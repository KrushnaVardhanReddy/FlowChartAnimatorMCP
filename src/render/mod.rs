pub mod text;

use crate::layout::parser::{LayoutGraph, Point};
use crate::objects::{create_object, rounded_rect_path, ObjectAnimState};
use crate::schema::Scene;
use crate::theme::Theme;
use crate::timeline::FrameState;
use cosmic_text::Align;
use text::TextRenderer;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

pub fn resolution_for_aspect_ratio(aspect_ratio: &str) -> (u32, u32) {
    match aspect_ratio {
        "16:9" => (1920, 1080),
        "9:16" => (1080, 1920),
        "1:1" => (1080, 1080),
        _ => (1920, 1080),
    }
}

fn world_to_screen(pt: Point, frame: &FrameState, width: f32, height: f32) -> (f32, f32) {
    let zoom = frame.camera.zoom.max(0.05);
    let sx = ((pt.x as f32 - frame.camera.x) * zoom) + width * 0.5;
    let sy = ((pt.y as f32 - frame.camera.y) * zoom) + height * 0.5;
    (sx, sy)
}

fn world_rect_to_screen(
    cx: f64,
    cy: f64,
    w: f64,
    h: f64,
    frame: &FrameState,
    canvas_w: f32,
    canvas_h: f32,
) -> Option<Rect> {
    let zoom = frame.camera.zoom.max(0.05);
    let sw = (w as f32 * zoom).max(1.0);
    let sh = (h as f32 * zoom).max(1.0);
    let (sx, sy) = world_to_screen(Point { x: cx, y: cy }, frame, canvas_w, canvas_h);
    Rect::from_xywh(sx - sw * 0.5, sy - sh * 0.5, sw, sh)
}

fn point_along_polyline(points: &[Point], t: f32) -> Option<Point> {
    if points.is_empty() {
        return None;
    }
    if points.len() == 1 {
        return Some(points[0].clone());
    }
    let clamped = t.clamp(0.0, 1.0) as f64;
    let mut seg_lengths = Vec::with_capacity(points.len() - 1);
    let mut total = 0.0;
    for pair in points.windows(2) {
        let dx = pair[1].x - pair[0].x;
        let dy = pair[1].y - pair[0].y;
        let len = (dx * dx + dy * dy).sqrt();
        seg_lengths.push(len);
        total += len;
    }
    if total <= f64::EPSILON {
        return Some(points[0].clone());
    }
    let mut target = total * clamped;
    for (idx, len) in seg_lengths.iter().enumerate() {
        if target <= *len || idx == seg_lengths.len() - 1 {
            let frac = if *len > f64::EPSILON {
                target / *len
            } else {
                0.0
            };
            return Some(Point {
                x: points[idx].x + (points[idx + 1].x - points[idx].x) * frac,
                y: points[idx].y + (points[idx + 1].y - points[idx].y) * frac,
            });
        }
        target -= *len;
    }
    points.last().cloned()
}

/// Renders a single animation frame onto a `tiny_skia::Pixmap`.
/// Draw order: Background -> Groups -> Edges -> Objects -> Packets -> Title -> Caption bar.
pub fn render_frame(scene: &Scene, layout: &LayoutGraph, frame: &FrameState) -> Pixmap {
    let (w, h) = resolution_for_aspect_ratio(&scene.aspect_ratio);
    let mut pixmap = Pixmap::new(w, h).expect("valid pixmap dimensions");
    let theme = Theme::from_schema(&scene.theme);
    let mut text_renderer = TextRenderer::new();
    let canvas_w = w as f32;
    let canvas_h = h as f32;
    let zoom = frame.camera.zoom.max(0.05);

    // 1. Background
    pixmap.fill(theme.background);

    // 2. Groups
    for group_layout in &layout.groups {
        if let Some(rect) = world_rect_to_screen(
            group_layout.x + group_layout.width * 0.5,
            group_layout.y + group_layout.height * 0.5,
            group_layout.width,
            group_layout.height,
            frame,
            canvas_w,
            canvas_h,
        ) {
            if let Some(path) = rounded_rect_path(rect, 14.0 * zoom) {
                let group_def = scene.groups.iter().find(|g| g.id == group_layout.id);
                let fill = theme.resolve_color(
                    group_def.and_then(|g| g.color.as_deref()),
                    theme.group_fill,
                );
                let mut fill_paint = Paint::default();
                fill_paint.set_color(fill);
                fill_paint.anti_alias = true;
                pixmap.fill_path(&path, &fill_paint, FillRule::Winding, Transform::identity(), None);

                let mut stroke_paint = Paint::default();
                stroke_paint.set_color(theme.group_stroke);
                stroke_paint.anti_alias = true;
                pixmap.stroke_path(
                    &path,
                    &stroke_paint,
                    &Stroke {
                        width: 1.5,
                        ..Stroke::default()
                    },
                    Transform::identity(),
                    None,
                );

                if let Some(label) = group_def.and_then(|g| g.label.as_deref()) {
                    if let Some(label_rect) = Rect::from_xywh(
                        rect.left() + 12.0,
                        rect.top() + 8.0,
                        (rect.width() - 24.0).max(1.0),
                        24.0,
                    ) {
                        text_renderer.draw_text(
                            &mut pixmap,
                            label,
                            label_rect,
                            14.0 * zoom.clamp(0.7, 1.5),
                            theme.text_secondary,
                            Align::Left,
                        );
                    }
                }
            }
        }
    }

    // 3. Edges
    for edge_layout in &layout.edges {
        if edge_layout.points.len() < 2 {
            continue;
        }
        let edge_def = scene
            .edges
            .iter()
            .find(|e| e.from == edge_layout.from && e.to == edge_layout.to);
        let edge_color = theme.resolve_color(
            edge_def.and_then(|e| e.color.as_deref()),
            theme.edge_stroke,
        );

        let mut pb = PathBuilder::new();
        let (x0, y0) = world_to_screen(edge_layout.points[0].clone(), frame, canvas_w, canvas_h);
        pb.move_to(x0, y0);
        for pt in &edge_layout.points[1..] {
            let (px, py) = world_to_screen(pt.clone(), frame, canvas_w, canvas_h);
            pb.line_to(px, py);
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(edge_color);
            paint.anti_alias = true;
            pixmap.stroke_path(
                &path,
                &paint,
                &Stroke {
                    width: 2.5 * zoom.clamp(0.7, 1.5),
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        }
    }

    // 4. Objects
    for node_layout in &layout.nodes {
        let Some(rect) = world_rect_to_screen(
            node_layout.x,
            node_layout.y,
            node_layout.width,
            node_layout.height,
            frame,
            canvas_w,
            canvas_h,
        ) else {
            continue;
        };
        if let Some(obj_def) = scene.objects.iter().find(|o| o.id == node_layout.id) {
            let drawable = create_object(obj_def);
            let anim_state = ObjectAnimState {
                highlighted: frame.highlighted_ids.contains(&obj_def.id),
                opacity: 1.0,
            };
            drawable.draw(&mut pixmap, rect, &anim_state, &theme);

            if let Some(label) = obj_def.label.as_deref() {
                let text_color =
                    theme.resolve_color(obj_def.text_color.as_deref(), theme.text_primary);
                if let Some(label_rect) = Rect::from_xywh(
                    rect.left() + 8.0,
                    rect.top() + 8.0,
                    (rect.width() - 16.0).max(1.0),
                    (rect.height() - 16.0).max(1.0),
                ) {
                    text_renderer.draw_text(
                        &mut pixmap,
                        label,
                        label_rect,
                        16.0 * zoom.clamp(0.7, 1.5),
                        text_color,
                        Align::Center,
                    );
                }
            }
        }
    }

    // 5. Packets
    for packet in &frame.active_packets {
        let edge_points = layout
            .edges
            .iter()
            .find(|e| e.from == packet.from && e.to == packet.to)
            .map(|e| e.points.as_slice());

        let world_pt = edge_points.and_then(|pts| point_along_polyline(pts, packet.progress));
        if let Some(pt) = world_pt {
            let (sx, sy) = world_to_screen(pt, frame, canvas_w, canvas_h);
            let radius = 8.0 * zoom.clamp(0.7, 1.6);
            if let Some(circle) = PathBuilder::from_circle(sx, sy, radius) {
                let mut paint = Paint::default();
                paint.set_color(theme.packet_color);
                paint.anti_alias = true;
                pixmap.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    // 6. Title
    if let Some(title) = scene.title.as_deref() {
        text_renderer.draw_title(&mut pixmap, title, &theme);
    }

    // 7. Caption bar
    if let Some(caption) = frame.caption.as_deref() {
        text_renderer.draw_caption(&mut pixmap, caption, &theme);
    }

    pixmap
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::parser::{EdgeLayout, NodeLayout};
    use crate::schema::{Direction, EdgeDef, ObjectDef, Theme as SchemaTheme};
    use crate::timeline::camera::Camera;
    use crate::timeline::ActivePacket;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn renders_three_node_frame_to_1920x1080_rgba_buffer() {
        let scene = Scene {
            imports: vec![],
            title: Some("Three-Node Architecture".to_string()),
            theme: SchemaTheme::WhimsicalDark,
            aspect_ratio: "16:9".to_string(),
            direction: Direction::LR,
            fps: 60,
            output_path: "/tmp/out.mp4".to_string(),
            audio_path: None,
            components: HashMap::new(),
            templates: HashMap::new(),
            groups: vec![],
            objects: vec![
                ObjectDef {
                    id: "client".to_string(),
                    kind: "user".to_string(),
                    label: Some("Client".to_string()),
                    sublabel: None,
                    group: None,
                    fill: None,
                    stroke: None,
                    text_color: None,
                    width: None,
                    height: None,
                },
                ObjectDef {
                    id: "api".to_string(),
                    kind: "card".to_string(),
                    label: Some("API".to_string()),
                    sublabel: None,
                    group: None,
                    fill: None,
                    stroke: None,
                    text_color: None,
                    width: None,
                    height: None,
                },
                ObjectDef {
                    id: "db".to_string(),
                    kind: "database".to_string(),
                    label: Some("Database".to_string()),
                    sublabel: None,
                    group: None,
                    fill: None,
                    stroke: None,
                    text_color: None,
                    width: None,
                    height: None,
                },
            ],
            edges: vec![
                EdgeDef {
                    id: None,
                    from: "client".to_string(),
                    to: "api".to_string(),
                    label: None,
                    color: None,
                },
                EdgeDef {
                    id: None,
                    from: "api".to_string(),
                    to: "db".to_string(),
                    label: None,
                    color: None,
                },
            ],
            steps: vec![],
        };

        let layout = LayoutGraph {
            width: 800.0,
            height: 200.0,
            nodes: vec![
                NodeLayout {
                    id: "client".to_string(),
                    x: -240.0,
                    y: 0.0,
                    width: 140.0,
                    height: 80.0,
                },
                NodeLayout {
                    id: "api".to_string(),
                    x: 0.0,
                    y: 0.0,
                    width: 140.0,
                    height: 80.0,
                },
                NodeLayout {
                    id: "db".to_string(),
                    x: 240.0,
                    y: 0.0,
                    width: 140.0,
                    height: 80.0,
                },
            ],
            groups: vec![],
            edges: vec![
                EdgeLayout {
                    from: "client".to_string(),
                    to: "api".to_string(),
                    points: vec![
                        Point { x: -170.0, y: 0.0 },
                        Point { x: -70.0, y: 0.0 },
                    ],
                },
                EdgeLayout {
                    from: "api".to_string(),
                    to: "db".to_string(),
                    points: vec![
                        Point { x: 70.0, y: 0.0 },
                        Point { x: 170.0, y: 0.0 },
                    ],
                },
            ],
        };

        let mut highlighted = HashSet::new();
        highlighted.insert("api".to_string());
        let frame = FrameState {
            camera: Camera {
                x: 0.0,
                y: 0.0,
                zoom: 1.0,
            },
            highlighted_ids: highlighted,
            active_packets: vec![ActivePacket {
                from: "client".to_string(),
                to: "api".to_string(),
                progress: 0.5,
            }],
            caption: Some("Routing request to API".to_string()),
        };

        let pixmap = render_frame(&scene, &layout, &frame);
        assert_eq!(pixmap.width(), 1920);
        assert_eq!(pixmap.height(), 1080);
        assert_eq!(pixmap.data().len(), 1920 * 1080 * 4);
    }
}
