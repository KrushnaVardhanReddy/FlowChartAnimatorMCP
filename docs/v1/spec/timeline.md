# v1 Spec: Timeline & Actions

## Supported Actions
* `highlight` — Increases glow/opacity on `target` objects while subtly dimming non-targeted objects.
* `send_packet` — Animates a glowing dot/badge along an edge from `from` to `to`.
* `zoom_to` — Smoothly pans and zooms the camera to frame `target` objects.
* `caption` — Displays a narration bar at the bottom of the frame for the step's duration.
* `wait` — Pauses the animation for `duration_ms` (e.g., giving viewers time to read a caption).
* `type_text` — Progressively types `text` into a target `terminal` object over `duration_ms`, with optional `prompt`, `append`, and `cursor` options.

## Sequential & Parallel Execution
* Steps in `steps:` execute **sequentially** by default.
* A step can contain `parallel:` to run multiple actions **concurrently**; the step's total duration is `max(child.duration_ms)`.

```yaml
steps:
  - action: zoom_to
    target: [client, api]
    duration_ms: 600
    caption: "1. Client initiates request"
  - parallel:
      - action: send_packet
        from: client
        to: api
        duration_ms: 800
      - action: highlight
        target: [api]
        duration_ms: 800
    caption: "2. Request arrives at API Gateway"
```

## Easing
All interpolations (`zoom_to`, `highlight`, `send_packet`) use **cubic ease-in-out** by default.
