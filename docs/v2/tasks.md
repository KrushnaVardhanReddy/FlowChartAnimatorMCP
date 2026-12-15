# v2 Tasks — Spec-TDD Plan (`tasks.md`)

Follow **Red → Green → Refactor**: write failing tests first, implement minimal code, then refactor.

## Phase 1: Audio Schema & Timeline Sync
- [ ] **Task 2.1: Audio & Narration Schema (TDD)**
  - *Tests:* Parse `audio`, `tts`, and per-step `narration` (`text` or `file`); reject invalid `volume` (`< 0.0` or `> 1.0`).
  - *Impl:* Extend `src/schema.rs`.
- [ ] **Task 2.2: Duration Auto-Stretch (TDD)**
  - *Tests:* Given a step with `duration_ms: 1000` and `audio_ms: 2400`, assert effective step duration is `2600ms`.
  - *Impl:* Extend `src/timeline/mod.rs`.

## Phase 2: Pluggable TTS & External Audio
- [ ] **Task 2.3: `TtsProvider` Trait & External File/HTTP (TDD)**
  - *Tests:* Mock HTTP TTS endpoint + local `.wav` file duration probe.
  - *Impl:* `src/audio/mod.rs` (`TtsProvider` trait, `FileAudio`, `HttpTts`).
- [ ] **Task 2.4: Local Offline TTS (`--features tts`) (TDD)**
  - *Tests:* Synthesize `"Hello"` to `.wav` bytes when `tts` feature is enabled.
  - *Impl:* `src/audio/local_tts.rs` (`sherpa-onnx` / `loqui-kokoro`).

## Phase 3: FFmpeg Multi-Track Mixing
- [ ] **Task 2.5: Narration + Background Music Muxing (TDD)**
  - *Tests:* Mix 2 delayed narration clips + background music into `.mp4` and verify output has an audio stream.
  - *Impl:* Extend `src/export.rs`.
