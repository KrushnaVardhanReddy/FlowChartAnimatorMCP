# v1 Spec: Scene Schema & Validation

## Input Format
`create_flowchart_animation` accepts either **JSON** or **YAML** matching the `Scene` schema:

```yaml
title: "Optional Video Title"
theme: whimsical-dark        # whimsical-dark | whimsical-light
aspect_ratio: "16:9"         # 16:9 (1920x1080) | 9:16 (1080x1920) | 1:1 (1080x1080)
fps: 60                      # default: 60 (30 recommended for GIF)
output_path: /tmp/out.mp4    # absolute path (.mp4 or .gif)

components: {}               # optional reusable custom object styles
groups: []                   # optional subgraphs/containers
objects: []                  # nodes to render
edges: []                    # directed connections
steps: []                    # animation timeline
```

## Validation Rules
1. `output_path` must be an **absolute path** ending in `.mp4` or `.gif`.
2. `aspect_ratio` must be `"16:9"`, `"9:16"`, or `"1:1"`.
3. `fps` must be `> 0`.
4. Every `edge.from` and `edge.to` must reference an existing `object.id`.
5. Every `object.group` (if set) must reference an existing `group.id`.
6. Every `step` target (`object.id` or `edge`) must exist, and `duration_ms` must be `> 0`.
