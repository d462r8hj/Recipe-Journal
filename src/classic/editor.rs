//! The form for creating and editing a recipe.

use eframe::egui::{self, Align, CornerRadius, FontId, Layout, Margin, RichText, Sense, Vec2};

use super::app::{Action, App, Draft};
use rezeptbuch_core::recipe::Recipe;
use super::widgets::*;

impl App {
    pub(crate) fn editor(&mut self, ui: &mut egui::Ui) {
        let App { draft, photos, lib, actions, .. } = self;
        let Some(d) = draft.as_mut() else { return };
        let all_cats: Vec<String> =
            lib.as_ref().map(|l| l.categories().into_iter().map(|c| c.0).collect()).unwrap_or_default();
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            actions.push(Action::SaveDraft);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            actions.push(Action::CancelDraft);
        }
        egui::Frame::new().inner_margin(Margin { left: 28, right: 28, top: 16, bottom: 10 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                let title = if d.is_new { "Neues Rezept" } else { "Rezept bearbeiten" };
                ui.label(RichText::new(title).size(22.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if accent_button(ui, "Speichern").clicked() {
                        actions.push(Action::SaveDraft);
                    }
                    if ui.button("Abbrechen").clicked() {
                        actions.push(Action::CancelDraft);
                    }
                });
            });
        });
        let Draft { recipe: r, new_category, .. } = d;
        egui::ScrollArea::vertical().id_salt("edit_scroll").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(Margin { left: 28, right: 28, top: 4, bottom: 28 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let full = ui.available_width();
                field_label(ui, "Name");
                ui.add(
                    egui::TextEdit::singleline(&mut r.name)
                        .hint_text("Name des Rezepts")
                        .font(FontId::proportional(18.0))
                        .desired_width(full)
                        .margin(Margin::symmetric(8, 6)),
                );
                ui.add_space(8.0);

                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        field_label(ui, "Foto");
                        let tex = photo_texture(photos, ui.ctx(), r);
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(180.0, 135.0), Sense::hover());
                        paint_photo(ui, rect, tex.as_ref(), r, 10, 44.0);
                        ui.horizontal(|ui| {
                            if ui.small_button("Foto wählen …").clicked() {
                                actions.push(Action::PickPhoto);
                            }
                            if r.photo_data.is_some() && ui.small_button("Entfernen").clicked() {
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
                            field_label(ui, "Bewertung");
                            if let Some(n) = stars(ui, r.rating, 18.0) {
                                r.rating = if n == r.rating { 0 } else { n };
                            }
                            ui.add_space(16.0);
                            ui.checkbox(&mut r.on_favorites, "Favorit");
                        });
                        ui.add_space(4.0);
                        let w = ((ui.available_width() - 16.0) / 2.0).max(150.0);
                        egui::Grid::new("meta").num_columns(4).spacing([8.0, 6.0]).show(ui, |ui| {
                            let cell = |ui: &mut egui::Ui, label: &str, val: &mut String, hint: &str| {
                                ui.label(RichText::new(label).color(MUTED));
                                ui.add(egui::TextEdit::singleline(val).hint_text(hint).desired_width(w - 110.0));
                            };
                            cell(ui, "Portionen", &mut r.servings, "z. B. 4");
                            cell(ui, "Schwierigkeit", &mut r.difficulty, "z. B. Einfach");
                            ui.end_row();
                            cell(ui, "Vorbereitung", &mut r.prep_time, "z. B. 15 Min.");
                            cell(ui, "Kochzeit", &mut r.cook_time, "z. B. 30 Min.");
                            ui.end_row();
                            cell(ui, "Gesamtzeit", &mut r.total_time, "z. B. 45 Min.");
                            cell(ui, "Quelle", &mut r.source, "Buch, Website …");
                            ui.end_row();
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Link").color(MUTED));
                            ui.add(
                                egui::TextEdit::singleline(&mut r.source_url)
                                    .hint_text("https://…")
                                    .desired_width(ui.available_width()),
                            );
                        });
                    });
                });
                ui.add_space(10.0);

                field_label(ui, "Kategorien");
                ui.horizontal_wrapped(|ui| {
                    let mut cats = all_cats.clone();
                    for c in &r.categories {
                        if !cats.contains(c) {
                            cats.push(c.clone());
                        }
                    }
                    for c in cats {
                        let on = r.categories.contains(&c);
                        let text = RichText::new(if on { format!("✔ {c}") } else { c.clone() })
                            .size(13.0)
                            .color(if on { ACCENT } else { TEXT });
                        let btn = egui::Button::new(text)
                            .fill(if on { ACCENT_SOFT } else { CHIP })
                            .corner_radius(CornerRadius::same(12));
                        if ui.add(btn).clicked() {
                            if on {
                                r.categories.retain(|x| x != &c);
                            } else {
                                r.categories.push(c);
                            }
                        }
                    }
                    let resp =
                        ui.add(egui::TextEdit::singleline(new_category).hint_text("Neue Kategorie").desired_width(140.0));
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if (ui.small_button("+").clicked() || enter) && !new_category.trim().is_empty() {
                        let c = new_category.trim().to_string();
                        if !r.categories.contains(&c) {
                            r.categories.push(c);
                        }
                        new_category.clear();
                    }
                });
                ui.add_space(10.0);

                let wide = full > 600.0;
                let ing = |ui: &mut egui::Ui, r: &mut Recipe, w: f32| {
                    field_label(ui, "Zutaten");
                    ui.add(
                        egui::TextEdit::multiline(&mut r.ingredients)
                            .hint_text("Eine Zutat pro Zeile, z. B.\n200 g Mehl\n2 Eier")
                            .desired_rows(12)
                            .desired_width(w),
                    );
                };
                let dir = |ui: &mut egui::Ui, r: &mut Recipe, w: f32| {
                    field_label(ui, "Zubereitung");
                    ui.add(
                        egui::TextEdit::multiline(&mut r.directions)
                            .hint_text("Ein Schritt pro Zeile")
                            .desired_rows(12)
                            .desired_width(w),
                    );
                };
                if wide {
                    ui.horizontal_top(|ui| {
                        let lw = (full * 0.38).floor();
                        ui.vertical(|ui| ing(ui, r, lw));
                        ui.add_space(12.0);
                        ui.vertical(|ui| dir(ui, r, full - lw - 24.0));
                    });
                } else {
                    ing(ui, r, full);
                    dir(ui, r, full);
                }
                ui.add_space(8.0);
                field_label(ui, "Notizen");
                ui.add(egui::TextEdit::multiline(&mut r.notes).desired_rows(3).desired_width(full));
                ui.add_space(8.0);
                field_label(ui, "Nährwerte");
                ui.add(egui::TextEdit::multiline(&mut r.nutritional_info).desired_rows(2).desired_width(full));
            });
        });
    }
}
