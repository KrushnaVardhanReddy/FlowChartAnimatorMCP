# Session Handoff

## Current State
* **Branch:** `feature/dev`
* **Status:** v1 is implemented and compiles cleanly (`cargo build -j 4`).
* **Tests (`cargo test -j 4`):** 27 passed, 1 failed (`mcp::tests::e2e_create_flowchart_animation_from_yaml` failed only because `dot` / Graphviz is not installed in `$PATH` on this machine).

## Implemented Modules
* `src/schema.rs` — JSON/YAML `Scene` parsing, validation, hex/token colors.
* `src/layout/` — DOT generator (`dot.rs`) and `dot -Tjson` parser/runner (`parser.rs`).
* `src/timeline/` — Cubic ease-in-out (`easing.rs`), `Camera` (`camera.rs`), sequential & `parallel` step evaluator (`mod.rs`).
* `src/theme.rs` & `src/objects/mod.rs` — `whimsical-dark` / `whimsical-light` themes, `DrawableObject` trait (`Card`, `Database`, `User`, `Cloud`, `Custom`).
* `src/render/` — `cosmic-text` text/title/caption renderer (`text.rs`) and `tiny-skia` frame compositor (`mod.rs`).
* `src/export.rs` — `ffmpeg` raw RGBA pipe exporter (`.mp4` & `.gif`).
* `src/mcp.rs` & `src/main.rs` — `rmcp` stdio MCP server (`create_flowchart_animation`) + CLI (`flowchart-mcp render <file>`).

## Important Rules
* Always pass `-j 4` (max `-j 6`) to `cargo build` / `cargo test` (see `AGENTS.md`).
* Spec-TDD docs live in `docs/v1/`.

## Next Steps
1. Install Graphviz (`sudo apt-get install graphviz`) and re-run `cargo test -j 4` to verify the e2e test passes.
2. Wire `imports` and `templates` pre-processing into `Scene` loading if not yet expanded.
3. Run `graphify` / generate wiki if desired, then merge `feature/dev` -> `main`.
