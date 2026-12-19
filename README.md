# FlowChartAnimatorMCP

A lightweight, deterministic **Model Context Protocol (MCP)** server written in **Rust** that compiles to a fast native binary and converts structured object-and-step definitions (JSON/YAML) into smooth, Whimsical-style animated **MP4 videos and GIFs**.

Instead of relying on unpredictable AI video generation models that hallucinate text or distort shapes, this tool gives an LLM a simple, declarative animation engine. The LLM translates plain-text explanations into high-level objects (`node`, `edge`, `packet`, `camera`, `caption`) and steps, and the MCP server deterministically renders crisp 60fps animations.

---

## Why Rust?

* **Crisp 2D Vector & Text Rendering:** Uses `tiny-skia` for anti-aliased Whimsical-style shapes (rounded cards, cylinders, bezier arrows) and `cosmic-text` for sharp typography.
* **Smooth 60fps Motion:** Native keyframe easing, moving data packets, highlights, and camera pan/zoom—piped directly to `ffmpeg` without writing temporary PNGs to disk.
* **100% Deterministic & Predictable:** Text, boxes, and arrows never warp or hallucinate.
* **Write Once, Reuse Infinitely:** The LLM does not write rendering code for each request; it simply calls `create_flowchart_animation` with structured JSON/YAML.

---

## Architecture & Workflow

1. **User Prompt:** You describe a process or architecture in plain English (e.g., *"Animate how OAuth2 works"*).
2. **LLM Choreography:** The AI maps your explanation into a declarative scene:
   * `objects`: Whimsical-style nodes (`card`, `database`, `user`, `cloud`, `code`).
   * `edges`: Directed arrows connecting objects.
   * `steps`: Timeline actions (`zoom_to`, `highlight`, `send_packet`, `caption`) with durations.
3. **Layout & Render:**
   * **Graphviz (`dot -Tjson`)** computes exact node positions and edge splines.
   * **Rust (`tiny-skia` + `cosmic-text`)** renders smooth 60fps frames with easing.
   * **FFmpeg** encodes the raw RGBA stream directly into `.mp4` or `.gif`.

---

## Tech Stack

| Component | Crate / Tool | Purpose |
| :--- | :--- | :--- |
| **MCP Server** | `rmcp` | Official Rust MCP SDK |
| **Layout Engine** | Graphviz (`dot -Tjson`) | Automatic node & edge coordinates |
| **2D Rendering** | `tiny-skia` + `cosmic-text` | Whimsical-style shapes, arrows & crisp text |
| **Video / GIF Export** | `ffmpeg` | Encodes raw frames to `.mp4` or `.gif` |

---

## Prerequisites

* **Rust / Cargo** (1.80+)
* **Graphviz** (`dot` in `$PATH`)
* **FFmpeg** (`ffmpeg` in `$PATH`)

### Install Graphviz & FFmpeg
* **macOS:** `brew install graphviz ffmpeg`
* **Linux (Ubuntu/Debian):** `sudo apt-get install graphviz ffmpeg`
* **Windows:** `winget install graphviz ffmpeg`

---

## Setup & Installation

1. Build the release binary:
```bash
cargo build --release
```

2. Add the compiled binary to your MCP client configuration (e.g., `claude_desktop_config.json` or `.cursor/mcp.json`):

```json
{
  "mcpServers": {
    "flowchart-animator": {
      "command": "/absolute/path/to/target/release/flowchart-mcp"
    }
  }
}
```

---

## Grid Layout (`row`, `col`)

There is **no fixed row or column limit** — the grid is **dynamic** and automatically sizes to `(max_row + 1)` rows × `(max_col + 1)` columns based on your objects:

- **0-indexed**: `(0, 0)` is top-left (`row` increases downward, `col` increases rightward).
- **Auto-sizing**: Each column expands to the widest object in that column (default `160px`, gap `64px`), and each row expands to the tallest object in that row (default `72px`, gap `56px`).
- **Auto-fit**: The camera scales the entire grid to fit the output resolution.

![Grid Layout Matrix](docs/assets/grid_matrix.gif)

*Generated from [`examples/grid_matrix.yaml`](examples/grid_matrix.yaml)*

---

## Example Tool Payload

Behind the scenes, your AI assistant invokes `create_flowchart_animation` using structured JSON/YAML like this:

```yaml
theme: dark
output_path: /tmp/architecture.mp4
fps: 60

objects:
  - id: client
    type: user
    label: Client
  - id: api
    type: card
    label: API Gateway
  - id: db
    type: database
    label: Postgres

edges:
  - { from: client, to: api, label: HTTPS }
  - { from: api, to: db, label: Query }

steps:
  - action: zoom_to
    target: [client, api]
    duration_ms: 600
    caption: "1. Client initiates request"

  - action: send_packet
    from: client
    to: api
    duration_ms: 800
    caption: "2. API Gateway authenticates request"

  - action: send_packet
    from: api
    to: db
    duration_ms: 800
    caption: "3. Database fetches records"
```

---

## Extensible Custom Objects

Users can extend the object library in two ways:
* **Data-Driven (No Recompile):** Define reusable custom styles/components in YAML/JSON (shape, colors, corner radius, or custom `.svg`/`.png` icon) and reference them by name in `objects`.
* **Rust Trait (`DrawableObject`):** Developers can implement a single `draw(&self, canvas, state)` trait to add new built-in visual primitives.

---

## Future Extensions

* **Pure-Rust Layout:** Replace Graphviz CLI with a pure-Rust Sugiyama layout crate for fewer external dependencies.
* **Additional Primitives:** Add `code_block`, `sequence_diagram`, and `chart` object types.
* **Custom Themes:** Support custom color palettes and SVG/PNG icons inside nodes.
