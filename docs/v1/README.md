# v1 Specification & TDD Plan

This folder contains the modular specification and TDD task list for **v1 (Core Whimsical Animator)**.

## Specification Modules
* [Schema & Validation](spec/schema.md) — Scene JSON/YAML format, presets, and validation rules.
* [Objects & Extensibility](spec/objects.md) — Built-in shapes, `custom` YAML/JSON components, and the `DrawableObject` Rust trait.
* [Timeline & Actions](spec/timeline.md) — `highlight`, `send_packet`, `zoom_to`, `caption`, `parallel` steps, and easing.
* [Layout, Renderer & MCP](spec/renderer.md) — `dot -Tjson` layout, `tiny-skia` + `cosmic-text` rendering, `ffmpeg` export, and `rmcp` server.

## Execution
* [v1 TDD Tasks](tasks.md) — Step-by-step **Red → Green → Refactor** implementation plan.
