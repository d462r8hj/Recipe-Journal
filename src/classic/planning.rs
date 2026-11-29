//! Shopping lists (by aisle or recipe), pantry, meal planner and menus.

use std::collections::BTreeMap;

use eframe::egui::{self, Align, Layout, Margin, RichText, Sense, Vec2};

use super::core::{self, GroceryItem, Meal, PantryItem, MEAL_SLOTS};
use super::i18n::{self, t, tf};
use super::model::{day_string, long_day, parse_day, week_start, week_title, Dialog, Model};
use super::theme::pal;
use super::widgets::*;

fn column_title(ui: &mut egui::Ui, title: &str, add: Option<&str>) -> bool {
    let mut clicked = false;
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(RichText::new(title).size(17.0).strong());
        if let Some(tip) = add {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                clicked = ui.button("+").on_hover_text(tip).clicked();
            });
        }
    });
    ui.add_space(6.0);
    rule(ui);
    ui.add_space(4.0);
    clicked
}

fn detail_header(ui: &mut egui::Ui, title: &str, subtitle: &str, tools: impl FnOnce(&mut egui::Ui)) {
    let p = pal(ui);
    egui::Frame::new().inner_margin(Margin { left: 22, right: 16, top: 10, bottom: 8 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(title).size(22.0).strong()).truncate());
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(13.0).color(p.muted));
            }
        });
        ui.horizontal_wrapped(tools);
    });
    rule(ui);
}

impl Model {
    // ---------- shopping ----------

    pub fn grocery_lists(&mut self, ui: &mut egui::Ui) {
        if column_title(ui, &t("Einkaufslisten"), Some(&t("Neue Einkaufsliste"))) {
            self.dialog = Some(Dialog::NewList(String::new()));
        }
        let mut delete = None;
        egui::Frame::new().inner_margin(Margin::symmetric(8, 0)).show(ui, |ui| {
            let can_delete = self.groceries.len() > 1;
            for l in &self.groceries {
                let open = l.items.iter().filter(|i| !i.checked).count();
                let r = nav_item(ui, "cart", &l.name, Some(open), self.selected_list.as_ref() == Some(&l.id));
                if r.clicked() {
                    self.selected_list = Some(l.id.clone());
                }
                r.context_menu(|ui| {
                    if ui.add_enabled(can_delete, egui::Button::new(t("Löschen"))).clicked() {
                        delete = Some(l.id.clone());
                    }
                });
            }
        });
        if let Some(id) = delete {
            self.groceries.retain(|l| l.id != id);
            self.selected_list = self.groceries.first().map(|l| l.id.clone());
            self.save_doc("groceries");
        }
    }

    pub fn grocery_items(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        let Some(li) = self.list_index() else {
            empty_state(ui, "cart", &t("Keine Liste"), &t("Lege links eine Einkaufsliste an."));
            return;
        };
        let list = self.groceries[li].clone();
        let open = list.items.iter().filter(|i| !i.checked).count();
        let any_done = list.items.iter().any(|i| i.checked);
        let mut remove_done = false;
        let mut to_pantry = false;
        let mut copy = false;
        let mut from_text = false;
        detail_header(ui, &list.name, &tf("%lld offen", &[&open]), |ui| {
            ui.label(RichText::new(t("Gruppieren")).color(p.muted));
            ui.selectable_value(&mut self.grocery_by_recipe, false, t("Gang"));
            ui.selectable_value(&mut self.grocery_by_recipe, true, t("Rezept"));
            ui.add_space(8.0);
            if ui.add_enabled(any_done, egui::Button::new(t("Erledigte entfernen"))).clicked() {
                remove_done = true;
            }
            if icon_button(ui, Icon::Shelf, &t("In Vorratskammer"), true).on_hover_text(t("Gekaufte Artikel in die Vorratskammer übernehmen")).clicked() {
                to_pantry = true;
            }
            if ui.button(t("Liste aus Text …")).clicked() {
                from_text = true;
            }
            if ui.button("📋").on_hover_text(t("Liste als Text kopieren")).clicked() {
                copy = true;
            }
        });
        egui::Frame::new().inner_margin(Margin::symmetric(20, 12)).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, enter) = entry(ui, &mut self.new_item, &t("Artikel hinzufügen, z. B. „2 Zitronen“"), (ui.available_width() - 120.0).max(120.0));
                let add = ui.add_enabled(!self.new_item.trim().is_empty(), egui::Button::new(t("Hinzufügen"))).clicked();
                if (enter || add) && !self.new_item.trim().is_empty() {
                    let text = std::mem::take(&mut self.new_item);
                    self.add_grocery_text(&text);
                    r.request_focus();
                }
            });
        });
        if list.items.is_empty() {
            empty_state(ui, "cart", &t("Liste ist leer"), &t("Füge Artikel hinzu oder setze in einem Rezept „Zur Einkaufsliste“. Zutaten aus der Vorratskammer werden automatisch abgehakt."));
        } else {
            let other = t("Sonstiges");
            let mut groups: BTreeMap<String, Vec<GroceryItem>> = BTreeMap::new();
            for it in list.items.iter().filter(|i| !i.checked) {
                let key = if self.grocery_by_recipe {
                    if it.recipe.is_empty() { other.clone() } else { it.recipe.clone() }
                } else {
                    i18n::aisle(&it.aisle)
                };
                groups.entry(key).or_default().push(it.clone());
            }
            let mut sections: Vec<(String, Vec<GroceryItem>)> = groups.into_iter().collect();
            let done: Vec<GroceryItem> = list.items.iter().filter(|i| i.checked).cloned().collect();
            if !done.is_empty() {
                sections.push((t("Erledigt"), done));
            }
            let mut toggle = None;
            let mut delete = None;
            egui::ScrollArea::vertical().id_salt("groceries").auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::new().inner_margin(Margin { left: 20, right: 20, top: 0, bottom: 20 }).show(ui, |ui| {
                    for (title, items) in sections {
                        ui.add_space(6.0);
                        ui.label(RichText::new(&title).size(13.0).strong().color(p.accent));
                        for it in items {
                            ui.horizontal(|ui| {
                                let r = ingredient_row(ui, &it.quantity, &it.name, it.checked, 15.0);
                                if r.clicked() {
                                    toggle = Some(it.id.clone());
                                }
                                if !it.recipe.is_empty() && !self.grocery_by_recipe {
                                    ui.label(RichText::new(&it.recipe).size(11.5).color(p.faint));
                                }
                                r.context_menu(|ui| {
                                    if ui.button(t("Löschen")).clicked() {
                                        delete = Some(it.id.clone());
                                    }
                                });
                            });
                        }
                    }
                });
            });
            if let Some(id) = toggle {
                if let Some(it) = self.groceries[li].items.iter_mut().find(|i| i.id == id) {
                    it.checked = !it.checked;
                }
                self.save_doc("groceries");
            }
            if let Some(id) = delete {
                self.groceries[li].items.retain(|i| i.id != id);
                self.save_doc("groceries");
            }
        }
        if remove_done {
            self.groceries[li].items.retain(|i| !i.checked);
            self.save_doc("groceries");
        }
        if to_pantry {
            for it in self.groceries[li].items.clone().into_iter().filter(|i| i.checked) {
                if !self.pantry.iter().any(|p| p.name.to_lowercase() == it.name.to_lowercase()) {
                    self.pantry.push(PantryItem { name: it.name, quantity: it.quantity, aisle: it.aisle, ..Default::default() });
                }
            }
            self.save_doc("pantry");
            self.say("Erledigte Artikel in die Vorratskammer übernommen");
        }
        if copy {
            let mut text = format!("{}\n", list.name);
            for it in list.items.iter().filter(|i| !i.checked) {
                let q = if it.quantity.is_empty() { String::new() } else { format!("{} ", it.quantity) };
                text.push_str(&format!("• {q}{}\n", it.name));
            }
            ui.ctx().copy_text(text);
            self.say("In die Zwischenablage kopiert");
        }
        if from_text {
            self.dialog = Some(Dialog::ListFromText { text: String::new() });
        }
    }

    // ---------- pantry ----------

    fn pantry_soon(&self) -> Vec<&PantryItem> {
        let limit = chrono::Local::now().date_naive() + chrono::Duration::days(7);
        self.pantry.iter().filter(|i| parse_day(&i.expires).is_some_and(|d| d <= limit)).collect()
    }

    fn pantry_aisle(i: &PantryItem) -> String {
        if i.aisle.is_empty() { "Sonstiges".into() } else { i.aisle.clone() }
    }

    pub fn pantry_filters(&mut self, ui: &mut egui::Ui) {
        column_title(ui, &t("Vorratskammer"), None);
        let soon = self.pantry_soon().len();
        let empty = self.pantry.iter().filter(|i| !i.in_stock).count();
        let mut aisles: Vec<String> = self.pantry.iter().map(Self::pantry_aisle).collect();
        aisles.sort();
        aisles.dedup();
        egui::Frame::new().inner_margin(Margin::symmetric(8, 0)).show(ui, |ui| {
            for (key, icon, title, n) in [
                ("Alle", "shelf", t("Alle Vorräte"), self.pantry.len()),
                ("Bald", "⚠", t("Läuft bald ab"), soon),
                ("Leer", "○", t("Aufgebraucht"), empty),
            ] {
                if nav_item(ui, icon, &title, Some(n), self.pantry_filter == key).clicked() {
                    self.pantry_filter = key.into();
                }
            }
            if !aisles.is_empty() {
                ui.add_space(8.0);
                section_label(ui, &t("Gänge"));
            }
            for a in aisles {
                let n = self.pantry.iter().filter(|i| Self::pantry_aisle(i) == a).count();
                if nav_item(ui, "▪", &i18n::aisle(&a), Some(n), self.pantry_filter == a).clicked() {
                    self.pantry_filter = a;
                }
            }
        });
    }

    pub fn pantry_items(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        detail_header(ui, &t("Vorratskammer"), "", |_| {});
        egui::Frame::new().inner_margin(Margin::symmetric(20, 12)).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, enter) = entry(ui, &mut self.new_pantry, &t("Vorrat hinzufügen, z. B. „1 kg Mehl“"), (ui.available_width() - 120.0).max(120.0));
                let add = ui.add_enabled(!self.new_pantry.trim().is_empty(), egui::Button::new(t("Hinzufügen"))).clicked();
                if (enter || add) && !self.new_pantry.trim().is_empty() {
                    let text = std::mem::take(&mut self.new_pantry);
                    self.add_pantry_text(&text);
                    r.request_focus();
                }
            });
        });
        let limit = chrono::Local::now().date_naive() + chrono::Duration::days(7);
        let mut ids: Vec<(String, String)> = self
            .pantry
            .iter()
            .filter(|i| match self.pantry_filter.as_str() {
                "Alle" => true,
                "Bald" => parse_day(&i.expires).is_some_and(|d| d <= limit),
                "Leer" => !i.in_stock,
                a => Self::pantry_aisle(i) == a,
            })
            .map(|i| (i.name.to_lowercase(), i.id.clone()))
            .collect();
        ids.sort();
        if ids.is_empty() {
            empty_state(ui, "shelf", &t("Keine Vorräte"), &t("Trage ein, was du zu Hause hast. Beim Übernehmen von Rezepten auf die Einkaufsliste wird Vorhandenes automatisch abgehakt."));
            return;
        }
        let mut changed = false;
        let mut delete = None;
        let mut shop = None;
        let today = chrono::Local::now().date_naive();
        egui::ScrollArea::both().id_salt("pantry").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(Margin { left: 20, right: 20, top: 0, bottom: 20 }).show(ui, |ui| {
                egui::Grid::new("pantry_grid").num_columns(6).striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
                    for h in ["Vorrätig", "Artikel", "Menge", "Gang", "Haltbar bis", ""] {
                        ui.label(RichText::new(t(h)).size(12.0).strong().color(p.muted));
                    }
                    ui.end_row();
                    for (_, id) in &ids {
                        let Some(i) = self.pantry.iter().position(|x| &x.id == id) else { continue };
                        let item = &mut self.pantry[i];
                        changed |= ui.checkbox(&mut item.in_stock, "").on_hover_text(t("Vorrätig")).changed();
                        let name = ui.add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut item.name));
                        if name.lost_focus() {
                            item.aisle = core::aisle(&item.name);
                            changed = true;
                        }
                        changed |= ui.add_sized([80.0, 24.0], egui::TextEdit::singleline(&mut item.quantity)).lost_focus();
                        ui.label(RichText::new(i18n::aisle(&item.aisle)).color(p.muted));
                        ui.horizontal(|ui| {
                            let soon = parse_day(&item.expires).is_some_and(|d| d <= today + chrono::Duration::days(3));
                            let r = ui.add_sized(
                                [110.0, 24.0],
                                egui::TextEdit::singleline(&mut item.expires)
                                    .hint_text(t("Datum (JJJJ-MM-TT)"))
                                    .text_color_opt(soon.then_some(p.accent)),
                            );
                            changed |= r.lost_focus();
                            if item.expires.is_empty() {
                                if ui.small_button("+7").on_hover_text(t("Datum")).clicked() {
                                    item.expires = day_string(today + chrono::Duration::days(7));
                                    changed = true;
                                }
                            } else if ui.small_button("✕").on_hover_text(t("Datum entfernen")).clicked() {
                                item.expires.clear();
                                changed = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            if icon_button(ui, Icon::Cart, "", true).on_hover_text(t("Auf die Einkaufsliste")).clicked() {
                                shop = Some(i);
                            }
                            if ui.small_button("🗑").on_hover_text(t("Löschen")).clicked() {
                                delete = Some(i);
                            }
                        });
                        ui.end_row();
                    }
                });
            });
        });
        if let Some(i) = shop {
            let it = self.pantry[i].clone();
            if let Some(li) = self.list_index() {
                self.groceries[li].items.push(GroceryItem { id: core::new_id(), name: it.name, aisle: it.aisle, ..Default::default() });
                self.save_doc("groceries");
                self.say_text(tf("%lld Artikel auf die Einkaufsliste gesetzt", &[&1]));
            }
        }
        if let Some(i) = delete {
            self.pantry.remove(i);
            changed = true;
        }
        if changed {
            self.save_doc("pantry");
        }
    }

    // ---------- meal plan ----------

    fn meals_in_week(&self, offset: i64) -> usize {
        let start = week_start(offset);
        let days: Vec<String> = (0..7).map(|d| day_string(start + chrono::Duration::days(d))).collect();
        self.meals.iter().filter(|m| days.contains(&m.date)).count()
    }

    pub fn meal_weeks(&mut self, ui: &mut egui::Ui) {
        column_title(ui, &t("Wochen"), None);
        egui::Frame::new().inner_margin(Margin::symmetric(8, 0)).show(ui, |ui| {
            for w in -2..=6 {
                let n = self.meals_in_week(w);
                if nav_item(ui, if w == 0 { "◉" } else { "📅" }, &week_title(w), Some(n), self.week_offset == w).clicked() {
                    self.week_offset = w;
                }
            }
        });
    }

    pub fn meal_plan(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        let start = week_start(self.week_offset);
        let days: Vec<chrono::NaiveDate> = (0..7).map(|d| start + chrono::Duration::days(d)).collect();
        let mut week = self.week_offset;
        let mut plan_menu = None;
        let mut shop_week = false;
        let menus: Vec<(String, String)> = self.menus.iter().map(|m| (m.id.clone(), m.name.clone())).collect();
        detail_header(ui, &week_title(self.week_offset), "", |ui| {
            if ui.button("‹").on_hover_text(t("Letzte Woche")).clicked() {
                week -= 1;
            }
            if ui.button(t("Heute")).clicked() {
                week = 0;
            }
            if ui.button("›").on_hover_text(t("Nächste Woche")).clicked() {
                week += 1;
            }
            ui.add_space(8.0);
            if icon_button(ui, Icon::Cart, &t("Woche zur Einkaufsliste"), true).on_hover_text(t("Zutaten aller Gerichte dieser Woche auf die Einkaufsliste")).clicked() {
                shop_week = true;
            }
            ui.menu_button(format!("🍽 {}", t("Menü einplanen")), |ui| {
                if menus.is_empty() {
                    ui.label(t("Noch keine Menüs"));
                }
                for (id, name) in &menus {
                    if ui.button(name).clicked() {
                        plan_menu = Some(id.clone());
                    }
                }
            })
            .response
            .on_hover_text(t("Ein Menü auf die Tage dieser Woche verteilen"));
        });
        self.week_offset = week;
        let today = chrono::Local::now().date_naive();
        let mut open = None;
        let mut remove = None;
        let mut add_for = None;
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().id_salt("meals").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(Margin::same(18)).show(ui, |ui| {
                let avail = ui.available_width();
                let cols = ((avail + 14.0) / (230.0 + 14.0)).floor().max(1.0) as usize;
                let w = (avail - 14.0 * (cols as f32 - 1.0)) / cols as f32;
                for row in days.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        for day in row {
                            let key = day_string(*day);
                            let mut meals: Vec<Meal> = self.meals.iter().filter(|m| m.date == key).cloned().collect();
                            meals.sort_by_key(|m| m.slot);
                            ui.allocate_ui(Vec2::new(w, 0.0), |ui| {
                                ui.set_width(w);
                                card(ui, *day == today, |ui| {
                                    ui.set_width(w - 30.0);
                                    ui.set_min_height(130.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(long_day(*day)).strong().color(if *day == today { p.accent } else { p.text }));
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui.small_button("+").on_hover_text(t("Gericht hinzufügen")).clicked() {
                                                add_for = Some(key.clone());
                                            }
                                        });
                                    });
                                    if meals.is_empty() {
                                        ui.label(RichText::new(t("Nichts geplant")).color(p.faint));
                                    }
                                    for meal in meals {
                                        let s = self.summary(&meal.recipe_uid).cloned();
                                        let name = s.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| meal.name.clone());
                                        let r = ui.horizontal(|ui| {
                                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                                            match &s {
                                                Some(s) => {
                                                    let tex = self.photos.get(&ctx, &s.uid, &s.photo_key, s.has_photo);
                                                    paint_photo(ui, rect, tex.as_ref(), &s.name, 6, 13.0);
                                                }
                                                None => {
                                                    ui.painter().rect_filled(rect, egui::CornerRadius::same(6), p.chip);
                                                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "🍴", egui::FontId::proportional(14.0), p.muted);
                                                }
                                            }
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 0.0;
                                                ui.label(RichText::new(t(MEAL_SLOTS[meal.slot.min(3)])).size(11.5).color(p.muted));
                                                ui.add(egui::Label::new(&name).wrap());
                                            });
                                        });
                                        let resp = r.response.interact(Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                                        if resp.clicked() && !meal.recipe_uid.is_empty() {
                                            open = Some(meal.recipe_uid.clone());
                                        }
                                        resp.context_menu(|ui| {
                                            if !meal.recipe_uid.is_empty() && ui.button(t("Rezept öffnen")).clicked() {
                                                open = Some(meal.recipe_uid.clone());
                                            }
                                            if ui.button(t("Entfernen")).clicked() {
                                                remove = Some(meal.id.clone());
                                            }
                                        });
                                    }
                                });
                            });
                        }
                    });
                    ui.add_space(14.0);
                }
            });
        });
        if let Some(date) = add_for {
            self.dialog = Some(Dialog::MealPicker { date, slot: 2, query: String::new() });
        }
        if let Some(id) = remove {
            self.meals.retain(|m| m.id != id);
            self.save_doc("meals");
        }
        if let Some(uid) = open {
            self.open(&uid);
        }
        if shop_week {
            let set: Vec<String> = days.iter().map(|d| day_string(*d)).collect();
            let uids: Vec<String> = self.meals.iter().filter(|m| set.contains(&m.date) && !m.recipe_uid.is_empty()).map(|m| m.recipe_uid.clone()).collect();
            self.add_to_groceries(&uids, 1.0);
        }
        if let Some(id) = plan_menu {
            if let Some(menu) = self.menus.iter().find(|m| m.id == id).cloned() {
                for (i, uid) in menu.recipe_uids.iter().enumerate() {
                    let day = days[i.min(days.len() - 1)];
                    let name = self.summary(uid).map(|s| s.name.clone()).unwrap_or_default();
                    self.meals.push(Meal { date: day_string(day), slot: 2, recipe_uid: uid.clone(), name, ..Default::default() });
                }
                self.save_doc("meals");
                self.say_text(tf("„%@“ eingeplant", &[&menu.name]));
            }
        }
    }

    // ---------- menus ----------

    pub fn menu_list(&mut self, ui: &mut egui::Ui) {
        if column_title(ui, &t("Menüs"), Some(&t("Neues Menü"))) {
            self.dialog = Some(Dialog::NewMenu(String::new()));
        }
        let mut delete = None;
        egui::Frame::new().inner_margin(Margin::symmetric(8, 0)).show(ui, |ui| {
            if self.menus.is_empty() {
                small_muted(ui, format!("   {}", t("Noch keine Menüs")));
            }
            for m in &self.menus {
                let r = nav_item(ui, "🍽", &m.name, Some(m.recipe_uids.len()), self.selected_menu.as_ref() == Some(&m.id));
                if r.clicked() {
                    self.selected_menu = Some(m.id.clone());
                }
                r.context_menu(|ui| {
                    if ui.button(t("Löschen")).clicked() {
                        delete = Some(m.id.clone());
                    }
                });
            }
        });
        if let Some(id) = delete {
            self.menus.retain(|m| m.id != id);
            self.selected_menu = self.menus.first().map(|m| m.id.clone());
            self.save_doc("menus");
        }
    }

    pub fn menu_detail(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        let Some(i) = self.menus.iter().position(|m| self.selected_menu.as_ref() == Some(&m.id)) else {
            empty_state(ui, "🍽", &t("Kein Menü"), &t("Lege links ein Menü an."));
            return;
        };
        let has = !self.menus[i].recipe_uids.is_empty();
        let mut add = false;
        let mut shop = false;
        let mut today = false;
        egui::Frame::new().inner_margin(Margin { left: 22, right: 16, top: 10, bottom: 8 }).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if accent_button(ui, &format!("+ {}", t("Rezept hinzufügen"))).clicked() {
                    add = true;
                }
                if icon_button(ui, Icon::Cart, &t("Zur Einkaufsliste"), has).clicked() {
                    shop = true;
                }
                if ui.add_enabled(has, egui::Button::new(format!("📅 {}", t("Heute einplanen")))).clicked() {
                    today = true;
                }
            });
        });
        rule(ui);
        let mut changed = false;
        let mut open = None;
        let mut remove = None;
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().id_salt("menu").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(Margin::same(22)).show(ui, |ui| {
                let menu = &mut self.menus[i];
                changed |= ui
                    .add(egui::TextEdit::singleline(&mut menu.name).font(egui::FontId::proportional(28.0)).frame(egui::Frame::new()).desired_width(f32::INFINITY).hint_text(t("Name")))
                    .lost_focus();
                changed |= ui
                    .add(egui::TextEdit::multiline(&mut menu.notes).frame(egui::Frame::new()).desired_rows(2).desired_width(f32::INFINITY).hint_text(t("Notizen zum Menü")).text_color(p.muted))
                    .lost_focus();
                ui.add_space(10.0);
                let uids = menu.recipe_uids.clone();
                if uids.is_empty() {
                    empty_state(ui, "🍽", &t("Leeres Menü"), &t("Füge Rezepte hinzu, z. B. Vorspeise, Hauptgang und Nachtisch."));
                }
                let avail = ui.available_width();
                let cols = ((avail + 18.0) / (180.0 + 18.0)).floor().max(1.0) as usize;
                let w = (avail - 18.0 * (cols as f32 - 1.0)) / cols as f32;
                let summaries: Vec<_> = uids.iter().filter_map(|u| self.recipes.iter().find(|s| &s.uid == u).cloned()).collect();
                for row in summaries.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;
                        for s in row {
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, w * 0.75 + 28.0), Sense::click());
                            let img = egui::Rect::from_min_size(rect.min, Vec2::new(w, w * 0.75));
                            let tex = self.photos.get(&ctx, &s.uid, &s.photo_key, s.has_photo);
                            paint_photo(ui, img, tex.as_ref(), &s.name, 12, 40.0);
                            let mut job = egui::text::LayoutJob::simple_singleline(s.name.clone(), egui::FontId::proportional(14.0), p.text);
                            job.wrap = egui::text::TextWrapping::truncate_at_width(w);
                            let g = ui.painter().layout_job(job);
                            ui.painter().galley(egui::pos2(rect.left(), img.bottom() + 6.0), g, p.text);
                            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &s.name));
                            if resp.clicked() {
                                open = Some(s.uid.clone());
                            }
                            resp.context_menu(|ui| {
                                if ui.button(t("Aus Menü entfernen")).clicked() {
                                    remove = Some(s.uid.clone());
                                }
                            });
                        }
                    });
                    ui.add_space(18.0);
                }
            });
        });
        if let Some(uid) = remove {
            self.menus[i].recipe_uids.retain(|u| u != &uid);
            changed = true;
        }
        if changed {
            self.save_doc("menus");
        }
        if let Some(uid) = open {
            self.open(&uid);
        }
        if add {
            self.dialog = Some(Dialog::MenuAddRecipe { query: String::new() });
        }
        if shop {
            let uids = self.menus[i].recipe_uids.clone();
            self.add_to_groceries(&uids, 1.0);
        }
        if today {
            let menu = self.menus[i].clone();
            let date = day_string(chrono::Local::now().date_naive());
            for uid in &menu.recipe_uids {
                let name = self.summary(uid).map(|s| s.name.clone()).unwrap_or_default();
                self.meals.push(Meal { date: date.clone(), slot: 2, recipe_uid: uid.clone(), name, ..Default::default() });
            }
            self.save_doc("meals");
            self.say_text(tf("„%@“ für heute eingeplant", &[&menu.name]));
        }
    }
}
