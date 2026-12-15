# v1 Spec: Objects & Extensibility

## Built-in Objects
* `card` — Rounded rectangle with clean border and label.
* `database` — Cylinder shape with label.
* `user` — Circle/person icon with label.
* `cloud` — Cloud silhouette with label.
* `group` — Labeled container box grouping child objects (mapped to Graphviz `cluster_<id>`).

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

### 2. Rust Trait (`DrawableObject`)
Developers can add new built-in primitives by implementing:
```rust
pub trait DrawableObject {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme);
}
```
