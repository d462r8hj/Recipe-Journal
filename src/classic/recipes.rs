//! The recipe list (list, compact or grid) and the context menu for a recipe.

use eframe::egui::{self, Align, CornerRadius, FontId, Layout, RichText, Role, Sense, Stroke, Vec2, WidgetInfo};

use super::core::{Summary, EXPORT_FORMATS};
use super::i18n::{t, tf};
use super::model::{Dialog, Filter, Model, Sort, ViewMode};
use super::theme::pal;
use super::widgets::*;

impl Model {
    fn list_header(&mut self, ui: &mut egui::Ui, count: usize) {
        let p = pal(ui);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.add(egui::Label::new(RichText::new(self.filter.title()).size(17.0).strong()).truncate());
        });
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(RichText::new(tf("%lld Rezepte", &[&count])).size(12.0).color(p.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                ui.menu_button("⇅", |ui| {
                    ui.label(RichText::new(t("Sortieren nach")).strong());
                    for s in Sort::ALL {
                        ui.radio_value(&mut self.prefs.sort, s, s.label());
                    }
                })
                .response
                .on_hover_text(t("Sortieren"));
                for (mode, icon, tip) in [(ViewMode::Grid, "⊞", "Raster"), (ViewMode::Compact, "☰", "Kompakt"), (ViewMode::List, "▤", "Liste")] {
                    let on = self.prefs.view_mode == mode;
                    let r = ui.selectable_label(on, icon).on_hover_text(t(tip));
                    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, t(tip)));
                    if r.clicked() {
                        self.prefs.view_mode = mode;
                        self.grid_open = false;
                    }
                }
                if self.filter == Filter::Trash && !self.trash.is_empty() && ui.button(t("Leeren")).on_hover_text(t("Papierkorb leeren")).clicked() {
                    self.dialog = Some(Dialog::PurgeAll);
                }
            });
        });
        ui.add_space(6.0);
        rule(ui);
    }

    fn empty_list(&mut self, ui: &mut egui::Ui) {
        if self.filter == Filter::Trash {
            empty_state(ui, "🗑", &t("Papierkorb ist leer"), &t("Gelöschte Rezepte landen hier und können wiederhergestellt werden."));
        } else if !self.search.trim().is_empty() {
            empty_state(ui, "🔍", &t("Keine Treffer"), &tf("Kein Rezept passt zu „%@“.", &[&self.search]));
        } else {
            empty_state(ui, "📖", &t("Keine Rezepte"), &t("Füge Rezepte hinzu: neues Rezept, Import von Dateien, eine Webseite oder kopierter Text."));
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                if accent_button(ui, &format!("+  {}", t("Neues Rezept"))).clicked() {
                    self.new_recipe();
                }
                if ui.button(format!("🌐  {}", t("Webseite importieren …"))).clicked() {
                    self.dialog = Some(Dialog::WebImport { url: String::new(), error: None });
                }
            });
        }
    }

    /// Middle column: the recipes in the current filter.
    pub fn recipe_list(&mut self, ui: &mut egui::Ui) {
        let visible = self.visible();
        self.list_header(ui, visible.len());
        if visible.is_empty() {
            self.empty_list(ui);
            return;
        }
        let compact = self.prefs.view_mode == ViewMode::Compact;
        let row_h = if compact { 32.0 } else { 70.0 };
        let selected = self.selected.clone();
        let ctx = ui.ctx().clone();
        let mut area = egui::ScrollArea::vertical().id_salt("list_scroll").auto_shrink([false, false]);
        // keyboard selection (↑/↓): keep the selected row in view
        if std::mem::take(&mut self.scroll_to_selection) {
            if let Some(i) = selected.as_ref().and_then(|u| visible.iter().position(|s| &s.uid == u)) {
                let view_h = ui.available_height();
                let state = egui::scroll_area::State::load(ui.ctx(), ui.make_persistent_id(egui::IdSalt::new("list_scroll")));
                let cur = state.map(|s| s.clamped_offset().y).unwrap_or(0.0);
                let top = i as f32 * row_h;
                if top < cur {
                    area = area.vertical_scroll_offset(top);
                } else if top + row_h > cur + view_h {
                    area = area.vertical_scroll_offset(top + row_h - view_h);
                }
            }
        }
        area.show_rows(ui, row_h, visible.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for s in &visible[range] {
                let is_sel = selected.as_deref() == Some(s.uid.as_str());
                let resp = self.recipe_row(ui, &ctx, s, is_sel, compact, row_h);
                if resp.clicked() {
                    self.select(&s.uid);
                }
                if resp.double_clicked() && !self.in_trash(&s.uid) {
                    self.start_cooking(&s.uid);
                }
                resp.context_menu(|ui| self.recipe_menu(ui, &s.uid));
            }
        });
    }

    fn recipe_row(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, s: &Summary, is_sel: bool, compact: bool, h: f32) -> egui::Response {
        let p = pal(ui);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let bg = rect.shrink2(Vec2::new(6.0, 2.0));
        if is_sel {
            ui.painter().rect_filled(bg, CornerRadius::same(9), p.accent_soft);
        } else if resp.hovered() {
            ui.painter().rect_filled(bg, CornerRadius::same(9), p.card);
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(bg, CornerRadius::same(9), Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
        }
        let mut a11y = s.name.clone();
        if s.rating > 0 {
            a11y.push_str(&format!(", {} ★", s.rating));
        }
        if s.on_favorites {
            a11y.push_str(&format!(", {}", t("Favorit")));
        }
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, is_sel, &a11y));
        let small = |c| egui::TextFormat::simple(FontId::proportional(12.0), c);
        if compact {
            let mut job = egui::text::LayoutJob::default();
            job.append(&s.name, 0.0, egui::TextFormat::simple(FontId::proportional(14.0), p.text));
            if s.on_favorites {
                job.append("  ♥", 0.0, small(p.accent));
            }
            job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 100.0);
            let g = ui.painter().layout_job(job);
            ui.painter().galley(egui::pos2(rect.left() + 16.0, rect.center().y - g.size().y / 2.0), g, p.text);
            if s.rating > 0 {
                ui.painter().text(
                    rect.right_center() - Vec2::new(14.0, 0.0),
                    egui::Align2::RIGHT_CENTER,
                    "★".repeat(s.rating as usize),
                    FontId::proportional(11.0),
                    p.gold,
                );
            }
            return resp;
        }
        let thumb = egui::Rect::from_min_size(rect.min + Vec2::new(14.0, 9.0), Vec2::splat(52.0));
        let tex = self.photos.get(ctx, &s.uid, &s.photo_key, s.has_photo);
        paint_photo(ui, thumb, tex.as_ref(), &s.name, 8, 21.0);
        let tx = thumb.right() + 12.0;
        let w = (rect.right() - tx - 12.0).max(20.0);
        let mut job = egui::text::LayoutJob::simple_singleline(s.name.clone(), FontId::proportional(14.5), p.text);
        job.wrap = egui::text::TextWrapping::truncate_at_width(w);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(tx, rect.top() + 11.0), g, p.text);

        let mut job = egui::text::LayoutJob::default();
        if s.rating > 0 {
            job.append(&"★".repeat(s.rating as usize), 0.0, small(p.gold));
            job.append("  ", 0.0, small(p.muted));
        }
        if s.on_favorites {
            job.append("♥  ", 0.0, small(p.accent));
        }
        job.append(&s.categories.join(", "), 0.0, small(p.muted));
        job.wrap = egui::text::TextWrapping::truncate_at_width(w);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(tx, rect.top() + 32.0), g, p.muted);

        let mut meta = Vec::new();
        if !s.total_time.is_empty() {
            meta.push(format!("⏱ {}", s.total_time));
        }
        if !s.servings.is_empty() {
            meta.push(tf("%@ Portionen", &[&s.servings]));
        }
        if !meta.is_empty() {
            let mut job = egui::text::LayoutJob::simple_singleline(meta.join("   "), FontId::proportional(11.0), p.faint);
            job.wrap = egui::text::TextWrapping::truncate_at_width(w);
            let g = ui.painter().layout_job(job);
            ui.painter().galley(egui::pos2(tx, rect.top() + 50.0), g, p.faint);
        }
        resp
    }

    /// Grid view: big photo cards over the whole detail area.
    pub fn recipe_grid(&mut self, ui: &mut egui::Ui) {
        let visible = self.visible();
        self.list_header(ui, visible.len());
        if visible.is_empty() {
            self.empty_list(ui);
            return;
        }
        let p = pal(ui);
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().id_salt("grid_scroll").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::same(18)).show(ui, |ui| {
                let avail = ui.available_width();
                let cols = ((avail + 18.0) / (190.0 + 18.0)).floor().max(1.0) as usize;
                let w = (avail - 18.0 * (cols as f32 - 1.0)) / cols as f32;
                for row in visible.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;
                        for s in row {
                            let h = w * 0.75 + 46.0;
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
                            let sel = self.selected.as_deref() == Some(s.uid.as_str());
                            let img = egui::Rect::from_min_size(rect.min, Vec2::new(w, w * 0.75));
                            let tex = self.photos.get(&ctx, &s.uid, &s.photo_key, s.has_photo);
                            paint_photo(ui, img, tex.as_ref(), &s.name, 12, 40.0);
                            if sel || resp.has_focus() {
                                ui.painter().rect_stroke(img, CornerRadius::same(12), Stroke::new(3.0, p.accent), egui::StrokeKind::Inside);
                            }
                            if s.on_favorites {
                                ui.painter().circle_filled(img.right_top() + Vec2::new(-18.0, 18.0), 13.0, egui::Color32::from_black_alpha(90));
                                ui.painter().text(img.right_top() + Vec2::new(-18.0, 18.0), egui::Align2::CENTER_CENTER, "♥", FontId::proportional(14.0), egui::Color32::WHITE);
                            }
                            let mut job = egui::text::LayoutJob::simple(s.name.clone(), FontId::proportional(14.0), p.text, w);
                            job.wrap.max_rows = 2;
                            let g = ui.painter().layout_job(job);
                            ui.painter().galley(egui::pos2(rect.left(), img.bottom() + 6.0), g, p.text);
                            if s.rating > 0 {
                                ui.painter().text(
                                    egui::pos2(rect.left(), rect.bottom() - 2.0),
                                    egui::Align2::LEFT_BOTTOM,
                                    "★".repeat(s.rating as usize),
                                    FontId::proportional(11.0),
                                    p.gold,
                                );
                            }
                            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &s.name));
                            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                            if resp.clicked() {
                                self.select(&s.uid);
                                self.grid_open = true;
                            }
                            resp.context_menu(|ui| self.recipe_menu(ui, &s.uid));
                        }
                    });
                    ui.add_space(18.0);
                }
            });
        });
    }

    /// Context menu for a recipe in any list.
    pub fn recipe_menu(&mut self, ui: &mut egui::Ui, uid: &str) {
        if self.in_trash(uid) {
            if ui.button(t("Wiederherstellen")).clicked() {
                self.restore(uid);
            }
            if ui.button(t("Endgültig löschen")).clicked() {
                self.purge(Some(uid));
            }
            return;
        }
        let Some(s) = self.summary(uid).cloned() else { return };
        if ui.button(format!("🍳  {}", t("Kochen"))).clicked() {
            self.start_cooking(uid);
        }
        if ui.button(format!("✏  {}", t("Bearbeiten"))).clicked() {
            self.edit(uid);
        }
        if icon_button(ui, Icon::Cart, &t("Zur Einkaufsliste"), true).clicked() {
            self.add_to_groceries(&[uid.to_string()], 1.0);
        }
        let pinned = self.settings.pinned.iter().any(|p| p == uid);
        if ui.button(format!("📌  {}", t(if pinned { "Lösen" } else { "Anheften" }))).clicked() {
            self.toggle_pin(uid);
        }
        if ui.button(format!("♥  {}", t(if s.on_favorites { "Aus Favoriten entfernen" } else { "Zu Favoriten" }))).clicked() {
            self.toggle_favorite(uid);
        }
        ui.menu_button(t("Exportieren als"), |ui| {
            for (id, title, _) in EXPORT_FORMATS {
                if ui.button(format!("{} …", t(title))).clicked() {
                    self.export(vec![uid.to_string()], &s.name, id);
                }
            }
        });
        ui.separator();
        if ui.button(format!("🗑  {}", t("In den Papierkorb"))).clicked() {
            self.move_to_trash(uid);
        }
    }
}
