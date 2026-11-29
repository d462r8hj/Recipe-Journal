//! The form for creating and editing a recipe.

use eframe::egui::{self, Align, CornerRadius, FontId, Layout, Margin, RichText, Sense, Vec2};

use super::core::Recipe;
use super::i18n::t;
use super::model::{Draft, Model};
use super::theme::pal;
use super::widgets::*;

impl Model {
    pub fn editor(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        let all_cats: Vec<String> = self.categories.iter().map(|c| c.name.clone()).collect();
        let (save, cancel) = ui.input_mut(|i| {
            (
                i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::S)),
                self.dialog.is_none() && i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        });
        let mut pick_photo = false;
        let mut do_save = save;
        let mut do_cancel = cancel;
        let Some(d) = self.editing.as_mut() else { return };
        egui::Frame::new().inner_margin(Margin { left: 24, right: 24, top: 12, bottom: 8 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t(if d.is_new { "Neues Rezept" } else { "Rezept bearbeiten" })).size(22.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let ok = !d.recipe.name.trim().is_empty();
                    if ui.add_enabled(ok, egui::Button::new(RichText::new(t("Sichern")).color(p.on_accent).strong()).fill(p.accent)).on_hover_text("Ctrl+S").clicked() {
                        do_save = true;
                    }
                    if ui.button(t("Abbrechen")).on_hover_text("Esc").clicked() {
                        do_cancel = true;
                    }
                });
            });
        });
        rule(ui);
        let Draft { recipe: r, new_category, .. } = d;
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().id_salt("edit_scroll").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(Margin { left: 24, right: 24, top: 12, bottom: 28 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let full = ui.available_width();
                let name = ui.add(
                    egui::TextEdit::singleline(&mut r.name)
                        .hint_text(t("Name des Rezepts"))
                        .font(FontId::proportional(20.0))
                        .desired_width(full)
                        .margin(Margin::symmetric(10, 7)),
                );
                if r.name.is_empty() && ui.memory(|m| m.focused().is_none()) {
                    name.request_focus();
                }
                ui.add_space(10.0);
                let stacked = full < 640.0;
                let layout = if stacked { Layout::top_down(Align::Min) } else { Layout::left_to_right(Align::Min) };
                ui.with_layout(layout, |ui| {
                    ui.vertical(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(200.0, 150.0), Sense::hover());
                        let tex = photo_preview(&ctx, r);
                        paint_photo(ui, rect, tex.as_ref(), if r.name.is_empty() { "?" } else { &r.name }, 12, 44.0);
                        ui.horizontal(|ui| {
                            if ui.small_button(format!("🖼 {}", t("Foto"))).on_hover_text(t("Aus Dateien …")).clicked() {
                                pick_photo = true;
                            }
                            if r.photo_data.is_some() && ui.small_button(t("Entfernen")).clicked() {
                                r.photo_data = None;
                                r.photo.clear();
                                r.photo_hash.clear();
                            }
                        });
                    });
                    ui.add_space(18.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t("Bewertung")).color(p.muted));
                            if let Some(n) = stars(ui, r.rating, 18.0, true) {
                                r.rating = if n == r.rating { 0 } else { n };
                            }
                            ui.add_space(16.0);
                            ui.checkbox(&mut r.on_favorites, t("Favorit"));
                        });
                        ui.add_space(4.0);
                        let two = ui.available_width() > 560.0;
                        let w = if two { ((ui.available_width() - 30.0) / 2.0 - 110.0).max(90.0) } else { (ui.available_width() - 120.0).max(90.0) };
                        egui::Grid::new("meta").num_columns(if two { 4 } else { 2 }).spacing([8.0, 6.0]).show(ui, |ui| {
                            let fields: [(&str, &mut String, &str); 6] = [
                                ("Portionen", &mut r.servings, "z. B. 4"),
                                ("Schwierigkeit", &mut r.difficulty, "z. B. Einfach"),
                                ("Vorbereitung", &mut r.prep_time, "z. B. 15 Min."),
                                ("Kochzeit", &mut r.cook_time, "z. B. 30 Min."),
                                ("Gesamtzeit", &mut r.total_time, "z. B. 45 Min."),
                                ("Quelle", &mut r.source, "Buch, Website …"),
                            ];
                            for (i, (label, val, hint)) in fields.into_iter().enumerate() {
                                ui.label(RichText::new(t(label)).color(p.muted));
                                ui.add(egui::TextEdit::singleline(val).hint_text(t(hint)).desired_width(w));
                                if !two || i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t("Link")).color(p.muted));
                            ui.add(egui::TextEdit::singleline(&mut r.source_url).hint_text("https://…").desired_width(ui.available_width()));
                        });
                    });
                });
                ui.add_space(10.0);
                ui.label(RichText::new(t("Kategorien")).strong());
                ui.horizontal_wrapped(|ui| {
                    let mut cats = all_cats.clone();
                    for c in &r.categories {
                        if !cats.contains(c) {
                            cats.push(c.clone());
                        }
                    }
                    cats.sort_by_key(|c| c.to_lowercase());
                    for c in cats {
                        let on = r.categories.contains(&c);
                        let text = RichText::new(if on { format!("✔ {c}") } else { format!("+ {c}") }).size(13.0).color(if on { p.accent } else { p.text });
                        let btn = egui::Button::new(text).fill(if on { p.accent_soft } else { p.chip }).corner_radius(CornerRadius::same(12));
                        let resp = ui.add(btn);
                        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, &c));
                        if resp.clicked() {
                            if on {
                                r.categories.retain(|x| x != &c);
                            } else {
                                r.categories.push(c);
                            }
                        }
                    }
                    let (resp, enter) = entry(ui, new_category, &t("Neue Kategorie"), 150.0);
                    if enter && !new_category.trim().is_empty() {
                        let c = new_category.trim().to_string();
                        if !r.categories.contains(&c) {
                            r.categories.push(c);
                        }
                        new_category.clear();
                        resp.request_focus();
                    }
                });
                ui.add_space(10.0);
                let boxes = |ui: &mut egui::Ui, r: &mut Recipe, w: f32| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t("Zutaten")).strong());
                        ui.add(egui::TextEdit::multiline(&mut r.ingredients).hint_text("200 g Mehl\n2 Eier").desired_rows(14).desired_width(w));
                        small_muted(ui, t("Eine Zutat pro Zeile · Überschriften mit Doppelpunkt, z. B. „Teig:“"));
                    });
                };
                let steps = |ui: &mut egui::Ui, r: &mut Recipe, w: f32| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t("Zubereitung")).strong());
                        ui.add(egui::TextEdit::multiline(&mut r.directions).desired_rows(14).desired_width(w));
                        small_muted(ui, t("Ein Schritt pro Zeile · Zeiten wie „20 Min.“ werden zu Timern"));
                    });
                };
                if full > 640.0 {
                    ui.horizontal_top(|ui| {
                        let lw = (full * 0.4).floor();
                        boxes(ui, r, lw);
                        ui.add_space(12.0);
                        steps(ui, r, full - lw - 28.0);
                    });
                } else {
                    boxes(ui, r, full);
                    steps(ui, r, full);
                }
                ui.add_space(8.0);
                ui.label(RichText::new(t("Notizen")).strong());
                ui.add(egui::TextEdit::multiline(&mut r.notes).desired_rows(3).desired_width(full));
                ui.add_space(8.0);
                ui.label(RichText::new(t("Nährwerte")).strong());
                ui.add(egui::TextEdit::multiline(&mut r.nutritional_info).desired_rows(2).desired_width(full));
            });
        });
        if pick_photo {
            if let Some(path) = rfd::FileDialog::new()
                .set_title(t("Foto wählen"))
                .add_filter(t("Bilder"), &["jpg", "jpeg", "png", "webp"])
                .pick_file()
            {
                match encode_photo(&path) {
                    Ok((data, hash)) => {
                        if let Some(d) = self.editing.as_mut() {
                            d.recipe.photo = format!("{}.jpg", super::core::new_id());
                            d.recipe.photo_hash = hash;
                            d.recipe.photo_data = Some(data);
                        }
                    }
                    Err(e) => self.say_text(e),
                }
            }
        }
        if do_cancel {
            self.editing = None;
        } else if do_save {
            self.save_draft();
        }
    }
}

/// The draft's photo as a texture (cached by its hash in egui's memory).
fn photo_preview(ctx: &egui::Context, r: &Recipe) -> Option<egui::TextureHandle> {
    let data = r.photo_data.as_ref()?;
    let id = egui::Id::unique(("draft_photo", &r.photo_hash, data.len()));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let img = super::jobs::decode_b64(data, 600)?;
    let tex = ctx.load_texture(format!("draft-{}", r.photo_hash), img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}
