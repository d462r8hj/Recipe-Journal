//! Recipe detail view, empty state and the two dialogs (storage, delete).

use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke, Vec2};

use super::app::{Action, App};
use rezeptbuch_core::library;
use super::widgets::*;

fn empty_state(ui: &mut egui::Ui, library_empty: bool, actions: &mut Vec<Action>) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.28).max(30.0));
        logo(ui, 48.0);
        ui.add_space(10.0);
        if library_empty {
            ui.label(RichText::new("Noch keine Rezepte").size(20.0).strong());
            ui.label(
                RichText::new(
                    "Importiere Rezepte (offene Formate oder Paprika) oder lege dein erstes Rezept an.\n\
                     Du kannst Dateien auch einfach ins Fenster ziehen.",
                )
                .color(MUTED),
            );
            ui.add_space(12.0);
            if ui.button("⬇  Importieren …").clicked() {
                actions.push(Action::Import);
            }
            if accent_button(ui, "+  Neues Rezept").clicked() {
                actions.push(Action::New);
            }
        } else {
            ui.label(RichText::new("Wähle links ein Rezept aus").size(17.0).color(MUTED));
        }
    });
}

impl App {
    pub(crate) fn detail(&mut self, ui: &mut egui::Ui) {
        let App { lib, photos, selected, checked, actions, .. } = self;
        let Some(lib) = lib.as_ref() else { return };
        let Some(r) = selected.as_deref().and_then(|u| lib.get(u)) else {
            empty_state(ui, lib.entries.is_empty(), actions);
            return;
        };
        let uid = r.uid.clone();
        egui::ScrollArea::vertical().id_salt("detail_scroll").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(Margin { left: 28, right: 28, top: 14, bottom: 28 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("🗑  Löschen").clicked() {
                            actions.push(Action::AskDelete(uid.clone()));
                        }
                        if ui.button("⬆  Exportieren").clicked() {
                            actions.push(Action::Export(vec![uid.clone()]));
                        }
                        if ui.button("✏  Bearbeiten").clicked() {
                            actions.push(Action::Edit(uid.clone()));
                        }
                    });
                });
                ui.add_space(8.0);
                // Header: photo + title block
                ui.horizontal_top(|ui| {
                    let tex = photo_texture(photos, ui.ctx(), r);
                    let size = if tex.is_some() { Vec2::new(220.0, 165.0) } else { Vec2::new(128.0, 128.0) };
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    paint_photo(ui, rect, tex.as_ref(), r, 12, 54.0);
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(RichText::new(r.display_name()).size(27.0).strong()).wrap());
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            if let Some(n) = stars(ui, r.rating, 19.0) {
                                actions.push(Action::SetRating(uid.clone(), if n == r.rating { 0 } else { n }));
                            }
                            ui.add_space(10.0);
                            let heart = RichText::new(if r.on_favorites { "♥ Favorit" } else { "♡ Favorit" })
                                .size(14.0)
                                .color(if r.on_favorites { ACCENT } else { MUTED });
                            if ui.add(egui::Button::new(heart).frame(false)).clicked() {
                                actions.push(Action::ToggleFavorite(uid.clone()));
                            }
                        });
                        ui.add_space(4.0);
                        if !r.categories.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for c in &r.categories {
                                    chip(ui, c, ACCENT_SOFT, ACCENT);
                                }
                            });
                        }
                        let meta: Vec<(&str, &str)> = [
                            ("Portionen", r.servings.as_str()),
                            ("Vorbereitung", r.prep_time.as_str()),
                            ("Kochzeit", r.cook_time.as_str()),
                            ("Gesamt", r.total_time.as_str()),
                            ("Schwierigkeit", r.difficulty.as_str()),
                        ]
                        .into_iter()
                        .filter(|(_, v)| !v.trim().is_empty())
                        .collect();
                        if !meta.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for (k, v) in meta {
                                    // one widget per pair, so label and value wrap together
                                    let mut job = egui::text::LayoutJob::default();
                                    job.append(k, 0.0, egui::TextFormat::simple(FontId::proportional(12.0), MUTED));
                                    job.append(v.trim(), 6.0, egui::TextFormat::simple(FontId::proportional(13.5), TEXT));
                                    ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));
                                    ui.add_space(10.0);
                                }
                            });
                        }
                        if !r.source.trim().is_empty() || !r.source_url.trim().is_empty() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Quelle").size(12.0).color(MUTED));
                                let text = if r.source.trim().is_empty() { r.source_url.trim() } else { r.source.trim() };
                                if r.source_url.trim().is_empty() {
                                    ui.label(RichText::new(text).size(13.0));
                                } else {
                                    ui.hyperlink_to(RichText::new(text).size(13.0), r.source_url.trim());
                                }
                            });
                        }
                    });
                });
                ui.add_space(18.0);
                let y = ui.cursor().top();
                ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, LINE));
                ui.add_space(16.0);

                let wide = ui.available_width() > 600.0;
                let mut ingredients = |ui: &mut egui::Ui| {
                    section_title(ui, "Zutaten");
                    if r.ingredients.trim().is_empty() {
                        ui.label(RichText::new("Keine Zutaten eingetragen").color(MUTED));
                    }
                    for (idx, line) in r.ingredients.lines().enumerate() {
                        let line = line.trim();
                        if line.is_empty() {
                            ui.add_space(6.0);
                            continue;
                        }
                        if is_heading(line) {
                            ui.add_space(4.0);
                            ui.label(RichText::new(line.trim_end_matches(':')).strong().color(ACCENT));
                            continue;
                        }
                        let key = (uid.clone(), idx);
                        let done = checked.contains(&key);
                        if ingredient_row(ui, line, done).clicked() {
                            if done {
                                checked.remove(&key);
                            } else {
                                checked.insert(key);
                            }
                        }
                    }
                };
                let directions = |ui: &mut egui::Ui| {
                    section_title(ui, "Zubereitung");
                    if r.directions.trim().is_empty() {
                        ui.label(RichText::new("Keine Zubereitung eingetragen").color(MUTED));
                    }
                    let mut step = 0;
                    for para in r.directions.lines().map(str::trim).filter(|l| !l.is_empty()) {
                        if is_heading(para) {
                            ui.add_space(4.0);
                            ui.label(RichText::new(para.trim_end_matches(':')).strong().color(ACCENT));
                            continue;
                        }
                        step += 1;
                        let text = strip_step_number(para);
                        ui.horizontal_top(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 11.5, ACCENT_SOFT);
                            ui.painter().text(rect.center(), Align2::CENTER_CENTER, step.to_string(), FontId::proportional(12.5), ACCENT);
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(RichText::new(text).size(15.0)).wrap());
                        });
                        ui.add_space(10.0);
                    }
                };
                if wide {
                    ui.horizontal_top(|ui| {
                        let total = ui.available_width();
                        let left_w = (total * 0.36).clamp(210.0, 360.0);
                        ui.vertical(|ui| {
                            ui.set_width(left_w);
                            ingredients(ui);
                        });
                        ui.add_space(24.0);
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            directions(ui);
                        });
                    });
                } else {
                    ingredients(ui);
                    ui.add_space(16.0);
                    directions(ui);
                }
                for (title, text) in [("Notizen", &r.notes), ("Nährwerte", &r.nutritional_info)] {
                    if text.trim().is_empty() {
                        continue;
                    }
                    ui.add_space(16.0);
                    egui::Frame::new()
                        .fill(CARD)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(title).strong().size(15.0));
                            ui.add_space(2.0);
                            ui.add(egui::Label::new(RichText::new(text.trim()).size(14.0)).wrap());
                        });
                }
                if !r.created.is_empty() {
                    ui.add_space(14.0);
                    ui.label(RichText::new(format!("Angelegt am {}", format_date(&r.created))).small().color(MUTED));
                }
            });
        });
    }

    pub(crate) fn storage_dialog(&mut self, ctx: &egui::Context) {
        let Some(lib) = self.lib.as_ref() else { return };
        let dir = lib.dir.clone();
        let count = lib.entries.len();
        let pending = lib.pending_cloud;
        let errors = lib.errors.clone();
        let icloud = library::default_icloud_dir();
        let resp = egui::Modal::new(egui::Id::unique("storage")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(RichText::new("Speicherort").size(20.0).strong());
            ui.add_space(6.0);
            match &dir {
                Some(d) => {
                    let (service, name) = library::describe_location(d);
                    ui.horizontal(|ui| {
                        let icon = if service == "iCloud Drive" { "☁" } else { "📁" };
                        ui.label(RichText::new(icon).size(22.0).color(ACCENT));
                        ui.vertical(|ui| {
                            ui.label(RichText::new(format!("{service} › {name}")).strong());
                            ui.add(egui::Label::new(RichText::new(d.display().to_string()).small().color(MUTED)).truncate());
                        });
                    });
                }
                None => {
                    ui.label(RichText::new("Beispielbibliothek (nicht gespeichert)").color(MUTED));
                }
            }
            ui.add_space(4.0);
            let mut info = format!("{count} {} in diesem Ordner", plural(count, "Rezept", "Rezepte"));
            if pending > 0 {
                info.push_str(&format!(" · {pending} werden noch aus iCloud geladen"));
            }
            ui.label(RichText::new(info).color(MUTED));
            for e in errors.iter().take(4) {
                ui.label(RichText::new(format!("⚠ {e}")).small().color(ACCENT));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("⟳  Jetzt synchronisieren").clicked() {
                    self.actions.push(Action::Rescan);
                }
                if dir.is_some() && ui.button("Im Finder zeigen").clicked() {
                    self.actions.push(Action::RevealFolder);
                }
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(RichText::new("Anderen Speicherort verwenden").strong());
            ui.label(
                RichText::new(
                    "Lege den Ordner in iCloud Drive, Dropbox, OneDrive oder auf ein Netzlaufwerk, \
                     damit deine Rezepte auf allen Geräten verfügbar sind.",
                )
                .small()
                .color(MUTED),
            );
            ui.add_space(4.0);
            ui.checkbox(&mut self.copy_on_move, "Vorhandene Rezepte in den neuen Ordner übernehmen");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let is_icloud = dir.is_some() && dir == icloud;
                let b = egui::Button::new("☁  iCloud Drive › Rezepte");
                if ui.add_enabled(icloud.is_some() && !is_icloud, b).clicked() {
                    if let Some(d) = icloud.clone() {
                        self.actions.push(Action::UseFolder(d));
                    }
                }
                if ui.button("📁  Ordner wählen …").clicked() {
                    self.actions.push(Action::PickFolder);
                }
            });
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if accent_button(ui, "Fertig").clicked() {
                    self.show_storage = false;
                }
            });
        });
        if resp.should_close() {
            self.show_storage = false;
        }
    }

    pub(crate) fn delete_dialog(&mut self, ctx: &egui::Context) {
        let Some(uid) = self.confirm_delete.clone() else { return };
        let name = self
            .lib
            .as_ref()
            .and_then(|l| l.get(&uid))
            .map(|r| r.display_name().to_string())
            .unwrap_or_default();
        let resp = egui::Modal::new(egui::Id::unique("delete")).show(ctx, |ui| {
            ui.set_width(340.0);
            ui.label(RichText::new(format!("„{name}“ löschen?")).size(17.0).strong());
            ui.label(
                RichText::new("Die Datei wird aus dem Speicherort entfernt – auch auf deinen anderen Geräten.").color(MUTED),
            );
            ui.add_space(10.0);
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if ui.add(egui::Button::new(RichText::new("Löschen").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                    self.actions.push(Action::Delete(uid.clone()));
                }
                if ui.button("Abbrechen").clicked() {
                    self.confirm_delete = None;
                }
            });
        });
        if resp.should_close() {
            self.confirm_delete = None;
        }
    }
}
