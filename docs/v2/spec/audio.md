# v2 Spec: Audio & Narration (`audio.md`)

## 1. Goals
Support **three** ways to add audio/narration, all optional and configurable:
1. **Local Offline TTS (Default):** `sherpa-onnx` (or `loqui-kokoro`) behind `--features tts`—zero API keys, runs offline.
2. **External Audio Files:** Pre-recorded `.mp3`/`.wav` per step (`narration.file`) or background music (`audio.path`).
3. **External TTS / Integrations:** Any OpenAI-compatible `/v1/audio/speech` endpoint (e.g., `Kokoros` local server, OpenAI TTS, ElevenLabs) configured via `tts.endpoint` + optional `tts.api_key_env`.

---

## 2. Schema Extensions

```yaml
audio:
  path: /path/to/bg_music.mp3   # optional background music
  volume: 0.15                  # 0.0 - 1.0 (auto-ducked during narration)

tts:
  provider: local               # local | http
  voice: af_heart               # model/voice ID
  endpoint: http://localhost:8880/v1/audio/speech  # for provider: http

steps:
  - action: send_packet
    from: client
    to: api
    duration_ms: 1000
    caption: "1. Client sends HTTPS request"
    narration:
      text: "First, the client sends an HTTPS request to the API gateway."
      # OR file: /path/to/step1.mp3
```

---

## 3. Timeline & Mixing Rules
* **Auto-Stretch:** If a step has `narration` audio of length `audio_ms`, the step's effective duration becomes `max(step.duration_ms, audio_ms + 200)` so voiceovers never get cut off.
* **FFmpeg Mixing:** Concatenate per-step narration clips at their exact start timestamps (`adelay`), mix with background `audio.path` (`amix` + sidechain/volume ducking), and mux into the `.mp4`.
