# v1 Spec: Scene Schema & Validation

## Input Format
`create_flowchart_animation` accepts either **JSON** or **YAML** matching the `Scene` schema:

```yaml
imports:                     # optional: split scenes/components across files
  - ./components.yaml
  - ./scenes/01_auth.yaml

title: "Optional Video Title"
theme: whimsical-dark        # whimsical-dark | whimsical-light
aspect_ratio: "16:9"         # 16:9 (1920x1080) | 9:16 (1080x1920) | 1:1 (1080x1080)
direction: LR                # LR (Left-to-Right) | TB (Top-to-Bottom)
fps: 60                      # default: 60 (30 recommended for GIF)
output_path: /tmp/out.mp4    # absolute path (.mp4 or .gif)

components: {}               # optional reusable custom object styles
templates: {}                # optional reusable step macros (like functions)
groups: []                   # optional subgraphs/containers
objects: []                  # nodes to render
edges: []                    # directed connections
steps: []                    # animation timeline
```

## Modularity (`imports` & `templates`)
* **`imports`:** Relative or absolute paths to other `.yaml`/`.json` files. Imported `components`, `templates`, `groups`, `objects`, `edges`, and `steps` are merged in order before validation.
* **`templates`:** Parameterized step macros (`params` + `steps`) invoked via `use: <name>` and `with: { ... }` inside `steps:`.

## Validation Rules
1. `output_path` must be an **absolute path** ending in `.mp4` or `.gif`.
2. `aspect_ratio` must be `"16:9"`, `"9:16"`, or `"1:1"`.
3. `fps` must be `> 0`.
4. Every `edge.from` and `edge.to` must reference an existing `object.id`.
5. Every `object.group` (if set) must reference an existing `group.id`.
6. Every `step` target (`object.id` or `edge`) must exist, and `duration_ms` must be `> 0`.

## Color & Styling Rules
* **Hex Colors:** Supports `#RRGGBB` and `#RRGGBBAA` (e.g., `#000000`, `#3B82F6`, `#00000080`).
* **Theme Tokens:** Also accepts `primary`, `accent`, `success`, `warning`, `danger`, `muted`.
* **Auto-Contrast:** If `fill` is customized without `text_color`, the renderer automatically picks light or dark text based on background luminance.
