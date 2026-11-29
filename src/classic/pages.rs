//! "Share & Import", Settings, the first-start screen and the small dialogs.

use eframe::egui::{self, Align, Layout, Margin, RichText};

use super::app::SHORTCUTS;
use super::core::{self, GroceryList, RecipeMenu, EXPORT_FORMATS, MEAL_SLOTS, STORAGE_FORMATS};
use super::i18n::{self, t, tf};
use super::model::{Dialog, Model, Section, ThemeChoice};
use super::theme::pal;
use super::widgets::*;

fn page<R>(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui) -> R) {
    egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new().inner_margin(Margin::same(28)).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(780.0));
            ui.spacing_mut().item_spacing.y = 8.0;
            add(ui);
        });
    });
}

fn pages_column(ui: &mut egui::Ui, title: &str, items: &[(&'static str, &str, &str)], current: &mut &'static str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(RichText::new(title).size(17.0).strong());
    });
    ui.add_space(6.0);
    rule(ui);
    ui.add_space(4.0);
    egui::Frame::new().inner_margin(Margin::symmetric(8, 0)).show(ui, |ui| {
        for (key, icon, label) in items {
            if nav_item(ui, icon, &t(label), None, current == key).clicked() {
                *current = key;
            }
        }
    });
}

impl Model {
    // ---------- share & import ----------

    pub fn share_pages(&mut self, ui: &mut egui::Ui) {
        pages_column(
            ui,
            &t("Teilen & Import"),
            &[
                ("export", "⬆", "Exportieren"),
                ("import", "⬇", "Massenimport"),
                ("web", "🌐", "Rezept von einer Webseite"),
                ("text", "📋", "Rezept aus Text"),
                ("share", "👥", "Mit anderen teilen"),
            ],
            &mut self.share_page,
        );
    }

    fn scope_uids(&self) -> Vec<String> {
        match self.export_scope.as_str() {
            "Alle" => self.recipes.iter().map(|s| s.uid.clone()).collect(),
            "Favoriten" => self.recipes.iter().filter(|s| s.on_favorites).map(|s| s.uid.clone()).collect(),
            c => self.recipes.iter().filter(|s| s.categories.iter().any(|x| x == c)).map(|s| s.uid.clone()).collect(),
        }
    }

    pub fn share_detail(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = pal(ui);
        match self.share_page {
            "import" => page(ui, "import", |ui| {
                page_title(ui, &t("Massenimport"));
                muted(ui, t("Wähle beliebig viele Dateien oder ganze Ordner – Unterordner werden mit durchsucht. Gleiche Rezepte werden aktualisiert statt doppelt angelegt."));
                ui.add_space(8.0);
                card(ui, false, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        ui.label(RichText::new("⬇").size(40.0).color(p.accent));
                        ui.label(RichText::new(t("Dateien, Ordner oder Datenbanken hierher ziehen")).size(17.0));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add_space((ui.available_width() - 330.0).max(0.0) / 2.0);
                            if accent_button(ui, &t("Dateien auswählen …")).clicked() {
                                self.choose_import(&ctx);
                            }
                            if ui.button(t("Ordner importieren …")).clicked() {
                                self.choose_import_folder(&ctx);
                            }
                        });
                        ui.add_space(10.0);
                    });
                });
                ui.add_space(8.0);
                ui.label(RichText::new(t("Unterstützte Formate")).strong());
                egui::Grid::new("formats").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
                    for (ext, text) in [
                        (".json", "schema.org-Rezepte – auch Exporte aus Nextcloud Kochbuch, Mealie, Tandoor"),
                        ("Ordner / .zip", "Nextcloud-Kochbuch-Ordner (recipe.json + full.jpg) und ZIP-Sammlungen"),
                        (".md", "Markdown-Rezepte mit Front Matter (z. B. aus Obsidian)"),
                        (".cook", "Cooklang-Rezepte"),
                        (".html", "Gespeicherte Webseiten mit Rezeptdaten"),
                        (".paprikarecipes", "Paprika-Archiv mit vielen Rezepten"),
                        (".paprikarecipe", "Einzelnes Paprika-Rezept"),
                        (".sqlite / .db", "Rezept-Datenbanken: Tabellen mit Name und Zutaten oder Zubereitung werden erkannt, inklusive Fotos"),
                    ] {
                        ui.label(RichText::new(t(ext)).monospace().color(p.accent));
                        ui.add(egui::Label::new(RichText::new(t(text)).color(p.muted)).wrap());
                        ui.end_row();
                    }
                });
            }),
            "web" => {
                let mut go = None;
                page(ui, "web", |ui| {
                    page_title(ui, &t("Rezept von einer Webseite"));
                    muted(ui, t("Füge die Adresse einer Rezeptseite ein. Die Seite wird geladen und das Rezept zum Prüfen im Editor geöffnet."));
                    ui.add_space(6.0);
                    let mut url = ui.data_mut(|d| d.get_temp::<String>(egui::Id::unique("web_url")).unwrap_or_default());
                    ui.horizontal(|ui| {
                        let (field, enter) = entry(ui, &mut url, "https://…", (ui.available_width() - 190.0).max(200.0));
                        if ui.button("📋").on_hover_text(t("Aus Zwischenablage einfügen")).clicked() {
                            // paste goes to the focused field
                            field.request_focus();
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                        }
                        if accent_button(ui, &t("Laden und importieren")).clicked() || enter {
                            go = Some(url.clone());
                        }
                    });
                    ui.data_mut(|d| d.insert_temp(egui::Id::unique("web_url"), url));
                    small_muted(ui, t("Seiten mit Anmeldung oder viel JavaScript funktionieren so eventuell nicht."));
                });
                if let Some(u) = go {
                    self.start_web_import(&ctx, &u);
                }
            }
            "text" => {
                let mut go = None;
                page(ui, "text", |ui| {
                    page_title(ui, &t("Rezept aus Text"));
                    muted(ui, t("Füge einen kopierten Rezepttext ein – Titel, Zutaten und Schritte werden erkannt."));
                    let mut text = ui.data_mut(|d| d.get_temp::<String>(egui::Id::unique("paste_text")).unwrap_or_default());
                    ui.add(egui::TextEdit::multiline(&mut text).desired_rows(16).desired_width(f32::INFINITY));
                    if accent_button(ui, &t("Erkennen")).clicked() {
                        go = Some(text.clone());
                    }
                    ui.data_mut(|d| d.insert_temp(egui::Id::unique("paste_text"), text));
                });
                if let Some(text) = go {
                    self.recipe_from_text(&text);
                }
            }
            "share" => page(ui, "share", |ui| {
                page_title(ui, &t("Mit anderen teilen"));
                muted(ui, t("Dein Kochbuch ist ein normaler Ordner mit offenen Dateien. Teile ihn über Nextcloud, Syncthing, Dropbox/OneDrive, ein Netzlaufwerk oder ein Git-Repository – alle sehen dieselben Rezepte, Einkaufslisten und den Speiseplan und dürfen mitbearbeiten. Liegt der Ordner in Nextcloud, kann die Nextcloud-Kochbuch-App dieselben Rezepte direkt anzeigen."));
                ui.add_space(6.0);
                if ui.add_enabled(self.status.dir.is_some(), egui::Button::new(t("Ordner im Dateimanager zeigen"))).clicked() {
                    self.reveal_folder();
                }
                muted(ui, t("Einzelne Rezepte exportierst du über „Teilen“ in der Rezeptansicht."));
            }),
            _ => {
                let uids = self.scope_uids();
                let mut go = false;
                let cats: Vec<String> = self.categories.iter().map(|c| c.name.clone()).collect();
                page(ui, "export", |ui| {
                    page_title(ui, &t("Exportieren"));
                    muted(ui, t("Teile deine Rezepte in offenen Formaten, die viele freie Rezept-Apps lesen – oder für Paprika-kompatible Apps."));
                    ui.add_space(6.0);
                    ui.label(RichText::new(t("Format")).strong());
                    for (id, title, detail) in EXPORT_FORMATS {
                        ui.radio_value(&mut self.export_format, id, t(title));
                        if self.export_format == id {
                            ui.indent(id, |ui| small_muted(ui, t(detail)));
                        }
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("Rezepte")).strong());
                        let label = match self.export_scope.as_str() {
                            "Alle" => t("Alle Rezepte"),
                            "Favoriten" => t("Favoriten"),
                            c => c.to_string(),
                        };
                        egui::ComboBox::from_id_salt("scope").selected_text(label).width(240.0).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.export_scope, "Alle".to_string(), t("Alle Rezepte"));
                            ui.selectable_value(&mut self.export_scope, "Favoriten".to_string(), t("Favoriten"));
                            for c in &cats {
                                ui.selectable_value(&mut self.export_scope, c.clone(), c);
                            }
                        });
                    });
                    muted(ui, tf("%lld Rezepte ausgewählt", &[&uids.len()]));
                    ui.add_space(4.0);
                    ui.add_enabled_ui(!uids.is_empty(), |ui| {
                        if accent_button(ui, &t("Exportieren …")).clicked() {
                            go = true;
                        }
                    });
                });
                if go {
                    let name = if self.export_scope == "Alle" { self.cookbook_name() } else { self.export_scope.clone() };
                    let fmt = self.export_format;
                    self.export(uids, &name, fmt);
                }
            }
        }
    }

    // ---------- settings ----------

    pub fn settings_pages(&mut self, ui: &mut egui::Ui) {
        pages_column(
            ui,
            &t("Einstellungen"),
            &[
                ("storage", "📁", "Speicherort"),
                ("cookbooks", "📚", "Kochbücher"),
                ("categories", "▪", "Kategorien"),
                ("appearance", "🎨", "Erscheinungsbild"),
                ("about", "ℹ", "Über"),
            ],
            &mut self.settings_page,
        );
    }

    pub fn settings_detail(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = pal(ui);
        match self.settings_page {
            "cookbooks" => page(ui, "cookbooks", |ui| {
                page_title(ui, &t("Kochbücher"));
                let mut open = None;
                let mut forget = None;
                for cb in &self.status.cookbooks {
                    card(ui, false, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📁").size(18.0).color(p.accent));
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&cb.name).strong());
                                ui.add(egui::Label::new(RichText::new(&cb.path).size(11.5).color(p.muted)).truncate());
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("➖").on_hover_text(t("Aus der Liste entfernen (Dateien bleiben erhalten)")).clicked() {
                                    forget = Some(cb.path.clone());
                                }
                                if self.status.dir.as_deref() == Some(cb.path.as_str()) {
                                    ui.label(RichText::new(t("Geöffnet")).color(p.muted));
                                } else if ui.button(t("Öffnen")).clicked() {
                                    open = Some(cb.path.clone());
                                }
                            });
                        });
                    });
                }
                if ui.button(t("Kochbuch hinzufügen …")).clicked() {
                    self.pick_cookbook_folder(false);
                }
                if let Some(pth) = open {
                    self.open_cookbook(&pth, false);
                }
                if let Some(pth) = forget {
                    self.forget_cookbook(&pth);
                }
            }),
            "categories" => page(ui, "categories", |ui| {
                page_title(ui, &t("Kategorien"));
                egui::Grid::new("cats").num_columns(2).striped(true).spacing([24.0, 6.0]).show(ui, |ui| {
                    for c in &self.categories {
                        ui.label(&c.name);
                        ui.label(RichText::new(tf("%lld Rezepte", &[&c.count])).color(p.muted));
                        ui.end_row();
                    }
                });
                if ui.button(format!("+ {}", t("Neue Kategorie"))).clicked() {
                    self.dialog = Some(Dialog::NewCategory(String::new()));
                }
            }),
            "appearance" => page(ui, "appearance", |ui| {
                page_title(ui, &t("Erscheinungsbild"));
                ui.label(RichText::new(t("Sprache")).strong());
                let cur = self.prefs.lang.clone();
                let mut lang_choice = None;
                for (val, label) in [(None, t("Wie das System")), (Some("de"), "Deutsch".to_string()), (Some("en"), "English".to_string())] {
                    if ui.radio(cur.as_deref() == val, label).clicked() {
                        lang_choice = Some(val);
                    }
                }
                if let Some(v) = lang_choice {
                    self.set_lang(&ctx, v);
                }
                ui.add_space(8.0);
                ui.label(RichText::new(t("Erscheinungsbild")).strong());
                ui.radio_value(&mut self.prefs.theme, ThemeChoice::System, t("Wie das System"));
                ui.radio_value(&mut self.prefs.theme, ThemeChoice::Light, t("Hell"));
                ui.radio_value(&mut self.prefs.theme, ThemeChoice::Dark, t("Dunkel"));
                ui.add_space(8.0);
                ui.label(RichText::new(t("Tastenkürzel")).strong());
                shortcut_grid(ui);
            }),
            "about" => page(ui, "about", |ui| {
                page_title(ui, &t("Rezeptbuch"));
                ui.label(format!("{} {}", t("Version"), env!("CARGO_PKG_VERSION")));
                muted(ui, t("Desktop-Oberfläche (egui) auf demselben plattformunabhängigen Kern wie die Apps für Mac, iPhone und iPad. Rezepte liegen in offenen Formaten (schema.org JSON, Markdown, Cooklang); Paprika-Dateien werden weiterhin importiert."));
            }),
            _ => {
                let mut convert = false;
                let mut format = None;
                page(ui, "storage", |ui| {
                    page_title(ui, &t("Speicherort"));
                    ui.label(RichText::new(t("Aktuelles Kochbuch")).strong());
                    let st = &self.status;
                    egui::Grid::new("st").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                        let row = |ui: &mut egui::Ui, k: &str, v: String| {
                            ui.label(RichText::new(t(k)).color(p.muted));
                            ui.add(egui::Label::new(v).wrap());
                            ui.end_row();
                        };
                        row(ui, "Dienst", i18n::service(st.service.as_deref().unwrap_or("–")));
                        let folder = if st.demo == Some(true) { t("Beispielrezepte (nicht gespeichert)") } else { st.dir.clone().unwrap_or_else(|| "–".into()) };
                        row(ui, "Ordner", folder);
                        row(ui, "Rezepte", st.count.unwrap_or(0).to_string());
                        row(ui, "Zuletzt synchronisiert", st.last_sync.as_ref().map(|s| tf("%@ Uhr", &[s])).unwrap_or_else(|| "–".into()));
                    });
                    for e in self.status.errors.iter().flatten().take(5) {
                        ui.label(RichText::new(format!("⚠ {e}")).size(12.0).color(p.danger));
                    }
                    ui.horizontal(|ui| {
                        if ui.button(t("Jetzt synchronisieren")).clicked() {
                            self.rescan();
                        }
                        if ui.add_enabled(self.status.dir.is_some(), egui::Button::new(t("Im Dateimanager zeigen"))).clicked() {
                            self.reveal_folder();
                        }
                    });
                    ui.add_space(10.0);
                    ui.label(RichText::new(t("Speicherformat")).strong());
                    ui.label(t("Rezepte speichern als"));
                    for (id, title, detail) in STORAGE_FORMATS {
                        if ui.radio(self.settings.storage_format == id, t(title)).clicked() && self.settings.storage_format != id {
                            format = Some(id);
                        }
                        if self.settings.storage_format == id {
                            ui.indent(id, |ui| small_muted(ui, t(detail)));
                        }
                    }
                    if let Some(n) = self.status.foreign_count.filter(|n| *n > 0) {
                        ui.horizontal(|ui| {
                            ui.label(tf("%lld Rezepte liegen noch in einem anderen Format (z. B. Paprika).", &[&n]));
                            if ui.button(t("Jetzt alle umwandeln")).clicked() {
                                convert = true;
                            }
                        });
                    } else {
                        small_muted(ui, t("Neue und bearbeitete Rezepte werden in diesem Format gespeichert; andere Formate im Ordner werden weiterhin gelesen."));
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new(t("Speicherort wechseln")).strong());
                    ui.checkbox(&mut self.copy_on_move, t("Vorhandene Rezepte mitnehmen"));
                    if ui.button(t("Anderen Ordner wählen …")).clicked() {
                        let c = self.copy_on_move;
                        self.pick_cookbook_folder(c);
                    }
                    small_muted(ui, t("Funktioniert mit jedem Ordner: Nextcloud, Syncthing, Dropbox, OneDrive, Netzlaufwerk oder Git. Einkaufslisten, Vorräte, Speiseplan und Menüs liegen als JSON im Unterordner „Rezeptbuch-Daten“. Änderungen von anderen Geräten werden automatisch geladen."));
                });
                if let Some(id) = format {
                    self.set_storage_format(&ctx, id, false);
                }
                if convert {
                    let id = self.settings.storage_format.clone();
                    self.set_storage_format(&ctx, &id, true);
                }
            }
        }
    }

    // ---------- first start ----------

    pub fn welcome(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.16).max(20.0));
            logo(ui, 72.0);
            ui.add_space(12.0);
            ui.label(RichText::new(t("Willkommen im Rezeptbuch")).size(28.0).strong());
            ui.add_space(6.0);
            ui.set_max_width(ui.available_width().min(520.0));
            muted(ui, t("Wo sollen deine Rezepte liegen? Jedes Rezept wird offen als schema.org-JSON gespeichert (kompatibel mit Nextcloud Kochbuch, Mealie, Tandoor). Wähle einen Ordner in Nextcloud, Syncthing, Dropbox oder auf einem Netzlaufwerk, damit es auf all deinen Geräten verfügbar ist."));
            ui.add_space(20.0);
            if big_button(ui, &format!("📁  {}", t("Ordner wählen …")), true).clicked() {
                self.pick_cookbook_folder(false);
            }
            ui.add_space(8.0);
            let cookbooks = self.status.cookbooks.clone();
            for cb in cookbooks {
                if big_button(ui, &format!("📚  {}", cb.name), false).on_hover_text(&cb.path).clicked() {
                    self.open_cookbook(&cb.path, false);
                }
            }
            if big_button(ui, &t("Beispielrezepte ansehen"), false).clicked() {
                self.open_demo();
            }
            ui.add_space(8.0);
            small_muted(ui, t("Auch Nextcloud, Syncthing, Dropbox, OneDrive, ein Netzlaufwerk oder ein Git-Ordner funktionieren."));
        });
    }

    // ---------- dialogs ----------

    pub fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let mut keep = true;
        let p = super::theme::pal_ctx(ctx);
        let resp = egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
            ui.set_width(420.0);
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            match &mut dialog {
                Dialog::NewCategory(name) => {
                    ui.label(RichText::new(t("Neue Kategorie")).size(18.0).strong());
                    let r = ui.add(egui::TextEdit::singleline(name).hint_text(t("Name")).desired_width(f32::INFINITY));
                    if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    if buttons(ui, &t("Anlegen"), !name.trim().is_empty(), &mut keep) || (enter && !name.trim().is_empty()) {
                        let n = name.clone();
                        self.add_category(&n);
                        keep = false;
                    }
                }
                Dialog::NewList(name) => {
                    ui.label(RichText::new(t("Neue Einkaufsliste")).size(18.0).strong());
                    let r = ui.add(egui::TextEdit::singleline(name).hint_text(t("Name")).desired_width(f32::INFINITY));
                    if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    if buttons(ui, &t("Anlegen"), true, &mut keep) || enter {
                        let l = GroceryList { id: core::new_id(), name: if name.trim().is_empty() { t("Einkaufsliste") } else { name.trim().to_string() }, items: Vec::new() };
                        self.selected_list = Some(l.id.clone());
                        self.groceries.push(l);
                        self.save_doc("groceries");
                        keep = false;
                    }
                }
                Dialog::NewMenu(name) => {
                    ui.label(RichText::new(t("Neues Menü")).size(18.0).strong());
                    let r = ui.add(egui::TextEdit::singleline(name).hint_text(t("Name")).desired_width(f32::INFINITY));
                    if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    if buttons(ui, &t("Anlegen"), true, &mut keep) || enter {
                        let m = RecipeMenu { id: core::new_id(), name: if name.trim().is_empty() { t("Menü") } else { name.trim().to_string() }, ..Default::default() };
                        self.selected_menu = Some(m.id.clone());
                        self.menus.push(m);
                        self.save_doc("menus");
                        keep = false;
                    }
                }
                Dialog::NewTimer { label, minutes } => {
                    ui.label(RichText::new(t("Neuer Timer")).size(18.0).strong());
                    ui.add(egui::TextEdit::singleline(label).hint_text(t("Bezeichnung (z. B. Nudeln)")).desired_width(f32::INFINITY));
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(minutes).range(1..=600).speed(0.2));
                        ui.label(t("Minuten"));
                    });
                    ui.horizontal(|ui| {
                        for m in [3, 5, 10, 15, 30, 60] {
                            if ui.selectable_label(*minutes == m, m.to_string()).clicked() {
                                *minutes = m;
                            }
                        }
                    });
                    if buttons(ui, &t("Starten"), true, &mut keep) || enter {
                        let l = if label.trim().is_empty() { t("Timer") } else { label.trim().to_string() };
                        self.timers.start(l, *minutes as u64 * 60);
                        keep = false;
                    }
                }
                Dialog::MealPicker { date, slot, query } => {
                    ui.label(RichText::new(t("Gericht hinzufügen")).size(18.0).strong());
                    if let Some(d) = super::model::parse_day(date) {
                        muted(ui, super::model::long_day(d));
                    }
                    ui.horizontal(|ui| {
                        for (i, s) in MEAL_SLOTS.iter().enumerate() {
                            ui.selectable_value(slot, i, t(s));
                        }
                    });
                    let r = ui.add(egui::TextEdit::singleline(query).hint_text(t("Rezept suchen oder eigenen Eintrag")).desired_width(f32::INFINITY));
                    if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    let q = query.to_lowercase();
                    let mut list: Vec<(String, String)> =
                        self.recipes.iter().filter(|s| q.is_empty() || s.name.to_lowercase().contains(&q)).map(|s| (s.name.clone(), s.uid.clone())).collect();
                    list.sort_by_key(|a| a.0.to_lowercase());
                    let mut pick = None;
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        for (name, uid) in &list {
                            if ui.selectable_label(false, name).clicked() {
                                pick = Some((uid.clone(), name.clone()));
                            }
                        }
                    });
                    if !query.trim().is_empty() && ui.button(tf("„%@“ als Eintrag hinzufügen", &[&query.trim()])).clicked() {
                        pick = Some((String::new(), query.trim().to_string()));
                    }
                    if enter && pick.is_none() {
                        pick = list.first().map(|(n, u)| (u.clone(), n.clone()));
                    }
                    if let Some((uid, name)) = pick {
                        self.meals.push(core::Meal { date: date.clone(), slot: *slot, recipe_uid: uid, name, ..Default::default() });
                        self.save_doc("meals");
                        keep = false;
                    }
                    if cancel_row(ui) {
                        keep = false;
                    }
                }
                Dialog::MenuAddRecipe { query } => {
                    ui.label(RichText::new(t("Rezept hinzufügen")).size(18.0).strong());
                    let r = ui.add(egui::TextEdit::singleline(query).hint_text(t("Suchen")).desired_width(f32::INFINITY));
                    if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    let q = query.to_lowercase();
                    let mut list: Vec<(String, String)> =
                        self.recipes.iter().filter(|s| q.is_empty() || s.name.to_lowercase().contains(&q)).map(|s| (s.name.clone(), s.uid.clone())).collect();
                    list.sort_by_key(|a| a.0.to_lowercase());
                    let mi = self.menus.iter().position(|m| self.selected_menu.as_ref() == Some(&m.id));
                    let mut toggle = None;
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for (name, uid) in &list {
                            let on = mi.is_some_and(|i| self.menus[i].recipe_uids.contains(uid));
                            if ui.selectable_label(on, format!("{} {name}", if on { "✔" } else { "  " })).clicked() {
                                toggle = Some(uid.clone());
                            }
                        }
                    });
                    if let (Some(uid), Some(i)) = (toggle, mi) {
                        let m = &mut self.menus[i];
                        if m.recipe_uids.contains(&uid) {
                            m.recipe_uids.retain(|u| u != &uid);
                        } else {
                            m.recipe_uids.push(uid);
                        }
                        self.save_doc("menus");
                    }
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if accent_button(ui, &t("Fertig")).clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::WebImport { url, error } => {
                    ui.label(RichText::new(t("Rezept von einer Webseite")).size(18.0).strong());
                    muted(ui, t("Füge die Adresse einer Rezeptseite ein. Die Seite wird geladen und das Rezept zum Prüfen im Editor geöffnet."));
                    let r = ui.add(egui::TextEdit::singleline(url).hint_text("https://…").desired_width(f32::INFINITY));
                    if url.is_empty() {
                        if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    }
                    small_muted(ui, t("Seiten mit Anmeldung oder viel JavaScript funktionieren so eventuell nicht."));
                    if let Some(e) = error {
                        ui.label(RichText::new(e.as_str()).color(p.danger));
                    }
                    let busy = self.busy.is_some();
                    if (buttons(ui, &t("Laden und importieren"), !url.trim().is_empty() && !busy, &mut keep) || enter) && !url.trim().is_empty() && !busy {
                        let u = url.clone();
                        self.dialog = None;
                        self.start_web_import(ctx, &u);
                    }
                }
                Dialog::TextImport { .. } | Dialog::ListFromText { .. } => {}
                Dialog::PurgeAll => {
                    ui.label(RichText::new(t("Papierkorb leeren")).size(18.0).strong());
                    muted(ui, tf("%lld Rezepte im Papierkorb", &[&self.trash.len()]));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if danger_button(ui, &t("Endgültig löschen")).clicked() {
                            self.purge(None);
                            keep = false;
                        }
                        if ui.button(t("Abbrechen")).clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::Shortcuts => {
                    ui.label(RichText::new(t("Tastenkürzel")).size(18.0).strong());
                    shortcut_grid(ui);
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if accent_button(ui, &t("Schließen")).clicked() {
                            keep = false;
                        }
                    });
                }
            }
            // text dialogs (shared layout)
            let is_list = matches!(dialog, Dialog::ListFromText { .. });
            if let Dialog::TextImport { text } | Dialog::ListFromText { text } = &mut dialog {
                ui.label(RichText::new(t(if is_list { "Artikel aus Text" } else { "Rezept aus Text" })).size(18.0).strong());
                muted(
                    ui,
                    t(if is_list {
                        "Füge eine Einkaufsliste als Text ein – eine Zeile pro Artikel."
                    } else {
                        "Füge einen kopierten Rezepttext ein – Titel, Zutaten und Schritte werden erkannt."
                    }),
                );
                let r = ui.add(egui::TextEdit::multiline(text).desired_rows(12).desired_width(f32::INFINITY));
                if text.is_empty() {
                    if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                }
                if buttons(ui, &t(if is_list { "Übernehmen" } else { "Erkennen" }), !text.trim().is_empty(), &mut keep) {
                    let tx = text.clone();
                    if is_list {
                        self.groceries_from_text(&tx);
                    } else {
                        self.recipe_from_text(&tx);
                    }
                    keep = false;
                }
            }
        });
        if resp.should_close() {
            keep = false;
        }
        if keep && self.dialog.is_none() {
            self.dialog = Some(dialog);
        }
        if !keep && self.section != Section::Recipes && self.editing.is_some() {
            self.section = Section::Recipes;
        }
    }
}

/// Cancel + primary button row. Returns true when the primary button was clicked.
fn buttons(ui: &mut egui::Ui, primary: &str, enabled: bool, keep: &mut bool) -> bool {
    let p = pal(ui);
    let mut go = false;
    ui.add_space(8.0);
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        if ui.add_enabled(enabled, egui::Button::new(RichText::new(primary).color(p.on_accent).strong()).fill(p.accent)).clicked() {
            go = true;
        }
        if ui.button(t("Abbrechen")).clicked() {
            *keep = false;
        }
    });
    go
}

fn cancel_row(ui: &mut egui::Ui) -> bool {
    let mut c = false;
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        c = ui.button(t("Abbrechen")).clicked();
    });
    c
}

pub fn shortcut_grid(ui: &mut egui::Ui) {
    let p = pal(ui);
    egui::Grid::new(ui.next_auto_id()).num_columns(2).spacing([18.0, 4.0]).show(ui, |ui| {
        for (keys, what) in SHORTCUTS {
            ui.label(RichText::new(t(keys)).monospace().color(p.accent));
            ui.label(t(what));
            ui.end_row();
        }
    });
}
