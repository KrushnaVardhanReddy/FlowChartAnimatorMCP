use crate::objects::rounded_rect_path;
use crate::theme::Theme;
use cosmic_text::{
    Align, Attrs, Buffer, Color as CosmicColor, Family, FontSystem, Metrics, Shaping, SwashCache,
    Wrap,
};
use tiny_skia::{Color, FillRule, Paint, Pixmap, Rect, Transform};

pub struct TextRenderer {
    font_system: FontSystem,
    swash_cache: SwashCache,
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextRenderer {
    pub fn new() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
        }
    }

    pub fn draw_text(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        rect: Rect,
        font_size: f32,
        color: Color,
        align: Align,
    ) {
        self.draw_text_with_family(pixmap, text, rect, font_size, color, align, Family::SansSerif);
    }

    pub fn draw_monospace_text(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        rect: Rect,
        font_size: f32,
        color: Color,
        align: Align,
    ) {
        self.draw_text_with_family(pixmap, text, rect, font_size, color, align, Family::Monospace);
    }

    fn draw_text_with_family(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        rect: Rect,
        font_size: f32,
        color: Color,
        align: Align,
        family: Family<'_>,
    ) {
        if text.trim().is_empty() || rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }

        let line_height = (font_size * 1.25).max(font_size + 2.0);
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(font_size, line_height));
        buffer.set_size(&mut self.font_system, Some(rect.width()), Some(rect.height()));
        buffer.set_wrap(&mut self.font_system, Wrap::WordOrGlyph);

        let attrs = Attrs::new().family(family);
        buffer.set_text(&mut self.font_system, text, attrs, Shaping::Advanced);
        for line in &mut buffer.lines {
            line.set_align(Some(align));
        }
        buffer.shape_until_scroll(&mut self.font_system, false);

        let r = (color.red() * 255.0).round() as u8;
        let g = (color.green() * 255.0).round() as u8;
        let b = (color.blue() * 255.0).round() as u8;
        let a = (color.alpha() * 255.0).round() as u8;
        let cosmic_color = CosmicColor::rgba(r, g, b, a);

        let origin_x = rect.left().round() as i32;
        let total_text_height: f32 = buffer
            .layout_runs()
            .map(|r| r.line_height)
            .sum();
        let y_offset = ((rect.height() - total_text_height).max(0.0)) * 0.5;
        let origin_y = (rect.top() + y_offset).round() as i32;
        let pm_w = pixmap.width() as i32;
        let pm_h = pixmap.height() as i32;
        let data = pixmap.data_mut();

        buffer.draw(
            &mut self.font_system,
            &mut self.swash_cache,
            cosmic_color,
            |gx, gy, w, h, c| {
                let alpha = c.a();
                if alpha == 0 {
                    return;
                }
                let px_base = origin_x + gx;
                let py_base = origin_y + gy;
                for dy in 0..h as i32 {
                    let py = py_base + dy;
                    if py < 0 || py >= pm_h {
                        continue;
                    }
                    for dx in 0..w as i32 {
                        let px = px_base + dx;
                        if px < 0 || px >= pm_w {
                            continue;
                        }
                        let idx = ((py as usize) * (pm_w as usize) + (px as usize)) * 4;
                        let src_a = alpha as f32 / 255.0;
                        let inv_a = 1.0 - src_a;
                        // tiny-skia stores premultiplied RGBA
                        data[idx] = ((c.r() as f32 * src_a) + (data[idx] as f32 * inv_a))
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        data[idx + 1] = ((c.g() as f32 * src_a) + (data[idx + 1] as f32 * inv_a))
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        data[idx + 2] = ((c.b() as f32 * src_a) + (data[idx + 2] as f32 * inv_a))
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        data[idx + 3] = ((255.0 * src_a) + (data[idx + 3] as f32 * inv_a))
                            .round()
                            .clamp(0.0, 255.0) as u8;
                    }
                }
            },
        );
    }

    pub fn draw_title(&mut self, pixmap: &mut Pixmap, title: &str, theme: &Theme) {
        let w = pixmap.width() as f32;
        let Some(rect) = Rect::from_xywh(40.0, 20.0, (w - 80.0).max(1.0), 64.0) else {
            return;
        };
        self.draw_text(pixmap, title, rect, 32.0, theme.text_primary, Align::Center);
    }

    pub fn draw_caption(&mut self, pixmap: &mut Pixmap, caption: &str, theme: &Theme) {
        let w = pixmap.width() as f32;
        let h = pixmap.height() as f32;
        let bar_w = (w * 0.82).min(1200.0).max(100.0);
        let bar_h = 72.0;
        let bar_x = (w - bar_w) * 0.5;
        let bar_y = (h - bar_h - 24.0).max(0.0);

        if let Some(bar_rect) = Rect::from_xywh(bar_x, bar_y, bar_w, bar_h) {
            if let Some(path) = rounded_rect_path(bar_rect, 14.0) {
                let mut bg = Paint::default();
                let mut c = theme.surface;
                c.set_alpha(0.88);
                bg.set_color(c);
                bg.anti_alias = true;
                pixmap.fill_path(&path, &bg, FillRule::Winding, Transform::identity(), None);
            }
            if let Some(text_rect) =
                Rect::from_xywh(bar_x + 20.0, bar_y + 14.0, (bar_w - 40.0).max(1.0), bar_h - 20.0)
            {
                self.draw_text(
                    pixmap,
                    caption,
                    text_rect,
                    22.0,
                    theme.text_primary,
                    Align::Center,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_non_zero_in_y_range(pixmap: &Pixmap, y_start: u32, y_end: u32) -> bool {
        let w = pixmap.width();
        let data = pixmap.data();
        for y in y_start..y_end.min(pixmap.height()) {
            for x in 0..w {
                let idx = ((y * w + x) * 4) as usize;
                if data[idx] != 0 || data[idx + 1] != 0 || data[idx + 2] != 0 || data[idx + 3] != 0 {
                    return true;
                }
            }
        }
        false
    }

    #[test]
    fn title_and_caption_modify_top_and_bottom_regions_and_handle_long_text() {
        let mut renderer = TextRenderer::new();
        let theme = Theme::whimsical_dark();
        let mut pixmap = Pixmap::new(1280, 720).unwrap();

        let long_title = "Distributed Request Flow Through API Gateway, Auth Service, and Primary Database Cluster";
        let long_caption = "Step 1: Incoming client traffic is validated at the edge gateway before being routed to downstream microservices for processing.";

        renderer.draw_title(&mut pixmap, long_title, &theme);
        renderer.draw_caption(&mut pixmap, long_caption, &theme);

        assert!(has_non_zero_in_y_range(&pixmap, 0, 120));
        assert!(has_non_zero_in_y_range(&pixmap, 600, 720));
    }

    #[test]
    fn multiline_label_renders_all_lines_centered_without_clipping() {
        let mut renderer = TextRenderer::new();
        let mut pixmap = Pixmap::new(400, 200).unwrap();
        let rect = Rect::from_xywh(20.0, 20.0, 360.0, 160.0).unwrap();

        renderer.draw_text(
            &mut pixmap,
            "Line One\nLine Two\nLine Three",
            rect,
            18.0,
            Color::WHITE,
            Align::Center,
        );

        // Verify pixels are rendered across the vertical span (not clipped to top or single line)
        assert!(has_non_zero_in_y_range(&pixmap, 50, 90));
        assert!(has_non_zero_in_y_range(&pixmap, 90, 140));
    }
}
