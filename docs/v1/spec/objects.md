# v1 Spec: Objects & Extensibility

## Built-in Objects
* `card` — Rounded rectangle with clean border and label.
* `database` — Cylinder shape with label.
* `user` — Circle/person icon with label.
* `cloud` — Cloud silhouette with label.
* `terminal` — Dark terminal window with macOS-style titlebar dots, monospace text, and progressive typing support.
* `group` — Labeled container box grouping child objects (mapped to Graphviz `cluster_<id>`).
* `edge` — Directed arrow connecting two objects, with optional `label`, `color`, and `style` (`solid` | `dashed` | `dotted`).

## Extending Objects (Two Ways)

### 1. Data-Driven (No Recompile)
Users can define reusable styles in `components` (inline or in `~/.config/flowchart-mcp/objects.yaml`):
```yaml
components:
  redis:
    shape: rect              # rect | pill | cylinder | circle
    fill: "#DC382D"
    stroke: "#FFFFFF"
    radius: 12
    icon: /path/to/redis.svg # optional .svg or .png
```
And reference it in `objects`:
```yaml
objects:
  - id: cache
    type: custom
    component: redis
    label: "Redis Cache"
```

### 2. Shareable Packs (Zero-Code)
Anyone can publish a folder with `objects.yaml` + `icons/*.svg` (e.g., `aws-pack/` or `k8s-pack/`), and others can use it immediately via:
```yaml
imports:
  - ./aws-pack/objects.yaml
```
Or drop it into `~/.config/flowchart-mcp/` to make it available globally across all prompts.

### 3. Rust Trait (`DrawableObject`)
Developers can add new built-in primitives by implementing:
```rust
pub trait DrawableObject {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme);
}
```
