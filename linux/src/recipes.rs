//! Recipes: list with search and sort beside the recipe page; editor; cooking mode.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::core::{self, Recipe, Step, TimerHint};
use crate::i18n::{t, tf};
use crate::state::{factor_label, photo_texture, photo_texture_b64, Filter, Kind, Sort, State};
use crate::util::*;

const FACTORS: [f64; 6] = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0];

pub fn page(st: &Rc<State>) -> adw::ToolbarView {
    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    let title = adw::WindowTitle::new(&t("Rezepte"), "");
    header.set_title_widget(Some(&title));
    let new = icon_button("list-add-symbolic", &t("Neues Rezept"));
    new.set_action_name(Some("win.new-recipe"));
    header.pack_start(&new);
    let sort_model = gtk::StringList::new(&Sort::ALL.map(|s| s.label()).iter().map(String::as_str).collect::<Vec<_>>());
    let sort = gtk::DropDown::builder().model(&sort_model).tooltip_text(t("Sortieren")).build();
    sort.set_selected(Sort::ALL.iter().position(|s| *s == st.prefs.borrow().sort).unwrap_or(0) as u32);
    {
        let st = st.clone();
        sort.connect_selected_notify(move |d| st.set_sort(Sort::ALL[d.selected() as usize % 4]));
    }
    header.pack_end(&sort);
    view.add_top_bar(&header);

    // list on the left
    let search = gtk::SearchEntry::builder().placeholder_text(t("Rezepte durchsuchen")).margin_start(8).margin_end(8).margin_top(8).margin_bottom(4).build();
    search.set_widget_name("recipe-search");
    {
        let st = st.clone();
        search.connect_search_changed(move |s| st.set_search(&s.text()));
    }
    let list = gtk::ListBox::new();
    list.add_css_class("navigation-sidebar");
    let list_scroll = gtk::ScrolledWindow::builder().child(&list).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
    let left = gtk::Box::new(gtk::Orientation::Vertical, 0);
    left.append(&search);
    left.append(&list_scroll);
    left.set_size_request(260, -1);

    // the recipe on the right
    let detail = gtk::Box::new(gtk::Orientation::Vertical, 0);
    detail.set_hexpand(true);
    let paned = gtk::Paned::builder().orientation(gtk::Orientation::Horizontal).start_child(&left).end_child(&detail).position(320).shrink_start_child(false).build();
    view.set_content(Some(&paned));

    let suppress = Rc::new(Cell::new(false));
    {
        let (st, suppress) = (st.clone(), suppress.clone());
        list.connect_row_selected(move |_, row| {
            if suppress.get() {
                return;
            }
            if let Some(row) = row {
                st.select(&row.widget_name());
            }
        });
    }
    let shown: Rc<RefCell<(Option<String>, String, f64)>> = Rc::new(RefCell::new((None, String::new(), 0.0)));
    let rebuild = {
        let (st, list, detail, title, suppress) = (st.clone(), list.clone(), detail.clone(), title.clone(), suppress.clone());
        move || {
            title.set_title(&st.filter.borrow().title());
            let visible = st.visible();
            title.set_subtitle(&tf("%lld Rezepte", &[&visible.len()]));
            suppress.set(true);
            while let Some(c) = list.first_child() {
                list.remove(&c);
            }
            let sel = st.selected.borrow().clone();
            let pinned = st.data.borrow().settings.pinned.clone();
            for s in &visible {
                let row = gtk::ListBoxRow::new();
                row.set_widget_name(&s.uid);
                let b = gtk::Box::new(gtk::Orientation::Vertical, 2);
                b.set_margin_top(4);
                b.set_margin_bottom(4);
                let name = if pinned.contains(&s.uid) { format!("📌 {}", s.name) } else { s.name.clone() };
                b.append(&label(&name, &[]));
                let mut meta = vec![];
                if s.rating > 0 {
                    meta.push("★".repeat(s.rating.clamp(0, 5) as usize));
                }
                if !s.total_time.is_empty() {
                    meta.push(s.total_time.clone());
                }
                if let Some(c) = s.categories.first() {
                    meta.push(c.clone());
                }
                if !meta.is_empty() {
                    b.append(&label(&meta.join(" · "), &["ds-caption", "ds-text-secondary"]));
                }
                row.set_child(Some(&b));
                list.append(&row);
                if sel.as_deref() == Some(s.uid.as_str()) {
                    list.select_row(Some(&row));
                }
            }
            if visible.is_empty() {
                let q = st.search.borrow().clone();
                let (h, m) = if q.trim().is_empty() {
                    (t("Keine Rezepte"), t("Lege ein Rezept an oder importiere welche."))
                } else {
                    (t("Keine Treffer"), tf("Nichts gefunden für „%@“", &[&q]))
                };
                let row = gtk::ListBoxRow::builder().selectable(false).activatable(false).build();
                let b = gtk::Box::new(gtk::Orientation::Vertical, 4);
                b.set_margin_top(24);
                b.append(&label(&h, &["ds-headline"]));
                b.append(&label(&m, &["ds-callout", "ds-text-secondary"]));
                row.set_child(Some(&b));
                list.append(&row);
            }
            suppress.set(false);

            // rebuild the recipe page only if the recipe, its file or the scaling changed
            let hash = sel.as_ref().and_then(|u| st.summary(u)).map(|s| s.hash).unwrap_or_default();
            let key = (sel.clone(), hash, st.factor.get());
            if *shown.borrow() != key || detail.first_child().is_none() {
                *shown.borrow_mut() = key;
                clear(&detail);
                detail.append(&match sel {
                    Some(uid) if st.in_trash(&uid) => trash_detail(&st, &uid),
                    Some(uid) => recipe_detail(&st, &uid),
                    None => empty_state("text-x-generic-symbolic", &t("Kein Rezept ausgewählt"), "").upcast(),
                });
            }
        }
    };
    rebuild();
    st.on(Kind::Recipes, rebuild);
    view
}

fn trash_detail(st: &Rc<State>, uid: &str) -> gtk::Widget {
    let s = st.summary(uid).unwrap_or_default();
    let page = empty_state("user-trash-symbolic", &s.name, &t("Dieses Rezept liegt im Papierkorb."));
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    b.set_halign(gtk::Align::Center);
    let restore = gtk::Button::with_label(&t("Wiederherstellen"));
    restore.add_css_class("pill");
    restore.add_css_class("suggested-action");
    let del = gtk::Button::with_label(&t("Endgültig löschen"));
    del.add_css_class("pill");
    del.add_css_class("destructive-action");
    {
        let (st, u) = (st.clone(), uid.to_string());
        restore.connect_clicked(move |_| st.restore(&u));
    }
    {
        let (st, u, name) = (st.clone(), uid.to_string(), s.name.clone());
        del.connect_clicked(move |_| {
            let (st2, u) = (st.clone(), u.clone());
            st.ask(&tf("„%@“ endgültig löschen?", &[&name]), &t("Das kann nicht rückgängig gemacht werden."), &t("Löschen"), true, move || st2.purge(Some(&u)));
        });
    }
    b.append(&restore);
    b.append(&del);
    page.set_child(Some(&b));
    page.upcast()
}

/// Scaled ingredient lines: heading, gap or (quantity, rest).
enum IngLine {
    Heading(String),
    Gap,
    Item(String, String),
}

fn ingredient_lines(text: &str, factor: f64) -> Vec<IngLine> {
    core::scaled(text, factor)
        .lines()
        .map(|raw| {
            let line = raw.trim();
            if line.is_empty() {
                IngLine::Gap
            } else if core::is_heading(line) {
                IngLine::Heading(line.trim_end_matches(':').to_string())
            } else {
                let (q, r) = core::split_quantity(line);
                IngLine::Item(q, r)
            }
        })
        .collect()
}

fn steps_with_timers(text: &str) -> Vec<(Step, Vec<TimerHint>)> {
    core::steps(text)
        .into_iter()
        .map(|s| {
            let hints = if s.heading { vec![] } else { core::timers(&s.text) };
            (s, hints)
        })
        .collect()
}

fn recipe_detail(st: &Rc<State>, uid: &str) -> gtk::Widget {
    let Some(r) = st.recipe(uid) else {
        return empty_state("dialog-warning-symbolic", &t("Rezept nicht gefunden"), "").upcast();
    };
    let factor = st.factor.get();
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);

    // toolbar
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bar.set_margin_top(6);
    bar.set_margin_bottom(6);
    bar.set_margin_start(12);
    bar.set_margin_end(12);
    let cook = gtk::Button::builder().label(t("Kochen")).tooltip_text(t("Kochmodus (F11)")).build();
    cook.add_css_class("suggested-action");
    cook.set_action_name(Some("win.cook"));
    bar.append(&cook);
    let edit = icon_button("document-edit-symbolic", &t("Bearbeiten (Strg+E)"));
    edit.set_action_name(Some("win.edit-recipe"));
    bar.append(&edit);
    let fav = icon_button(if r.on_favorites { "starred-symbolic" } else { "non-starred-symbolic" }, &t("Favorit"));
    {
        let (st, u) = (st.clone(), uid.to_string());
        fav.connect_clicked(move |_| st.toggle_favorite(&u));
    }
    bar.append(&fav);
    let groceries = icon_button("list-add-symbolic", &t("Auf die Einkaufsliste"));
    {
        let (st, u) = (st.clone(), uid.to_string());
        groceries.connect_clicked(move |_| st.add_to_groceries(std::slice::from_ref(&u), st.factor.get()));
    }
    bar.append(&groceries);
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    bar.append(&spacer);
    let fmodel = gtk::StringList::new(&FACTORS.map(factor_label).iter().map(String::as_str).collect::<Vec<_>>());
    let scale = gtk::DropDown::builder().model(&fmodel).tooltip_text(t("Menge anpassen")).build();
    scale.set_selected(FACTORS.iter().position(|f| *f == factor).unwrap_or(1) as u32);
    {
        let st = st.clone();
        scale.connect_selected_notify(move |d| {
            st.factor.set(FACTORS[d.selected() as usize]);
            st.changed(Kind::Recipes);
        });
    }
    bar.append(&scale);
    let menu = gio::Menu::new();
    let pinned = st.data.borrow().settings.pinned.iter().any(|p| p == uid);
    menu.append(Some(&t(if pinned { "Nicht mehr anheften" } else { "Anheften" })), Some("win.pin"));
    menu.append(Some(&t("Exportieren …")), Some("win.export-recipe"));
    menu.append(Some(&t("In den Papierkorb")), Some("win.trash"));
    let more = gtk::MenuButton::builder().icon_name("view-more-symbolic").menu_model(&menu).tooltip_text(t("Mehr")).build();
    more.add_css_class("flat");
    bar.append(&more);
    outer.append(&bar);
    outer.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
    content.set_margin_top(18);
    content.set_margin_bottom(32);
    content.set_margin_start(18);
    content.set_margin_end(18);
    let clamp = adw::Clamp::builder().maximum_size(760).child(&content).build();
    let scroll = gtk::ScrolledWindow::builder().child(&clamp).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
    outer.append(&scroll);

    if let Some(tex) = photo_texture(uid) {
        let pic = gtk::Picture::for_paintable(&tex);
        pic.set_content_fit(gtk::ContentFit::Cover);
        pic.set_height_request(260);
        pic.add_css_class("card");
        pic.set_overflow(gtk::Overflow::Hidden);
        content.append(&pic);
    }
    content.append(&label(&r.name, &["ds-title2"]));

    // rating
    let stars = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    for i in 1..=5i64 {
        let b = icon_button(if i <= r.rating { "starred-symbolic" } else { "non-starred-symbolic" }, &tf("%lld Sterne", &[&i]));
        if i <= r.rating {
            b.add_css_class("ds-warning");
        }
        let (st, u, current) = (st.clone(), uid.to_string(), r.rating);
        b.connect_clicked(move |_| st.set_rating(&u, if current == i { 0 } else { i }));
        stars.append(&b);
    }
    if !r.categories.is_empty() {
        let c = label(&r.categories.join(" · "), &["ds-callout", "ds-text-secondary"]);
        c.set_margin_start(12);
        stars.append(&c);
    }
    content.append(&stars);

    // facts
    let facts = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).max_children_per_line(6).column_spacing(24).row_spacing(8).build();
    for (k, v) in [("Portionen", &r.servings), ("Vorbereitung", &r.prep_time), ("Kochzeit", &r.cook_time), ("Gesamtzeit", &r.total_time), ("Schwierigkeit", &r.difficulty)] {
        if v.trim().is_empty() {
            continue;
        }
        let v = if k == "Portionen" && factor != 1.0 { format!("{} × {}", v.trim(), factor_label(factor)) } else { v.trim().to_string() };
        let b = gtk::Box::new(gtk::Orientation::Vertical, 0);
        b.append(&label(&t(k), &["ds-caption", "ds-text-secondary"]));
        b.append(&label(&v, &["ds-headline"]));
        facts.insert(&b, -1);
    }
    content.append(&facts);

    // ingredients to tick off
    if !r.ingredients.trim().is_empty() {
        content.append(&label(&t("Zutaten"), &["ds-title3"]));
        let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        for line in ingredient_lines(&r.ingredients, factor) {
            match line {
                IngLine::Heading(h) => {
                    let l = label(&h, &["ds-headline"]);
                    l.set_margin_top(8);
                    list.append(&l);
                }
                IngLine::Gap => list.append(&gtk::Box::new(gtk::Orientation::Vertical, 4)),
                IngLine::Item(q, rest) => {
                    let text = if q.is_empty() { esc(&rest) } else { format!("<b>{}</b> {}", esc(&q), esc(&rest)) };
                    let l = gtk::Label::new(None);
                    l.set_markup(&text);
                    l.set_wrap(true);
                    l.set_xalign(0.0);
                    let c = gtk::CheckButton::new();
                    c.set_child(Some(&l));
                    let l2 = l.clone();
                    c.connect_toggled(move |c| l2.set_opacity(if c.is_active() { 0.45 } else { 1.0 }));
                    list.append(&c);
                }
            }
        }
        content.append(&list);
    }

    // steps with timers
    let steps = steps_with_timers(&r.directions);
    if !steps.is_empty() {
        content.append(&label(&t("Zubereitung"), &["ds-title3"]));
        for (s, hints) in steps {
            if s.heading {
                let l = label(&s.text, &["ds-headline"]);
                l.set_margin_top(6);
                content.append(&l);
                continue;
            }
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            let n = label(&s.number.to_string(), &["ds-headline", "ds-link"]);
            n.set_valign(gtk::Align::Start);
            n.set_width_chars(2);
            row.append(&n);
            let col = gtk::Box::new(gtk::Orientation::Vertical, 4);
            col.set_hexpand(true);
            let text = label(&s.text, &[]);
            text.set_selectable(true);
            col.append(&text);
            if !hints.is_empty() {
                let tb = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                for h in hints {
                    let b = gtk::Button::builder().icon_name("alarm-symbolic").label(&h.label).build();
                    b.add_css_class("pill");
                    b.add_css_class("ds-caption");
                    let (st, name, num, secs) = (st.clone(), r.name.clone(), s.number, h.seconds);
                    b.connect_clicked(move |_| st.start_timer(&tf("%@: Schritt %lld", &[&name, &num]), secs));
                    tb.append(&b);
                }
                col.append(&tb);
            }
            row.append(&col);
            content.append(&row);
        }
    }

    for (title, text) in [("Notizen", &r.notes), ("Nährwerte", &r.nutritional_info)] {
        if !text.trim().is_empty() {
            content.append(&label(&t(title), &["ds-title3"]));
            let l = label(text.trim(), &[]);
            l.set_selectable(true);
            content.append(&l);
        }
    }
    if !r.source.trim().is_empty() || !r.source_url.trim().is_empty() {
        let b = gtk::Box::new(gtk::Orientation::Vertical, 2);
        b.append(&label(&t("Quelle"), &["ds-caption", "ds-text-secondary"]));
        if r.source_url.starts_with("http") {
            let shown = if r.source.trim().is_empty() { r.source_url.clone() } else { r.source.clone() };
            let link = gtk::LinkButton::with_label(&r.source_url, &shown);
            link.set_halign(gtk::Align::Start);
            b.append(&link);
        } else {
            b.append(&label(&r.source, &[]));
        }
        content.append(&b);
    }
    outer.upcast()
}

// ---------- editor ----------

fn text_view(text: &str, height: i32) -> (gtk::ScrolledWindow, gtk::TextView) {
    let tv = gtk::TextView::builder().wrap_mode(gtk::WrapMode::WordChar).top_margin(8).bottom_margin(8).left_margin(8).right_margin(8).build();
    tv.buffer().set_text(text);
    tv.add_css_class("card");
    let sw = gtk::ScrolledWindow::builder().child(&tv).min_content_height(height).hscrollbar_policy(gtk::PolicyType::Never).build();
    (sw, tv)
}

fn text_of(tv: &gtk::TextView) -> String {
    let b = tv.buffer();
    b.text(&b.start_iter(), &b.end_iter(), false).to_string()
}

/// Opens the editor for a new or existing recipe.
pub fn edit(st: &Rc<State>, recipe: Recipe, is_new: bool) {
    let draft = Rc::new(RefCell::new(recipe));
    let r = draft.borrow().clone();
    let dialog = adw::Dialog::builder().title(t(if is_new { "Neues Rezept" } else { "Rezept bearbeiten" })).content_width(720).content_height(820).build();
    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::builder().show_end_title_buttons(false).show_start_title_buttons(false).build();
    let cancel = gtk::Button::with_label(&t("Abbrechen"));
    let save = gtk::Button::with_label(&t("Sichern"));
    save.add_css_class("suggested-action");
    header.pack_start(&cancel);
    header.pack_end(&save);
    view.add_top_bar(&header);

    let page = adw::PreferencesPage::new();
    let basics = adw::PreferencesGroup::new();
    let name = adw::EntryRow::builder().title(t("Name")).text(&r.name).build();
    basics.add(&name);
    // photo
    let photo_row = adw::ActionRow::builder().title(t("Foto")).build();
    let thumb = gtk::Picture::builder().width_request(96).height_request(64).content_fit(gtk::ContentFit::Cover).build();
    let initial_photo = r.photo_data.as_deref().and_then(photo_texture_b64).or_else(|| if is_new { None } else { photo_texture(&r.uid) });
    if let Some(tex) = initial_photo {
        thumb.set_paintable(Some(&tex));
    }
    photo_row.add_suffix(&thumb);
    let choose = gtk::Button::with_label(&t("Foto wählen …"));
    choose.set_valign(gtk::Align::Center);
    {
        let (st, draft, thumb) = (st.clone(), draft.clone(), thumb.clone());
        choose.connect_clicked(move |b| {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some(&t("Bilder")));
            filter.add_pixbuf_formats();
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            let fd = gtk::FileDialog::builder().title(t("Foto wählen")).filters(&filters).modal(true).build();
            let win = b.root().and_downcast::<gtk::Window>();
            let (st, draft, thumb) = (st.clone(), draft.clone(), thumb.clone());
            fd.open(win.as_ref(), None::<&gio::Cancellable>, move |res| {
                let Ok(f) = res else { return };
                let Some(p) = f.path() else { return };
                match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| crate::state::encode_photo_bytes(&b)) {
                    Ok((data, hash)) => {
                        if let Some(tex) = photo_texture_b64(&data) {
                            thumb.set_paintable(Some(&tex));
                        }
                        let mut d = draft.borrow_mut();
                        d.photo = format!("{}.jpg", core::new_id());
                        d.photo_hash = hash;
                        d.photo_data = Some(data);
                    }
                    Err(e) => st.say_text(&e),
                }
            });
        });
    }
    photo_row.add_suffix(&choose);
    basics.add(&photo_row);
    page.add(&basics);

    // categories
    let cats = adw::PreferencesGroup::builder().title(t("Kategorien")).build();
    let flow = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).max_children_per_line(8).column_spacing(6).row_spacing(6).build();
    let chosen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(r.categories.clone()));
    let add_chip = {
        let (flow, chosen) = (flow.clone(), chosen.clone());
        move |name: &str| {
            let tb = gtk::ToggleButton::with_label(name);
            tb.add_css_class("pill");
            tb.set_active(chosen.borrow().iter().any(|c| c == name));
            let (chosen, name) = (chosen.clone(), name.to_string());
            tb.connect_toggled(move |b| {
                let mut c = chosen.borrow_mut();
                if b.is_active() {
                    if !c.contains(&name) {
                        c.push(name.clone());
                    }
                } else {
                    c.retain(|x| x != &name);
                }
            });
            flow.insert(&tb, -1);
            tb
        }
    };
    let mut names = st.category_names();
    for c in &r.categories {
        if !names.contains(c) {
            names.push(c.clone());
        }
    }
    for n in &names {
        add_chip(n);
    }
    cats.add(&flow);
    let new_cat = adw::EntryRow::builder().title(t("Neue Kategorie")).show_apply_button(true).build();
    {
        let (chosen, add_chip) = (chosen.clone(), add_chip.clone());
        new_cat.connect_apply(move |e| {
            let n = e.text().trim().to_string();
            if n.is_empty() {
                return;
            }
            if !chosen.borrow().contains(&n) {
                chosen.borrow_mut().push(n.clone());
            }
            add_chip(&n).set_active(true);
            e.set_text("");
        });
    }
    cats.add(&new_cat);
    page.add(&cats);

    // facts
    let facts = adw::PreferencesGroup::builder().title(t("Angaben")).build();
    let rows: Vec<(&str, adw::EntryRow)> = [
        ("servings", "Portionen", &r.servings),
        ("prep_time", "Vorbereitung", &r.prep_time),
        ("cook_time", "Kochzeit", &r.cook_time),
        ("total_time", "Gesamtzeit", &r.total_time),
        ("difficulty", "Schwierigkeit", &r.difficulty),
        ("source", "Quelle", &r.source),
        ("source_url", "Link", &r.source_url),
    ]
    .into_iter()
    .map(|(k, title, v)| {
        let row = adw::EntryRow::builder().title(t(title)).text(v.as_str()).build();
        facts.add(&row);
        (k, row)
    })
    .collect();
    page.add(&facts);

    let mut texts = vec![];
    for (k, title, v, h) in [
        ("ingredients", "Zutaten", &r.ingredients, 180),
        ("directions", "Zubereitung", &r.directions, 220),
        ("notes", "Notizen", &r.notes, 80),
        ("nutritional_info", "Nährwerte", &r.nutritional_info, 60),
    ] {
        let g = adw::PreferencesGroup::builder().title(t(title)).build();
        if k == "ingredients" {
            g.set_description(Some(&t("Eine Zutat pro Zeile. Zeilen mit Doppelpunkt am Ende sind Zwischenüberschriften.")));
        }
        let (sw, tv) = text_view(v, h);
        g.add(&sw);
        page.add(&g);
        texts.push((k, tv));
    }
    view.set_content(Some(&page));
    dialog.set_child(Some(&view));

    {
        let d = dialog.clone();
        cancel.connect_clicked(move |_| {
            d.close();
        });
    }
    {
        let (st, d, name) = (st.clone(), dialog.clone(), name.clone());
        save.connect_clicked(move |_| {
            let mut r = draft.borrow().clone();
            r.name = name.text().to_string();
            r.categories = chosen.borrow().clone();
            for (k, row) in &rows {
                let v = row.text().trim().to_string();
                match *k {
                    "servings" => r.servings = v,
                    "prep_time" => r.prep_time = v,
                    "cook_time" => r.cook_time = v,
                    "total_time" => r.total_time = v,
                    "difficulty" => r.difficulty = v,
                    "source" => r.source = v,
                    _ => r.source_url = v,
                }
            }
            for (k, tv) in &texts {
                let v = text_of(tv);
                match *k {
                    "ingredients" => r.ingredients = v,
                    "directions" => r.directions = v,
                    "notes" => r.notes = v,
                    _ => r.nutritional_info = v,
                }
            }
            for c in &r.categories {
                st.add_category(c);
            }
            if st.save_recipe(r) {
                d.close();
            }
        });
    }
    let shortcut = gtk::ShortcutController::new();
    shortcut.set_scope(gtk::ShortcutScope::Managed);
    {
        let save = save.clone();
        shortcut.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string("<Control>s"),
            Some(gtk::CallbackAction::new(move |_, _| {
                save.emit_clicked();
                glib::Propagation::Stop
            })),
        ));
    }
    dialog.add_controller(shortcut);
    dialog.present(Some(&st.window));
    name.grab_focus();
}

// ---------- cooking mode ----------

pub fn cook(st: &Rc<State>, uid: &str) {
    let Some(r) = st.recipe(uid) else { return };
    let factor = st.factor.get();
    let steps: Vec<(Step, Vec<TimerHint>)> = steps_with_timers(&r.directions).into_iter().filter(|(s, _)| !s.heading).collect();
    let index = Rc::new(Cell::new(0usize));
    let checked: Rc<RefCell<HashSet<usize>>> = Rc::new(RefCell::new(HashSet::new()));

    let win = adw::Window::builder().title(format!("{} – {}", r.name, t("Kochmodus"))).transient_for(&st.window).modal(true).default_width(1100).default_height(760).build();
    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::WindowTitle::new(&r.name, &t("Kochmodus"))));
    view.add_top_bar(&header);

    let split = gtk::Paned::builder().orientation(gtk::Orientation::Horizontal).position(340).build();
    // ingredients on the left
    let ing = gtk::Box::new(gtk::Orientation::Vertical, 6);
    ing.set_margin_top(18);
    ing.set_margin_start(18);
    ing.set_margin_end(12);
    ing.append(&label(&format!("{} · {}", t("Zutaten"), factor_label(factor)), &["ds-title3"]));
    for (i, line) in ingredient_lines(&r.ingredients, factor).into_iter().enumerate() {
        match line {
            IngLine::Heading(h) => ing.append(&label(&h, &["ds-headline"])),
            IngLine::Gap => {}
            IngLine::Item(q, rest) => {
                let c = gtk::CheckButton::with_label(format!("{q} {rest}").trim());
                let checked = checked.clone();
                c.connect_toggled(move |c| {
                    if c.is_active() {
                        checked.borrow_mut().insert(i);
                    } else {
                        checked.borrow_mut().remove(&i);
                    }
                });
                ing.append(&c);
            }
        }
    }
    split.set_start_child(Some(&gtk::ScrolledWindow::builder().child(&ing).hscrollbar_policy(gtk::PolicyType::Never).build()));

    // the step, large
    let right = gtk::Box::new(gtk::Orientation::Vertical, 24);
    right.set_margin_top(32);
    right.set_margin_bottom(24);
    right.set_margin_start(32);
    right.set_margin_end(32);
    let counter = label("", &["ds-headline", "ds-text-secondary"]);
    let text = label("", &[]);
    text.add_css_class("cook-step");
    text.set_vexpand(true);
    text.set_valign(gtk::Align::Start);
    let hints = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let nav = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let prev = gtk::Button::with_label(&t("Zurück"));
    prev.add_css_class("pill");
    let next = gtk::Button::with_label(&t("Weiter"));
    next.add_css_class("pill");
    next.add_css_class("suggested-action");
    nav.set_halign(gtk::Align::End);
    nav.append(&prev);
    nav.append(&next);
    let timers_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
    right.append(&counter);
    right.append(&text);
    right.append(&hints);
    right.append(&timers_box);
    right.append(&nav);
    split.set_end_child(Some(&right));
    view.set_content(Some(&split));
    win.set_content(Some(&view));

    let show: Rc<dyn Fn()> = {
        let (st, index, counter, text, hints, prev, next, name, win) = (st.clone(), index.clone(), counter.clone(), text.clone(), hints.clone(), prev.clone(), next.clone(), r.name.clone(), win.clone());
        Rc::new(move || {
            let i = index.get();
            clear(&hints);
            if steps.is_empty() {
                text.set_text(&t("Dieses Rezept hat keine Schritte."));
                return;
            }
            let (s, hs) = &steps[i];
            counter.set_text(&tf("Schritt %lld von %lld", &[&(i + 1), &steps.len()]));
            text.set_text(&s.text);
            for h in hs {
                let b = gtk::Button::builder().icon_name("alarm-symbolic").label(&h.label).build();
                b.add_css_class("pill");
                let (st, name, num, secs) = (st.clone(), name.clone(), s.number, h.seconds);
                b.connect_clicked(move |_| st.start_timer(&tf("%@: Schritt %lld", &[&name, &num]), secs));
                hints.append(&b);
            }
            prev.set_sensitive(i > 0);
            next.set_label(&t(if i + 1 >= steps.len() { "Fertig" } else { "Weiter" }));
            let _ = &win;
        })
    };
    show();
    let step_by = {
        let (index, show, win) = (index.clone(), show.clone(), win.clone());
        let n = steps_len(&r.directions);
        Rc::new(move |d: i64| {
            let i = index.get() as i64 + d;
            if i >= n as i64 && d > 0 {
                win.close();
                return;
            }
            index.set(i.clamp(0, (n as i64 - 1).max(0)) as usize);
            show();
        })
    };
    {
        let s = step_by.clone();
        prev.connect_clicked(move |_| s(-1));
    }
    {
        let s = step_by.clone();
        next.connect_clicked(move |_| s(1));
    }
    // timers of the whole app, live
    let render_timers = {
        let (st, timers_box) = (st.clone(), timers_box.clone());
        move || {
            clear(&timers_box);
            for tm in st.timers.borrow().iter() {
                timers_box.append(&timer_row(&st, tm));
            }
        }
    };
    render_timers();
    st.on(Kind::Timers, render_timers);

    let keys = gtk::EventControllerKey::new();
    {
        let (s, win) = (step_by.clone(), win.clone());
        keys.connect_key_pressed(move |_, key, _, _| {
            use gtk::gdk::Key;
            match key {
                Key::Right | Key::space | Key::Page_Down => s(1),
                Key::Left | Key::Page_Up => s(-1),
                Key::Escape | Key::F11 => win.close(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
    }
    win.add_controller(keys);
    win.present();
    win.fullscreen();
}

fn steps_len(directions: &str) -> usize {
    core::steps(directions).into_iter().filter(|s| !s.heading).count()
}

/// One kitchen timer: label, time left, pause/continue, remove.
pub fn timer_row(st: &Rc<State>, tm: &crate::state::CookTimer) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let left = tm.left().as_secs();
    let time = label(&format!("{}:{:02}", left / 60, left % 60), &["ds-headline", "ds-numeric"]);
    if tm.finished {
        time.add_css_class("ds-negative");
    }
    b.append(&time);
    let l = label(&tm.label, &["ds-callout"]);
    l.set_hexpand(true);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    b.append(&l);
    if !tm.finished {
        let p = icon_button(if tm.end.is_some() { "media-playback-pause-symbolic" } else { "media-playback-start-symbolic" }, &t("Pause"));
        let (st, id) = (st.clone(), tm.id);
        p.connect_clicked(move |_| st.toggle_timer(id));
        b.append(&p);
    }
    let x = icon_button("window-close-symbolic", &t("Entfernen"));
    let (st, id) = (st.clone(), tm.id);
    x.connect_clicked(move |_| st.remove_timer(id));
    b.append(&x);
    b
}

/// Section list entries for the sidebar: recipe filters and categories.
pub fn filters(st: &State) -> Vec<Filter> {
    let mut v = vec![Filter::All, Filter::Favorites, Filter::Newest, Filter::TopRated];
    let cats: Vec<String> = st.data.borrow().categories.iter().map(|c| c.name.clone()).collect();
    v.extend(cats.into_iter().map(Filter::Category));
    v.push(Filter::Uncategorized);
    v.push(Filter::Trash);
    v
}
