//! EarFun Studio "studio console" design system: paper & ink (Light) / graphite & bone
//! (Dark) palettes with a signal-orange accent, machined radii, flat hairline panels,
//! mono readouts, and global `egui` visual configuration.

use crate::settings::ThemeMode;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Rounding, Stroke, Vec2,
};
use std::sync::LazyLock;

const FONT_REGULAR: &[u8] = include_bytes!("../../assets/fonts/BeVietnamPro-Regular.ttf");
const FONT_MEDIUM: &[u8] = include_bytes!("../../assets/fonts/BeVietnamPro-Medium.ttf");
const FONT_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/BeVietnamPro-SemiBold.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../../assets/fonts/BeVietnamPro-Bold.ttf");

static FAMILY_MEDIUM: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name("Medium".into()));
static FAMILY_SEMIBOLD: LazyLock<FontFamily> =
    LazyLock::new(|| FontFamily::Name("SemiBold".into()));
static FAMILY_BOLD: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name("Bold".into()));

// Layout & radius scale tokens. The "studio console" look uses tight, machined corners
// instead of soft pills: panels read like hardware faceplates, controls like keys.
pub const RADIUS_CARD: f32 = 6.0;
pub const RADIUS_CTRL: f32 = 4.0;
pub const RADIUS_PILL: f32 = 3.0;
pub const CTRL_HEIGHT: f32 = 31.0;

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Semantic color palette: warm paper & ink (Light) or graphite & bone (Dark),
/// with a single "signal orange" accent and phosphor-green status LEDs.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub bg_top_left: Color32,
    pub bg_mid: Color32,
    pub bg_bot_right: Color32,
    /// Engineering-paper dot grid painted over the window background.
    pub bg_dot: Color32,
    pub sidebar_bg: Color32,
    pub footer_bg: Color32,
    pub card_bg: Color32,
    pub card_subtle_bg: Color32,
    pub card_border: Color32,
    pub row_divider: Color32,
    pub text_primary: Color32,
    pub text_subtitle: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_strong: Color32,
    /// High-contrast "ink" fill for selected segments and hard shadows.
    pub ink: Color32,
    /// Text drawn on top of `ink`.
    pub on_ink: Color32,
    pub primary_bg: Color32,
    pub primary_hover: Color32,
    pub primary_disabled_bg: Color32,
    pub primary_disabled_fg: Color32,
    pub ctrl_bg: Color32,
    pub ctrl_hover: Color32,
    pub ctrl_border: Color32,
    pub input_bg: Color32,
    pub badge_icon_bg: Color32,
    pub nav_active_bg: Color32,
    pub nav_active_border: Color32,
    pub nav_hover_bg: Color32,
    pub chip_active_bg: Color32,
    pub track_bg: Color32,
    pub success_bg: Color32,
    pub success_border: Color32,
    pub success_text: Color32,
    pub warn_bg: Color32,
    pub warn_border: Color32,
    pub warn_text: Color32,
    pub danger_bg: Color32,
    pub danger_border: Color32,
    pub danger_text: Color32,
    pub info_bg: Color32,
    pub info_border: Color32,
    pub info_text: Color32,
    pub chart_bg: Color32,
    pub chart_border: Color32,
    pub chart_grid: Color32,
    pub chart_zero: Color32,
    pub chart_fill_top: Color32,
    pub chart_fill_zero: Color32,
}

impl Palette {
    pub fn light() -> Self {
        let ink = rgb(28, 26, 23);
        Self {
            is_dark: false,
            bg_top_left: rgb(238, 234, 225),
            bg_mid: rgb(235, 231, 222),
            bg_bot_right: rgb(229, 224, 213),
            bg_dot: Color32::from_rgba_unmultiplied(28, 26, 23, 20),
            sidebar_bg: rgb(226, 221, 209),
            footer_bg: rgb(246, 243, 237),
            card_bg: rgb(250, 248, 243),
            card_subtle_bg: rgb(242, 239, 232),
            card_border: rgb(214, 207, 193),
            row_divider: rgb(229, 223, 211),
            text_primary: ink,
            text_subtitle: rgb(96, 90, 80),
            text_muted: rgb(142, 135, 123),
            accent: rgb(229, 83, 26),
            accent_strong: rgb(178, 58, 12),
            ink,
            on_ink: rgb(250, 248, 243),
            primary_bg: rgb(229, 83, 26),
            primary_hover: rgb(204, 70, 18),
            primary_disabled_bg: rgb(226, 220, 208),
            primary_disabled_fg: rgb(142, 135, 123),
            ctrl_bg: rgb(244, 241, 234),
            ctrl_hover: rgb(234, 229, 218),
            ctrl_border: rgb(205, 197, 182),
            input_bg: rgb(255, 253, 249),
            badge_icon_bg: rgb(236, 230, 219),
            nav_active_bg: rgb(244, 241, 234),
            nav_active_border: rgb(229, 83, 26),
            nav_hover_bg: rgb(234, 229, 218),
            chip_active_bg: rgb(250, 226, 214),
            track_bg: rgb(220, 213, 200),
            success_bg: rgb(227, 241, 230),
            success_border: rgb(169, 211, 180),
            success_text: rgb(30, 122, 70),
            warn_bg: rgb(250, 238, 214),
            warn_border: rgb(230, 198, 138),
            warn_text: rgb(138, 88, 14),
            danger_bg: rgb(249, 227, 220),
            danger_border: rgb(231, 179, 165),
            danger_text: rgb(168, 50, 31),
            info_bg: rgb(236, 231, 221),
            info_border: rgb(205, 197, 182),
            info_text: ink,
            chart_bg: rgb(252, 250, 245),
            chart_border: rgb(214, 207, 193),
            chart_grid: rgb(232, 226, 214),
            chart_zero: rgb(186, 177, 160),
            chart_fill_top: Color32::from_rgba_unmultiplied(229, 83, 26, 42),
            chart_fill_zero: Color32::from_rgba_unmultiplied(229, 83, 26, 4),
        }
    }

    pub fn dark() -> Self {
        let bone = rgb(237, 232, 223);
        Self {
            is_dark: true,
            bg_top_left: rgb(22, 22, 20),
            bg_mid: rgb(19, 19, 18),
            bg_bot_right: rgb(16, 16, 15),
            bg_dot: Color32::from_rgba_unmultiplied(237, 232, 223, 11),
            sidebar_bg: rgb(13, 13, 12),
            footer_bg: rgb(26, 25, 23),
            card_bg: rgb(28, 27, 25),
            card_subtle_bg: rgb(23, 23, 21),
            card_border: rgb(48, 46, 41),
            row_divider: rgb(40, 38, 34),
            text_primary: bone,
            text_subtitle: rgb(168, 161, 148),
            text_muted: rgb(112, 106, 96),
            accent: rgb(255, 107, 44),
            accent_strong: rgb(255, 140, 90),
            ink: bone,
            on_ink: rgb(20, 20, 19),
            primary_bg: rgb(240, 90, 30),
            primary_hover: rgb(255, 107, 44),
            primary_disabled_bg: rgb(42, 40, 37),
            primary_disabled_fg: rgb(122, 116, 106),
            ctrl_bg: rgb(36, 35, 32),
            ctrl_hover: rgb(46, 44, 40),
            ctrl_border: rgb(60, 57, 51),
            input_bg: rgb(17, 17, 16),
            badge_icon_bg: rgb(38, 36, 33),
            nav_active_bg: rgb(28, 27, 25),
            nav_active_border: rgb(255, 107, 44),
            nav_hover_bg: rgb(24, 23, 21),
            chip_active_bg: rgb(62, 36, 22),
            track_bg: rgb(50, 48, 43),
            success_bg: rgb(22, 41, 29),
            success_border: rgb(44, 90, 60),
            success_text: rgb(110, 220, 151),
            warn_bg: rgb(46, 36, 19),
            warn_border: rgb(107, 82, 34),
            warn_text: rgb(242, 184, 91),
            danger_bg: rgb(51, 26, 21),
            danger_border: rgb(116, 54, 42),
            danger_text: rgb(255, 141, 117),
            info_bg: rgb(34, 33, 30),
            info_border: rgb(60, 57, 51),
            info_text: bone,
            chart_bg: rgb(21, 21, 20),
            chart_border: rgb(48, 46, 41),
            chart_grid: rgb(35, 34, 31),
            chart_zero: rgb(78, 74, 66),
            chart_fill_top: Color32::from_rgba_unmultiplied(255, 107, 44, 54),
            chart_fill_zero: Color32::from_rgba_unmultiplied(255, 107, 44, 6),
        }
    }
}

#[inline]
pub fn palette(ctx: &egui::Context) -> Palette {
    if ctx.style().visuals.dark_mode {
        Palette::dark()
    } else {
        Palette::light()
    }
}

#[inline]
pub fn ui_palette(ui: &egui::Ui) -> Palette {
    if ui.visuals().dark_mode {
        Palette::dark()
    } else {
        Palette::light()
    }
}

#[inline]
pub fn font_regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

#[inline]
pub fn font_medium(size: f32) -> FontId {
    FontId::new(size, FAMILY_MEDIUM.clone())
}

#[inline]
pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FAMILY_SEMIBOLD.clone())
}

#[inline]
pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FAMILY_BOLD.clone())
}

/// Instrument-readout face for numbers, codes and levels (battery %, dB, firmware, MAC).
#[inline]
pub fn font_mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Panels are flat: hairline borders instead of soft drop shadows.
pub fn card_shadow_for(_is_dark: bool) -> egui::epaint::Shadow {
    egui::epaint::Shadow::NONE
}

pub fn card_shadow() -> egui::epaint::Shadow {
    card_shadow_for(false)
}

/// Hard, offset block shadow for dialogs and popups (no blur), like a printed label.
pub fn modal_shadow(is_dark: bool) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: Vec2::new(6.0, 6.0),
        blur: 0.0,
        spread: 0.0,
        color: if is_dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 200)
        } else {
            Color32::from_rgba_unmultiplied(28, 26, 23, 230)
        },
    }
}

fn popup_shadow(is_dark: bool) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: Vec2::new(3.0, 3.0),
        blur: 0.0,
        spread: 0.0,
        color: if is_dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 170)
        } else {
            Color32::from_rgba_unmultiplied(28, 26, 23, 60)
        },
    }
}

pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "BeVietnamPro-Regular".to_owned(),
        FontData::from_static(FONT_REGULAR),
    );
    fonts.font_data.insert(
        "BeVietnamPro-Medium".to_owned(),
        FontData::from_static(FONT_MEDIUM),
    );
    fonts.font_data.insert(
        "BeVietnamPro-SemiBold".to_owned(),
        FontData::from_static(FONT_SEMIBOLD),
    );
    fonts.font_data.insert(
        "BeVietnamPro-Bold".to_owned(),
        FontData::from_static(FONT_BOLD),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "BeVietnamPro-Regular".to_owned());

    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    for (family_name, primary_font) in [
        ("Medium", "BeVietnamPro-Medium"),
        ("SemiBold", "BeVietnamPro-SemiBold"),
        ("Bold", "BeVietnamPro-Bold"),
    ] {
        let mut list = vec![primary_font.to_owned()];
        list.extend(fallback.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family_name.into()), list);
    }

    // Readouts use the monospace face; fall back to Be Vietnam Pro for Vietnamese text.
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .push("BeVietnamPro-Regular".to_owned());

    ctx.set_fonts(fonts);
}

pub fn resolve_dark_mode(ctx: &egui::Context, mode: ThemeMode) -> bool {
    match mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => {
            matches!(ctx.input(|i| i.raw.system_theme), Some(egui::Theme::Dark))
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let is_dark = resolve_dark_mode(ctx, mode);
    let p = if is_dark {
        Palette::dark()
    } else {
        Palette::light()
    };

    ctx.set_theme(if is_dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });

    let mut visuals = if is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = is_dark;
    visuals.panel_fill = p.bg_mid;
    visuals.window_fill = p.card_bg;
    visuals.extreme_bg_color = p.input_bg;
    visuals.faint_bg_color = p.card_subtle_bg;
    visuals.window_stroke = Stroke::new(1.0_f32, p.card_border);
    visuals.window_rounding = Rounding::same(RADIUS_CARD);
    visuals.window_shadow = modal_shadow(is_dark);
    visuals.popup_shadow = popup_shadow(is_dark);
    visuals.menu_rounding = Rounding::same(RADIUS_CTRL);
    visuals.override_text_color = Some(p.text_primary);

    visuals.widgets.noninteractive.bg_fill = p.card_subtle_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.card_subtle_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.ctrl_border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.rounding = Rounding::same(RADIUS_CTRL);

    visuals.widgets.inactive.bg_fill = p.ctrl_bg;
    visuals.widgets.inactive.weak_bg_fill = p.ctrl_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.ctrl_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.2_f32, p.text_primary);
    visuals.widgets.inactive.rounding = Rounding::same(RADIUS_CTRL);

    visuals.widgets.hovered.bg_fill = p.ctrl_hover;
    visuals.widgets.hovered.weak_bg_fill = p.ctrl_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.text_subtitle);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.4_f32, p.text_primary);
    visuals.widgets.hovered.rounding = Rounding::same(RADIUS_CTRL);

    visuals.widgets.active.bg_fill = p.chip_active_bg;
    visuals.widgets.active.weak_bg_fill = p.chip_active_bg;
    visuals.widgets.active.bg_stroke = Stroke::new(1.3_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, p.text_primary);
    visuals.widgets.active.rounding = Rounding::same(RADIUS_CTRL);

    visuals.widgets.open.bg_fill = p.chip_active_bg;
    visuals.widgets.open.weak_bg_fill = p.chip_active_bg;
    visuals.widgets.open.bg_stroke = Stroke::new(1.2_f32, p.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.4_f32, p.text_primary);
    visuals.widgets.open.rounding = Rounding::same(RADIUS_CTRL);

    visuals.selection.bg_fill = p.chip_active_bg;
    visuals.selection.stroke = Stroke::new(1.2_f32, p.text_primary);
    visuals.hyperlink_color = p.accent_strong;
    visuals.slider_trailing_fill = true;
    // Rectangular fader caps instead of round knobs, matching the EQ/balance controls.
    visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.55 };

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(9.0, 9.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.5);
    style.spacing.combo_height = 250.0;
    style.spacing.interact_size = Vec2::new(38.0, CTRL_HEIGHT);
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 6.0;
    ctx.set_style(style);
}

pub fn configure_style(ctx: &egui::Context) {
    apply_theme(ctx, ThemeMode::Light);
}

/// Paint the window background: a near-flat tone with a faint engineering-paper dot grid.
pub fn paint_window_background(ctx: &egui::Context) {
    let p = palette(ctx);
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::background());
    let mut mesh = egui::epaint::Mesh::default();
    for (pos, color) in [
        (screen.left_top(), p.bg_top_left),
        (screen.right_top(), p.bg_mid),
        (screen.right_bottom(), p.bg_bot_right),
        (screen.left_bottom(), p.bg_mid),
    ] {
        mesh.vertices.push(egui::epaint::Vertex {
            pos,
            uv: egui::epaint::WHITE_UV,
            color,
        });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);

    // Dot grid as tiny quads in the same mesh (one draw call, no per-dot shapes).
    const STEP: f32 = 18.0;
    const DOT: f32 = 1.2;
    let mut y = screen.top() + STEP * 0.5;
    while y < screen.bottom() {
        let mut x = screen.left() + STEP * 0.5;
        while x < screen.right() {
            let base = mesh.vertices.len() as u32;
            for (dx, dy) in [(0.0, 0.0), (DOT, 0.0), (DOT, DOT), (0.0, DOT)] {
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: egui::pos2(x + dx, y + dy),
                    uv: egui::epaint::WHITE_UV,
                    color: p.bg_dot,
                });
            }
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
            x += STEP;
        }
        y += STEP;
    }
    painter.add(egui::Shape::mesh(mesh));
}
