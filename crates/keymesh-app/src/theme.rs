//! KeyMesh design tokens, color palettes, typography, radii, spacing, and egui theme application.
//!
//! Strictly follows `docs/DESIGN.md` and the Stitch D2/D3 design system:
//! - Tonal surface steps + 1px hairline borders
//! - Zero heavy drop shadows, zero frosted glass / blur
//! - High-contrast Simplified Chinese + monospace hierarchy

use egui::{
    Color32, Context, FontFamily, FontId, Shadow, Stroke, SystemTheme, TextStyle, Theme,
    ThemePreference, ViewportCommand, Visuals,
};

/// Construct an opaque [`Color32`] from `0xRRGGBB`.
#[inline]
pub const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
    )
}

/// User-selectable color theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeMode {
    Dark,
    #[default]
    Light,
    System,
}

impl ThemeMode {
    /// Chinese label matching the segmented control in D3.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "深色",
            Self::Light => "浅色",
            Self::System => "跟随系统",
        }
    }

    pub const fn to_index(self) -> usize {
        match self {
            Self::Dark => 0,
            Self::Light => 1,
            Self::System => 2,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Light,
            2 => Self::System,
            _ => Self::Dark,
        }
    }

    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];
}

/// Muted solid-color avatar tones for initial badges (vault sites & contacts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AvatarTone {
    Emerald,
    Blue,
    Amber,
    Slate,
    Danger,
}

impl AvatarTone {
    pub const ALL: [Self; 5] = [
        Self::Emerald,
        Self::Blue,
        Self::Amber,
        Self::Slate,
        Self::Danger,
    ];
}

/// Deterministic avatar tone derived from an arbitrary key (site title, Tox ID, nickname).
pub fn avatar_tone_for_key(key: &str) -> AvatarTone {
    let mut h: u32 = 2166136261;
    for b in key.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    // Use the 4 calm default tones for auto-assignment (reserve Danger for explicit alerts/errors).
    const AUTO: [AvatarTone; 4] = [
        AvatarTone::Blue,
        AvatarTone::Emerald,
        AvatarTone::Amber,
        AvatarTone::Slate,
    ];
    AUTO[(h as usize) % AUTO.len()]
}

/// Complete resolved color palette for the current theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    pub is_dark: bool,

    // Surfaces
    pub canvas: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub input: Color32,

    // Borders (1px solid)
    pub border_subtle: Color32,
    pub border_strong: Color32,

    // Typography
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    // Outgoing chat bubbles
    pub outgoing_bubble: Color32,
    pub outgoing_border: Color32,

    // Semantic accents (invariant across dark/light)
    pub primary: Color32,
    pub primary_hover: Color32,
    pub security: Color32,
    pub warning: Color32,
    pub danger: Color32,

    // Foreground colors on filled semantic badges/buttons
    pub on_accent: Color32,
    pub on_warning: Color32,

    // Avatar tone fills
    pub avatar_emerald: Color32,
    pub avatar_blue: Color32,
    pub avatar_amber: Color32,
    pub avatar_slate: Color32,
    pub avatar_danger: Color32,
}

impl ThemePalette {
    /// Exact Dark theme tokens (`#0D1117` canvas, default).
    pub const DARK: Self = Self {
        is_dark: true,
        canvas: hex(0x0D1117),
        sidebar: hex(0x11161E),
        surface: hex(0x161C26),
        surface_hover: hex(0x1E2633),
        surface_active: hex(0x232D3D),
        input: hex(0x0F141C),
        border_subtle: hex(0x242D3B),
        border_strong: hex(0x344155),
        text_primary: hex(0xEDF2F7),
        text_secondary: hex(0x94A3B8),
        text_muted: hex(0x64748B),
        outgoing_bubble: hex(0x1D3A6E),
        outgoing_border: hex(0x2563EB),
        primary: hex(0x3B82F6),
        primary_hover: hex(0x2563EB),
        security: hex(0x10B981),
        warning: hex(0xF59E0B),
        danger: hex(0xEF4444),
        on_accent: hex(0xFFFFFF),
        on_warning: hex(0x0F172A),
        avatar_emerald: hex(0x0F766E),
        avatar_blue: hex(0x2563EB),
        avatar_amber: hex(0xB45309),
        avatar_slate: hex(0x475569),
        avatar_danger: hex(0xDC2626),
    };

    /// Exact Light theme tokens (`#F6F8FA` canvas).
    pub const LIGHT: Self = Self {
        is_dark: false,
        canvas: hex(0xF6F8FA),
        sidebar: hex(0xEEF2F6),
        surface: hex(0xFFFFFF),
        surface_hover: hex(0xF1F5F9),
        surface_active: hex(0xE2E8F0),
        input: hex(0xFFFFFF),
        border_subtle: hex(0xDCE3EC),
        border_strong: hex(0xCBD5E1),
        text_primary: hex(0x0F172A),
        text_secondary: hex(0x475569),
        text_muted: hex(0x64748B),
        outgoing_bubble: hex(0xDBEAFE),
        outgoing_border: hex(0x93C5FD),
        primary: hex(0x3B82F6),
        primary_hover: hex(0x2563EB),
        security: hex(0x10B981),
        warning: hex(0xF59E0B),
        danger: hex(0xEF4444),
        on_accent: hex(0xFFFFFF),
        on_warning: hex(0x0F172A),
        avatar_emerald: hex(0x0D9488),
        avatar_blue: hex(0x2563EB),
        avatar_amber: hex(0xD97706),
        avatar_slate: hex(0x475569),
        avatar_danger: hex(0xDC2626),
    };

    #[inline]
    pub const fn dark() -> Self {
        Self::DARK
    }

    #[inline]
    pub const fn light() -> Self {
        Self::LIGHT
    }

    #[inline]
    pub const fn avatar_color(&self, tone: AvatarTone) -> Color32 {
        match tone {
            AvatarTone::Emerald => self.avatar_emerald,
            AvatarTone::Blue => self.avatar_blue,
            AvatarTone::Amber => self.avatar_amber,
            AvatarTone::Slate => self.avatar_slate,
            AvatarTone::Danger => self.avatar_danger,
        }
    }

    /// Subtle translucent tint of an accent color (e.g. pill borders / status banners).
    #[inline]
    pub fn tint(&self, color: Color32, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
    }

    /// Standard 1px subtle border stroke.
    #[inline]
    pub const fn stroke_subtle(&self) -> Stroke {
        Stroke {
            width: 1.0,
            color: self.border_subtle,
        }
    }

    /// Standard 1px strong border stroke.
    #[inline]
    pub const fn stroke_strong(&self) -> Stroke {
        Stroke {
            width: 1.0,
            color: self.border_strong,
        }
    }
}

/// Resolve whether dark mode should be active for `mode` given the OS theme flag.
#[inline]
pub const fn is_dark_for(mode: ThemeMode, system_dark: bool) -> bool {
    match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => system_dark,
    }
}

/// Resolve dark mode using `ctx.system_theme()` (defaults to dark if unknown).
pub fn resolve_dark_mode(ctx: &Context, mode: ThemeMode) -> bool {
    let sys_dark = !matches!(ctx.system_theme(), Some(Theme::Light));
    is_dark_for(mode, sys_dark)
}

/// Return the [`ThemePalette`] for a dark-mode boolean flag.
#[inline]
pub const fn palette_for_dark(is_dark: bool) -> ThemePalette {
    if is_dark {
        ThemePalette::DARK
    } else {
        ThemePalette::LIGHT
    }
}

/// Return the [`ThemePalette`] for a [`ThemeMode`] and OS dark flag.
#[inline]
pub const fn palette_for(mode: ThemeMode, system_dark: bool) -> ThemePalette {
    palette_for_dark(is_dark_for(mode, system_dark))
}

/// Border-radius tokens (`xs4, sm6, md8, lg12, pill`).
pub mod radius {
    use egui::CornerRadius;

    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const PILL: f32 = 9999.0;

    #[inline]
    pub const fn xs() -> CornerRadius {
        CornerRadius::same(4)
    }

    #[inline]
    pub const fn sm() -> CornerRadius {
        CornerRadius::same(6)
    }

    #[inline]
    pub const fn md() -> CornerRadius {
        CornerRadius::same(8)
    }

    #[inline]
    pub const fn lg() -> CornerRadius {
        CornerRadius::same(12)
    }

    #[inline]
    pub const fn pill() -> CornerRadius {
        CornerRadius::same(255)
    }

    /// Convert a radius in pixels (`f32`) to [`CornerRadius`].
    #[inline]
    pub fn px(r: f32) -> CornerRadius {
        CornerRadius::same(r.clamp(0.0, 255.0).round() as u8)
    }
}

/// Layout spacing constants (4px base grid).
pub mod spacing {
    pub const UNIT: f32 = 4.0;
    pub const COMPACT_GAP: f32 = 8.0;
    pub const CARD_PADDING: f32 = 12.0;
    pub const PANEL_PADDING: f32 = 16.0;
    pub const SECTION_GAP: f32 = 24.0;
    pub const MODAL_PADDING: f32 = 28.0;
    pub const NAV_RAIL_WIDTH: f32 = 60.0;
}

/// Typography scale helpers matching Stitch D2/D3.
pub mod typography {
    use egui::{FontFamily, FontId, RichText};

    pub const DISPLAY_LG_PX: f32 = 22.0;
    pub const PAGE_TITLE_PX: f32 = 18.0;
    pub const SECTION_TITLE_PX: f32 = 14.0;
    pub const BODY_PX: f32 = 13.0;
    pub const LABEL_PX: f32 = 13.0;
    pub const LABEL_SM_PX: f32 = 11.0;
    pub const CAPTION_PX: f32 = 11.0;
    pub const MONO_CODE_PX: f32 = 12.0;
    pub const MONO_SM_PX: f32 = 11.0;

    #[inline]
    pub const fn font_display_lg() -> FontId {
        FontId::new(DISPLAY_LG_PX, FontFamily::Proportional)
    }

    #[inline]
    pub const fn font_page_title() -> FontId {
        FontId::new(PAGE_TITLE_PX, FontFamily::Proportional)
    }

    #[inline]
    pub const fn font_section_title() -> FontId {
        FontId::new(SECTION_TITLE_PX, FontFamily::Proportional)
    }

    #[inline]
    pub const fn font_body() -> FontId {
        FontId::new(BODY_PX, FontFamily::Proportional)
    }

    #[inline]
    pub const fn font_label() -> FontId {
        FontId::new(LABEL_PX, FontFamily::Proportional)
    }

    #[inline]
    pub const fn font_label_sm() -> FontId {
        FontId::new(LABEL_SM_PX, FontFamily::Proportional)
    }

    #[inline]
    pub const fn font_caption() -> FontId {
        FontId::new(CAPTION_PX, FontFamily::Proportional)
    }

    #[inline]
    pub const fn font_mono_code() -> FontId {
        FontId::new(MONO_CODE_PX, FontFamily::Monospace)
    }

    #[inline]
    pub const fn font_mono_sm() -> FontId {
        FontId::new(MONO_SM_PX, FontFamily::Monospace)
    }

    /// 22px / 600 display title.
    #[inline]
    pub fn display_lg(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_display_lg()).strong()
    }

    /// 18px / 600 page title.
    #[inline]
    pub fn page_title(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_page_title()).strong()
    }

    /// 14px / 600 section title.
    #[inline]
    pub fn section_title(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_section_title()).strong()
    }

    /// 13px / 400 body copy.
    #[inline]
    pub fn body(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_body())
    }

    /// 13px / 500 control label.
    #[inline]
    pub fn label(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_label()).strong()
    }

    /// 11px / 500 compact label.
    #[inline]
    pub fn label_sm(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_label_sm())
    }

    /// 11px / 400 caption / secondary metadata.
    #[inline]
    pub fn caption(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_caption())
    }

    /// 12px / 500 monospace (URLs, Tox IDs, passwords, timers).
    #[inline]
    pub fn mono_code(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_mono_code())
    }

    /// 11px / 400 compact monospace (shortcuts, metadata codes).
    #[inline]
    pub fn mono_sm(text: impl Into<String>) -> RichText {
        RichText::new(text).font(font_mono_sm())
    }
}

/// Apply KeyMesh visuals, 1px hairline strokes, zero heavy shadows, and typography scale to `ctx`.
///
/// Returns the resolved [`ThemePalette`] so callers can pass it directly to widgets and screens.
pub fn apply_theme(ctx: &Context, mode: ThemeMode) -> ThemePalette {
    let is_dark = resolve_dark_mode(ctx, mode);
    let p = palette_for_dark(is_dark);

    let mut visuals = if is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.dark_mode = is_dark;
    visuals.override_text_color = Some(p.text_primary);
    visuals.hyperlink_color = p.primary;
    visuals.faint_bg_color = p.surface;
    visuals.extreme_bg_color = p.input;
    visuals.code_bg_color = p.input;
    visuals.warn_fg_color = p.warning;
    visuals.error_fg_color = p.danger;

    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.surface;
    visuals.window_stroke = p.stroke_strong();
    visuals.window_corner_radius = radius::md();
    visuals.menu_corner_radius = radius::sm();

    // Native ultra-low-memory rule: NO heavy shadows or blur.
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;

    visuals.selection.bg_fill = p.tint(p.primary, if is_dark { 72 } else { 52 });
    visuals.selection.stroke = Stroke::new(1.0, p.primary);

    // Widget states: 1px strokes, sm (6px) radius, crisp tonal steps.
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = p.stroke_subtle();
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = radius::sm();

    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface_hover;
    visuals.widgets.inactive.bg_stroke = p.stroke_subtle();
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.inactive.corner_radius = radius::sm();

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = p.stroke_strong();
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.hovered.corner_radius = radius::sm();
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = p.surface_active;
    visuals.widgets.active.weak_bg_fill = p.surface_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.active.corner_radius = radius::sm();
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = p.surface_active;
    visuals.widgets.open.weak_bg_fill = p.surface_active;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, p.primary);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.open.corner_radius = radius::sm();

    visuals.striped = false;
    visuals.button_frame = true;

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(spacing::COMPACT_GAP, spacing::COMPACT_GAP);
    style.spacing.button_padding = egui::vec2(spacing::CARD_PADDING, 6.0);
    style.spacing.window_margin = egui::Margin::same(spacing::PANEL_PADDING as i8);
    style.spacing.menu_margin = egui::Margin::same(spacing::UNIT as i8);
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(typography::PAGE_TITLE_PX, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(typography::BODY_PX, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(typography::LABEL_PX, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(typography::CAPTION_PX, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(typography::MONO_CODE_PX, FontFamily::Monospace),
    );

    ctx.set_theme(match mode {
        ThemeMode::Dark => ThemePreference::Dark,
        ThemeMode::Light => ThemePreference::Light,
        ThemeMode::System => ThemePreference::System,
    });
    ctx.set_style(style);
    ctx.send_viewport_cmd(ViewportCommand::SetTheme(match mode {
        ThemeMode::Dark => SystemTheme::Dark,
        ThemeMode::Light => SystemTheme::Light,
        ThemeMode::System => SystemTheme::SystemDefault,
    }));
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_palette_exact_hex_tokens() {
        let d = ThemePalette::dark();
        assert!(d.is_dark);
        assert_eq!(d.canvas, Color32::from_rgb(0x0D, 0x11, 0x17));
        assert_eq!(d.sidebar, Color32::from_rgb(0x11, 0x16, 0x1E));
        assert_eq!(d.surface, Color32::from_rgb(0x16, 0x1C, 0x26));
        assert_eq!(d.surface_hover, Color32::from_rgb(0x1E, 0x26, 0x33));
        assert_eq!(d.surface_active, Color32::from_rgb(0x23, 0x2D, 0x3D));
        assert_eq!(d.input, Color32::from_rgb(0x0F, 0x14, 0x1C));
        assert_eq!(d.border_subtle, Color32::from_rgb(0x24, 0x2D, 0x3B));
        assert_eq!(d.border_strong, Color32::from_rgb(0x34, 0x41, 0x55));
        assert_eq!(d.text_primary, Color32::from_rgb(0xED, 0xF2, 0xF7));
        assert_eq!(d.text_secondary, Color32::from_rgb(0x94, 0xA3, 0xB8));
        assert_eq!(d.text_muted, Color32::from_rgb(0x64, 0x74, 0x8B));
        assert_eq!(d.outgoing_bubble, Color32::from_rgb(0x1D, 0x3A, 0x6E));
        assert_eq!(d.outgoing_border, Color32::from_rgb(0x25, 0x63, 0xEB));
        assert_eq!(d.primary, Color32::from_rgb(0x3B, 0x82, 0xF6));
        assert_eq!(d.primary_hover, Color32::from_rgb(0x25, 0x63, 0xEB));
        assert_eq!(d.security, Color32::from_rgb(0x10, 0xB9, 0x81));
        assert_eq!(d.warning, Color32::from_rgb(0xF5, 0x9E, 0x0B));
        assert_eq!(d.danger, Color32::from_rgb(0xEF, 0x44, 0x44));
    }

    #[test]
    fn light_palette_exact_hex_tokens() {
        let l = ThemePalette::light();
        assert!(!l.is_dark);
        assert_eq!(l.canvas, Color32::from_rgb(0xF6, 0xF8, 0xFA));
        assert_eq!(l.sidebar, Color32::from_rgb(0xEE, 0xF2, 0xF6));
        assert_eq!(l.surface, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(l.surface_hover, Color32::from_rgb(0xF1, 0xF5, 0xF9));
        assert_eq!(l.surface_active, Color32::from_rgb(0xE2, 0xE8, 0xF0));
        assert_eq!(l.input, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(l.border_subtle, Color32::from_rgb(0xDC, 0xE3, 0xEC));
        assert_eq!(l.border_strong, Color32::from_rgb(0xCB, 0xD5, 0xE1));
        assert_eq!(l.text_primary, Color32::from_rgb(0x0F, 0x17, 0x2A));
        assert_eq!(l.text_secondary, Color32::from_rgb(0x47, 0x55, 0x69));
        assert_eq!(l.text_muted, Color32::from_rgb(0x64, 0x74, 0x8B));
        assert_eq!(l.outgoing_bubble, Color32::from_rgb(0xDB, 0xEA, 0xFE));
        assert_eq!(l.outgoing_border, Color32::from_rgb(0x93, 0xC5, 0xFD));
        assert_eq!(l.primary, Color32::from_rgb(0x3B, 0x82, 0xF6));
        assert_eq!(l.primary_hover, Color32::from_rgb(0x25, 0x63, 0xEB));
        assert_eq!(l.security, Color32::from_rgb(0x10, 0xB9, 0x81));
        assert_eq!(l.warning, Color32::from_rgb(0xF5, 0x9E, 0x0B));
        assert_eq!(l.danger, Color32::from_rgb(0xEF, 0x44, 0x44));
    }

    #[test]
    fn palette_for_mode_resolution() {
        assert_eq!(palette_for(ThemeMode::Dark, false), ThemePalette::DARK);
        assert_eq!(palette_for(ThemeMode::Light, true), ThemePalette::LIGHT);
        assert_eq!(palette_for(ThemeMode::System, true), ThemePalette::DARK);
        assert_eq!(palette_for(ThemeMode::System, false), ThemePalette::LIGHT);
        assert_eq!(palette_for_dark(true), ThemePalette::DARK);
        assert_eq!(palette_for_dark(false), ThemePalette::LIGHT);
    }

    #[test]
    fn apply_theme_uses_no_shadows_and_1px_strokes() {
        let ctx = Context::default();
        let p = apply_theme(&ctx, ThemeMode::Dark);
        assert_eq!(p, ThemePalette::DARK);
        let style = ctx.style();
        assert_eq!(style.visuals.window_shadow, Shadow::NONE);
        assert_eq!(style.visuals.popup_shadow, Shadow::NONE);
        assert_eq!(style.visuals.window_stroke.width, 1.0);
        assert_eq!(style.visuals.widgets.inactive.bg_stroke.width, 1.0);
        assert_eq!(style.visuals.panel_fill, p.canvas);
    }

    #[test]
    fn default_theme_mode_is_light() {
        assert_eq!(ThemeMode::default(), ThemeMode::Light);
    }

    #[test]
    fn avatar_tone_deterministic() {
        let a = avatar_tone_for_key("ecs.console.aliyun.com");
        let b = avatar_tone_for_key("ecs.console.aliyun.com");
        assert_eq!(a, b);
    }
}
