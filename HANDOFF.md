# Session Handoff

## Current State
* **Branch:** `feature/dev`
* **Status:** v1 + v2 Audio/Narration + SVG Icons + Terminal/Typewriter are implemented and pushed.
* **Tests (`cargo test -j 4`):** `52 passed, 1 failed` (`audio::tests::http_tts_synthesizes_and_probes_duration` fails inside sandbox due to network restriction; passes outside sandbox).

---

## What's Done
* **Core Engine (v1):**
  * `src/schema.rs` — JSON/YAML `Scene` parsing, validation, hex/token colors, `row`/`col` grid fields, `icon`/`icon_size`/`icon_color`/`text_align`, `audio`/`narration`, `terminal`/`type_text`.
  * `src/loader.rs` — Helm-style `values.yaml` + `minijinja` templating + recursive `imports:` + `scenes:` transitions.
  * `src/layout/` — Graphviz `dot -Tjson` (`dot.rs`, `parser.rs`) + pure-Rust dynamic 0-indexed `row`/`col` grid layout (`grid.rs`).
  * `src/timeline/` — Cubic ease-in-out (`easing.rs`), `Camera` (`camera.rs`), sequential & `parallel` steps, `type_text` progressive reveal, and `effective_duration_ms` audio auto-stretch (`mod.rs`).
  * `src/theme.rs` & `src/objects/mod.rs` — `whimsical-dark` / `whimsical-light` themes, `DrawableObject` trait (`Card`, `Database`, `User`, `Cloud`, `Custom` with `resvg` SVG icons, `Terminal`).
  * `src/render/` — `cosmic-text` text/title/caption/monospace renderer (`text.rs`) and `tiny-skia` frame compositor + `blend_frames` transitions (`mod.rs`).
  * `src/audio/mod.rs` — `TtsProvider`, `HttpTts` (OpenAI-compatible `/v1/audio/speech`), `ffprobe` duration probing.
  * `src/export.rs` — `rayon` parallel frame rendering + `ffmpeg` raw RGBA pipe exporter (`.mp4`, `.gif`, `h264_nvenc` auto-detect, `adelay` + `amix` multi-track audio).
  * `src/mcp.rs` & `src/main.rs` — `rmcp` stdio MCP server (`create_flowchart_animation`) + CLI (`flowchart-mcp render <file>`).
* **Assets, Examples & Docs:**
  * `assets/icons/*.svg` — 6 Lucide SVG icons (`cloud`, `cpu`, `database`, `lock`, `server`, `user`).
  * `examples/` — `transformer/`, `math_addition.yaml`, `oauth2_flow/`, `rag_pipeline/`, `cicd_pipeline/`, `kafka_events/`, `dns_https/`, `icons_showcase/`, `grid_matrix.yaml`, `terminal_demo.yaml`.
  * `docs/assets/` — `grid_matrix.gif` and `terminal_demo.gif` embedded/referenced in `README.md`.
  * `docs/v1/` & `docs/v2/` — Spec-TDD specs, `docs/RULES.md`, `docs/roadmap.md`, `docs/competitors.md`.

---

## What's Pending (Next Polish & Features)
1. **Arrowheads, Card Shadows & Smart Edge Routing:**
   * Add arrowheads at edge endpoints in `src/render/mod.rs`.
   * Add soft drop shadows behind cards in `src/objects/mod.rs`.
   * Add orthogonal Manhattan edge routing with rounded corners in `src/layout/grid.rs`.
2. **Zero-Setup Built-in TTS (`--features tts`):**
   * Add optional `tts` feature in `Cargo.toml` (`loqui-kokoro` or `sherpa-onnx`) so narration works without an external HTTP TTS server.
3. **Rich Content Objects (`code_block`, `table`):**
   * `code_block` with `syntect` syntax highlighting + line numbers.
   * `table` with `headers` + `rows`.
4. **Animation Primitives (`fade_in`, `scale_in`, `draw`):**
   * Per-object `opacity` / `scale` and per-edge `draw_progress` in `src/timeline/mod.rs` + `src/render/mod.rs`.
5. **Live Preview (`flowchart-mcp watch`):**
   * Hot-reload local HTTP frame scrubber using `notify`.
6. **Release:**
   * Merge `feature/dev` -> `main` once ready.

---

## Important Rules
* Always pass `-j 4` (max `-j 6`) to `cargo build` / `cargo test` (see `AGENTS.md`).
* Follow Spec-TDD: update `docs/v1/` or `docs/v2/` specs before implementing.
