use crate::schema::{Color as SchemaColor, Theme as SchemaTheme, ThemeToken};
use tiny_skia::Color;

/// Resolved color palette for rendering scenes.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub is_dark: bool,
    pub background: Color,
    pub surface: Color,
    pub surface_stroke: Color,
    pub group_fill: Color,
    pub group_stroke: Color,
    pub edge_stroke: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub packet_color: Color,
    pub highlight_glow: Color,
    pub primary: Color,
    pub accent: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub muted: Color,
}

impl Theme {
    pub fn whimsical_dark() -> Self {
        Self {
            is_dark: true,
            background: Color::from_rgba8(18, 19, 26, 255),
            surface: Color::from_rgba8(32, 35, 48, 255),
            surface_stroke: Color::from_rgba8(82, 90, 118, 255),
            group_fill: Color::from_rgba8(26, 28, 38, 200),
            group_stroke: Color::from_rgba8(72, 79, 104, 255),
            edge_stroke: Color::from_rgba8(130, 140, 175, 255),
            text_primary: Color::from_rgba8(240, 242, 248, 255),
            text_secondary: Color::from_rgba8(165, 173, 203, 255),
            packet_color: Color::from_rgba8(56, 189, 248, 255),
            highlight_glow: Color::from_rgba8(99, 102, 241, 255),
            primary: Color::from_rgba8(99, 102, 241, 255),
            accent: Color::from_rgba8(56, 189, 248, 255),
            success: Color::from_rgba8(34, 197, 94, 255),
            warning: Color::from_rgba8(245, 158, 11, 255),
            danger: Color::from_rgba8(239, 68, 68, 255),
            muted: Color::from_rgba8(100, 116, 139, 255),
        }
    }

    pub fn whimsical_light() -> Self {
        Self {
            is_dark: false,
            background: Color::from_rgba8(248, 250, 252, 255),
            surface: Color::from_rgba8(255, 255, 255, 255),
            surface_stroke: Color::from_rgba8(203, 213, 225, 255),
            group_fill: Color::from_rgba8(241, 245, 249, 210),
            group_stroke: Color::from_rgba8(148, 163, 184, 255),
            edge_stroke: Color::from_rgba8(100, 116, 139, 255),
            text_primary: Color::from_rgba8(15, 23, 42, 255),
            text_secondary: Color::from_rgba8(71, 85, 105, 255),
            packet_color: Color::from_rgba8(14, 165, 233, 255),
            highlight_glow: Color::from_rgba8(79, 70, 229, 255),
            primary: Color::from_rgba8(79, 70, 229, 255),
            accent: Color::from_rgba8(14, 165, 233, 255),
            success: Color::from_rgba8(22, 163, 74, 255),
            warning: Color::from_rgba8(217, 119, 6, 255),
            danger: Color::from_rgba8(220, 38, 38, 255),
            muted: Color::from_rgba8(148, 163, 184, 255),
        }
    }

    pub fn from_schema(schema_theme: &SchemaTheme) -> Self {
        match schema_theme {
            SchemaTheme::WhimsicalDark => Self::whimsical_dark(),
            SchemaTheme::WhimsicalLight => Self::whimsical_light(),
        }
    }

    pub fn resolve_token(&self, token: &ThemeToken) -> Color {
        match token {
            ThemeToken::Primary => self.primary,
            ThemeToken::Accent => self.accent,
            ThemeToken::Success => self.success,
            ThemeToken::Warning => self.warning,
            ThemeToken::Danger => self.danger,
            ThemeToken::Muted => self.muted,
        }
    }

    pub fn resolve_color(&self, input: Option<&str>, fallback: Color) -> Color {
        let Some(raw) = input else {
            return fallback;
        };
        match SchemaColor::parse(raw) {
            Ok(SchemaColor::Rgba { r, g, b, a }) => Color::from_rgba8(r, g, b, a),
            Ok(SchemaColor::Token(token)) => self.resolve_token(&token),
            Err(_) => fallback,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_palettes_have_distinct_backgrounds_and_tokens() {
        let dark = Theme::from_schema(&SchemaTheme::WhimsicalDark);
        let light = Theme::from_schema(&SchemaTheme::WhimsicalLight);

        assert!(dark.is_dark);
        assert!(!light.is_dark);
        assert_ne!(dark.background, light.background);
        assert_eq!(dark.resolve_token(&ThemeToken::Primary), dark.primary);
        assert_eq!(light.resolve_token(&ThemeToken::Danger), light.danger);
    }

    #[test]
    fn resolve_color_handles_hex_tokens_and_fallback() {
        let theme = Theme::whimsical_dark();
        let fallback = Color::from_rgba8(1, 2, 3, 255);

        assert_eq!(
            theme.resolve_color(Some("#FF0000"), fallback),
            Color::from_rgba8(255, 0, 0, 255)
        );
        assert_eq!(theme.resolve_color(Some("accent"), fallback), theme.accent);
        assert_eq!(theme.resolve_color(Some("not-a-color"), fallback), fallback);
        assert_eq!(theme.resolve_color(None, fallback), fallback);
    }
}
