# FlowChartAnimatorMCP — Framework Rules

Follow these rules (for both humans and AI assistants) to get clean, readable, zero-overlap animations every time.

## 1. Grid & Screen Limits
Use `row` and `col` on `objects` for predictable placement:
* **`16:9` (Widescreen):** ≤ 6 rows × ≤ 4 columns
* **`9:16` (Shorts / Reels):** ≤ 8 rows × ≤ 2 columns
* **`1:1` (LinkedIn / Square):** ≤ 5 rows × ≤ 3 columns

## 2. Helm-Style File Split
For anything larger than a quick 4-node diagram, split into:
* `values.yaml` — `theme`, `fps`, `aspect_ratio`, `step_duration`, `node_width`, `node_height`, `audio_path`
* `layout.yaml` — `groups`, `objects` (with `row`, `col`), `edges`
* `steps.yaml` — `steps` (`send_packet`, `highlight`, `caption`, `wait`)
* `main.yaml` — `imports:` + `{{ values.* }}`

## 3. Pacing & Captions
* Keep `step_duration` ≥ `1000ms`, with `800–1000ms` `wait` pauses on key takeaways.
* Keep `caption` short (≤ 10 words) so it fits cleanly in the bottom bar.
* Use `fps: 30` for fast iteration/GIFs; `fps: 60` for final MP4s.

## 4. Colors & Contrast
* Use `#RRGGBB` / `#RRGGBBAA` or theme tokens (`primary`, `accent`, `success`, `warning`, `danger`).
* Omit `text_color` to let auto-contrast pick readable light/dark text.

## 5. Camera
* Default to **one screen** (no `zoom_to`) so viewers see the entire system at once.
* Only use `zoom_to` for intentional close-up tours.
