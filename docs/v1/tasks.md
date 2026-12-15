# v1 Tasks — Spec-TDD Plan (`TASKS_V1.md`)

Follow **Red → Green → Refactor** for every task: write the unit/integration test first, watch it fail, implement the minimum code to pass, then clean up.

---

## Phase 1: Project Setup & Schema
- [ ] **Task 1.1: Initialize Cargo Workspace**
  - Create `Cargo.toml` with `rmcp`, `tiny-skia`, `cosmic-text`, `serde`, `serde_json`, `serde_yaml`, `thiserror`, `tokio`.
- [ ] **Task 1.2: Scene Schema & Validation (TDD)**
  - *Tests:* Parse valid JSON/YAML scenes; reject relative `output_path`, unknown `edge` node IDs, invalid `aspect_ratio`, or `duration_ms == 0`.
  - *Impl:* `src/schema.rs` (`Scene`, `ObjectDef`, `EdgeDef`, `StepDef`, `validate()`).

## Phase 2: Layout Engine
- [ ] **Task 2.1: DOT Generator (TDD)**
  - *Tests:* Given `objects`, `groups`, and `edges`, assert generated DOT string contains `cluster_` subgraphs and valid node/edge declarations.
  - *Impl:* `src/layout/dot.rs`.
- [ ] **Task 2.2: `dot -Tjson` Parser (TDD)**
  - *Tests:* Parse fixture JSON output from `dot -Tjson` into `LayoutGraph` with exact node `(x, y, w, h)`, group bounds, and edge spline points.
  - *Impl:* `src/layout/parser.rs` + `dot` CLI runner.

## Phase 3: Timeline & Easing
- [ ] **Task 3.1: Easing & Camera Math (TDD)**
  - *Tests:* `ease_in_out(0.0) == 0.0`, `ease_in_out(0.5) == 0.5`, `ease_in_out(1.0) == 1.0`; `zoom_to` interpolates camera center and scale smoothly.
  - *Impl:* `src/timeline/easing.rs` & `src/timeline/camera.rs`.
- [ ] **Task 3.2: Step & Parallel Timeline Evaluator (TDD)**
  - *Tests:* Sequential steps sum durations; `parallel` step takes `max(child_durations)` and activates all child actions simultaneously; `send_packet` progress `t` moves from `0.0` to `1.0`.
  - *Impl:* `src/timeline/mod.rs`.

## Phase 4: Extensible Objects & 2D Renderer
- [ ] **Task 4.1: Themes & `DrawableObject` Trait (TDD)**
  - *Tests:* `whimsical-dark` and `whimsical-light` theme lookups; `Card`, `Database`, `User`, `Cloud`, and `Custom` objects draw non-empty pixels onto a test `Pixmap`.
  - *Impl:* `src/objects/mod.rs`, `src/theme.rs`.
- [ ] **Task 4.2: Text & Caption Rendering (TDD)**
  - *Tests:* Rendering a `title` and `caption` onto a `Pixmap` modifies pixels in the expected top/bottom regions without panicking on long/wrapped text.
  - *Impl:* `src/render/text.rs` using `cosmic-text`.
- [ ] **Task 4.3: Full Frame Compositor (TDD)**
  - *Tests:* Render a 3-node `FrameState` to a `1920x1080` `Pixmap` and verify RGBA buffer length is `1920 * 1080 * 4`.
  - *Impl:* `src/render/mod.rs`.

## Phase 5: FFmpeg Exporter & MCP Server
- [ ] **Task 5.1: FFmpeg Pipe Exporter (TDD)**
  - *Tests:* Pipe 10 synthetic RGBA frames to `ffmpeg` and verify a valid `.mp4` and `.gif` file are created on disk (non-zero size).
  - *Impl:* `src/export.rs`.
- [ ] **Task 5.2: `rmcp` Server & `create_flowchart_animation` Tool (TDD)**
  - *Tests:* End-to-end test invoking the tool handler with a sample YAML/JSON payload and verifying the output `.mp4` exists.
  - *Impl:* `src/mcp.rs` & `src/main.rs`.
