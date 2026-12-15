# FlowChartAnimatorMCP — Roadmap

## v1: Core Whimsical Animator (MVP)
**Goal:** Deterministic, 60fps Whimsical-style flowchart animations (`.mp4` & `.gif`) driven by JSON/YAML via MCP.
* **Language & Stack:** Rust (`rmcp`, `tiny-skia`, `cosmic-text`, `serde`, `serde_yaml`) + Graphviz (`dot -Tjson`) + `ffmpeg`.
* **Objects:** `card`, `database`, `user`, `cloud`, `group` (subgraph), `custom` (YAML/JSON style + `.svg`/`.png` icon), plus `DrawableObject` Rust trait.
* **Actions:** `highlight`, `send_packet`, `zoom_to`, `caption`, and `parallel` step execution.
* **Text on Video:** Optional `title` + per-step `caption` narration bar.
* **Presets:** `16:9`, `9:16`, `1:1` aspect ratios; `whimsical-dark` & `whimsical-light` themes.

## v2: Rich Technical Explainers
**Goal:** Expand beyond flowcharts into code walkthroughs, math, and voiceover.
* `code_block` object with syntax highlighting and animated line/diff transitions.
* Audio / voiceover support (optional `audio_path` muxing + TTS integration).
* LaTeX / math equation rendering.
* Additional diagram types: `sequence_diagram` and `chart`.

## v3: Zero-Dependency Distribution
**Goal:** Eliminate external system binaries for true single-binary distribution.
* Pure-Rust Sugiyama graph layout (replacing Graphviz `dot`).
* Optional pure-Rust GIF/video encoding or bundled `ffmpeg` static libs.
