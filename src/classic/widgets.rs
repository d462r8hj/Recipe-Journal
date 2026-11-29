//! Small drawing helpers shared by the screens.

use base64::Engine;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Margin, Response, RichText, Role, Sense, Stroke, TextureHandle, Vec2, WidgetInfo};

use super::i18n::t;
use super::theme::{pal, TILE_COLORS};

/// App mark: a rounded square with a simple pot.
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_logo(ui.painter(), rect, pal(ui).accent);
}

pub fn paint_logo(p: &egui::Painter, rect: egui::Rect, accent: Color32) {
    let size = rect.width();
    p.rect_filled(rect, CornerRadius::same((size * 0.26) as u8), accent);
    let cream = Color32::from_rgb(255, 241, 230);
    let w = size * 0.56;
    let body = egui::Rect::from_center_size(rect.center() + Vec2::new(0.0, size * 0.08), Vec2::new(w, size * 0.34));
    let br = (size * 0.12) as u8;
    p.rect_filled(body, CornerRadius { nw: 2, ne: 2, sw: br, se: br }, cream);
    let lid = egui::Rect::from_center_size(body.center_top() - Vec2::new(0.0, size * 0.06), Vec2::new(w * 1.12, size * 0.07));
    p.rect_filled(lid, CornerRadius::same((size * 0.035) as u8), cream);
    p.circle_filled(lid.center_top() - Vec2::new(0.0, size * 0.04), size * 0.05, cream);
}

pub fn big_button(ui: &mut egui::Ui, text: &str, accent: bool) -> Response {
    let p = pal(ui);
    let t = RichText::new(text).size(16.0).color(if accent { p.on_accent } else { p.text });
    let mut b = egui::Button::new(t).min_size(Vec2::new(300.0, 42.0)).corner_radius(CornerRadius::same(10));
    if accent {
        b = b.fill(p.accent);
    }
    ui.add(b)
}

pub fn accent_button(ui: &mut egui::Ui, text: &str) -> Response {
    let p = pal(ui);
    ui.add(egui::Button::new(RichText::new(text).color(p.on_accent).strong()).fill(p.accent))
}

pub fn danger_button(ui: &mut egui::Ui, text: &str) -> Response {
    let p = pal(ui);
    ui.add(egui::Button::new(RichText::new(text).color(Color32::WHITE).strong()).fill(p.danger))
}

pub fn section_label(ui: &mut egui::Ui, text: &str) {
    let p = pal(ui);
    ui.add_space(4.0);
    ui.label(RichText::new(format!("  {}", text.to_uppercase())).size(10.5).strong().color(p.muted));
    ui.add_space(1.0);
}

pub fn page_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(26.0).strong());
}

pub fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(19.0).strong());
    ui.add_space(4.0);
}

pub fn muted(ui: &mut egui::Ui, text: impl Into<String>) -> Response {
    let c = pal(ui).muted;
    ui.add(egui::Label::new(RichText::new(text.into()).color(c)).wrap())
}

pub fn small_muted(ui: &mut egui::Ui, text: impl Into<String>) -> Response {
    let c = pal(ui).muted;
    ui.add(egui::Label::new(RichText::new(text.into()).size(12.0).color(c)).wrap())
}

fn focus_ring(ui: &egui::Ui, resp: &Response, rect: egui::Rect) {
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(2.0, pal(ui).accent), egui::StrokeKind::Inside);
    }
}

/// A row in the sidebar or a list column: icon, label, count. Returns the response.
pub fn nav_item(ui: &mut egui::Ui, icon: &str, label: &str, count: Option<usize>, selected: bool) -> Response {
    let p = pal(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(7), p.accent);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(7), p.hover);
    }
    focus_ring(ui, &resp, rect);
    let fg = if selected { p.on_accent } else { p.text };
    let icon_col = if selected { p.on_accent } else { p.accent };
    let icon_at = rect.left_center() + Vec2::new(11.0, 0.0);
    match Icon::named(icon) {
        Some(ic) => ic.paint(painter, egui::Rect::from_center_size(icon_at, Vec2::splat(15.0)), icon_col),
        None => {
            painter.text(icon_at, Align2::CENTER_CENTER, icon, FontId::proportional(13.0), icon_col);
        }
    }
    let mut job = egui::text::LayoutJob::simple_singleline(label.to_string(), FontId::proportional(14.0), fg);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 64.0);
    let g = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(rect.left() + 26.0, rect.center().y - g.size().y / 2.0), g, fg);
    if let Some(n) = count {
        ui.painter().text(
            rect.right_center() - Vec2::new(10.0, 0.0),
            Align2::RIGHT_CENTER,
            n.to_string(),
            FontId::proportional(12.5),
            if selected { Color32::from_rgb(255, 225, 215) } else { p.muted },
        );
    }
    let label_s = match count {
        Some(n) => format!("{label}, {n}"),
        None => label.to_string(),
    };
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, &label_s));
    ui.add_space(1.0);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn chip(ui: &mut egui::Ui, text: &str) {
    let p = pal(ui);
    egui::Frame::new()
        .fill(p.accent_soft)
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.5).color(p.accent));
        });
}

/// Five stars; returns the star clicked (1-5). Keyboard: focus a star and press Enter.
pub fn stars(ui: &mut egui::Ui, rating: i64, size: f32, interactive: bool) -> Option<i64> {
    let p = pal(ui);
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        for i in 1..=5 {
            let on = i <= rating;
            let text = RichText::new("★").size(size).color(if on { p.gold } else { p.star_off });
            if interactive {
                let r = ui
                    .add(egui::Button::new(text).frame(false).min_size(Vec2::splat(size + 2.0)))
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, i == rating, format!("{i} ★")));
                if r.clicked() {
                    clicked = Some(i);
                }
            } else {
                ui.label(text);
            }
        }
    });
    clicked
}

/// One ingredient: quantity in the accent colour, tick to cross off.
pub fn ingredient_row(ui: &mut egui::Ui, qty: &str, rest: &str, done: bool, size: f32) -> Response {
    let p = pal(ui);
    let mut job = egui::text::LayoutJob::default();
    let col = if done { p.faint } else { p.text };
    let mut fmt_q = egui::TextFormat::simple(FontId::proportional(size), if done { col } else { p.accent });
    let mut fmt_r = egui::TextFormat::simple(FontId::proportional(size), col);
    if done {
        fmt_q.strikethrough = Stroke::new(1.0, col);
        fmt_r.strikethrough = Stroke::new(1.0, col);
    }
    let bullet = egui::TextFormat::simple(FontId::proportional(size), if done { p.accent } else { p.faint });
    job.append(if done { "✔  " } else { "○  " }, 0.0, bullet);
    if !qty.is_empty() {
        job.append(qty, 0.0, fmt_q);
        job.append(" ", 0.0, fmt_r.clone());
    }
    job.append(rest, 0.0, fmt_r);
    job.wrap.max_width = ui.available_width();
    let label = format!("{qty} {rest}");
    let r = ui.add(egui::Label::new(job).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, done, &label));
    ui.add_space(3.0);
    r
}

pub fn format_date(s: &str) -> String {
    let fmt = if super::i18n::lang() == super::i18n::Lang::En { "%b %-d, %Y" } else { "%d.%m.%Y" };
    chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
        .map(|d| d.format(fmt).to_string())
        .or_else(|_| chrono::NaiveDate::parse_from_str(s.get(..10).unwrap_or(s), "%Y-%m-%d").map(|d| d.format(fmt).to_string()))
        .unwrap_or_else(|_| s.to_string())
}

pub fn tile_color(name: &str) -> Color32 {
    let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    TILE_COLORS[(h as usize) % TILE_COLORS.len()]
}

/// Draw the recipe photo cropped to fill `rect`, or a coloured tile with the initial.
pub fn paint_photo(ui: &egui::Ui, rect: egui::Rect, tex: Option<&TextureHandle>, name: &str, radius: u8, letter: f32) {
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
        let base = tile_color(name);
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(radius), base);
        let hl = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.center().y));
        p.rect_filled(hl, CornerRadius { nw: radius, ne: radius, sw: 0, se: 0 }, Color32::from_white_alpha(26));
        let initial: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_else(|| "?".into());
        p.text(rect.center(), Align2::CENTER_CENTER, initial, FontId::proportional(letter), Color32::from_white_alpha(235));
    }
}

/// Shrink a picture to max 1400 px and return (base64 JPEG, sha256) as the recipe formats expect.
pub fn encode_photo_bytes(bytes: &[u8]) -> Result<(String, String), String> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("{}: {e}", t("Foto nicht lesbar")))?;
    let img = if img.width() > 1400 || img.height() > 1400 { img.resize(1400, 1400, image::imageops::FilterType::Triangle) } else { img };
    let rgb = img.to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85)
        .encode_image(&rgb)
        .map_err(|e| e.to_string())?;
    let hash = rezeptbuch_core::recipe::sha256_hex(&out);
    Ok((base64::engine::general_purpose::STANDARD.encode(&out), hash))
}

pub fn encode_photo(path: &std::path::Path) -> Result<(String, String), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    encode_photo_bytes(&bytes)
}

/// Centered empty state with a title, a message and optional buttons.
pub fn empty_state(ui: &mut egui::Ui, icon: &str, title: &str, message: &str) {
    let p = pal(ui);
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.22).max(24.0));
        match Icon::named(icon) {
            Some(ic) => {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ic.paint(ui.painter(), rect, p.accent);
            }
            None => {
                ui.label(RichText::new(icon).size(40.0).color(p.accent));
            }
        }
        ui.add_space(6.0);
        ui.label(RichText::new(title).size(20.0).strong());
        ui.add_space(2.0);
        ui.set_max_width(ui.available_width().min(440.0));
        ui.add(egui::Label::new(RichText::new(message).color(p.muted)).wrap());
    });
}

/// A thin horizontal rule across the current width.
pub fn rule(ui: &mut egui::Ui) {
    let y = ui.cursor().top();
    let c = pal(ui).line;
    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, c));
    ui.add_space(1.0);
}

/// A card frame.
pub fn card<R>(ui: &mut egui::Ui, highlight: bool, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = pal(ui);
    egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(if highlight { 1.5 } else { 1.0 }, if highlight { p.accent } else { p.line }))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| ui.vertical(add).inner)
        .inner
}

/// Text entry with a hint that reports Enter.
pub fn entry(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32) -> (Response, bool) {
    let r = ui.add(egui::TextEdit::singleline(text).hint_text(hint).desired_width(width).margin(Margin::symmetric(8, 5)));
    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    (r, enter)
}

/// Icons drawn as lines (no emoji font has them in black and white): pass `"cart"` or
/// `"shelf"` wherever an icon text is expected, or use [`icon_button`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Cart,
    Shelf,
}

impl Icon {
    pub fn named(name: &str) -> Option<Icon> {
        match name {
            "cart" => Some(Icon::Cart),
            "shelf" => Some(Icon::Shelf),
            _ => None,
        }
    }

    /// Draw the icon inside `rect` (square) in one colour.
    pub fn paint(self, p: &egui::Painter, rect: egui::Rect, color: Color32) {
        let s = rect.width().min(rect.height());
        let o = rect.center() - Vec2::splat(s / 2.0);
        let at = |x: f32, y: f32| o + Vec2::new(x * s, y * s);
        let stroke = Stroke::new((s * 0.09).max(1.2), color);
        match self {
            Icon::Cart => {
                // handle, frame and basket
                p.add(egui::Shape::line(vec![at(0.04, 0.16), at(0.2, 0.16), at(0.34, 0.66), at(0.84, 0.66)], stroke));
                p.add(egui::Shape::closed_line(vec![at(0.24, 0.3), at(0.94, 0.3), at(0.85, 0.54), at(0.3, 0.54)], stroke));
                p.circle_filled(at(0.4, 0.84), s * 0.08, color);
                p.circle_filled(at(0.78, 0.84), s * 0.08, color);
            }
            Icon::Shelf => {
                // two sides, three boards, jars and boxes on the boards
                p.line_segment([at(0.1, 0.06), at(0.1, 0.96)], stroke);
                p.line_segment([at(0.9, 0.06), at(0.9, 0.96)], stroke);
                for y in [0.1, 0.52, 0.92] {
                    p.line_segment([at(0.06, y), at(0.94, y)], stroke);
                }
                let fill = |x0: f32, y0: f32, x1: f32, y1: f32| {
                    p.rect_filled(egui::Rect::from_min_max(at(x0, y0), at(x1, y1)), CornerRadius::same((s * 0.04) as u8), color);
                };
                fill(0.2, 0.26, 0.36, 0.47);
                fill(0.44, 0.33, 0.62, 0.47);
                fill(0.68, 0.22, 0.8, 0.47);
                fill(0.2, 0.7, 0.44, 0.87);
                fill(0.54, 0.62, 0.72, 0.87);
            }
        }
    }
}

/// A button with a drawn icon in front of the text (text may be empty for an icon-only button).
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, text: &str, enabled: bool) -> Response {
    let size = ui.text_style_height(&egui::TextStyle::Button);
    let label = if text.is_empty() { "    ".to_string() } else { format!("      {text}") };
    let resp = ui.add_enabled(enabled, egui::Button::new(label));
    let visuals = ui.style().interact(&resp);
    let color = if enabled { visuals.text_color() } else { ui.visuals().weak_text_color() };
    let pad = ui.spacing().button_padding.x;
    let r = egui::Rect::from_min_size(egui::pos2(resp.rect.left() + pad, resp.rect.center().y - size / 2.0), Vec2::splat(size));
    icon.paint(ui.painter(), r, color);
    if text.is_empty() {
        let name = match icon {
            Icon::Cart => t("Einkaufsliste"),
            Icon::Shelf => t("Vorratskammer"),
        };
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &name));
    }
    resp
}
