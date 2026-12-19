# AGENTS.md — Project Guidelines

## Repository Overview
**FlowChartAnimatorMCP** is a Rust MCP server (`rmcp`) that converts declarative JSON/YAML scene definitions into 60fps Whimsical-style animated `.mp4` videos and `.gif`s using Graphviz (`dot -Tjson`), `tiny-skia` + `cosmic-text`, and `ffmpeg`.

## Build & Test Rules (Important)
* **CPU / Job Limit:** Always pass `-j 4` (max `-j 6`) to Cargo commands so the machine does not struggle:
  * `cargo build -j 4`
  * `cargo test -j 4`
  * `cargo check -j 4`
* **System Dependencies:** `dot` (Graphviz) and `ffmpeg` are required in `$PATH` for layout and export.

## Spec-TDD Workflow
1. **Spec First:** Read the relevant module spec in `docs/v1/spec/` (`schema.md`, `objects.md`, `timeline.md`, `renderer.md`) and `docs/v1/tasks.md` before writing code.
2. **Red → Green → Refactor:**
   * Write unit/integration tests first and verify they fail.
   * Implement the minimum clean code to make tests pass.
   * Refactor without breaking tests.
3. **Extensibility:** Keep objects (`DrawableObject` trait), themes, and schema pre-processing (`imports`, `templates`) modular.
