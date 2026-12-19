use crate::schema::AudioConfig;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct NarrationClip {
    pub path: PathBuf,
    pub start_ms: u64,
}

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("ffmpeg not found in PATH: {0}")]
    FfmpegNotFound(String),
    #[error("ffmpeg failed with status {status}: {stderr}")]
    FfmpegFailed { status: i32, stderr: String },
    #[error("unsupported output format (expected .mp4 or .gif): {0}")]
    UnsupportedFormat(String),
    #[error("invalid frame buffer size: expected {expected} bytes, got {actual}")]
    InvalidFrameSize { expected: usize, actual: usize },
    #[error("no frames provided to export")]
    EmptyFrames,
    #[error("I/O error during export: {0}")]
    Io(#[from] std::io::Error),
}

fn has_nvenc() -> bool {
    Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=256x256:d=0.1",
            "-c:v",
            "h264_nvenc",
            "-f",
            "null",
            "-",
        ])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

pub fn export_frames<I>(
    frames: I,
    width: u32,
    height: u32,
    fps: u32,
    output_path: &Path,
    audio_path: Option<&str>,
) -> Result<(), ExportError>
where
    I: IntoIterator<Item = Vec<u8>>,
{
    let ext = output_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    if ext != "mp4" && ext != "gif" {
        return Err(ExportError::UnsupportedFormat(
            output_path.display().to_string(),
        ));
    }

    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let size_arg = format!("{}x{}", width, height);
    let fps_arg = fps.to_string();
    let out_arg = output_path.to_string_lossy().to_string();

    let mut args = vec![
        "-y".to_string(),
        "-f".to_string(),
        "rawvideo".to_string(),
        "-pix_fmt".to_string(),
        "rgba".to_string(),
        "-s".to_string(),
        size_arg,
        "-r".to_string(),
        fps_arg,
        "-i".to_string(),
        "pipe:0".to_string(),
    ];

    if ext == "mp4" {
        if let Some(audio) = audio_path {
            args.extend(["-i".to_string(), audio.to_string()]);
        }
        let video_codec = if has_nvenc() {
            "h264_nvenc"
        } else {
            "libx264"
        };
        args.extend([
            "-c:v".to_string(),
            video_codec.to_string(),
            "-pix_fmt".to_string(),
            "yuv420p".to_string(),
            "-movflags".to_string(),
            "+faststart".to_string(),
        ]);
        if audio_path.is_some() {
            args.extend([
                "-map".to_string(),
                "0:v:0".to_string(),
                "-map".to_string(),
                "1:a:0".to_string(),
                "-shortest".to_string(),
                "-c:a".to_string(),
                "aac".to_string(),
            ]);
        }
        args.push(out_arg);
    } else {
        args.extend([
            "-vf".to_string(),
            "split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse".to_string(),
            "-loop".to_string(),
            "0".to_string(),
            out_arg,
        ]);
    }

    run_ffmpeg_with_frames(&args, frames, width, height)
}

pub fn export_frames_with_audio<I>(
    frames: I,
    width: u32,
    height: u32,
    fps: u32,
    output_path: &Path,
    bg_audio: Option<&AudioConfig>,
    narration_clips: &[NarrationClip],
) -> Result<(), ExportError>
where
    I: IntoIterator<Item = Vec<u8>>,
{
    let ext = output_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    if ext != "mp4" && ext != "gif" {
        return Err(ExportError::UnsupportedFormat(
            output_path.display().to_string(),
        ));
    }

    if ext == "gif" || (bg_audio.is_none() && narration_clips.is_empty()) {
        return export_frames(frames, width, height, fps, output_path, None);
    }

    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let size_arg = format!("{}x{}", width, height);
    let fps_arg = fps.to_string();
    let out_arg = output_path.to_string_lossy().to_string();

    let mut args = vec![
        "-y".to_string(),
        "-f".to_string(),
        "rawvideo".to_string(),
        "-pix_fmt".to_string(),
        "rgba".to_string(),
        "-s".to_string(),
        size_arg,
        "-r".to_string(),
        fps_arg,
        "-i".to_string(),
        "pipe:0".to_string(),
    ];

    let mut next_idx = 1usize;
    let mut filter_parts = Vec::new();
    let mut mix_inputs = Vec::new();

    if let Some(bg) = bg_audio {
        args.extend(["-i".to_string(), bg.path.clone()]);
        filter_parts.push(format!("[{next_idx}:a]volume={:.3}[bg]", bg.volume));
        mix_inputs.push("[bg]".to_string());
        next_idx += 1;
    }

    for (i, clip) in narration_clips.iter().enumerate() {
        args.extend([
            "-i".to_string(),
            clip.path.to_string_lossy().to_string(),
        ]);
        let delay = clip.start_ms;
        filter_parts.push(format!("[{next_idx}:a]adelay={delay}|{delay}[n{i}]"));
        mix_inputs.push(format!("[n{i}]"));
        next_idx += 1;
    }

    let mix_count = mix_inputs.len();
    filter_parts.push(format!(
        "{}amix=inputs={mix_count}:duration=longest:normalize=0[aout]",
        mix_inputs.concat()
    ));
    let filter_complex = filter_parts.join(";");

    let video_codec = if has_nvenc() {
        "h264_nvenc"
    } else {
        "libx264"
    };

    args.extend([
        "-filter_complex".to_string(),
        filter_complex,
        "-c:v".to_string(),
        video_codec.to_string(),
        "-pix_fmt".to_string(),
        "yuv420p".to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
        "-map".to_string(),
        "0:v:0".to_string(),
        "-map".to_string(),
        "[aout]".to_string(),
        "-shortest".to_string(),
        "-c:a".to_string(),
        "aac".to_string(),
        out_arg,
    ]);

    run_ffmpeg_with_frames(&args, frames, width, height)
}

fn run_ffmpeg_with_frames<I>(
    args: &[String],
    frames: I,
    width: u32,
    height: u32,
) -> Result<(), ExportError>
where
    I: IntoIterator<Item = Vec<u8>>,
{
    let mut child = Command::new("ffmpeg")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                ExportError::FfmpegNotFound(e.to_string())
            } else {
                ExportError::Io(e)
            }
        })?;

    let expected_bytes = (width as usize) * (height as usize) * 4;
    let mut frame_count = 0usize;

    {
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| ExportError::Io(std::io::Error::other("failed to open ffmpeg stdin")))?;

        for frame in frames {
            if frame.len() != expected_bytes {
                return Err(ExportError::InvalidFrameSize {
                    expected: expected_bytes,
                    actual: frame.len(),
                });
            }
            if let Err(e) = stdin.write_all(&frame) {
                drop(stdin);
                let output = child.wait_with_output()?;
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                    return Err(ExportError::FfmpegFailed {
                        status: output.status.code().unwrap_or(-1),
                        stderr,
                    });
                }
                if e.kind() == ErrorKind::BrokenPipe && frame_count > 0 {
                    return Ok(());
                }
                return Err(ExportError::Io(e));
            }
            frame_count += 1;
        }
    }

    if frame_count == 0 {
        let _ = child.kill();
        let _ = child.wait();
        return Err(ExportError::EmptyFrames);
    }

    let output = child.wait_with_output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(ExportError::FfmpegFailed {
            status: output.status.code().unwrap_or(-1),
            stderr,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn synthetic_frames(count: usize, width: u32, height: u32) -> Vec<Vec<u8>> {
        let len = (width * height * 4) as usize;
        (0..count)
            .map(|i| {
                let mut buf = vec![0u8; len];
                let r = ((i * 25) % 255) as u8;
                let g = 120u8;
                let b = 200u8;
                for px in buf.chunks_exact_mut(4) {
                    px[0] = r;
                    px[1] = g;
                    px[2] = b;
                    px[3] = 255;
                }
                buf
            })
            .collect()
    }

    #[test]
    fn exports_10_synthetic_frames_to_mp4() {
        let out = std::env::temp_dir().join("flowchart_mcp_test_export.mp4");
        let _ = fs::remove_file(&out);

        let frames = synthetic_frames(10, 64, 64);
        export_frames(frames, 64, 64, 10, &out, None).expect("mp4 export should succeed");

        let meta = fs::metadata(&out).expect("mp4 file should exist");
        assert!(meta.len() > 0, "mp4 file should be non-empty");
        let _ = fs::remove_file(&out);
    }

    #[test]
    fn exports_10_synthetic_frames_to_gif() {
        let out = std::env::temp_dir().join("flowchart_mcp_test_export.gif");
        let _ = fs::remove_file(&out);

        let frames = synthetic_frames(10, 64, 64);
        export_frames(frames, 64, 64, 10, &out, None).expect("gif export should succeed");

        let meta = fs::metadata(&out).expect("gif file should exist");
        assert!(meta.len() > 0, "gif file should be non-empty");
        let _ = fs::remove_file(&out);
    }

    #[test]
    fn exports_10_frames_with_bg_and_narration_audio() {
        let dir = std::env::temp_dir();
        let bg_wav = dir.join("flowchart_mcp_test_bg.wav");
        let clip1_wav = dir.join("flowchart_mcp_test_clip1.wav");
        let clip2_wav = dir.join("flowchart_mcp_test_clip2.wav");
        let out_mp4 = dir.join("flowchart_mcp_test_mixed.mp4");
        let _ = fs::remove_file(&out_mp4);

        for (p, dur) in [(&bg_wav, "1.5"), (&clip1_wav, "0.3"), (&clip2_wav, "0.3")] {
            let status = Command::new("ffmpeg")
                .args(["-y", "-f", "lavfi", "-i", "anullsrc=r=44100:cl=mono", "-t", dur])
                .arg(p)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("ffmpeg should generate synthetic wav");
            assert!(status.success());
        }

        let bg = AudioConfig {
            path: bg_wav.to_string_lossy().to_string(),
            volume: 0.2,
        };
        let clips = vec![
            NarrationClip {
                path: clip1_wav.clone(),
                start_ms: 0,
            },
            NarrationClip {
                path: clip2_wav.clone(),
                start_ms: 400,
            },
        ];

        let frames = synthetic_frames(10, 64, 64);
        export_frames_with_audio(frames, 64, 64, 10, &out_mp4, Some(&bg), &clips)
            .expect("mixed mp4 export should succeed");

        let meta = fs::metadata(&out_mp4).expect("mixed mp4 should exist");
        assert!(meta.len() > 0, "mixed mp4 should be non-empty");

        let probe = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-select_streams",
                "a",
                "-show_entries",
                "stream=codec_type",
                "-of",
                "default=noprint_wrappers=1:nokey=1",
            ])
            .arg(&out_mp4)
            .output()
            .expect("ffprobe should run");
        assert!(probe.status.success());
        let streams = String::from_utf8_lossy(&probe.stdout);
        assert!(
            streams.trim().contains("audio"),
            "expected audio stream in mp4, got: {streams}"
        );

        let _ = fs::remove_file(&bg_wav);
        let _ = fs::remove_file(&clip1_wav);
        let _ = fs::remove_file(&clip2_wav);
        let _ = fs::remove_file(&out_mp4);
    }
}
