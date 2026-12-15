# v1 Spec: Layout, Renderer, Exporter & MCP

## 1. Layout Engine (`dot -Tjson`)
* Converts `objects`, `groups` (`cluster_<id>`), and `edges` into DOT format.
* Runs `dot -Tjson` and parses node `(x, y, width, height)`, group bounding boxes, and edge spline control points into world coordinates.

## 2. 2D Renderer (`tiny-skia` + `cosmic-text`)
* Renders each frame onto a `tiny-skia::Pixmap` at the target resolution (`1920x1080`, `1080x1920`, or `1080x1080`).
* Draw order: Background → Groups → Edges → Objects → Packets → Title → Caption bar.
* Uses `cosmic-text` for crisp, wrapped typography.

## 3. Exporter (`ffmpeg`)
* Spawns `ffmpeg` reading raw RGBA frames from `stdin`:
  `-f rawvideo -pix_fmt rgba -s WxH -r FPS -i pipe:0`
* Outputs `.mp4` (H.264, `yuv420p`) or `.gif` (`palettegen`/`paletteuse`).
* No temporary PNG files written to disk.

## 4. MCP Server (`rmcp`)
* Runs over stdio.
* Exposes `create_flowchart_animation`, returning `output_path`, duration, frame count, and resolution on success, or structured validation/render errors.
