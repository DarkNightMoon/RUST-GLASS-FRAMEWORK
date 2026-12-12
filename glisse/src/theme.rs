use egui::{Color32, Context, Id};

/// Control height presets matching Glisse's `sm`, `md`, `lg` sizes (28, 32, 40 px).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

impl Size {
    #[inline]
    pub const fn height(self) -> f32 {
        match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 40.0,
        }
    }

    #[inline]
    pub const fn font_size(self) -> f32 {
        match self {
            Self::Sm => 13.0,
            Self::Md => 14.0,
            Self::Lg => 15.0,
        }
    }

    #[inline]
    pub const fn padding_x(self) -> f32 {
        match self {
            Self::Sm => 10.0,
            Self::Md => 14.0,
            Self::Lg => 18.0,
        }
    }
}

/// Which of Apple's two glasses it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassVariant {
    #[default]
    Regular,
    Clear,
}

/// Corner geometry: circular (`Round`, exponent 2.0) or continuous squircle (`Squircle`, exponent > 2.0).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum CornerShape {
    #[default]
    Round,
    Squircle(f32),
}

impl CornerShape {
    /// Superellipse exponent `e` for `|x|^e + |y|^e = 1`.
    #[inline]
    pub const fn exponent(self) -> f32 {
        match self {
            Self::Round => 2.0,
            Self::Squircle(e) => e,
        }
    }
}

/// Complete Glisse color & optical token set for light and dark themes.
#[derive(Debug, Clone, Copy)]
pub struct GlisseTheme {
    pub dark: bool,
    pub foreground: Color32,
    pub muted: Color32,
    pub glass: Color32,
    pub sidebar_glass: Color32,
    pub glass_active: Color32,
    pub glass_clear: Color32,
    pub glass_clear_active: Color32,
    pub edge: Color32,
    pub drop: Color32,
    pub selection: Color32,
    pub lens: Color32,
    pub lens_drop: Color32,
    pub segment_track: Color32,
    pub segment_thumb: Color32,
    pub segment_label: Color32,
    pub surface: Color32,
    pub surface_edge: Color32,
    pub shadow: Color32,
    pub highlight: Color32,
    pub hover: Color32,
    pub separator: Color32,
    pub destructive: Color32,
    pub track: Color32,
    pub rail: Color32,
    pub within: Color32,
    pub within_active: Color32,
    pub dialog_action: Color32,
    pub dialog_action_active: Color32,
    pub on: Color32,
    pub fill: Color32,
    pub ring: Color32,
    pub rim_shine: f32,
    pub field_glass: Color32,
    pub field_glass_active: Color32,
    pub field_shine: f32,
    pub field_outline: Color32,
    pub field_shade: Color32,
    pub placeholder: Color32,
}

impl GlisseTheme {
    pub const LIGHT: Self = Self {
        dark: false,
        foreground: Color32::from_rgba_premultiplied(0, 0, 0, 224),
        muted: Color32::from_rgba_premultiplied(36, 36, 40, 153),
        glass: Color32::from_rgba_premultiplied(153, 153, 153, 153),
        sidebar_glass: Color32::from_rgba_premultiplied(136, 136, 135, 153),
        glass_active: Color32::from_rgba_premultiplied(201, 201, 204, 217),
        glass_clear: Color32::from_rgba_premultiplied(36, 36, 36, 36),
        glass_clear_active: Color32::from_rgba_premultiplied(71, 71, 71, 71),
        edge: Color32::from_rgba_premultiplied(0, 0, 0, 20),
        drop: Color32::from_rgba_premultiplied(0, 0, 0, 15),
        selection: Color32::from_rgba_premultiplied(0, 0, 0, 26),
        lens: Color32::from_rgba_premultiplied(0, 0, 0, 8),
        lens_drop: Color32::from_rgba_premultiplied(0, 0, 0, 28),
        segment_track: Color32::from_rgba_premultiplied(14, 14, 15, 31),
        segment_thumb: Color32::from_rgb(255, 255, 255),
        segment_label: Color32::from_rgb(0, 0, 0),
        surface: Color32::from_rgba_premultiplied(215, 215, 217, 219),
        surface_edge: Color32::from_rgba_premultiplied(0, 0, 0, 20),
        shadow: Color32::from_rgba_premultiplied(3, 3, 4, 31),
        highlight: Color32::from_rgba_premultiplied(5, 5, 6, 23),
        hover: Color32::from_rgba_premultiplied(0, 0, 0, 13),
        separator: Color32::from_rgba_premultiplied(9, 9, 10, 38),
        destructive: Color32::from_rgb(0xff, 0x38, 0x3c),
        track: Color32::from_rgba_premultiplied(18, 18, 20, 77),
        rail: Color32::from_rgba_premultiplied(0, 0, 0, 26),
        within: Color32::from_rgba_premultiplied(0, 0, 0, 15),
        within_active: Color32::from_rgba_premultiplied(0, 0, 0, 28),
        dialog_action: Color32::from_rgba_premultiplied(0, 0, 0, 26),
        dialog_action_active: Color32::from_rgba_premultiplied(0, 0, 0, 43),
        on: Color32::from_rgb(0x34, 0xc7, 0x59),
        fill: Color32::from_rgb(0x00, 0x88, 0xff),
        ring: Color32::from_rgba_premultiplied(0, 0, 0, 102),
        rim_shine: 0.3,
        field_glass: Color32::from_rgba_premultiplied(126, 126, 126, 128),
        field_glass_active: Color32::from_rgba_premultiplied(189, 189, 192, 204),
        field_shine: 0.5,
        field_outline: Color32::from_rgba_premultiplied(0, 0, 0, 15),
        field_shade: Color32::from_rgba_premultiplied(0, 0, 0, 18),
        placeholder: Color32::from_rgba_premultiplied(0, 0, 0, 128),
    };

    pub const DARK: Self = Self {
        dark: true,
        foreground: Color32::from_rgb(255, 255, 255),
        muted: Color32::from_rgba_premultiplied(141, 141, 147, 153),
        glass: Color32::from_rgba_premultiplied(25, 25, 25, 158),
        sidebar_glass: Color32::from_rgba_premultiplied(12, 12, 12, 158),
        glass_active: Color32::from_rgba_premultiplied(43, 43, 43, 158),
        glass_clear: Color32::from_rgba_premultiplied(31, 31, 31, 31),
        glass_clear_active: Color32::from_rgba_premultiplied(61, 61, 61, 61),
        edge: Color32::from_rgba_premultiplied(20, 20, 20, 20),
        drop: Color32::TRANSPARENT,
        selection: Color32::from_rgba_premultiplied(37, 37, 37, 37),
        lens: Color32::from_rgba_premultiplied(14, 14, 14, 14),
        lens_drop: Color32::TRANSPARENT,
        segment_track: Color32::TRANSPARENT,
        segment_thumb: Color32::from_rgba_premultiplied(71, 71, 74, 77),
        segment_label: Color32::from_rgb(255, 255, 255),
        surface: Color32::from_rgba_premultiplied(24, 24, 27, 219),
        surface_edge: Color32::from_rgba_premultiplied(33, 33, 33, 33),
        shadow: Color32::from_rgba_premultiplied(0, 0, 0, 97),
        highlight: Color32::from_rgba_premultiplied(30, 30, 32, 33),
        hover: Color32::from_rgba_premultiplied(26, 26, 26, 26),
        separator: Color32::from_rgba_premultiplied(38, 38, 39, 41),
        destructive: Color32::from_rgb(0xff, 0x42, 0x45),
        track: Color32::from_rgba_premultiplied(71, 71, 74, 77),
        rail: Color32::from_rgba_premultiplied(26, 26, 26, 26),
        within: Color32::from_rgba_premultiplied(23, 23, 23, 23),
        within_active: Color32::from_rgba_premultiplied(43, 43, 43, 43),
        dialog_action: Color32::from_rgba_premultiplied(38, 38, 38, 38),
        dialog_action_active: Color32::from_rgba_premultiplied(61, 61, 61, 61),
        on: Color32::from_rgb(0x30, 0xd1, 0x58),
        fill: Color32::from_rgb(0x00, 0x91, 0xff),
        ring: Color32::from_rgba_premultiplied(128, 128, 128, 128),
        rim_shine: 0.13,
        field_glass: Color32::from_rgba_premultiplied(38, 38, 38, 89),
        field_glass_active: Color32::from_rgba_premultiplied(60, 60, 60, 102),
        field_shine: 0.27,
        field_outline: Color32::from_rgba_premultiplied(0, 0, 0, 51),
        field_shade: Color32::from_rgba_premultiplied(0, 0, 0, 51),
        placeholder: Color32::from_rgba_premultiplied(168, 168, 168, 168),
    };

    /// Resolve the active `GlisseTheme` from `egui::Context` (uses explicit override if set,
    /// otherwise matches `ctx.style().visuals.dark_mode`).
    pub fn from_ctx(ctx: &Context) -> Self {
        let id = Id::NULL.with("glisse_theme_override");
        if let Some(theme) = ctx.data(|d| d.get_temp::<Self>(id)) {
            return theme;
        }
        if ctx.theme() == egui::Theme::Dark {
            Self::DARK
        } else {
            Self::LIGHT
        }
    }

    /// Explicitly install a `GlisseTheme` override on `egui::Context`.
    pub fn set_on_ctx(ctx: &Context, theme: Self) {
        ctx.data_mut(|d| d.insert_temp(Id::NULL.with("glisse_theme_override"), theme));
    }
}

/// Linearly blend two `Color32` colors (component-wise).
#[inline]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_premultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

/// Apply an opacity multiplier to a `Color32`.
#[inline]
pub fn with_alpha_mul(c: Color32, mul: f32) -> Color32 {
    c.linear_multiply(mul.clamp(0.0, 1.0))
}
