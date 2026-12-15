# FlowChartAnimatorMCP

A lightweight, deterministic **Model Context Protocol (MCP)** server written in **Go** (or Rust) that compiles to a single static binary and converts structured node-and-edge lists into step-by-step animated GIFs.

Instead of relying on unpredictable AI video generation models that hallucinate text or distort shapes, this tool gives an LLM a simple, rigid drawing engine. The LLM translates plain-text explanations into a structured JSON schema (`nodes`, `edges`, and `steps`), and the MCP server deterministically renders pixel-accurate flowcharts frame-by-frame.

---

## Why Go / Rust?

* **Single Binary Distribution:** No Python virtual environments, `pip` dependencies, or runtime version conflicts—just compile once and point your MCP client to the executable.
* **100% Deterministic & Predictable:** Text, boxes, and arrows never warp or hallucinate.
* **Zero Heavy UI Frameworks:** Uses **Graphviz** (`dot`) for automatic layout math and native standard library image/GIF encoders (`image/gif` in Go or the `gif` crate in Rust) to stitch frames in milliseconds.
* **Write Once, Reuse Infinitely:** The LLM does not write rendering code for each request; it simply calls the `create_flowchart_gif` tool with new JSON arguments.

---

## Architecture & Workflow

1. **User Prompt:** You describe a process or architecture in plain English (e.g., *"Animate how a Transformer processes text"*).
2. **LLM Choreography:** The AI maps your explanation into three simple lists:
   * `nodes`: Boxes with IDs and labels.
   * `edges`: Directed arrows connecting nodes.
   * `steps`: Frame-by-frame instructions specifying which nodes/edges to highlight and what caption to display.
3. **Deterministic Render:** The Go/Rust MCP server executes `create_flowchart_gif`, renders each frame via Graphviz `dot`, quantizes and stitches the frames natively in memory, and writes a looping `.gif` to disk.

---

## Tech Stack Options

| Language | Official / Popular MCP SDK | Layout Engine | GIF Assembly |
| :--- | :--- | :--- | :--- |
| **Go** *(Recommended for speed of build)* | `https://github.com` | Graphviz CLI (`os/exec` -> `dot -Tpng`) | Standard Library (`image/png`, `image/gif`, `image/draw`) |
| **Rust** | `rmcp` (Official Rust MCP SDK) | Graphviz CLI (`std::process::Command` -> `dot -Tpng`) | `image` + `gif` crates |

---

## Prerequisites

* **Go 1.22+** (or **Rust / Cargo**)
* **Graphviz** (System binary required for automatic flowchart layout)

### Install Graphviz
* **macOS:** `brew install graphviz`
* **Linux (Ubuntu/Debian):** `sudo apt-get install graphviz`
* **Windows:** `winget install graphviz`

---

## Setup & Installation (Go Example)

1. Build the binary:
```bash
go build -o flowchart-mcp .
```

2. Add the compiled binary to your MCP client configuration (e.g., `claude_desktop_config.json` or `.cursor/mcp.json`):

```json
{
  "mcpServers": {
    "flowchart-animator": {
      "command": "/absolute/path/to/flowchart-mcp"
    }
  }
}
```

---

## Example Tool Payload

Behind the scenes, your AI assistant invokes `create_flowchart_gif` using structured JSON like this:

```json
{
  "nodes": [
    {"id": "1", "label": "Client"},
    {"id": "2", "label": "API Gateway"},
    {"id": "3", "label": "Database"}
  ],
  "edges": [
    {"from": "1", "to": "2", "label": "HTTPS"},
    {"from": "2", "to": "3", "label": "Query"}
  ],
  "steps": [
    {
      "active_nodes": ["1"],
      "caption": "1. Client initiates request"
    },
    {
      "active_nodes": ["2"],
      "active_edges": [{"from": "1", "to": "2"}],
      "caption": "2. API Gateway authenticates request"
    },
    {
      "active_nodes": ["3"],
      "active_edges": [{"from": "2", "to": "3"}],
      "caption": "3. Database fetches records"
    }
  ],
  "output_path": "architecture.gif",
  "frame_duration_ms": 800
}
```

---

## Future Extensions

* **Zero External Dependencies:** Replace Graphviz CLI with a pure Go/Rust Sugiyama layout algorithm for a 100% standalone binary.
* **Additional Primitives:** Add `create_sequence_diagram_gif` and `create_moving_sprite_gif` tools to the same binary.
* **Custom Themes:** Support dark mode, custom palettes, and SVG/PNG sprite icons inside nodes.
