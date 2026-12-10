//! Groceries, pantry, meal plan, menus, share & import, settings.

use std::collections::BTreeMap;
use std::rc::Rc;

use adw::prelude::*;

use crate::core::{self, GroceryList, Meal, RecipeMenu};
use crate::i18n::{self, t, tf};
use crate::state::{Kind, State};
use crate::util::*;

fn delete_button(tip: &str, f: impl Fn() + 'static) -> gtk::Button {
    let b = icon_button("user-trash-symbolic", tip);
    b.connect_clicked(move |_| f());
    b
}

/// An entry row that hands its text to `add` on Enter or the apply button, then clears.
fn add_row(title: &str, add: impl Fn(&str) + 'static) -> adw::EntryRow {
    let row = adw::EntryRow::builder().title(title).show_apply_button(true).build();
    row.connect_apply(move |r| {
        add(&r.text());
        r.set_text("");
        r.grab_focus();
    });
    row
}

/// Search dialog over all recipes; `picked` gets the uid.
pub fn pick_recipe(st: &Rc<State>, title: &str, picked: impl Fn(String) + 'static) {
    let dialog = adw::Dialog::builder().title(title).content_width(460).content_height(560).build();
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    let b = gtk::Box::new(gtk::Orientation::Vertical, 8);
    b.set_margin_start(12);
    b.set_margin_end(12);
    b.set_margin_bottom(12);
    let search = gtk::SearchEntry::builder().placeholder_text(t("Rezepte durchsuchen")).build();
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    let sw = gtk::ScrolledWindow::builder().child(&list).vexpand(true).build();
    b.append(&search);
    b.append(&sw);
    view.set_content(Some(&b));
    dialog.set_child(Some(&view));
    let picked = Rc::new(picked);
    let fill = {
        let (st, list, dialog, picked, search) = (st.clone(), list.clone(), dialog.clone(), picked.clone(), search.clone());
        move || {
            while let Some(c) = list.first_child() {
                list.remove(&c);
            }
            let q = search.text().to_lowercase();
            for s in st.data.borrow().recipes.iter().filter(|s| q.is_empty() || s.name.to_lowercase().contains(&q)).take(200) {
                let row = adw::ActionRow::builder().title(esc(&s.name)).activatable(true).build();
                let (d, p, u) = (dialog.clone(), picked.clone(), s.uid.clone());
                row.connect_activated(move |_| {
                    p(u.clone());
                    d.close();
                });
                list.append(&row);
            }
        }
    };
    fill();
    search.connect_search_changed(move |_| fill());
    dialog.present(Some(&st.window));
    search.grab_focus();
}

// ---------- groceries ----------

pub fn groceries(st: &Rc<State>) -> adw::ToolbarView {
    let (view, header, content) = page(&t("Einkaufsliste"), 720);
    let new_list = icon_button("list-add-symbolic", &t("Neue Liste"));
    {
        let st = st.clone();
        new_list.connect_clicked(move |b| {
            let st = st.clone();
            prompt(b, &t("Neue Liste"), &t("Name"), &t("Anlegen"), "", move |name| {
                let id = core::new_id();
                st.edit_doc("groceries", |d| d.groceries.push(GroceryList { id: id.clone(), name, items: vec![] }));
                *st.selected_list.borrow_mut() = Some(id);
                st.changed(Kind::Docs);
            });
        });
    }
    header.pack_start(&new_list);
    let menu = gtk::gio::Menu::new();
    menu.append(Some(&t("Abgehakte entfernen")), Some("win.groceries-clear-checked"));
    menu.append(Some(&t("Aus Text übernehmen …")), Some("win.groceries-from-text"));
    menu.append(Some(&t("Liste löschen")), Some("win.groceries-delete-list"));
    header.pack_end(&gtk::MenuButton::builder().icon_name("view-more-symbolic").menu_model(&menu).build());

    let rebuild = {
        let (st, content) = (st.clone(), content.clone());
        move || {
            clear(&content);
            let lists = st.data.borrow().groceries.clone();
            if lists.len() > 1 {
                let names: Vec<String> = lists.iter().map(|l| l.name.clone()).collect();
                let dd = gtk::DropDown::from_strings(&names.iter().map(String::as_str).collect::<Vec<_>>());
                dd.set_halign(gtk::Align::Start);
                dd.set_selected(st.list_index().unwrap_or(0) as u32);
                let st2 = st.clone();
                dd.connect_selected_notify(move |d| {
                    let id = st2.data.borrow().groceries.get(d.selected() as usize).map(|l| l.id.clone());
                    *st2.selected_list.borrow_mut() = id;
                    let st3 = st2.clone();
                    gtk::glib::idle_add_local_once(move || st3.changed(Kind::Docs));
                });
                content.append(&dd);
            }
            let add_group = adw::PreferencesGroup::new();
            let s2 = st.clone();
            add_group.add(&add_row(&t("Artikel hinzufügen, z. B. „2 Zwiebeln“"), move |text| s2.add_grocery_text(text)));
            content.append(&add_group);

            let Some(li) = st.list_index() else {
                content.append(&empty_state("view-list-symbolic", &t("Keine Einkaufsliste"), &t("Lege eine Liste an oder setze Zutaten eines Rezepts darauf.")));
                return;
            };
            let list = lists[li].clone();
            if list.items.is_empty() {
                content.append(&empty_state("view-list-symbolic", &t("Die Liste ist leer"), &t("Füge Artikel hinzu oder setze Zutaten eines Rezepts darauf.")));
                return;
            }
            let mut by_aisle: BTreeMap<(bool, String), Vec<_>> = BTreeMap::new();
            for item in &list.items {
                by_aisle.entry((item.checked, item.aisle.clone())).or_default().push(item.clone());
            }
            for ((checked, aisle), items) in by_aisle {
                let title = if checked { t("Erledigt") } else { i18n::aisle(&aisle) };
                let g = adw::PreferencesGroup::builder().title(esc(&title)).build();
                for item in items {
                    let row = adw::ActionRow::builder().title(esc(&item.name)).build();
                    if !item.quantity.is_empty() {
                        row.set_subtitle(&esc(&item.quantity));
                    }
                    if !item.recipe.is_empty() {
                        row.set_tooltip_text(Some(&item.recipe));
                    }
                    let c = gtk::CheckButton::builder().active(item.checked).valign(gtk::Align::Center).build();
                    row.add_prefix(&c);
                    row.set_activatable_widget(Some(&c));
                    let (st2, id) = (st.clone(), item.id.clone());
                    c.connect_toggled(move |c| {
                        let on = c.is_active();
                        let (st3, id) = (st2.clone(), id.clone());
                        // after the click has finished: the row moves to another group
                        gtk::glib::idle_add_local_once(move || {
                            st3.edit_doc("groceries", |d| {
                                if let Some(i) = d.groceries[li].items.iter_mut().find(|x| x.id == id) {
                                    i.checked = on;
                                }
                            })
                        });
                    });
                    let (st2, id) = (st.clone(), item.id.clone());
                    row.add_suffix(&delete_button(&t("Entfernen"), move || st2.edit_doc("groceries", |d| d.groceries[li].items.retain(|x| x.id != id))));
                    g.add(&row);
                }
                content.append(&g);
            }
        }
    };
    rebuild();
    st.on(Kind::Docs, rebuild);
    view
}

// ---------- pantry ----------

pub fn pantry(st: &Rc<State>) -> adw::ToolbarView {
    let (view, _, content) = page(&t("Vorratskammer"), 720);
    let rebuild = {
        let (st, content) = (st.clone(), content.clone());
        move || {
            clear(&content);
            let g = adw::PreferencesGroup::new();
            let s2 = st.clone();
            g.add(&add_row(&t("Vorrat hinzufügen, z. B. „500 g Mehl“"), move |text| s2.add_pantry_text(text)));
            content.append(&g);
            let items = st.data.borrow().pantry.clone();
            if items.is_empty() {
                content.append(&empty_state("view-grid-symbolic", &t("Die Vorratskammer ist leer"), &t("Trage ein, was du zu Hause hast.")));
                return;
            }
            let mut by_aisle: BTreeMap<String, Vec<_>> = BTreeMap::new();
            for item in items {
                by_aisle.entry(item.aisle.clone()).or_default().push(item);
            }
            for (aisle, items) in by_aisle {
                let g = adw::PreferencesGroup::builder().title(esc(&i18n::aisle(&aisle))).build();
                for item in items {
                    let mut sub = vec![];
                    if !item.quantity.is_empty() {
                        sub.push(item.quantity.clone());
                    }
                    if !item.expires.is_empty() {
                        sub.push(tf("haltbar bis %@", &[&item.expires]));
                    }
                    let row = adw::ActionRow::builder().title(esc(&item.name)).subtitle(esc(&sub.join(" · "))).build();
                    let sw = gtk::Switch::builder().active(item.in_stock).valign(gtk::Align::Center).tooltip_text(t("Vorrätig")).build();
                    let (st2, id) = (st.clone(), item.id.clone());
                    sw.connect_active_notify(move |s| {
                        let on = s.is_active();
                        let id = id.clone();
                        st2.edit_doc("pantry", |d| {
                            if let Some(i) = d.pantry.iter_mut().find(|x| x.id == id) {
                                i.in_stock = on;
                            }
                        });
                    });
                    row.add_suffix(&sw);
                    let (st2, id) = (st.clone(), item.id.clone());
                    row.add_suffix(&delete_button(&t("Entfernen"), move || st2.edit_doc("pantry", |d| d.pantry.retain(|x| x.id != id))));
                    g.add(&row);
                }
                content.append(&g);
            }
        }
    };
    rebuild();
    st.on(Kind::Docs, rebuild);
    view
}

// ---------- meal plan ----------

pub fn meals(st: &Rc<State>) -> adw::ToolbarView {
    let (view, header, content) = page(&t("Speiseplaner"), 820);
    let prev = icon_button("go-previous-symbolic", &t("Vorherige Woche"));
    let today = gtk::Button::with_label(&t("Heute"));
    let next = icon_button("go-next-symbolic", &t("Nächste Woche"));
    let nav = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    nav.add_css_class("linked");
    nav.append(&prev);
    nav.append(&today);
    nav.append(&next);
    header.pack_start(&nav);
    let to_list = gtk::Button::with_label(&t("Auf die Einkaufsliste"));
    to_list.set_tooltip_text(Some(&t("Zutaten aller Rezepte dieser Woche auf die Einkaufsliste")));
    header.pack_end(&to_list);
    for (b, d) in [(&prev, -1i64), (&today, 0), (&next, 1)] {
        let st = st.clone();
        b.connect_clicked(move |_| {
            st.week_offset.set(if d == 0 { 0 } else { st.week_offset.get() + d });
            st.changed(Kind::Docs);
        });
    }
    {
        let st = st.clone();
        to_list.connect_clicked(move |_| {
            let start = week_start(st.week_offset.get());
            let days: Vec<String> = (0..7).map(|i| day_string(start + chrono::Duration::days(i))).collect();
            let uids: Vec<String> = st.data.borrow().meals.iter().filter(|m| days.contains(&m.date) && !m.recipe_uid.is_empty()).map(|m| m.recipe_uid.clone()).collect();
            if uids.is_empty() {
                st.say("In dieser Woche sind keine Rezepte geplant");
            } else {
                st.add_to_groceries(&uids, 1.0);
            }
        });
    }
    let rebuild = {
        let (st, content) = (st.clone(), content.clone());
        move || {
            clear(&content);
            let offset = st.week_offset.get();
            content.append(&label(&week_title(offset), &["ds-title2"]));
            let start = week_start(offset);
            let meals = st.data.borrow().meals.clone();
            for i in 0..7 {
                let day = start + chrono::Duration::days(i);
                let ds = day_string(day);
                let g = adw::PreferencesGroup::builder().title(esc(&day_title(day))).build();
                if day == chrono::Local::now().date_naive() {
                    g.add_css_class("today");
                }
                let add = icon_button("list-add-symbolic", &t("Gericht planen"));
                {
                    let (st2, ds) = (st.clone(), ds.clone());
                    add.connect_clicked(move |_| {
                        let (st3, ds) = (st2.clone(), ds.clone());
                        pick_recipe(&st2, &t("Gericht planen"), move |uid| {
                            let name = st3.summary(&uid).map(|s| s.name).unwrap_or_default();
                            let ds = ds.clone();
                            st3.edit_doc("meals", |d| d.meals.push(Meal { date: ds, slot: 2, recipe_uid: uid, name, ..Default::default() }));
                        });
                    });
                }
                g.set_header_suffix(Some(&add));
                let mut day_meals: Vec<&Meal> = meals.iter().filter(|m| m.date == ds).collect();
                day_meals.sort_by_key(|m| m.slot);
                for m in day_meals {
                    let name = if m.recipe_uid.is_empty() { m.name.clone() } else { st.summary(&m.recipe_uid).map(|s| s.name).unwrap_or_else(|| m.name.clone()) };
                    let row = adw::ActionRow::builder().title(esc(&name)).subtitle(t(core::MEAL_SLOTS.get(m.slot).copied().unwrap_or("Abendessen"))).build();
                    if !m.recipe_uid.is_empty() {
                        row.set_activatable(true);
                        let (st2, u) = (st.clone(), m.recipe_uid.clone());
                        row.connect_activated(move |_| st2.open(&u));
                        row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
                    }
                    let (st2, id) = (st.clone(), m.id.clone());
                    row.add_suffix(&delete_button(&t("Entfernen"), move || st2.edit_doc("meals", |d| d.meals.retain(|x| x.id != id))));
                    g.add(&row);
                }
                content.append(&g);
            }
        }
    };
    rebuild();
    st.on(Kind::Docs, rebuild.clone());
    st.on(Kind::Recipes, rebuild);
    view
}

// ---------- menus ----------

pub fn menus(st: &Rc<State>) -> adw::ToolbarView {
    let (view, header, content) = page(&t("Menüs"), 720);
    let new_menu = icon_button("list-add-symbolic", &t("Neues Menü"));
    {
        let st = st.clone();
        new_menu.connect_clicked(move |b| {
            let st = st.clone();
            prompt(b, &t("Neues Menü"), &t("Name"), &t("Anlegen"), "", move |name| {
                let id = core::new_id();
                st.edit_doc("menus", |d| d.menus.push(RecipeMenu { id: id.clone(), name, ..Default::default() }));
                *st.selected_menu.borrow_mut() = Some(id);
                st.changed(Kind::Docs);
            });
        });
    }
    header.pack_start(&new_menu);
    let rebuild = {
        let (st, content) = (st.clone(), content.clone());
        move || {
            clear(&content);
            let menus = st.data.borrow().menus.clone();
            if menus.is_empty() {
                content.append(&empty_state("view-list-symbolic", &t("Keine Menüs"), &t("Fasse Rezepte zu einem Menü zusammen, etwa für ein Fest.")));
                return;
            }
            for m in menus {
                let g = adw::PreferencesGroup::builder().title(esc(&m.name)).build();
                if !m.notes.is_empty() {
                    g.set_description(Some(&esc(&m.notes)));
                }
                let actions = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                let add = icon_button("list-add-symbolic", &t("Rezept hinzufügen"));
                {
                    let (st2, id) = (st.clone(), m.id.clone());
                    add.connect_clicked(move |_| {
                        let (st3, id) = (st2.clone(), id.clone());
                        pick_recipe(&st2, &t("Rezept hinzufügen"), move |uid| {
                            let id = id.clone();
                            st3.edit_doc("menus", |d| {
                                if let Some(m) = d.menus.iter_mut().find(|x| x.id == id) {
                                    if !m.recipe_uids.contains(&uid) {
                                        m.recipe_uids.push(uid);
                                    }
                                }
                            });
                        });
                    });
                }
                actions.append(&add);
                let shop = icon_button("view-list-symbolic", &t("Auf die Einkaufsliste"));
                {
                    let (st2, uids) = (st.clone(), m.recipe_uids.clone());
                    shop.connect_clicked(move |_| st2.add_to_groceries(&uids, 1.0));
                }
                actions.append(&shop);
                let (st2, id, name) = (st.clone(), m.id.clone(), m.name.clone());
                actions.append(&delete_button(&t("Menü löschen"), move || {
                    let (st3, id) = (st2.clone(), id.clone());
                    st2.ask(&tf("„%@“ löschen?", &[&name]), "", &t("Löschen"), true, move || st3.edit_doc("menus", |d| d.menus.retain(|x| x.id != id)));
                }));
                g.set_header_suffix(Some(&actions));
                if m.recipe_uids.is_empty() {
                    g.add(&adw::ActionRow::builder().title(t("Noch keine Rezepte")).build());
                }
                for uid in &m.recipe_uids {
                    let name = st.summary(uid).map(|s| s.name).unwrap_or_else(|| t("Gelöschtes Rezept"));
                    let row = adw::ActionRow::builder().title(esc(&name)).activatable(true).build();
                    let (st2, u) = (st.clone(), uid.clone());
                    row.connect_activated(move |_| st2.open(&u));
                    let (st2, u, id) = (st.clone(), uid.clone(), m.id.clone());
                    row.add_suffix(&delete_button(&t("Entfernen"), move || {
                        st2.edit_doc("menus", |d| {
                            if let Some(m) = d.menus.iter_mut().find(|x| x.id == id) {
                                m.recipe_uids.retain(|x| x != &u);
                            }
                        })
                    }));
                    g.add(&row);
                }
                content.append(&g);
            }
        }
    };
    rebuild();
    st.on(Kind::Docs, rebuild.clone());
    st.on(Kind::Recipes, rebuild);
    view
}

// ---------- share & import ----------

pub fn share(st: &Rc<State>) -> adw::ToolbarView {
    let (view, _, content) = page(&t("Teilen & Import"), 720);

    let web = adw::PreferencesGroup::builder().title(t("Aus dem Web")).description(t("Füge den Link einer Rezeptseite ein. Titel, Zutaten, Schritte und Foto werden übernommen.")).build();
    let url = adw::EntryRow::builder().title(t("Link zum Rezept")).show_apply_button(true).build();
    {
        let st = st.clone();
        url.connect_apply(move |e| {
            let u = e.text().trim().to_string();
            if u.is_empty() {
                return;
            }
            st.say("Lade Seite …");
            let e = e.clone();
            st.web_import(&u, move |st, r| match r {
                Ok(r) => {
                    e.set_text("");
                    st.say("Bitte prüfen: Titel, Zutaten und Schritte wurden erkannt");
                    crate::recipes::edit(st, r, true);
                }
                Err(err) => {
                    let msg = if err.starts_with("Auf dieser Seite") { t(&err) } else { tf("Seite konnte nicht geladen werden: %@", &[&err]) };
                    st.say_text(&msg);
                }
            });
        });
    }
    web.add(&url);
    content.append(&web);

    let text = adw::PreferencesGroup::builder().title(t("Aus Text")).build();
    let paste = adw::ActionRow::builder().title(t("Rezept aus der Zwischenablage")).subtitle(t("Titel, Zutaten und Schritte werden erkannt")).build();
    let pb = gtk::Button::with_label(&t("Einfügen"));
    pb.set_valign(gtk::Align::Center);
    {
        let st = st.clone();
        pb.connect_clicked(move |b| {
            let st = st.clone();
            b.clipboard().read_text_async(None::<&gtk::gio::Cancellable>, move |res| {
                let text = res.ok().flatten().map(|s| s.to_string()).unwrap_or_default();
                if let Some(r) = st.recipe_from_text(&text) {
                    st.say("Bitte prüfen: Titel, Zutaten und Schritte wurden erkannt");
                    crate::recipes::edit(&st, r, true);
                }
            });
        });
    }
    paste.add_suffix(&pb);
    text.add(&paste);
    content.append(&text);

    let files = adw::PreferencesGroup::builder()
        .title(t("Dateien importieren"))
        .description(t("Paprika (.paprikarecipes), schema.org JSON, Nextcloud-Kochbuch (ZIP), Markdown, Cooklang und weitere."))
        .build();
    for (title, folder) in [("Dateien wählen …", false), ("Ordner importieren …", true)] {
        let row = adw::ActionRow::builder().title(t(title)).activatable(true).build();
        row.add_suffix(&gtk::Image::from_icon_name("document-open-symbolic"));
        let st = st.clone();
        row.connect_activated(move |_| st.choose_import(folder));
        files.add(&row);
    }
    content.append(&files);

    let export = adw::PreferencesGroup::builder().title(t("Alle Rezepte exportieren")).build();
    for (id, title, detail) in core::EXPORT_FORMATS {
        let row = adw::ActionRow::builder().title(t(title)).subtitle(t(detail)).activatable(true).build();
        row.add_suffix(&gtk::Image::from_icon_name("document-save-symbolic"));
        let st = st.clone();
        row.connect_activated(move |_| {
            let name = st.cookbook_name();
            st.export(vec![], &name, id);
        });
        export.add(&row);
    }
    content.append(&export);
    view
}

// ---------- settings ----------

pub fn settings(st: &Rc<State>) -> adw::ToolbarView {
    let (view, _, content) = page(&t("Einstellungen"), 720);
    let rebuild = {
        let (st, content) = (st.clone(), content.clone());
        move || {
            clear(&content);
            let status = st.data.borrow().status.clone();
            let book = adw::PreferencesGroup::builder().title(t("Kochbuch")).build();
            let dir = status.dir.clone().unwrap_or_default();
            let row = adw::ActionRow::builder().title(esc(&st.cookbook_name())).subtitle(esc(&dir)).build();
            row.set_subtitle_selectable(true);
            if !dir.is_empty() {
                let open = icon_button("folder-symbolic", &t("Im Dateimanager zeigen"));
                let d = dir.clone();
                open.connect_clicked(move |_| {
                    let _ = gtk::gio::AppInfo::launch_default_for_uri(&gtk::gio::File::for_path(&d).uri(), None::<&gtk::gio::AppLaunchContext>);
                });
                row.add_suffix(&open);
            }
            book.add(&row);
            if let Some(last) = &status.last_sync {
                book.add(&adw::ActionRow::builder().title(t("Zuletzt synchronisiert")).subtitle(esc(last)).build());
            }
            let actions = adw::ActionRow::builder().title(t("Anderen Ordner wählen …")).subtitle(t("Rezepte in einem Ordner von Nextcloud, Syncthing oder Dropbox teilen sich alle Geräte.")).build();
            let choose = gtk::Button::with_label(&t("Wählen …"));
            choose.set_valign(gtk::Align::Center);
            {
                let st = st.clone();
                choose.connect_clicked(move |_| st.choose_cookbook(false));
            }
            actions.add_suffix(&choose);
            book.add(&actions);
            let sync = adw::ActionRow::builder().title(t("Jetzt neu einlesen")).build();
            let sb = gtk::Button::with_label(&t("Neu einlesen"));
            sb.set_valign(gtk::Align::Center);
            {
                let st = st.clone();
                sb.connect_clicked(move |_| st.rescan());
            }
            sync.add_suffix(&sb);
            book.add(&sync);
            content.append(&book);

            let others: Vec<_> = status.cookbooks.iter().filter(|c| Some(&c.path) != status.dir.as_ref()).cloned().collect();
            if !others.is_empty() {
                let g = adw::PreferencesGroup::builder().title(t("Andere Kochbücher")).build();
                for c in others {
                    let row = adw::ActionRow::builder().title(esc(&c.name)).subtitle(esc(&c.path)).build();
                    let open = gtk::Button::with_label(&t("Öffnen"));
                    open.set_valign(gtk::Align::Center);
                    let (st2, p) = (st.clone(), c.path.clone());
                    open.connect_clicked(move |_| st2.open_cookbook(&p, false));
                    row.add_suffix(&open);
                    let (st2, p) = (st.clone(), c.path.clone());
                    row.add_suffix(&delete_button(&t("Aus der Liste entfernen"), move || st2.forget_cookbook(&p)));
                    g.add(&row);
                }
                content.append(&g);
            }

            let fmt = adw::PreferencesGroup::builder().title(t("Speicherformat")).build();
            let current = st.data.borrow().settings.storage_format.clone();
            let names: Vec<String> = core::STORAGE_FORMATS.iter().map(|f| t(f.1)).collect();
            let combo = adw::ComboRow::builder().title(t("Neue und geänderte Rezepte speichern als")).model(&gtk::StringList::new(&names.iter().map(String::as_str).collect::<Vec<_>>())).build();
            combo.set_selected(core::STORAGE_FORMATS.iter().position(|f| f.0 == current).unwrap_or(0) as u32);
            if let Some(f) = core::STORAGE_FORMATS.iter().find(|f| f.0 == current) {
                combo.set_subtitle(&esc(&t(f.2)));
            }
            {
                let st = st.clone();
                combo.connect_selected_notify(move |c| {
                    let id = core::STORAGE_FORMATS[c.selected() as usize].0;
                    let st2 = st.clone();
                    st.ask(&t("Vorhandene Rezepte umwandeln?"), &t("Neue und geänderte Rezepte werden im gewählten Format gespeichert. Sollen auch alle vorhandenen Rezepte umgewandelt werden?"), &t("Alle umwandeln"), false, move || st2.set_storage_format(id, true));
                    st.set_storage_format(id, false);
                });
            }
            fmt.add(&combo);
            content.append(&fmt);

            let general = adw::PreferencesGroup::builder().title(t("Allgemein")).build();
            let langs = [t("Wie das System"), "Deutsch".to_string(), "English".to_string()];
            let lang = adw::ComboRow::builder().title(t("Sprache")).model(&gtk::StringList::new(&langs.iter().map(String::as_str).collect::<Vec<_>>())).build();
            lang.set_selected(match st.prefs.borrow().lang.as_deref() {
                Some("de") => 1,
                Some("en") => 2,
                _ => 0,
            });
            {
                let st = st.clone();
                lang.connect_selected_notify(move |c| {
                    let st = st.clone();
                    let sel = c.selected();
                    gtk::glib::idle_add_local_once(move || st.set_lang(match sel {
                        1 => Some("de"),
                        2 => Some("en"),
                        _ => None,
                    }));
                });
            }
            general.add(&lang);
            let trash_n = st.data.borrow().trash.len();
            let trash = adw::ActionRow::builder().title(t("Papierkorb leeren")).subtitle(tf("%lld Rezepte", &[&trash_n])).build();
            let tb = gtk::Button::with_label(&t("Leeren"));
            tb.add_css_class("destructive-action");
            tb.set_valign(gtk::Align::Center);
            tb.set_sensitive(trash_n > 0);
            {
                let st = st.clone();
                tb.connect_clicked(move |_| {
                    let st2 = st.clone();
                    st.ask(&t("Papierkorb leeren?"), &t("Das kann nicht rückgängig gemacht werden."), &t("Leeren"), true, move || st2.purge(None));
                });
            }
            trash.add_suffix(&tb);
            general.add(&trash);
            content.append(&general);
        }
    };
    rebuild();
    st.on(Kind::All, rebuild);
    view
}
