//! Small drawing helpers and colours shared by the screens.

use std::collections::HashMap;

use base64::Engine;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Margin, RichText, Sense, Stroke, TextureHandle, Vec2};

use rezeptbuch_core::recipe::{self, Recipe};

pub const ACCENT: Color32 = Color32::from_rgb(196, 62, 40);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(248, 224, 214);
pub const BG: Color32 = Color32::from_rgb(252, 249, 245);
pub const SIDEBAR: Color32 = Color32::from_rgb(243, 236, 227);
pub const LIST_BG: Color32 = Color32::from_rgb(255, 253, 250);
pub const TEXT: Color32 = Color32::from_rgb(44, 37, 32);
pub const MUTED: Color32 = Color32::from_rgb(128, 115, 104);
pub const LINE: Color32 = Color32::from_rgb(230, 220, 208);
pub const GOLD: Color32 = Color32::from_rgb(232, 166, 38);
pub const CARD: Color32 = Color32::from_rgb(247, 241, 233);
pub const CHIP: Color32 = Color32::from_rgb(238, 230, 220);

const TILE_COLORS: [Color32; 6] = [
    Color32::from_rgb(214, 104, 72),
    Color32::from_rgb(222, 158, 74),
    Color32::from_rgb(128, 154, 96),
    Color32::from_rgb(110, 140, 160),
    Color32::from_rgb(170, 110, 140),
    Color32::from_rgb(150, 120, 90),
];

pub fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.style_mut_of(egui::Theme::Light, |s| {
        use egui::TextStyle;
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.5));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(22.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(10.0, 5.0);
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = BG;
        v.extreme_bg_color = Color32::WHITE;
        v.faint_bg_color = CARD;
        v.override_text_color = Some(TEXT);
        v.hyperlink_color = ACCENT;
        v.selection.bg_fill = ACCENT_SOFT;
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.window_corner_radius = CornerRadius::same(12);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = CornerRadius::same(7);
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        v.widgets.inactive.weak_bg_fill = CHIP;
        v.widgets.inactive.bg_fill = CHIP;
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(230, 219, 206);
        v.widgets.hovered.bg_fill = Color32::from_rgb(230, 219, 206);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(214, 198, 180));
        v.widgets.active.weak_bg_fill = Color32::from_rgb(222, 208, 192);
    });
}

pub fn plural(n: usize, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 {
        one
    } else {
        many
    }
}

/// App mark: a rounded square with a simple pot.
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same((size * 0.26) as u8), ACCENT);
    let cream = Color32::from_rgb(255, 241, 230);
    let w = size * 0.56;
    let body = egui::Rect::from_center_size(rect.center() + Vec2::new(0.0, size * 0.08), Vec2::new(w, size * 0.34));
    let br = (size * 0.12) as u8;
    p.rect_filled(body, CornerRadius { nw: 2, ne: 2, sw: br, se: br }, cream);
    let lid = egui::Rect::from_center_size(body.center_top() - Vec2::new(0.0, size * 0.06), Vec2::new(w * 1.12, size * 0.07));
    p.rect_filled(lid, CornerRadius::same((size * 0.035) as u8), cream);
    p.circle_filled(lid.center_top() - Vec2::new(0.0, size * 0.04), size * 0.05, cream);
}

pub fn big_button(ui: &mut egui::Ui, text: &str, accent: bool) -> egui::Response {
    let t = RichText::new(text).size(16.0).color(if accent { Color32::WHITE } else { TEXT });
    let mut b = egui::Button::new(t).min_size(Vec2::new(300.0, 42.0)).corner_radius(CornerRadius::same(10));
    if accent {
        b = b.fill(ACCENT);
    }
    ui.add(b)
}

pub fn accent_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(Color32::WHITE).strong()).fill(ACCENT))
}

pub fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(format!("  {text}")).size(10.5).strong().color(MUTED));
    ui.add_space(2.0);
}

pub fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(18.0).strong());
    ui.add_space(6.0);
}

pub fn field_label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.5).strong().color(MUTED));
}

pub fn nav_item(ui: &mut egui::Ui, icon: &str, label: &str, count: usize, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(7), ACCENT);
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(7), Color32::from_rgb(232, 222, 209));
    }
    let fg = if selected { Color32::WHITE } else { TEXT };
    let icon_col = if selected { Color32::WHITE } else { ACCENT };
    p.text(rect.left_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(13.0), icon_col);
    let mut job = egui::text::LayoutJob::simple_singleline(label.to_string(), FontId::proportional(14.0), fg);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 70.0);
    let g = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(rect.left() + 30.0, rect.center().y - g.size().y / 2.0), g, fg);
    ui.painter().text(
        rect.right_center() - Vec2::new(10.0, 0.0),
        Align2::RIGHT_CENTER,
        count.to_string(),
        FontId::proportional(12.5),
        if selected { Color32::from_rgb(255, 225, 215) } else { MUTED },
    );
    ui.add_space(2.0);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

pub fn chip(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.5).color(fg));
        });
}

/// Five stars; returns the star clicked (1-5).
pub fn stars(ui: &mut egui::Ui, rating: i64, size: f32) -> Option<i64> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        for i in 1..=5 {
            let on = i <= rating;
            let t = RichText::new("★").size(size).color(if on { GOLD } else { Color32::from_rgb(222, 210, 196) });
            if ui
                .add(egui::Label::new(t).sense(Sense::click()))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn ingredient_row(ui: &mut egui::Ui, line: &str, done: bool) -> egui::Response {
    let (qty, rest) = split_quantity(line);
    let mut job = egui::text::LayoutJob::default();
    let col = if done { Color32::from_rgb(180, 168, 156) } else { TEXT };
    let mut fmt_q = egui::TextFormat::simple(FontId::proportional(15.0), if done { col } else { ACCENT });
    let mut fmt_r = egui::TextFormat::simple(FontId::proportional(15.0), col);
    if done {
        fmt_q.strikethrough = Stroke::new(1.0, col);
        fmt_r.strikethrough = Stroke::new(1.0, col);
    }
    let bullet = egui::TextFormat::simple(FontId::proportional(15.0), if done { col } else { MUTED });
    job.append(if done { "✔  " } else { "•  " }, 0.0, bullet);
    if !qty.is_empty() {
        job.append(qty, 0.0, fmt_q);
        job.append(" ", 0.0, fmt_r.clone());
    }
    job.append(rest, 0.0, fmt_r);
    job.wrap.max_width = ui.available_width();
    let r = ui
        .add(egui::Label::new(job).sense(Sense::click()))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Anklicken zum Abhaken");
    ui.add_space(3.0);
    r
}

/// "120 g Rindermark" -> ("120 g", "Rindermark")
pub fn split_quantity(line: &str) -> (&str, &str) {
    const UNITS: [&str; 31] = [
        "g", "kg", "mg", "ml", "l", "cl", "dl", "el", "tl", "esslöffel", "teelöffel", "prise", "prisen",
        "stück", "stk", "stk.", "pck", "pck.", "päckchen", "dose", "dosen", "becher", "bund", "zehe",
        "zehen", "tasse", "tassen", "msp", "msp.", "scheiben", "scheibe",
    ];
    let is_num = |w: &str| {
        !w.is_empty()
            && w.chars().all(|c| c.is_ascii_digit() || ",./-–½¼¾⅓⅔⅛".contains(c))
            && w.chars().any(|c| c.is_ascii_digit() || "½¼¾⅓⅔⅛".contains(c))
    };
    let mut end = 0;
    let mut seen_num = false;
    let mut pos = 0;
    for w in line.split_whitespace().take(4) {
        let start = line[pos..].find(w).map(|o| o + pos).unwrap_or(pos);
        let w_end = start + w.len();
        pos = w_end;
        if is_num(w) {
            seen_num = true;
            end = w_end;
        } else if seen_num && UNITS.contains(&w.to_lowercase().as_str()) {
            end = w_end;
            break;
        } else {
            break;
        }
    }
    if !seen_num {
        return ("", line);
    }
    (line[..end].trim(), line[end..].trim())
}

pub fn is_heading(line: &str) -> bool {
    line.ends_with(':') && line.chars().count() < 48
}

pub fn strip_step_number(s: &str) -> &str {
    let t = s.trim_start();
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && digits < 3 {
        let rest = &t[digits..];
        if let Some(r) = rest.strip_prefix('.').or_else(|| rest.strip_prefix(')')) {
            return r.trim_start();
        }
    }
    t
}

pub fn format_date(s: &str) -> String {
    chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
        .map(|d| d.format("%d.%m.%Y").to_string())
        .unwrap_or_else(|_| s.to_string())
}

fn tile_color(name: &str) -> Color32 {
    let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    TILE_COLORS[(h as usize) % TILE_COLORS.len()]
}

/// Draw the recipe photo cropped to fill `rect`, or a coloured tile with the initial.
pub fn paint_photo(ui: &egui::Ui, rect: egui::Rect, tex: Option<&TextureHandle>, r: &Recipe, radius: u8, letter: f32) {
    if let Some(t) = tex {
        let [w, h] = t.size();
        let target = rect.width() / rect.height();
        let src = w as f32 / h as f32;
        let uv = if src > target {
            let f = target / src;
            egui::Rect::from_min_max(egui::pos2((1.0 - f) / 2.0, 0.0), egui::pos2((1.0 + f) / 2.0, 1.0))
        } else {
            let f = src / target;
            egui::Rect::from_min_max(egui::pos2(0.0, (1.0 - f) / 2.0), egui::pos2(1.0, (1.0 + f) / 2.0))
        };
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
            .uv(uv)
            .corner_radius(CornerRadius::same(radius))
            .paint_at(ui, rect);
    } else {
        let base = tile_color(r.display_name());
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(radius), base);
        let hl = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.center().y));
        p.rect_filled(hl, CornerRadius { nw: radius, ne: radius, sw: 0, se: 0 }, Color32::from_white_alpha(26));
        let initial: String = r.display_name().chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        p.text(rect.center(), Align2::CENTER_CENTER, initial, FontId::proportional(letter), Color32::from_white_alpha(235));
    }
}

pub fn photo_texture(
    cache: &mut HashMap<String, Option<TextureHandle>>,
    ctx: &egui::Context,
    r: &Recipe,
) -> Option<TextureHandle> {
    let data = r.photo_data.as_ref()?;
    let key = format!("{}:{}:{}", r.uid, r.photo_hash, data.len());
    if let Some(t) = cache.get(&key) {
        return t.clone();
    }
    let tex = (|| {
        let clean: String = data.chars().filter(|c| !c.is_whitespace()).collect();
        let bytes = base64::engine::general_purpose::STANDARD.decode(clean).ok()?;
        let img = image::load_from_memory(&bytes).ok()?;
        let img = if img.width() > 900 || img.height() > 900 { img.thumbnail(900, 900) } else { img };
        let rgba = img.to_rgba8();
        let ci = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
        Some(ctx.load_texture(key.clone(), ci, egui::TextureOptions::LINEAR))
    })();
    cache.insert(key, tex.clone());
    tex
}

/// Load a picture, shrink it and return (base64 JPEG, sha256).
pub fn encode_photo(path: &std::path::Path) -> Result<(String, String), String> {
    let img = image::open(path).map_err(|e| format!("Foto nicht lesbar: {e}"))?;
    let img = if img.width() > 1400 || img.height() > 1400 {
        img.resize(1400, 1400, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let rgb = img.to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85)
        .encode_image(&rgb)
        .map_err(|e| format!("Foto konnte nicht umgewandelt werden: {e}"))?;
    let hash = recipe::sha256_hex(&out);
    Ok((base64::engine::general_purpose::STANDARD.encode(&out), hash))
}
