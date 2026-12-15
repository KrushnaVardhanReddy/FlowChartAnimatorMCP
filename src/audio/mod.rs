use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("ffprobe not found in PATH: {0}")]
    FfprobeNotFound(String),
    #[error("ffprobe failed with status {status}: {stderr}")]
    FfprobeFailed { status: i32, stderr: String },
    #[error("invalid audio duration output from ffprobe: {0}")]
    InvalidDuration(String),
    #[error("curl not found in PATH: {0}")]
    CurlNotFound(String),
    #[error("http tts request failed with status {status}: {stderr}")]
    HttpFailed { status: i32, stderr: String },
    #[error("I/O error during audio operation: {0}")]
    Io(#[from] std::io::Error),
}

pub trait TtsProvider {
    fn synthesize(&self, text: &str, out_path: &Path) -> Result<u32, AudioError>;
}

pub fn probe_audio_duration_ms(path: &Path) -> Result<u32, AudioError> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ])
        .arg(path)
        .output()
        .map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                AudioError::FfprobeNotFound(e.to_string())
            } else {
                AudioError::Io(e)
            }
        })?;

    if !output.status.success() {
        return Err(AudioError::FfprobeFailed {
            status: output.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let secs: f64 = stdout
        .parse()
        .map_err(|_| AudioError::InvalidDuration(stdout.clone()))?;
    if !secs.is_finite() || secs < 0.0 {
        return Err(AudioError::InvalidDuration(stdout));
    }

    Ok((secs * 1000.0).round() as u32)
}

#[derive(Debug, Clone)]
pub struct HttpTts {
    pub endpoint: String,
    pub voice: String,
    pub model: String,
    pub api_key: Option<String>,
}

impl HttpTts {
    pub fn new(endpoint: impl Into<String>, voice: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            voice: voice.into(),
            model: "tts-1".to_string(),
            api_key: None,
        }
    }

    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }
}

impl TtsProvider for HttpTts {
    fn synthesize(&self, text: &str, out_path: &Path) -> Result<u32, AudioError> {
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let payload = serde_json::json!({
            "model": self.model,
            "input": text,
            "voice": self.voice,
        })
        .to_string();

        let mut cmd = Command::new("curl");
        cmd.args([
            "-sS",
            "-f",
            "-X",
            "POST",
            &self.endpoint,
            "-H",
            "Content-Type: application/json",
        ]);
        if let Some(key) = &self.api_key {
            cmd.args(["-H", &format!("Authorization: Bearer {}", key)]);
        }
        cmd.args(["-d", &payload, "-o"]).arg(out_path);

        let output = cmd.output().map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                AudioError::CurlNotFound(e.to_string())
            } else {
                AudioError::Io(e)
            }
        })?;

        if !output.status.success() {
            return Err(AudioError::HttpFailed {
                status: output.status.code().unwrap_or(-1),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }

        probe_audio_duration_ms(out_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_wav_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("flowchart_mcp_{name}_{nanos}.wav"))
    }

    fn generate_synthetic_wav(path: &Path, duration_secs: f32) {
        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=44100:cl=mono",
                "-t",
                &format!("{duration_secs}"),
            ])
            .arg(path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .expect("ffmpeg should be available for audio tests");
        assert!(status.success(), "ffmpeg failed to generate synthetic wav");
    }

    #[test]
    fn probe_audio_duration_ms_reads_synthetic_wav() {
        let wav_path = temp_wav_path("probe_500ms");
        generate_synthetic_wav(&wav_path, 0.5);

        let duration_ms = probe_audio_duration_ms(&wav_path).expect("probe should succeed");
        assert!(
            (450..=550).contains(&duration_ms),
            "expected ~500ms, got {duration_ms}ms"
        );

        let _ = std::fs::remove_file(&wav_path);
    }

    #[test]
    fn probe_audio_duration_ms_errors_on_missing_file() {
        let missing = temp_wav_path("does_not_exist");
        let err = probe_audio_duration_ms(&missing).unwrap_err();
        assert!(matches!(err, AudioError::FfprobeFailed { .. }));
    }

    #[test]
    fn http_tts_synthesizes_and_probes_duration() {
        let fixture_wav = temp_wav_path("http_fixture");
        generate_synthetic_wav(&fixture_wav, 0.5);
        let wav_bytes = std::fs::read(&fixture_wav).expect("read fixture wav");
        let _ = std::fs::remove_file(&fixture_wav);

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let addr = listener.local_addr().unwrap();

        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept connection");
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).expect("read request");
            let req = String::from_utf8_lossy(&buf[..n]);
            assert!(req.starts_with("POST /v1/audio/speech HTTP/"));

            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                wav_bytes.len()
            );
            stream.write_all(header.as_bytes()).unwrap();
            stream.write_all(&wav_bytes).unwrap();
            stream.flush().unwrap();
        });

        let out_wav = temp_wav_path("http_out");
        let tts = HttpTts::new(format!("http://{addr}/v1/audio/speech"), "af_heart");
        let duration_ms = tts
            .synthesize("Hello world", &out_wav)
            .expect("http tts should succeed");

        assert!(
            (450..=550).contains(&duration_ms),
            "expected ~500ms, got {duration_ms}ms"
        );

        handle.join().unwrap();
        let _ = std::fs::remove_file(&out_wav);
    }
}
