//! Colours and sizes in one place, for light and dark mode.

use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, Vec2};

#[derive(Clone, Copy)]
pub struct Palette {
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub bg: Color32,
    pub sidebar: Color32,
    pub list_bg: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub line: Color32,
    pub gold: Color32,
    pub star_off: Color32,
    pub card: Color32,
    pub chip: Color32,
    pub hover: Color32,
    pub field: Color32,
    pub danger: Color32,
    pub toast_bg: Color32,
}

pub const LIGHT: Palette = Palette {
    accent: Color32::from_rgb(196, 62, 40),
    accent_soft: Color32::from_rgb(248, 224, 214),
    on_accent: Color32::WHITE,
    bg: Color32::from_rgb(252, 249, 245),
    sidebar: Color32::from_rgb(243, 236, 227),
    list_bg: Color32::from_rgb(255, 253, 250),
    text: Color32::from_rgb(44, 37, 32),
    muted: Color32::from_rgb(118, 105, 94),
    faint: Color32::from_rgb(170, 158, 146),
    line: Color32::from_rgb(230, 220, 208),
    gold: Color32::from_rgb(214, 148, 20),
    star_off: Color32::from_rgb(222, 210, 196),
    card: Color32::from_rgb(247, 241, 233),
    chip: Color32::from_rgb(238, 230, 220),
    hover: Color32::from_rgb(232, 222, 209),
    field: Color32::WHITE,
    danger: Color32::from_rgb(190, 40, 30),
    toast_bg: Color32::from_rgb(52, 44, 38),
};

pub const DARK: Palette = Palette {
    accent: Color32::from_rgb(236, 104, 78),
    accent_soft: Color32::from_rgb(78, 42, 34),
    on_accent: Color32::WHITE,
    bg: Color32::from_rgb(30, 27, 25),
    sidebar: Color32::from_rgb(38, 34, 31),
    list_bg: Color32::from_rgb(34, 31, 28),
    text: Color32::from_rgb(238, 230, 222),
    muted: Color32::from_rgb(170, 158, 146),
    faint: Color32::from_rgb(120, 110, 100),
    line: Color32::from_rgb(62, 56, 51),
    gold: Color32::from_rgb(240, 180, 60),
    star_off: Color32::from_rgb(80, 72, 64),
    card: Color32::from_rgb(44, 40, 36),
    chip: Color32::from_rgb(54, 49, 44),
    hover: Color32::from_rgb(56, 50, 45),
    field: Color32::from_rgb(22, 20, 18),
    danger: Color32::from_rgb(240, 90, 80),
    toast_bg: Color32::from_rgb(70, 62, 56),
};

/// The palette for the current theme.
pub fn pal(ui: &egui::Ui) -> &'static Palette {
    pal_ctx(ui.ctx())
}

pub fn pal_ctx(ctx: &egui::Context) -> &'static Palette {
    if ctx.theme() == egui::Theme::Dark {
        &DARK
    } else {
        &LIGHT
    }
}

pub const TILE_COLORS: [Color32; 6] = [
    Color32::from_rgb(214, 104, 72),
    Color32::from_rgb(222, 158, 74),
    Color32::from_rgb(128, 154, 96),
    Color32::from_rgb(110, 140, 160),
    Color32::from_rgb(170, 110, 140),
    Color32::from_rgb(150, 120, 90),
];

pub fn setup_style(ctx: &egui::Context) {
    for (theme, p) in [(egui::Theme::Light, &LIGHT), (egui::Theme::Dark, &DARK)] {
        ctx.style_mut_of(theme, |s| {
            use egui::TextStyle;
            s.text_styles.insert(TextStyle::Body, FontId::proportional(14.5));
            s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
            s.text_styles.insert(TextStyle::Heading, FontId::proportional(22.0));
            s.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
            s.spacing.item_spacing = Vec2::new(8.0, 6.0);
            s.spacing.button_padding = Vec2::new(10.0, 5.0);
            s.spacing.interact_size.y = 26.0;
            let v = &mut s.visuals;
            v.panel_fill = p.bg;
            v.window_fill = p.bg;
            v.extreme_bg_color = p.field;
            v.faint_bg_color = p.card;
            v.override_text_color = Some(p.text);
            v.hyperlink_color = p.accent;
            v.selection.bg_fill = if theme == egui::Theme::Dark { Color32::from_rgb(110, 54, 42) } else { p.accent_soft };
            v.selection.stroke = Stroke::new(1.0, p.accent);
            v.window_corner_radius = CornerRadius::same(12);
            v.window_stroke = Stroke::new(1.0, p.line);
            v.text_cursor.stroke = Stroke::new(2.0, p.accent);
            for w in [
                &mut v.widgets.noninteractive,
                &mut v.widgets.inactive,
                &mut v.widgets.hovered,
                &mut v.widgets.active,
                &mut v.widgets.open,
            ] {
                w.corner_radius = CornerRadius::same(7);
            }
            v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
            v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
            v.widgets.inactive.weak_bg_fill = p.chip;
            v.widgets.inactive.bg_fill = p.chip;
            v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
            v.widgets.hovered.weak_bg_fill = p.hover;
            v.widgets.hovered.bg_fill = p.hover;
            v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.faint);
            v.widgets.active.weak_bg_fill = p.hover;
            v.widgets.open.weak_bg_fill = p.hover;
        });
    }
}
