//! The recipe page: photo and facts, scaled ingredients to tick off, numbered steps with
//! timer buttons, notes. Recipes in the trash show restore / delete instead.

use eframe::egui::{self, Align2, CornerRadius, FontId, Margin, RichText, Sense, Vec2};

use super::core::EXPORT_FORMATS;
use super::i18n::{t, tf};
use super::model::{factor_label, IngLine, Model, ViewMode};
use super::theme::pal;
use super::widgets::*;

pub const FACTORS: [f64; 6] = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0];

impl Model {
    pub fn recipe_detail(&mut self, ui: &mut egui::Ui) {
        let Some(uid) = self.selected.clone() else {
            if self.recipes.is_empty() {
                empty_state(ui, "📖", &t("Keine Rezepte"), &t("Füge Rezepte hinzu: neues Rezept, Import von Dateien, eine Webseite oder kopierter Text."));
            } else {
                empty_state(ui, "📖", &t("Rezept wählen"), &t("Wähle links ein Rezept aus"));
            }
            return;
        };
        if self.in_trash(&uid) {
            self.trash_detail(ui, &uid);
            return;
        }
        self.ensure_detail();
        if self.detail.is_none() {
            empty_state(ui, "❓", &t("Rezept nicht gefunden"), &t("Es wurde vielleicht auf einem anderen Gerät gelöscht."));
            return;
        }
        let ctx = ui.ctx().clone();
        self.detail_toolbar(ui, &uid);
        rule(ui);
        let p = pal(ui);
        let s = self.summary(&uid).cloned().unwrap_or_default();
        let tex = self.photos.get(&ctx, &s.uid, &s.photo_key, s.has_photo);
        let mut rate = None;
        let mut fav = false;
        let mut timer = None;
        egui::ScrollArea::vertical().id_salt(("detail", &uid)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(Margin { left: 28, right: 28, top: 18, bottom: 28 }).show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(1000.0));
                ui.set_width(ui.available_width().min(1000.0));
                let d = self.detail.as_ref().unwrap();
                let r = &d.recipe;
                // narrow window: photo above the title, so the name doesn't break mid-word
                let header_layout = if ui.available_width() < 560.0 {
                    egui::Layout::top_down(egui::Align::Min)
                } else {
                    egui::Layout::left_to_right(egui::Align::Min)
                };
                ui.with_layout(header_layout, |ui| {
                    let size = if tex.is_some() { Vec2::new(250.0, 188.0) } else { Vec2::new(140.0, 140.0) };
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    paint_photo(ui, rect, tex.as_ref(), &r.name, 14, 58.0);
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(RichText::new(&r.name).size(28.0).strong()).wrap().selectable(true));
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            if let Some(n) = stars(ui, r.rating, 19.0, true) {
                                rate = Some(if n == r.rating { 0 } else { n });
                            }
                            ui.add_space(10.0);
                            let heart = RichText::new(format!("{} {}", if r.on_favorites { "♥" } else { "♡" }, t("Favorit")))
                                .color(if r.on_favorites { p.accent } else { p.muted });
                            if ui.add(egui::Button::new(heart).frame(false)).clicked() {
                                fav = true;
                            }
                        });
                        if !r.categories.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for c in &r.categories {
                                    chip(ui, c);
                                }
                            });
                        }
                        let meta: Vec<(&str, String)> = [
                            ("Portionen", r.servings.clone()),
                            ("Vorbereitung", r.prep_time.clone()),
                            ("Kochzeit", r.cook_time.clone()),
                            ("Gesamt", r.total_time.clone()),
                            ("Schwierigkeit", r.difficulty.clone()),
                        ]
                        .into_iter()
                        .filter(|(_, v)| !v.trim().is_empty())
                        .collect();
                        if !meta.is_empty() {
                            ui.add_space(4.0);
                            egui::Frame::new().fill(p.card).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing.x = 18.0;
                                    for (k, v) in meta {
                                        let v = if k == "Portionen" && d.factor != 1.0 { format!("{} × {}", v.trim(), factor_label(d.factor)) } else { v.trim().to_string() };
                                        let mut job = egui::text::LayoutJob::default();
                                        job.append(&format!("{}\n", t(k)), 0.0, egui::TextFormat::simple(FontId::proportional(11.5), p.muted));
                                        job.append(&v, 0.0, egui::TextFormat::simple(FontId::proportional(13.5), p.text));
                                        ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));
                                    }
                                });
                            });
                        }
                        if !r.source.trim().is_empty() || !r.source_url.trim().is_empty() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(t("Quelle")).size(12.5).color(p.muted));
                                let text = if r.source.trim().is_empty() { r.source_url.trim() } else { r.source.trim() };
                                if r.source_url.trim().starts_with("http") {
                                    ui.hyperlink_to(RichText::new(text).size(13.0), r.source_url.trim());
                                } else {
                                    ui.label(RichText::new(text).size(13.0));
                                }
                            });
                        }
                    });
                });
                ui.add_space(16.0);
                rule(ui);
                ui.add_space(14.0);

                let checked = &mut self.checked;
                let ingredients = |ui: &mut egui::Ui, checked: &mut std::collections::HashSet<usize>| {
                    ui.horizontal(|ui| {
                        section_title(ui, &t("Zutaten"));
                        if d.factor != 1.0 {
                            chip(ui, &factor_label(d.factor));
                        }
                    });
                    if d.ingredients.is_empty() || r.ingredients.trim().is_empty() {
                        muted(ui, t("Keine Zutaten eingetragen"));
                    }
                    for (i, line) in d.ingredients.iter().enumerate() {
                        match line {
                            IngLine::Gap => ui.add_space(5.0),
                            IngLine::Heading(h) => {
                                ui.add_space(4.0);
                                ui.label(RichText::new(h).strong().color(p.accent));
                            }
                            IngLine::Item { qty, rest } => {
                                let done = checked.contains(&i);
                                if ingredient_row(ui, qty, rest, done, 15.0).clicked() {
                                    if done {
                                        checked.remove(&i);
                                    } else {
                                        checked.insert(i);
                                    }
                                }
                            }
                        }
                    }
                };
                let mut directions = |ui: &mut egui::Ui| {
                    section_title(ui, &t("Zubereitung"));
                    if d.steps.is_empty() {
                        muted(ui, t("Keine Zubereitung eingetragen"));
                    }
                    for (step, hints) in &d.steps {
                        if step.heading {
                            ui.add_space(4.0);
                            ui.label(RichText::new(&step.text).strong().color(p.accent));
                            continue;
                        }
                        ui.horizontal_top(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 12.5, p.accent_soft);
                            ui.painter().text(rect.center(), Align2::CENTER_CENTER, step.number.to_string(), FontId::proportional(12.5), p.accent);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.add(egui::Label::new(RichText::new(&step.text).size(15.0)).wrap().selectable(true));
                                if !hints.is_empty() {
                                    ui.horizontal_wrapped(|ui| {
                                        for h in hints {
                                            if ui.small_button(format!("⏱ {}", h.label)).on_hover_text(t("Timer starten")).clicked() {
                                                timer = Some((tf("%@: Schritt %lld", &[&r.name, &step.number]), h.seconds));
                                            }
                                        }
                                    });
                                }
                            });
                        });
                        ui.add_space(10.0);
                    }
                };
                if ui.available_width() > 720.0 {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(300.0);
                            ingredients(ui, checked);
                        });
                        ui.add_space(30.0);
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            directions(ui);
                        });
                    });
                } else {
                    ingredients(ui, checked);
                    ui.add_space(18.0);
                    directions(ui);
                }
                for (title, text) in [("Notizen", &r.notes), ("Nährwerte", &r.nutritional_info)] {
                    if text.trim().is_empty() {
                        continue;
                    }
                    ui.add_space(16.0);
                    card(ui, false, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(t(title)).strong().size(15.0));
                        ui.add(egui::Label::new(RichText::new(text.trim()).size(14.0)).wrap().selectable(true));
                    });
                }
                if !r.created.is_empty() {
                    ui.add_space(14.0);
                    small_muted(ui, tf("Angelegt am %@", &[&format_date(&r.created)]));
                }
            });
        });
        if let Some(n) = rate {
            self.set_rating(&uid, n);
        }
        if fav {
            self.toggle_favorite(&uid);
        }
        if let Some((label, secs)) = timer {
            self.timers.start(label, secs);
        }
    }

    fn detail_toolbar(&mut self, ui: &mut egui::Ui, uid: &str) {
        let name = self.summary(uid).map(|s| s.name.clone()).unwrap_or_default();
        egui::Frame::new().inner_margin(Margin::symmetric(16, 8)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if self.prefs.view_mode == ViewMode::Grid && ui.button("‹").on_hover_text(t("Zurück zur Liste")).clicked() {
                    self.grid_open = false;
                }
                if accent_button(ui, &format!("🍳 {}", t("Kochen"))).on_hover_text(format!("{} (Ctrl+K)", t("Zubereitungsansicht mit Timern"))).clicked() {
                    self.start_cooking(uid);
                }
                egui::ComboBox::from_id_salt("factor")
                    .selected_text(format!("⤢ {}", factor_label(self.factor)))
                    .width(70.0)
                    .show_ui(ui, |ui| {
                        for f in FACTORS {
                            ui.selectable_value(&mut self.factor, f, factor_label(f));
                        }
                    })
                    .response
                    .on_hover_text(t("Menge anpassen"));
                if icon_button(ui, Icon::Cart, &t("Zur Einkaufsliste"), true).on_hover_text(t("Zutaten auf die Einkaufsliste")).clicked() {
                    let f = self.factor;
                    self.add_to_groceries(&[uid.to_string()], f);
                }
                let pinned = self.settings.pinned.iter().any(|x| x == uid);
                if ui
                    .selectable_label(pinned, format!("📌 {}", t("Anheften")))
                    .on_hover_text(t(if pinned { "Lösen" } else { "In der Seitenleiste anheften" }))
                    .clicked()
                {
                    self.toggle_pin(uid);
                }
                ui.menu_button(format!("⬆ {}", t("Teilen")), |ui| {
                    ui.label(RichText::new(t("Sichern als")).strong());
                    for (id, title, _) in EXPORT_FORMATS {
                        if ui.button(format!("{} …", t(title))).clicked() {
                            self.export(vec![uid.to_string()], &name, id);
                        }
                    }
                })
                .response
                .on_hover_text(t("Teilen oder exportieren – offene Formate oder Paprika"));
                if ui.button(format!("✏ {}", t("Bearbeiten"))).on_hover_text("Ctrl+E").clicked() {
                    self.edit(uid);
                }
                if ui.button("🗑").on_hover_text(format!("{} ({})", t("In den Papierkorb"), t("Entf"))).clicked() {
                    self.move_to_trash(uid);
                }
            });
        });
    }

    fn trash_detail(&mut self, ui: &mut egui::Ui, uid: &str) {
        let Some(s) = self.summary(uid).cloned() else { return };
        let ctx = ui.ctx().clone();
        let tex = self.photos.get(&ctx, &s.uid, &s.photo_key, s.has_photo);
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(120.0), Sense::hover());
            paint_photo(ui, rect, tex.as_ref(), &s.name, 14, 48.0);
            ui.add_space(10.0);
            ui.label(RichText::new(&s.name).size(24.0).strong());
            muted(ui, t("Gelöschte Rezepte landen hier und können wiederhergestellt werden."));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 340.0).max(0.0) / 2.0);
                if accent_button(ui, &t("Wiederherstellen")).clicked() {
                    self.restore(uid);
                }
                if danger_button(ui, &t("Endgültig löschen")).clicked() {
                    self.purge(Some(uid));
                }
            });
        });
    }
}
