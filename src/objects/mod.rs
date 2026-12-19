use crate::schema::ObjectDef;
use crate::theme::Theme;
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

/// Per-frame animation state for an object.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectAnimState {
    pub highlighted: bool,
    pub opacity: f32,
}

impl Default for ObjectAnimState {
    fn default() -> Self {
        Self {
            highlighted: false,
            opacity: 1.0,
        }
    }
}

/// Trait implemented by all drawable flowchart objects.
pub trait DrawableObject {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme);
}

#[derive(Debug, Clone)]
pub struct Card {
    pub fill: Option<String>,
    pub stroke: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Database {
    pub fill: Option<String>,
    pub stroke: Option<String>,
}

#[derive(Debug, Clone)]
pub struct User {
    pub fill: Option<String>,
    pub stroke: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Cloud {
    pub fill: Option<String>,
    pub stroke: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Custom {
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub radius: f32,
    pub icon: Option<String>,
    pub icon_size: Option<f32>,
    pub icon_color: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Terminal {
    pub fill: Option<String>,
    pub stroke: Option<String>,
}

pub fn create_object(def: &ObjectDef) -> Box<dyn DrawableObject> {
    match def.kind.as_str() {
        "database" => Box::new(Database {
            fill: def.fill.clone(),
            stroke: def.stroke.clone(),
        }),
        "user" => Box::new(User {
            fill: def.fill.clone(),
            stroke: def.stroke.clone(),
        }),
        "cloud" => Box::new(Cloud {
            fill: def.fill.clone(),
            stroke: def.stroke.clone(),
        }),
        "custom" => Box::new(Custom {
            fill: def.fill.clone(),
            stroke: def.stroke.clone(),
            radius: 12.0,
            icon: def.icon.clone(),
            icon_size: def.icon_size,
            icon_color: def.icon_color.clone(),
        }),
        "terminal" => Box::new(Terminal {
            fill: def.fill.clone(),
            stroke: def.stroke.clone(),
        }),
        _ => Box::new(Card {
            fill: def.fill.clone(),
            stroke: def.stroke.clone(),
        }),
    }
}

fn with_opacity(mut color: Color, opacity: f32) -> Color {
    let clamped = opacity.clamp(0.0, 1.0);
    color.set_alpha(color.alpha() * clamped);
    color
}

fn fill_and_stroke_path(
    pixmap: &mut Pixmap,
    path: &Path,
    fill_color: Color,
    stroke_color: Color,
    stroke_width: f32,
    state: &ObjectAnimState,
    theme: &Theme,
) {
    if state.highlighted {
        let mut glow_paint = Paint::default();
        glow_paint.set_color(with_opacity(theme.highlight_glow, 0.35 * state.opacity));
        glow_paint.anti_alias = true;
        let glow_stroke = Stroke {
            width: stroke_width + 6.0,
            ..Stroke::default()
        };
        pixmap.stroke_path(path, &glow_paint, &glow_stroke, Transform::identity(), None);
    }

    let mut fill_paint = Paint::default();
    fill_paint.set_color(with_opacity(fill_color, state.opacity));
    fill_paint.anti_alias = true;
    pixmap.fill_path(
        path,
        &fill_paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );

    let mut stroke_paint = Paint::default();
    let effective_stroke = if state.highlighted {
        theme.highlight_glow
    } else {
        stroke_color
    };
    stroke_paint.set_color(with_opacity(effective_stroke, state.opacity));
    stroke_paint.anti_alias = true;
    let stroke = Stroke {
        width: if state.highlighted {
            stroke_width + 1.0
        } else {
            stroke_width
        },
        ..Stroke::default()
    };
    pixmap.stroke_path(path, &stroke_paint, &stroke, Transform::identity(), None);
}

pub fn rounded_rect_path(rect: Rect, radius: f32) -> Option<Path> {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    let x = rect.left();
    let y = rect.top();
    let w = rect.width();
    let h = rect.height();
    let k = 0.552_284_8 * r;

    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

impl DrawableObject for Card {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme) {
        let Some(path) = rounded_rect_path(rect, 10.0) else {
            return;
        };
        let fill = theme.resolve_color(self.fill.as_deref(), theme.surface);
        let stroke = theme.resolve_color(self.stroke.as_deref(), theme.surface_stroke);
        fill_and_stroke_path(pixmap, &path, fill, stroke, 2.0, state, theme);
    }
}

impl DrawableObject for Custom {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme) {
        let Some(path) = rounded_rect_path(rect, self.radius) else {
            return;
        };
        let fill = theme.resolve_color(self.fill.as_deref(), theme.surface);
        let stroke = theme.resolve_color(self.stroke.as_deref(), theme.accent);
        fill_and_stroke_path(pixmap, &path, fill, stroke, 2.0, state, theme);

        if let Some(icon_path) = self.icon.as_deref() {
            if icon_path.ends_with(".svg") {
                draw_svg_icon(
                    pixmap,
                    rect,
                    icon_path,
                    state.opacity,
                    self.icon_size.unwrap_or(24.0),
                    self.icon_color.as_deref().unwrap_or("#38BDF8"),
                );
            }
        }
    }
}

fn draw_svg_icon(
    pixmap: &mut Pixmap,
    rect: Rect,
    icon_path: &str,
    opacity: f32,
    icon_size: f32,
    icon_color: &str,
) {
    let Ok(svg_data) = std::fs::read(icon_path) else {
        return;
    };
    let svg_text = String::from_utf8_lossy(&svg_data).replace("currentColor", icon_color);
    let Ok(tree) = resvg::usvg::Tree::from_data(svg_text.as_bytes(), &resvg::usvg::Options::default()) else {
        return;
    };

    let icon_size_px = icon_size.round().max(1.0) as u32;
    let Some(mut icon_pixmap) = Pixmap::new(icon_size_px, icon_size_px) else {
        return;
    };

    let svg_size = tree.size();
    let scale_x = icon_size_px as f32 / svg_size.width().max(1.0);
    let scale_y = icon_size_px as f32 / svg_size.height().max(1.0);
    let transform = tiny_skia::Transform::from_scale(scale_x, scale_y);
    resvg::render(&tree, transform, &mut icon_pixmap.as_mut());

    let x = (rect.left() + 10.0).round() as i32;
    let y = (rect.top() + (rect.height() - icon_size_px as f32) * 0.5).round() as i32;
    let paint = tiny_skia::PixmapPaint {
        opacity,
        ..Default::default()
    };
    pixmap.draw_pixmap(
        x,
        y,
        icon_pixmap.as_ref(),
        &paint,
        tiny_skia::Transform::identity(),
        None,
    );
}

impl DrawableObject for Database {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme) {
        let x = rect.left();
        let y = rect.top();
        let w = rect.width();
        let h = rect.height();
        let cap_h = (h * 0.18).clamp(8.0, 22.0);
        let rx = w * 0.5;
        let kx = rx * 0.552_284_8;
        let ky = (cap_h * 0.5) * 0.552_284_8;

        let mut pb = PathBuilder::new();
        pb.move_to(x, y + cap_h * 0.5);
        pb.cubic_to(x, y + cap_h * 0.5 - ky, x + rx - kx, y, x + rx, y);
        pb.cubic_to(x + rx + kx, y, x + w, y + cap_h * 0.5 - ky, x + w, y + cap_h * 0.5);
        pb.line_to(x + w, y + h - cap_h * 0.5);
        pb.cubic_to(
            x + w,
            y + h - cap_h * 0.5 + ky,
            x + rx + kx,
            y + h,
            x + rx,
            y + h,
        );
        pb.cubic_to(
            x + rx - kx,
            y + h,
            x,
            y + h - cap_h * 0.5 + ky,
            x,
            y + h - cap_h * 0.5,
        );
        pb.close();

        if let Some(body) = pb.finish() {
            let fill = theme.resolve_color(self.fill.as_deref(), theme.surface);
            let stroke = theme.resolve_color(self.stroke.as_deref(), theme.surface_stroke);
            fill_and_stroke_path(pixmap, &body, fill, stroke, 2.0, state, theme);

            // Top rim curve
            let mut rim = PathBuilder::new();
            rim.move_to(x, y + cap_h * 0.5);
            rim.cubic_to(
                x,
                y + cap_h * 0.5 + ky,
                x + rx - kx,
                y + cap_h,
                x + rx,
                y + cap_h,
            );
            rim.cubic_to(
                x + rx + kx,
                y + cap_h,
                x + w,
                y + cap_h * 0.5 + ky,
                x + w,
                y + cap_h * 0.5,
            );
            if let Some(rim_path) = rim.finish() {
                let mut rim_paint = Paint::default();
                rim_paint.set_color(with_opacity(
                    if state.highlighted {
                        theme.highlight_glow
                    } else {
                        stroke
                    },
                    state.opacity,
                ));
                rim_paint.anti_alias = true;
                pixmap.stroke_path(
                    &rim_path,
                    &rim_paint,
                    &Stroke {
                        width: 1.5,
                        ..Stroke::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
        }
    }
}

impl DrawableObject for User {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme) {
        let Some(card_path) = rounded_rect_path(rect, 12.0) else {
            return;
        };
        let fill = theme.resolve_color(self.fill.as_deref(), theme.surface);
        let stroke = theme.resolve_color(self.stroke.as_deref(), theme.surface_stroke);
        fill_and_stroke_path(pixmap, &card_path, fill, stroke, 2.0, state, theme);

        // Draw a simple person icon at the top-center of the card.
        let cx = rect.left() + rect.width() * 0.5;
        let head_r = (rect.height() * 0.12).clamp(5.0, 12.0);
        let head_cy = rect.top() + rect.height() * 0.28;
        if let Some(head) = PathBuilder::from_circle(cx, head_cy, head_r) {
            let mut icon_paint = Paint::default();
            icon_paint.set_color(with_opacity(theme.text_secondary, state.opacity));
            icon_paint.anti_alias = true;
            pixmap.fill_path(
                &head,
                &icon_paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
}

impl DrawableObject for Terminal {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme) {
        let bg_color = theme.resolve_color(
            self.fill.as_deref(),
            Color::from_rgba8(24, 24, 37, 255),
        );
        let stroke_color = theme.resolve_color(
            self.stroke.as_deref(),
            Color::from_rgba8(69, 71, 90, 255),
        );

        if let Some(path) = rounded_rect_path(rect, 10.0) {
            let mut paint = Paint::default();
            paint.set_color(with_opacity(bg_color, state.opacity));
            paint.anti_alias = true;
            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);

            let mut stroke_paint = Paint::default();
            stroke_paint.set_color(with_opacity(
                if state.highlighted { theme.accent } else { stroke_color },
                state.opacity,
            ));
            stroke_paint.anti_alias = true;
            let stroke = Stroke {
                width: if state.highlighted { 2.5 } else { 1.5 },
                ..Default::default()
            };
            pixmap.stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
        }

        // Titlebar strip
        let titlebar_h = 26.0_f32.min(rect.height() * 0.25);
        if let Some(bar_rect) = Rect::from_xywh(rect.left(), rect.top(), rect.width(), titlebar_h) {
            if let Some(bar_path) = rounded_rect_path(bar_rect, 10.0) {
                let mut bar_paint = Paint::default();
                bar_paint.set_color(with_opacity(Color::from_rgba8(30, 30, 46, 255), state.opacity));
                bar_paint.anti_alias = true;
                pixmap.fill_path(&bar_path, &bar_paint, FillRule::Winding, Transform::identity(), None);
            }
        }

        // 3 macOS-style dots
        let dot_y = rect.top() + titlebar_h * 0.5;
        let dot_r = 4.5_f32;
        let dots = [
            (rect.left() + 14.0, Color::from_rgba8(255, 95, 86, 255)),
            (rect.left() + 30.0, Color::from_rgba8(255, 189, 46, 255)),
            (rect.left() + 46.0, Color::from_rgba8(39, 201, 63, 255)),
        ];
        for (dx, color) in dots {
            if let Some(circle) = PathBuilder::from_circle(dx, dot_y, dot_r) {
                let mut paint = Paint::default();
                paint.set_color(with_opacity(color, state.opacity));
                paint.anti_alias = true;
                pixmap.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
    }
}

impl DrawableObject for Cloud {
    fn draw(&self, pixmap: &mut Pixmap, rect: Rect, state: &ObjectAnimState, theme: &Theme) {
        let x = rect.left();
        let y = rect.top();
        let w = rect.width();
        let h = rect.height();

        let mut pb = PathBuilder::new();
        pb.move_to(x + w * 0.22, y + h * 0.78);
        pb.cubic_to(
            x + w * 0.05,
            y + h * 0.78,
            x + w * 0.05,
            y + h * 0.48,
            x + w * 0.20,
            y + h * 0.44,
        );
        pb.cubic_to(
            x + w * 0.18,
            y + h * 0.20,
            x + w * 0.45,
            y + h * 0.14,
            x + w * 0.55,
            y + h * 0.28,
        );
        pb.cubic_to(
            x + w * 0.68,
            y + h * 0.14,
            x + w * 0.90,
            y + h * 0.26,
            x + w * 0.84,
            y + h * 0.46,
        );
        pb.cubic_to(
            x + w * 0.96,
            y + h * 0.52,
            x + w * 0.94,
            y + h * 0.78,
            x + w * 0.76,
            y + h * 0.78,
        );
        pb.close();

        if let Some(path) = pb.finish() {
            let fill = theme.resolve_color(self.fill.as_deref(), theme.surface);
            let stroke = theme.resolve_color(self.stroke.as_deref(), theme.surface_stroke);
            fill_and_stroke_path(pixmap, &path, fill, stroke, 2.0, state, theme);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_non_zero_pixels(pixmap: &Pixmap) -> usize {
        pixmap
            .data()
            .chunks_exact(4)
            .filter(|px| px[0] != 0 || px[1] != 0 || px[2] != 0 || px[3] != 0)
            .count()
    }

    #[test]
    fn all_builtin_objects_draw_non_empty_pixels() {
        let theme = Theme::whimsical_dark();
        let rect = Rect::from_xywh(10.0, 10.0, 140.0, 70.0).unwrap();
        let state = ObjectAnimState::default();

        let objects: Vec<Box<dyn DrawableObject>> = vec![
            Box::new(Card {
                fill: None,
                stroke: None,
            }),
            Box::new(Database {
                fill: None,
                stroke: None,
            }),
            Box::new(User {
                fill: None,
                stroke: None,
            }),
            Box::new(Cloud {
                fill: None,
                stroke: None,
            }),
            Box::new(Custom {
                fill: Some("#DC382D".to_string()),
                stroke: Some("#FFFFFF".to_string()),
                radius: 12.0,
                icon: None,
                icon_size: None,
                icon_color: None,
            }),
        ];

        for obj in objects {
            let mut pixmap = Pixmap::new(180, 100).unwrap();
            obj.draw(&mut pixmap, rect, &state, &theme);
            assert!(count_non_zero_pixels(&pixmap) > 100);
        }
    }

    #[test]
    fn custom_object_with_svg_icon_draws_without_panicking() {
        let theme = Theme::whimsical_dark();
        let state = ObjectAnimState::default();
        let rect = Rect::from_xywh(10.0, 10.0, 160.0, 80.0).unwrap();
        let obj = Custom {
            fill: Some("#1E293B".to_string()),
            stroke: Some("#38BDF8".to_string()),
            radius: 12.0,
            icon: Some("assets/icons/server.svg".to_string()),
            icon_size: None,
            icon_color: None,
        };

        let mut pixmap = Pixmap::new(180, 100).unwrap();
        obj.draw(&mut pixmap, rect, &state, &theme);
        assert!(count_non_zero_pixels(&pixmap) > 100);
    }

    #[test]
    fn terminal_object_draws_non_empty_pixels() {
        let theme = Theme::from_schema(&crate::schema::Theme::WhimsicalDark);
        let state = ObjectAnimState::default();
        let rect = Rect::from_xywh(10.0, 10.0, 320.0, 180.0).unwrap();
        let obj = Terminal {
            fill: None,
            stroke: None,
        };
        let mut pixmap = Pixmap::new(340, 200).unwrap();
        obj.draw(&mut pixmap, rect, &state, &theme);
        assert!(count_non_zero_pixels(&pixmap) > 1000);
    }
}
