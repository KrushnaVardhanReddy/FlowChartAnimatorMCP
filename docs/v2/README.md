# v2 Specification & TDD Plan

**v1 is complete!** All 41 tests pass, and the core Rust MCP server (`rmcp`), `row`/`col` grid + Graphviz layout, `minijinja` + `values.yaml` + `imports:` + `scenes:` transitions, `rayon` parallel rendering, and `h264_nvenc` GPU export are working.

## v2 Focus: Audio, Narration & Rich Explainers
* [Audio & Narration Spec](spec/audio.md) — Local TTS (`sherpa-onnx` / `loqui-kokoro`), external `.mp3`/`.wav` files, external HTTP/OpenAI-compatible TTS, and background music ducking.
* [v2 TDD Tasks](tasks.md) — Step-by-step **Red → Green → Refactor** implementation plan.
