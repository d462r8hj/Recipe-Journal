//! Recipe-Journal for Linux: GTK 4 / libadwaita front end on the Rust core
//! (`rezeptbuch_core::call`, the same commands the other apps send).
//!
//!   recipe-journal-gtk [files…]           import recipe files (file manager "Open with")
//!                      [--demo]           sample recipes, nothing saved
//!                      [--screenshot <file.png>]  render the window and quit (for checks);
//!                                         REZEPTBUCH_SHOT_VIEW=groceries|pantry|meals|menus|share|settings|edit

#[path = "../../src/classic/core.rs"]
#[allow(dead_code)]
mod core;
#[path = "../../src/classic/i18n.rs"]
#[allow(dead_code)]
mod i18n;
mod pages;
mod recipes;
mod state;
mod util;

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::{gdk, gio, glib};

use i18n::t;
use state::{Filter, Kind, State, APP_ID};

const STYLE: &str = include_str!("../data/style.css");
const STYLE_DARK: &str = include_str!("../data/style-dark.css");
const APP_STYLE: &str = "
.cook-step { font-size: 1.9em; line-height: 1.35; }
.sidebar-count { font-feature-settings: \"tnum\"; }
";

const SECTIONS: [(&str, &str, &str); 6] = [
    ("groceries", "Einkaufsliste", "view-list-symbolic"),
    ("pantry", "Vorratskammer", "view-grid-symbolic"),
    ("meals", "Speiseplaner", "x-office-calendar-symbolic"),
    ("menus", "Menüs", "view-list-symbolic"),
    ("share", "Teilen & Import", "send-to-symbolic"),
    ("settings", "Einstellungen", "preferences-system-symbolic"),
];

#[derive(Default, Clone)]
struct Options {
    demo: bool,
    screenshot: Option<PathBuf>,
    files: Vec<PathBuf>,
}

fn main() -> glib::ExitCode {
    let mut opts = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--demo" => opts.demo = true,
            "--screenshot" => {
                opts.screenshot = args.next().map(PathBuf::from);
                opts.demo = true;
            }
            _ if !a.starts_with("--") => opts.files.push(PathBuf::from(a)),
            _ => {}
        }
    }
    let app = adw::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::NON_UNIQUE).build();
    app.connect_activate(move |app| activate(app, &opts));
    app.run_with_args(&[std::env::args().next().unwrap_or_default()])
}

fn load_css() {
    let Some(display) = gdk::Display::default() else { return };
    let base = gtk::CssProvider::new();
    base.load_from_string(&(STYLE.to_string() + APP_STYLE));
    gtk::style_context_add_provider_for_display(&display, &base, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    let dark = gtk::CssProvider::new();
    dark.load_from_string(STYLE_DARK);
    let apply = move |is_dark: bool| {
        if is_dark {
            gtk::style_context_add_provider_for_display(&display, &dark, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
        } else {
            gtk::style_context_remove_provider_for_display(&display, &dark);
        }
    };
    let sm = adw::StyleManager::default();
    apply(sm.is_dark());
    sm.connect_dark_notify(move |sm| apply(sm.is_dark()));
}

fn activate(app: &adw::Application, opts: &Options) {
    load_css();
    let window = adw::ApplicationWindow::builder().application(app).title(t("Rezeptbuch")).default_width(1280).default_height(820).width_request(360).height_request(480).build();
    let toasts = adw::ToastOverlay::new();
    window.set_content(Some(&toasts));
    let st = State::new(app, &window, &toasts, opts.demo);

    // pages
    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.add_named(&recipes::page(&st), Some("recipes"));
    stack.add_named(&pages::groceries(&st), Some("groceries"));
    stack.add_named(&pages::pantry(&st), Some("pantry"));
    stack.add_named(&pages::meals(&st), Some("meals"));
    stack.add_named(&pages::menus(&st), Some("menus"));
    stack.add_named(&pages::share(&st), Some("share"));
    stack.add_named(&pages::settings(&st), Some("settings"));

    // sidebar: recipe filters and categories, then the other sections, then timers
    let list = gtk::ListBox::new();
    list.add_css_class("navigation-sidebar");
    let timers = gtk::Box::new(gtk::Orientation::Vertical, 4);
    timers.set_margin_start(10);
    timers.set_margin_end(10);
    let footer = util::label("", &["ds-caption", "ds-text-tertiary"]);
    footer.set_margin_start(12);
    footer.set_margin_end(12);
    footer.set_margin_bottom(10);
    let side_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
    side_box.append(&gtk::ScrolledWindow::builder().child(&list).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build());
    side_box.append(&timers);
    side_box.append(&footer);
    let side_view = adw::ToolbarView::new();
    let side_header = adw::HeaderBar::new();
    let side_title = adw::WindowTitle::new(&t("Rezeptbuch"), "");
    side_header.set_title_widget(Some(&side_title));
    side_view.add_top_bar(&side_header);
    side_view.set_content(Some(&side_box));

    let split = adw::NavigationSplitView::new();
    split.set_min_sidebar_width(220.0);
    split.set_sidebar(Some(&adw::NavigationPage::new(&side_view, &t("Rezeptbuch"))));
    let content_page = adw::NavigationPage::new(&stack, &t("Rezepte"));
    split.set_content(Some(&content_page));

    // first start: no cookbook yet
    let onboarding = adw::StatusPage::builder().icon_name("text-x-generic-symbolic").title(t("Willkommen bei Rezeptbuch")).description(t("Wähle einen Ordner für deine Rezepte – am besten einen, den Nextcloud, Syncthing oder Dropbox mit deinen anderen Geräten teilt.")).build();
    let ob = gtk::Box::new(gtk::Orientation::Vertical, 12);
    ob.set_halign(gtk::Align::Center);
    let choose = gtk::Button::with_label(&t("Ordner wählen …"));
    choose.add_css_class("pill");
    choose.add_css_class("suggested-action");
    let demo = gtk::Button::with_label(&t("Mit Beispielrezepten ausprobieren"));
    demo.add_css_class("pill");
    ob.append(&choose);
    ob.append(&demo);
    onboarding.set_child(Some(&ob));
    {
        let st = st.clone();
        choose.connect_clicked(move |_| st.choose_cookbook(false));
    }
    {
        let st = st.clone();
        demo.connect_clicked(move |_| st.open_demo());
    }
    let root = gtk::Stack::new();
    root.add_named(&split, Some("main"));
    root.add_named(&onboarding, Some("welcome"));
    toasts.set_child(Some(&root));

    let bp = adw::Breakpoint::new(adw::BreakpointCondition::new_length(adw::BreakpointConditionLengthType::MaxWidth, 700.0, adw::LengthUnit::Sp));
    bp.add_setter(&split, "collapsed", Some(&true.to_value()));
    window.add_breakpoint(bp);

    // navigation
    {
        let (stack, content_page, split, list) = (stack.clone(), content_page.clone(), split.clone(), list.clone());
        *st.navigate.borrow_mut() = Some(Rc::new(move |name: &str| {
            stack.set_visible_child_name(name);
            let title = if name == "recipes" { t("Rezepte") } else { SECTIONS.iter().find(|s| s.0 == name).map(|s| t(s.1)).unwrap_or_default() };
            content_page.set_title(&title);
            split.set_show_content(true);
            // keep the sidebar selection in step
            if name != "recipes" {
                let mut i = 0;
                while let Some(row) = list.row_at_index(i) {
                    if row.widget_name() == format!("section:{name}") {
                        if !row.is_selected() {
                            list.select_row(Some(&row));
                        }
                        break;
                    }
                    i += 1;
                }
            }
        }));
    }
    let building = Rc::new(std::cell::Cell::new(false));
    {
        let (st, building) = (st.clone(), building.clone());
        list.connect_row_selected(move |_, row| {
            if building.get() {
                return;
            }
            let Some(row) = row else { return };
            let name = row.widget_name().to_string();
            if let Some(sec) = name.strip_prefix("section:") {
                st.go(sec);
            } else if let Some(f) = name.strip_prefix("filter:") {
                let filters = recipes::filters(&st);
                if let Some(f) = filters.into_iter().find(|x| filter_key(x) == f) {
                    st.set_filter(f);
                }
                st.go("recipes");
            } else if let Some(uid) = name.strip_prefix("pin:") {
                st.open(uid);
            }
        });
    }
    let rebuild_sidebar = {
        let (st, list, root, footer, side_title, stack, building) = (st.clone(), list.clone(), root.clone(), footer.clone(), side_title.clone(), stack.clone(), building.clone());
        move || {
            root.set_visible_child_name(if st.is_open() { "main" } else { "welcome" });
            side_title.set_title(&st.cookbook_name());
            building.set(true);
            while let Some(c) = list.first_child() {
                list.remove(&c);
            }
            let header = |text: &str| {
                let row = gtk::ListBoxRow::builder().selectable(false).activatable(false).build();
                let l = util::label(text, &["ds-caption", "ds-text-secondary"]);
                l.set_margin_top(10);
                l.set_margin_start(6);
                row.set_child(Some(&l));
                row
            };
            let entry = |name: &str, title: &str, icon: &str, count: Option<usize>| {
                let row = gtk::ListBoxRow::new();
                row.set_widget_name(name);
                let b = gtk::Box::new(gtk::Orientation::Horizontal, 10);
                b.set_margin_top(4);
                b.set_margin_bottom(4);
                b.append(&gtk::Image::from_icon_name(icon));
                let l = util::label(title, &[]);
                l.set_hexpand(true);
                l.set_wrap(false);
                l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                b.append(&l);
                if let Some(n) = count {
                    b.append(&util::label(&n.to_string(), &["ds-caption", "ds-text-tertiary", "sidebar-count"]));
                }
                row.set_child(Some(&b));
                row
            };
            let on_recipes = stack.visible_child_name().as_deref() == Some("recipes");
            let current = st.filter.borrow().clone();
            list.append(&header(&t("Rezepte")));
            for f in recipes::filters(&st) {
                let icon = match &f {
                    Filter::All => "text-x-generic-symbolic",
                    Filter::Favorites => "starred-symbolic",
                    Filter::Newest => "document-open-recent-symbolic",
                    Filter::TopRated => "starred-symbolic",
                    Filter::Uncategorized => "folder-symbolic",
                    Filter::Trash => "user-trash-symbolic",
                    Filter::Category(_) => "tag-symbolic",
                };
                let row = entry(&format!("filter:{}", filter_key(&f)), &f.title(), icon, Some(st.count(&f)));
                list.append(&row);
                if on_recipes && f == current {
                    list.select_row(Some(&row));
                }
            }
            let pinned = st.data.borrow().settings.pinned.clone();
            if !pinned.is_empty() {
                list.append(&header(&t("Angeheftet")));
                for uid in pinned {
                    if let Some(s) = st.summary(&uid) {
                        list.append(&entry(&format!("pin:{uid}"), &s.name, "text-x-generic-symbolic", None));
                    }
                }
            }
            list.append(&header(&t("Planen")));
            let visible = stack.visible_child_name().map(|s| s.to_string()).unwrap_or_default();
            for (name, title, icon) in SECTIONS {
                let count = match name {
                    "groceries" => st.list_index().map(|i| st.data.borrow().groceries[i].items.iter().filter(|x| !x.checked).count()),
                    _ => None,
                };
                let row = entry(&format!("section:{name}"), &t(title), icon, count.filter(|n| *n > 0));
                list.append(&row);
                if visible == name {
                    list.select_row(Some(&row));
                }
            }
            building.set(false);
            let s = &st.data.borrow().status;
            footer.set_text(&match (&s.service, s.count) {
                _ if s.demo == Some(true) => t("Beispielrezepte – nichts wird gespeichert"),
                (Some(service), Some(n)) if !service.is_empty() => format!("{} · {}", i18n::service(service), i18n::tf("%lld Rezepte", &[&n])),
                (_, Some(n)) => i18n::tf("%lld Rezepte", &[&n]),
                _ => String::new(),
            });
        }
    };
    rebuild_sidebar();
    st.on(Kind::All, rebuild_sidebar);
    {
        let (st, timers) = (st.clone(), timers.clone());
        st.clone().on(Kind::Timers, move || {
            util::clear(&timers);
            for tm in st.timers.borrow().iter() {
                timers.append(&recipes::timer_row(&st, tm));
            }
        });
    }

    add_actions(&st, &window);

    // timers tick, other devices' changes are picked up
    {
        let st = st.clone();
        glib::timeout_add_seconds_local(1, move || {
            st.tick_timers();
            glib::ControlFlow::Continue
        });
    }
    {
        let st = st.clone();
        glib::timeout_add_seconds_local(3, move || {
            st.poll();
            glib::ControlFlow::Continue
        });
    }

    // drag and drop of recipe files
    let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    {
        let st = st.clone();
        drop.connect_drop(move |_, v, _, _| {
            if let Ok(list) = v.get::<gdk::FileList>() {
                st.import(list.files().iter().filter_map(|f| f.path()).collect());
            }
            true
        });
    }
    window.add_controller(drop);
    if !opts.files.is_empty() {
        st.import(opts.files.clone());
    }

    if opts.screenshot.is_some() {
        // views for checks are set before the first frame (a headless backend draws only once)
        stack.set_transition_type(gtk::StackTransitionType::None);
        let view = std::env::var("REZEPTBUCH_SHOT_VIEW").unwrap_or_default();
        match view.as_str() {
            "groceries" | "pantry" | "meals" | "menus" | "share" | "settings" => st.go(&view),
            "edit" => gio::prelude::ActionGroupExt::activate_action(&window, "edit-recipe", None),
            _ => {}
        }
    }
    window.present();
    if let Some(png) = opts.screenshot.clone() {
        let (window, app) = (window.clone(), app.clone());
        let tries = std::cell::Cell::new(0);
        // a headless backend may not have drawn yet: try again a few times
        glib::timeout_add_local(Duration::from_millis(1500), move || match screenshot(&window, &png) {
            Ok(()) => {
                println!("wrote {}", png.display());
                app.quit();
                glib::ControlFlow::Break
            }
            Err(e) if tries.get() >= 4 => {
                eprintln!("screenshot failed: {e}");
                app.quit();
                glib::ControlFlow::Break
            }
            Err(_) => {
                tries.set(tries.get() + 1);
                window.queue_draw();
                glib::ControlFlow::Continue
            }
        });
    }
}

fn filter_key(f: &Filter) -> String {
    match f {
        Filter::All => "all".into(),
        Filter::Newest => "newest".into(),
        Filter::TopRated => "top".into(),
        Filter::Favorites => "favorites".into(),
        Filter::Uncategorized => "uncategorized".into(),
        Filter::Trash => "trash".into(),
        Filter::Category(c) => format!("cat:{c}"),
    }
}

/// Window actions with GNOME shortcuts.
type Handler = Box<dyn Fn(&Rc<State>)>;

fn add_actions(st: &Rc<State>, window: &adw::ApplicationWindow) {
    let app = &st.app;
    let action = |name: &str, accels: &[&str], f: Handler| {
        let a = gio::SimpleAction::new(name, None);
        let st = st.clone();
        a.connect_activate(move |_, _| f(&st));
        window.add_action(&a);
        if !accels.is_empty() {
            app.set_accels_for_action(&format!("win.{name}"), accels);
        }
    };
    let selected = |st: &Rc<State>| st.selected.borrow().clone().filter(|u| !st.in_trash(u));
    action("new-recipe", &["<Control>n"], Box::new(|st| {
        let mut r = core::Recipe::new();
        if let Filter::Category(c) = &*st.filter.borrow() {
            r.categories.push(c.clone());
        }
        recipes::edit(st, r, true);
    }));
    action("edit-recipe", &["<Control>e"], Box::new(move |st| {
        if let Some(r) = selected(st).and_then(|u| st.recipe(&u)) {
            recipes::edit(st, r, false);
        }
    }));
    action("cook", &["F11"], Box::new(move |st| {
        if let Some(u) = selected(st) {
            recipes::cook(st, &u);
        }
    }));
    action("pin", &[], Box::new(move |st| {
        if let Some(u) = selected(st) {
            st.toggle_pin(&u);
        }
    }));
    action("trash", &["Delete"], Box::new(|st| {
        let Some(u) = st.selected.borrow().clone() else { return };
        if st.in_trash(&u) {
            let name = st.summary(&u).map(|s| s.name).unwrap_or_default();
            let st2 = st.clone();
            st.ask(&i18n::tf("„%@“ endgültig löschen?", &[&name]), &t("Das kann nicht rückgängig gemacht werden."), &t("Löschen"), true, move || st2.purge(Some(&u)));
        } else {
            st.move_to_trash(&u);
        }
    }));
    action("export-recipe", &[], Box::new(move |st| {
        if let Some(u) = selected(st) {
            let name = st.summary(&u).map(|s| s.name).unwrap_or_default();
            st.export(vec![u], &name, "json");
        }
    }));
    action("search", &["<Control>f"], Box::new(|st| {
        st.go("recipes");
        if let Some(w) = find_named(st.window.upcast_ref(), "recipe-search") {
            w.grab_focus();
        }
    }));
    action("open-cookbook", &["<Control>o"], Box::new(|st| st.choose_cookbook(true)));
    action("import", &["<Control>i"], Box::new(|st| st.choose_import(false)));
    action("reload", &["F5", "<Control>r"], Box::new(|st| st.rescan()));
    action("preferences", &["<Control>comma"], Box::new(|st| st.go("settings")));
    action("close", &["<Control>w", "<Control>q"], Box::new(|st| st.window.close()));
    action("groceries-clear-checked", &[], Box::new(|st| {
        if let Some(li) = st.list_index() {
            st.edit_doc("groceries", |d| d.groceries[li].items.retain(|x| !x.checked));
        }
    }));
    action("groceries-delete-list", &[], Box::new(|st| {
        let Some(li) = st.list_index() else { return };
        let name = st.data.borrow().groceries[li].name.clone();
        let st2 = st.clone();
        st.ask(&i18n::tf("„%@“ löschen?", &[&name]), "", &t("Löschen"), true, move || {
            st2.edit_doc("groceries", |d| {
                d.groceries.remove(li);
            });
        });
    }));
    action("groceries-from-text", &[], Box::new(|st| {
        let st2 = st.clone();
        st.window.clipboard().read_text_async(None::<&gio::Cancellable>, move |res| {
            let text = res.ok().flatten().map(|s| s.to_string()).unwrap_or_default();
            if text.trim().is_empty() {
                st2.say("Die Zwischenablage enthält keinen Text");
            } else {
                st2.groceries_from_text(&text);
            }
        });
    }));
    action("shortcuts", &["<Control>question", "F1"], Box::new(shortcuts_dialog));
}

fn find_named(w: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    if w.widget_name() == name {
        return Some(w.clone());
    }
    let mut c = w.first_child();
    while let Some(ch) = c {
        if let Some(f) = find_named(&ch, name) {
            return Some(f);
        }
        c = ch.next_sibling();
    }
    None
}

fn shortcuts_dialog(st: &Rc<State>) {
    let rows = [
        ("Strg+N", "Neues Rezept"),
        ("Strg+F", "Suchen"),
        ("Strg+E", "Rezept bearbeiten"),
        ("F11", "Kochmodus (←/→, Leertaste)"),
        ("Entf", "In den Papierkorb"),
        ("Strg+O", "Kochbuch wählen"),
        ("Strg+I", "Rezepte importieren"),
        ("F5", "Neu einlesen"),
        ("Strg+,", "Einstellungen"),
        ("Strg+S", "Sichern (im Editor)"),
    ];
    let g = adw::PreferencesGroup::new();
    for (k, what) in rows {
        let r = adw::ActionRow::builder().title(t(what)).build();
        r.add_suffix(&util::label(k, &["dim-label"]));
        g.add(&r);
    }
    let d = adw::Dialog::builder().title(t("Tastaturkurzbefehle")).content_width(420).build();
    let v = adw::ToolbarView::new();
    v.add_top_bar(&adw::HeaderBar::new());
    let b = gtk::Box::new(gtk::Orientation::Vertical, 0);
    b.set_margin_start(12);
    b.set_margin_end(12);
    b.set_margin_bottom(12);
    b.append(&g);
    v.set_content(Some(&b));
    d.set_child(Some(&v));
    d.present(Some(&st.window));
}

fn screenshot(window: &adw::ApplicationWindow, png: &std::path::Path) -> Result<(), String> {
    let (w, h) = (window.width() as f64, window.height() as f64);
    let paintable = gtk::WidgetPaintable::new(Some(window));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, w, h);
    let node = snapshot.to_node().ok_or("nothing rendered")?;
    let renderer = window.native().and_then(|n| n.renderer()).ok_or("no renderer")?;
    renderer.render_texture(&node, None).save_to_png(png).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    /// Every German text the GTK app shows has an English translation.
    #[test]
    fn texts_are_translated() {
        let mut keys: Vec<String> = Vec::new();
        for file in ["main.rs", "recipes.rs", "pages.rs", "state.rs", "util.rs"] {
            let src = std::fs::read_to_string(format!("{}/src/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
            for pat in ["t(\"", "tf(\"", "say(\""] {
                for (i, _) in src.match_indices(pat) {
                    // only the functions themselves, not e.g. `insert("`
                    if src[..i].chars().last().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let rest = &src[i + pat.len()..];
                    if let Some(end) = rest.find('"') {
                        keys.push(rest[..end].to_string());
                    }
                }
            }
        }
        // texts passed through t() from tables
        for (_, title, _) in super::SECTIONS {
            keys.push(title.into());
        }
        for k in ["Portionen", "Vorbereitung", "Kochzeit", "Gesamtzeit", "Schwierigkeit", "Quelle", "Link", "Zutaten", "Zubereitung", "Notizen", "Nährwerte", "Nicht mehr anheften", "Anheften", "Neues Rezept", "Rezept bearbeiten", "Weiter", "Fertig", "Dateien wählen …", "Ordner importieren …"] {
            keys.push(k.into());
        }
        keys.sort();
        keys.dedup();
        let missing: Vec<&String> = keys.iter().filter(|k| !k.is_empty() && !super::i18n::known(k)).collect();
        assert!(missing.is_empty(), "{} texts without English translation:\n{}", missing.len(), missing.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    }
}
