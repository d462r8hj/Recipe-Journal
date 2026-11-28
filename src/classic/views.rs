//! Welcome screen, toolbar, sidebar and recipe list.

use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke, Vec2};

use super::app::{Action, App, Filter, Sort};
use rezeptbuch_core::library;
use super::widgets::*;

impl App {
    pub(crate) fn welcome(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.18).max(20.0));
                logo(ui, 56.0);
                ui.add_space(12.0);
                ui.label(RichText::new("Willkommen im Rezeptbuch").size(28.0).strong());
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Wo sollen deine Rezepte liegen? Jedes Rezept wird offen als\n\
                         schema.org-JSON gespeichert und über deinen Speicher\n\
                         auf all deine Geräte synchronisiert.",
                    )
                    .color(MUTED),
                );
                ui.add_space(22.0);
                let icloud = library::default_icloud_dir();
                ui.add_enabled_ui(icloud.is_some(), |ui| {
                    if big_button(ui, "☁  iCloud Drive verwenden", true).clicked() {
                        if let Some(d) = icloud.clone() {
                            self.actions.push(Action::UseFolder(d));
                        }
                    }
                });
                let hint = if icloud.is_some() {
                    "Ordner „Rezepte“ in iCloud Drive"
                } else {
                    "iCloud Drive ist auf diesem Gerät nicht eingeschaltet"
                };
                ui.label(RichText::new(hint).small().color(MUTED));
                ui.add_space(12.0);
                if big_button(ui, "📁  Anderen Ordner wählen …", false).clicked() {
                    self.actions.push(Action::PickFolder);
                }
                ui.label(
                    RichText::new("z. B. Dropbox, OneDrive, Google Drive, Nextcloud oder ein Netzlaufwerk")
                        .small()
                        .color(MUTED),
                );
            });
        });
    }

    pub(crate) fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            logo(ui, 26.0);
            ui.label(RichText::new("Rezeptbuch").size(19.0).strong().color(TEXT));
            ui.add_space(14.0);
            let editing = self.draft.is_some();
            let visible: Vec<String> = match self.lib.as_ref() {
                Some(l) => self.visible().into_iter().map(|i| l.entries[i].recipe.uid.clone()).collect(),
                None => Vec::new(),
            };
            let selected = self.selected.clone();
            let title = self.filter_title();
            ui.add_enabled_ui(!editing, |ui| {
                if accent_button(ui, "+  Neues Rezept").clicked() {
                    self.actions.push(Action::New);
                }
                if ui
                    .button("⬇  Importieren …")
                    .on_hover_text("Offene Formate (JSON, Markdown, Cooklang, Nextcloud) oder Paprika-Dateien hinzufügen – auch ins Fenster ziehen")
                    .clicked()
                {
                    self.actions.push(Action::Import);
                }
                ui.menu_button("⬆  Exportieren", |ui| {
                    ui.add_enabled_ui(selected.is_some(), |ui| {
                        if ui.button("Ausgewähltes Rezept …").clicked() {
                            if let Some(s) = selected.clone() {
                                self.actions.push(Action::Export(vec![s]));
                            }
                        }
                    });
                    ui.add_enabled_ui(!visible.is_empty(), |ui| {
                        if ui.button(format!("{title} ({}) …", visible.len())).clicked() {
                            self.actions.push(Action::Export(visible.clone()));
                        }
                    });
                });
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let service = self
                    .lib
                    .as_ref()
                    .and_then(|l| l.dir.as_ref())
                    .map(|d| library::describe_location(d).0)
                    .unwrap_or_else(|| "iCloud Drive".into());
                let icon = if service == "iCloud Drive" { "☁" } else { "📁" };
                if ui.button(format!("{icon}  {service}")).on_hover_text("Speicherort der Rezepte").clicked() {
                    self.actions.push(Action::OpenStorage);
                }
                ui.add_space(6.0);
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("🔍  Rezepte durchsuchen")
                        .desired_width(240.0)
                        .margin(Margin::symmetric(8, 5)),
                );
                if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) {
                    resp.request_focus();
                }
            });
        });
    }

    pub(crate) fn sidebar(&mut self, ui: &mut egui::Ui) {
        let Some(lib) = &self.lib else { return };
        let total = lib.entries.len();
        let favs = lib.entries.iter().filter(|e| e.recipe.on_favorites).count();
        let uncategorized = lib.entries.iter().filter(|e| e.recipe.categories.is_empty()).count();
        let cats = lib.categories();
        let (service, folder) = match &lib.dir {
            Some(d) => library::describe_location(d),
            None => ("iCloud Drive".into(), "Rezepte (Beispiel)".into()),
        };
        let synced = chrono::DateTime::<chrono::Local>::from(lib.last_sync).format("%H:%M").to_string();
        let pending = lib.pending_cloud;
        let errors = lib.errors.len();
        let mut choose = None;

        let list_h = (ui.available_height() - 100.0).max(60.0);
        egui::ScrollArea::vertical()
            .id_salt("side_scroll")
            .auto_shrink([false, true])
            .max_height(list_h)
            .show(ui, |ui| {
                section_label(ui, "BIBLIOTHEK");
                if nav_item(ui, "📖", "Alle Rezepte", total, self.filter == Filter::All) {
                    choose = Some(Filter::All);
                }
                if nav_item(ui, "♥", "Favoriten", favs, self.filter == Filter::Favorites) {
                    choose = Some(Filter::Favorites);
                }
                ui.add_space(12.0);
                section_label(ui, "KATEGORIEN");
                if cats.is_empty() {
                    ui.label(RichText::new("  Noch keine Kategorien").small().color(MUTED));
                }
                for (c, n) in &cats {
                    let sel = self.filter == Filter::Category(c.clone());
                    if nav_item(ui, "▪", c, *n, sel) {
                        choose = Some(Filter::Category(c.clone()));
                    }
                }
                if uncategorized > 0
                    && !cats.is_empty()
                    && nav_item(ui, "▫", "Ohne Kategorie", uncategorized, self.filter == Filter::Uncategorized)
                {
                    choose = Some(Filter::Uncategorized);
                }
            });

        // Storage card at the bottom.
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            // push the card to the bottom edge (card is about 80 px tall)
            ui.add_space((ui.available_height() - 92.0).max(6.0));
            let resp = egui::Frame::new()
                .fill(Color32::from_rgb(235, 226, 214))
                .corner_radius(CornerRadius::same(9))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let icon = if service == "iCloud Drive" { "☁" } else { "📁" };
                        ui.label(RichText::new(icon).size(18.0).color(ACCENT));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(RichText::new(&service).strong().size(13.0));
                            ui.add(egui::Label::new(RichText::new(&folder).size(12.0).color(MUTED)).truncate());
                        });
                    });
                    let line = if pending > 0 {
                        format!("⟳ {pending} werden geladen …")
                    } else if errors > 0 {
                        format!("⚠ {errors} Dateien nicht lesbar")
                    } else {
                        format!("✔ Synchron · {synced} Uhr")
                    };
                    ui.label(RichText::new(line).size(11.5).color(MUTED));
                    });
                })
                .response
                .interact(Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Speicherort ändern oder neu synchronisieren");
            if resp.clicked() {
                self.actions.push(Action::OpenStorage);
            }
        });

        if let Some(f) = choose {
            self.filter = f;
        }
    }

    pub(crate) fn list(&mut self, ui: &mut egui::Ui) {
        let visible = self.visible();
        let title = self.filter_title();
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(RichText::new(&title).size(17.0).strong());
            ui.label(RichText::new(format!("{}", visible.len())).color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                egui::ComboBox::from_id_salt("sort")
                    .selected_text(RichText::new(self.sort.label()).size(12.5))
                    .width(118.0)
                    .show_ui(ui, |ui| {
                        for s in [Sort::Name, Sort::Newest, Sort::Rating] {
                            ui.selectable_value(&mut self.sort, s, s.label());
                        }
                    });
            });
        });
        ui.add_space(6.0);
        let y = ui.cursor().top();
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, LINE));
        ui.add_space(4.0);

        let App { lib, photos, selected, search, actions, .. } = self;
        let Some(lib) = lib.as_ref() else { return };
        if visible.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                let msg = if !search.trim().is_empty() {
                    "Keine Treffer"
                } else if lib.entries.is_empty() {
                    "Noch keine Rezepte"
                } else {
                    "Keine Rezepte in dieser Ansicht"
                };
                ui.label(RichText::new(msg).color(MUTED));
            });
            return;
        }
        egui::ScrollArea::vertical().id_salt("list_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in visible {
                let r = &lib.entries[i].recipe;
                let is_sel = selected.as_deref() == Some(r.uid.as_str());
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), Sense::click());
                let bg = rect.shrink2(Vec2::new(6.0, 2.0));
                if is_sel {
                    ui.painter().rect_filled(bg, CornerRadius::same(9), ACCENT_SOFT);
                } else if resp.hovered() {
                    ui.painter().rect_filled(bg, CornerRadius::same(9), CARD);
                }
                let thumb = egui::Rect::from_min_size(rect.min + Vec2::new(14.0, 9.0), Vec2::splat(48.0));
                let tex = photo_texture(photos, ui.ctx(), r);
                paint_photo(ui, thumb, tex.as_ref(), r, 8, 21.0);
                let tx = thumb.right() + 12.0;
                let name_w = (rect.right() - tx - 14.0).max(20.0);

                let mut job =
                    egui::text::LayoutJob::simple_singleline(r.display_name().to_string(), FontId::proportional(14.5), TEXT);
                job.wrap = egui::text::TextWrapping::truncate_at_width(name_w);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(egui::pos2(tx, rect.top() + 14.0), g, TEXT);

                let mut job = egui::text::LayoutJob::default();
                let small = |c| egui::TextFormat::simple(FontId::proportional(12.0), c);
                if r.rating > 0 {
                    job.append(&"★".repeat(r.rating as usize), 0.0, small(GOLD));
                    job.append("  ", 0.0, small(MUTED));
                }
                if r.on_favorites {
                    job.append("♥  ", 0.0, small(ACCENT));
                }
                let cat = if r.categories.is_empty() { "Ohne Kategorie".to_string() } else { r.categories.join(", ") };
                job.append(&cat, 0.0, small(MUTED));
                job.wrap = egui::text::TextWrapping::truncate_at_width(name_w);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(egui::pos2(tx, rect.top() + 37.0), g, MUTED);

                if resp.clicked() {
                    actions.push(Action::Select(r.uid.clone()));
                }
                resp.context_menu(|ui| {
                    if ui.button("Bearbeiten").clicked() {
                        actions.push(Action::Edit(r.uid.clone()));
                    }
                    if ui.button("Exportieren …").clicked() {
                        actions.push(Action::Export(vec![r.uid.clone()]));
                    }
                    let fav = if r.on_favorites { "Aus Favoriten entfernen" } else { "Zu Favoriten" };
                    if ui.button(fav).clicked() {
                        actions.push(Action::ToggleFavorite(r.uid.clone()));
                    }
                    ui.separator();
                    if ui.button("Löschen …").clicked() {
                        actions.push(Action::AskDelete(r.uid.clone()));
                    }
                });
            }
            ui.add_space(12.0);
        });
    }
}
