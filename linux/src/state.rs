//! What the window shows. Data lives in the Rust core (`rezeptbuch_core::call`); this
//! mirrors it, like AppModel.swift / AppModel.cs, and turns clicks into core commands.
//! Pages register a refresh closure; `changed()` runs them after every change.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::{gio, glib};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::core::{
    self, CategoryCount, CookbookSettings, GroceryItem, GroceryList, Meal, PantryItem, Recipe, RecipeMenu, Status, Summary,
};
use crate::i18n::{self, t, tf, Lang};

pub const APP_ID: &str = "app.recipejournal.RecipeJournal";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Filter {
    All,
    Newest,
    TopRated,
    Favorites,
    Uncategorized,
    Trash,
    Category(String),
}

impl Filter {
    pub fn title(&self) -> String {
        match self {
            Filter::All => t("Alle Rezepte"),
            Filter::Newest => t("Neueste"),
            Filter::TopRated => t("Am besten bewertet"),
            Filter::Favorites => t("Favoriten"),
            Filter::Uncategorized => t("Unkategorisiert"),
            Filter::Trash => t("Papierkorb"),
            Filter::Category(c) => c.clone(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Sort {
    #[default]
    Name,
    Created,
    Rating,
    Time,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Name, Sort::Created, Sort::Rating, Sort::Time];
    pub fn label(self) -> String {
        t(match self {
            Sort::Name => "Name",
            Sort::Created => "Hinzugefügt",
            Sort::Rating => "Bewertung",
            Sort::Time => "Gesamtzeit",
        })
    }
}

/// Settings of this computer (not synced): language and sort order.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Prefs {
    /// None = like the system
    pub lang: Option<String>,
    pub sort: Sort,
}

impl Prefs {
    fn path() -> std::path::PathBuf {
        glib::user_config_dir().join("recipe-journal").join("gtk-prefs.json")
    }
    pub fn load() -> Self {
        std::fs::read_to_string(Self::path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        let p = Self::path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, serde_json::to_string_pretty(self).unwrap_or_default());
    }
    pub fn language(&self) -> Lang {
        match self.lang.as_deref() {
            Some("de") => Lang::De,
            Some("en") => Lang::En,
            _ => i18n::system_lang(),
        }
    }
}

type Refresher = (Kind, Rc<dyn Fn()>);
type Navigate = Rc<dyn Fn(&str)>;

pub struct CookTimer {
    pub id: u64,
    pub label: String,
    pub end: Option<Instant>,
    pub left: Duration,
    pub finished: bool,
}

impl CookTimer {
    pub fn left(&self) -> Duration {
        match self.end {
            Some(end) => end.saturating_duration_since(Instant::now()),
            None => self.left,
        }
    }
}

#[derive(Default)]
pub struct Data {
    pub status: Status,
    pub recipes: Vec<Summary>,
    pub trash: Vec<Summary>,
    pub categories: Vec<CategoryCount>,
    pub groceries: Vec<GroceryList>,
    pub pantry: Vec<PantryItem>,
    pub meals: Vec<Meal>,
    pub menus: Vec<RecipeMenu>,
    pub settings: CookbookSettings,
}

pub struct State {
    pub data: RefCell<Data>,
    pub prefs: RefCell<Prefs>,
    pub filter: RefCell<Filter>,
    pub search: RefCell<String>,
    search_hits: RefCell<Option<HashSet<String>>>,
    pub selected: RefCell<Option<String>>,
    pub factor: Cell<f64>,
    pub selected_list: RefCell<Option<String>>,
    pub selected_menu: RefCell<Option<String>>,
    pub week_offset: Cell<i64>,
    pub timers: RefCell<Vec<CookTimer>>,
    next_timer: Cell<u64>,
    pub demo: bool,
    pub busy: Cell<usize>,
    pub app: adw::Application,
    pub window: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    refreshers: RefCell<Vec<Refresher>>,
    /// set by main.rs: show a section ("recipes", "groceries", …)
    pub navigate: RefCell<Option<Navigate>>,
}

/// What a refresh closure depends on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Recipes,
    Docs,
    Timers,
    All,
}

/// "1 Std. 20 Min." -> 80, for sorting by time.
fn minutes(s: &str) -> i64 {
    let nums: Vec<i64> = s.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect();
    let l = s.to_lowercase();
    if (l.contains("std") || l.contains("hour") || l.contains('h') && !l.contains("min")) && !nums.is_empty() {
        return nums[0] * 60 + nums.get(1).copied().unwrap_or(0);
    }
    nums.first().copied().unwrap_or(i64::MAX)
}

impl State {
    pub fn new(app: &adw::Application, window: &adw::ApplicationWindow, toasts: &adw::ToastOverlay, demo: bool) -> Rc<Self> {
        let prefs = if demo { Prefs::default() } else { Prefs::load() };
        i18n::set_lang(if demo { i18n::system_lang() } else { prefs.language() });
        let st = Rc::new(State {
            data: RefCell::new(Data::default()),
            prefs: RefCell::new(prefs),
            filter: RefCell::new(Filter::All),
            search: RefCell::new(String::new()),
            search_hits: RefCell::new(None),
            selected: RefCell::new(None),
            factor: Cell::new(1.0),
            selected_list: RefCell::new(None),
            selected_menu: RefCell::new(None),
            week_offset: Cell::new(0),
            timers: RefCell::new(Vec::new()),
            next_timer: Cell::new(0),
            demo,
            busy: Cell::new(0),
            app: app.clone(),
            window: window.clone(),
            toasts: toasts.clone(),
            refreshers: RefCell::new(Vec::new()),
            navigate: RefCell::new(None),
        });
        let samples = demo && std::env::var("REZEPTBUCH_SHOT_DEMO").as_deref() != Ok("0");
        match core::get::<Status>(json!({"cmd": if samples { "open_demo" } else { "open_saved" }})) {
            Ok(s) => st.data.borrow_mut().status = s,
            Err(e) => st.say_text(&e),
        }
        st.load_all();
        *st.selected.borrow_mut() = st.visible().first().map(|s| s.uid.clone());
        st
    }

    // ---------- refresh ----------

    pub fn on(&self, kind: Kind, f: impl Fn() + 'static) {
        self.refreshers.borrow_mut().push((kind, Rc::new(f)));
    }

    pub fn changed(&self, kind: Kind) {
        let list: Vec<_> = self.refreshers.borrow().clone();
        for (k, f) in list {
            if kind == Kind::All || k == kind || k == Kind::All {
                f();
            }
        }
    }

    pub fn go(&self, section: &str) {
        let nav = self.navigate.borrow().clone();
        if let Some(f) = nav {
            f(section);
        }
    }

    // ---------- messages ----------

    pub fn say(&self, german: &str) {
        self.say_text(&t(german));
    }

    pub fn say_text(&self, text: &str) {
        let toast = adw::Toast::new(text);
        toast.set_timeout(4);
        self.toasts.add_toast(toast);
    }

    pub fn ask(&self, heading: &str, body: &str, confirm: &str, destructive: bool, then: impl Fn() + 'static) {
        let d = adw::AlertDialog::new(Some(heading), Some(body));
        d.add_responses(&[("cancel", &t("Abbrechen")), ("ok", confirm)]);
        d.set_response_appearance("ok", if destructive { adw::ResponseAppearance::Destructive } else { adw::ResponseAppearance::Suggested });
        d.set_default_response(Some(if destructive { "cancel" } else { "ok" }));
        d.connect_response(None, move |_, r| {
            if r == "ok" {
                then();
            }
        });
        d.present(Some(&self.window));
    }

    // ---------- loading ----------

    pub fn is_open(&self) -> bool {
        self.data.borrow().status.open
    }

    fn load_all(&self) {
        if !self.is_open() {
            return;
        }
        self.load_recipes();
        self.load_docs();
    }

    fn load_recipes(&self) {
        let mut d = self.data.borrow_mut();
        d.recipes = core::get(json!({"cmd": "recipes"})).unwrap_or_default();
        d.trash = core::get(json!({"cmd": "trash_list"})).unwrap_or_default();
        d.categories = core::get(json!({"cmd": "categories"})).unwrap_or_default();
        if let Ok(s) = core::get(json!({"cmd": "status"})) {
            d.status = s;
        }
        drop(d);
        self.update_search();
    }

    fn load_docs(&self) {
        let mut d = self.data.borrow_mut();
        d.groceries = core::get(json!({"cmd": "doc_get", "name": "groceries"})).unwrap_or_default();
        d.pantry = core::get(json!({"cmd": "doc_get", "name": "pantry"})).unwrap_or_default();
        d.meals = core::get(json!({"cmd": "doc_get", "name": "meals"})).unwrap_or_default();
        d.menus = core::get(json!({"cmd": "doc_get", "name": "menus"})).unwrap_or_default();
        d.settings = core::get(json!({"cmd": "doc_get", "name": "settings"})).unwrap_or_default();
        let list_ok = self.selected_list.borrow().as_ref().is_some_and(|id| d.groceries.iter().any(|l| &l.id == id));
        if !list_ok {
            *self.selected_list.borrow_mut() = d.groceries.first().map(|l| l.id.clone());
        }
        let menu_ok = self.selected_menu.borrow().as_ref().is_some_and(|id| d.menus.iter().any(|m| &m.id == id));
        if !menu_ok {
            *self.selected_menu.borrow_mut() = d.menus.first().map(|m| m.id.clone());
        }
    }

    pub fn reload_recipes(&self) {
        self.load_recipes();
        self.changed(Kind::Recipes);
    }

    pub fn reload_docs(&self) {
        self.load_docs();
        self.changed(Kind::Docs);
    }

    pub fn reload_all(&self) {
        self.load_all();
        self.changed(Kind::All);
    }

    /// Runs `work` on a worker thread and `done` on the main loop with its result.
    pub fn background<T: Send + 'static>(
        self: &Rc<Self>,
        work: impl FnOnce() -> T + Send + 'static,
        done: impl FnOnce(&Rc<Self>, T) + 'static,
    ) {
        let st = self.clone();
        st.busy.set(st.busy.get() + 1);
        glib::MainContext::default().spawn_local(async move {
            let result = gio::spawn_blocking(work).await;
            st.busy.set(st.busy.get().saturating_sub(1));
            if let Ok(r) = result {
                done(&st, r);
            }
        });
    }

    /// Another device changed the synced folder -> reload (called every 3 s).
    pub fn poll(self: &Rc<Self>) {
        if self.demo || !self.is_open() || self.busy.get() > 0 || self.data.borrow().status.demo == Some(true) {
            return;
        }
        self.background(
            || core::call(json!({"cmd": "poll"})).ok().and_then(|v| v.as_bool()).unwrap_or(false),
            |st, changed| {
                if changed {
                    st.reload_all();
                    let service = i18n::service(st.data.borrow().status.service.as_deref().unwrap_or(""));
                    st.say_text(&tf("Änderungen aus %@ geladen", &[&service]));
                }
            },
        );
    }

    // ---------- cookbooks ----------

    pub fn open_cookbook(&self, path: &str, copy: bool) {
        match core::get::<Status>(json!({"cmd": "open", "dir": path, "copy": copy})) {
            Ok(s) => {
                let name = s.folder.clone().unwrap_or_default();
                self.data.borrow_mut().status = s;
                *self.filter.borrow_mut() = Filter::All;
                self.load_all();
                *self.selected.borrow_mut() = self.visible().first().map(|s| s.uid.clone());
                self.changed(Kind::All);
                self.say_text(&tf("Kochbuch „%@“ geöffnet", &[&name]));
            }
            Err(e) => self.say_text(&e),
        }
    }

    pub fn open_demo(&self) {
        if let Ok(s) = core::get::<Status>(json!({"cmd": "open_demo"})) {
            self.data.borrow_mut().status = s;
            self.load_all();
            *self.selected.borrow_mut() = self.visible().first().map(|s| s.uid.clone());
            self.changed(Kind::All);
        }
    }

    pub fn forget_cookbook(&self, path: &str) {
        if let Ok(s) = core::get(json!({"cmd": "forget_cookbook", "dir": path})) {
            self.data.borrow_mut().status = s;
            self.changed(Kind::All);
        }
    }

    pub fn cookbook_name(&self) -> String {
        let d = self.data.borrow();
        if d.status.demo == Some(true) {
            return t("Mein Kochbuch");
        }
        d.status.folder.clone().unwrap_or_else(|| t("Mein Kochbuch"))
    }

    pub fn rescan(&self) {
        if let Ok(s) = core::get(json!({"cmd": "rescan"})) {
            self.data.borrow_mut().status = s;
        }
        self.reload_all();
        self.say("Synchronisiert");
    }

    pub fn choose_cookbook(self: &Rc<Self>, copy: bool) {
        let dialog = gtk::FileDialog::builder().title(t("Ordner für Rezepte wählen")).modal(true).build();
        let st = self.clone();
        dialog.select_folder(Some(&self.window), None::<&gio::Cancellable>, move |res| {
            let Ok(f) = res else { return };
            let Some(p) = f.path() else { return };
            let copy = copy && st.is_open() && st.data.borrow().status.demo != Some(true);
            st.open_cookbook(&p.to_string_lossy(), copy);
        });
    }

    // ---------- recipes ----------

    pub fn summary(&self, uid: &str) -> Option<Summary> {
        let d = self.data.borrow();
        d.recipes.iter().chain(d.trash.iter()).find(|s| s.uid == uid).cloned()
    }

    pub fn in_trash(&self, uid: &str) -> bool {
        self.data.borrow().trash.iter().any(|s| s.uid == uid)
    }

    pub fn count(&self, f: &Filter) -> usize {
        let d = self.data.borrow();
        match f {
            Filter::All => d.recipes.len(),
            Filter::Newest => d.recipes.len().min(50),
            Filter::TopRated => d.recipes.iter().filter(|r| r.rating >= 4).count(),
            Filter::Favorites => d.recipes.iter().filter(|r| r.on_favorites).count(),
            Filter::Uncategorized => d.recipes.iter().filter(|r| r.categories.is_empty()).count(),
            Filter::Trash => d.trash.len(),
            Filter::Category(c) => d.recipes.iter().filter(|r| r.categories.contains(c)).count(),
        }
    }

    pub fn visible(&self) -> Vec<Summary> {
        let d = self.data.borrow();
        let filter = self.filter.borrow().clone();
        let mut list: Vec<Summary> = match &filter {
            Filter::All => d.recipes.clone(),
            Filter::Newest => {
                let mut v = d.recipes.clone();
                v.sort_by(|a, b| b.created.cmp(&a.created));
                v.truncate(50);
                v
            }
            Filter::TopRated => d.recipes.iter().filter(|r| r.rating >= 4).cloned().collect(),
            Filter::Favorites => d.recipes.iter().filter(|r| r.on_favorites).cloned().collect(),
            Filter::Uncategorized => d.recipes.iter().filter(|r| r.categories.is_empty()).cloned().collect(),
            Filter::Trash => d.trash.clone(),
            Filter::Category(c) => d.recipes.iter().filter(|r| r.categories.contains(c)).cloned().collect(),
        };
        if let Some(hits) = self.search_hits.borrow().as_ref() {
            let q = self.search.borrow().to_lowercase();
            list.retain(|s| hits.contains(&s.uid) || (filter == Filter::Trash && s.name.to_lowercase().contains(&q)));
        }
        let key = |s: &Summary| s.name.to_lowercase();
        match (&filter, self.prefs.borrow().sort) {
            (Filter::Newest, _) => {}
            (Filter::TopRated, _) | (_, Sort::Rating) => list.sort_by(|a, b| b.rating.cmp(&a.rating).then_with(|| key(a).cmp(&key(b)))),
            (_, Sort::Name) => list.sort_by_key(key),
            (_, Sort::Created) => list.sort_by(|a, b| b.created.cmp(&a.created)),
            (_, Sort::Time) => list.sort_by_key(|s| minutes(&s.total_time)),
        }
        list
    }

    pub fn set_search(&self, q: &str) {
        *self.search.borrow_mut() = q.to_string();
        self.update_search();
        self.changed(Kind::Recipes);
    }

    fn update_search(&self) {
        let q = self.search.borrow().trim().to_string();
        *self.search_hits.borrow_mut() = if q.is_empty() {
            None
        } else {
            Some(core::get::<Vec<String>>(json!({"cmd": "search", "query": q})).unwrap_or_default().into_iter().collect())
        };
    }

    pub fn recipe(&self, uid: &str) -> Option<Recipe> {
        core::get(json!({"cmd": "recipe", "uid": uid})).ok()
    }

    pub fn set_filter(&self, f: Filter) {
        if *self.filter.borrow() == f {
            return;
        }
        *self.filter.borrow_mut() = f;
        let first = self.visible().first().map(|s| s.uid.clone());
        *self.selected.borrow_mut() = first;
        self.factor.set(1.0);
        self.changed(Kind::Recipes);
    }

    pub fn select(&self, uid: &str) {
        if self.selected.borrow().as_deref() != Some(uid) {
            *self.selected.borrow_mut() = Some(uid.to_string());
            self.factor.set(1.0);
            self.changed(Kind::Recipes);
        }
    }

    /// Show a recipe (from a pinned entry, the meal plan, a menu, after import).
    pub fn open(&self, uid: &str) {
        if !self.visible().iter().any(|s| s.uid == uid) {
            *self.filter.borrow_mut() = if self.in_trash(uid) { Filter::Trash } else { Filter::All };
            self.search.borrow_mut().clear();
            self.update_search();
        }
        *self.selected.borrow_mut() = Some(uid.to_string());
        self.factor.set(1.0);
        self.changed(Kind::Recipes);
        self.go("recipes");
    }

    /// Change some fields of a recipe (rating, favourite …) and save it.
    pub fn update(&self, uid: &str, mut fields: serde_json::Map<String, Value>) {
        fields.insert("uid".into(), json!(uid));
        match core::call(json!({"cmd": "update", "fields": fields})) {
            Ok(_) => self.reload_recipes(),
            Err(e) => self.say_text(&e),
        }
    }

    pub fn set_rating(&self, uid: &str, stars: i64) {
        let mut f = serde_json::Map::new();
        f.insert("rating".into(), json!(stars));
        self.update(uid, f);
    }

    pub fn toggle_favorite(&self, uid: &str) {
        let on = self.summary(uid).is_some_and(|s| s.on_favorites);
        let mut f = serde_json::Map::new();
        f.insert("on_favorites".into(), json!(!on));
        self.update(uid, f);
    }

    /// Saves an edited or new recipe; returns false (and says why) if it was not saved.
    pub fn save_recipe(&self, mut r: Recipe) -> bool {
        r.name = r.name.trim().to_string();
        if r.name.is_empty() {
            self.say("Bitte gib dem Rezept einen Namen");
            return false;
        }
        let mut v = core::to_value(&r);
        if r.photo_data.is_none() {
            v["photo_data"] = Value::Null;
        }
        match core::call(json!({"cmd": "update", "fields": v})) {
            Ok(_) => {
                self.load_recipes();
                self.say_text(&tf("„%@“ gespeichert", &[&r.name]));
                self.open(&r.uid);
                true
            }
            Err(e) => {
                self.say_text(&e);
                false
            }
        }
    }

    pub fn move_to_trash(&self, uid: &str) {
        let name = self.summary(uid).map(|s| s.name).unwrap_or_else(|| t("Rezept"));
        let next = self.neighbour(uid);
        if let Err(e) = core::call(json!({"cmd": "trash", "uid": uid})) {
            self.say_text(&e);
            return;
        }
        let pinned = self.data.borrow().settings.pinned.iter().any(|p| p == uid);
        if pinned {
            self.data.borrow_mut().settings.pinned.retain(|p| p != uid);
            self.save_doc("settings");
        }
        *self.selected.borrow_mut() = next;
        self.reload_recipes();
        self.say_text(&tf("„%@“ in den Papierkorb gelegt", &[&name]));
    }

    fn neighbour(&self, uid: &str) -> Option<String> {
        let v = self.visible();
        let i = v.iter().position(|s| s.uid == uid)?;
        v.get(i + 1).or_else(|| i.checked_sub(1).and_then(|j| v.get(j))).map(|s| s.uid.clone())
    }

    pub fn restore(&self, uid: &str) {
        let _ = core::call(json!({"cmd": "restore", "uid": uid}));
        self.reload_recipes();
        self.say("Wiederhergestellt");
    }

    pub fn purge(&self, uid: Option<&str>) {
        let next = uid.and_then(|u| self.neighbour(u));
        let mut req = json!({"cmd": "purge"});
        if let Some(u) = uid {
            req["uid"] = json!(u);
        }
        let _ = core::call(req);
        *self.selected.borrow_mut() = next;
        self.reload_recipes();
    }

    pub fn toggle_pin(&self, uid: &str) {
        {
            let mut d = self.data.borrow_mut();
            if d.settings.pinned.iter().any(|p| p == uid) {
                d.settings.pinned.retain(|p| p != uid);
            } else {
                d.settings.pinned.push(uid.to_string());
            }
        }
        self.save_doc("settings");
        self.changed(Kind::Recipes);
    }

    pub fn add_category(&self, name: &str) {
        let n = name.trim();
        if n.is_empty() || self.data.borrow().settings.categories.iter().any(|c| c == n) {
            return;
        }
        self.data.borrow_mut().settings.categories.push(n.to_string());
        self.save_doc("settings");
        self.reload_recipes();
    }

    /// All category names: the cookbook's list plus those recipes use.
    pub fn category_names(&self) -> Vec<String> {
        let d = self.data.borrow();
        let mut v: Vec<String> = d.settings.categories.clone();
        for c in &d.categories {
            if !v.contains(&c.name) {
                v.push(c.name.clone());
            }
        }
        v
    }

    // ---------- import / export ----------

    pub fn import(self: &Rc<Self>, paths: Vec<std::path::PathBuf>) {
        if paths.is_empty() || !self.is_open() {
            return;
        }
        self.say("Importiere …");
        self.background(
            move || core::get::<core::ImportReport>(json!({"cmd": "import", "paths": paths})),
            |st, r| match r {
                Ok(r) => {
                    st.reload_recipes();
                    let mut msg = tf("%lld neu, %lld aktualisiert aus %lld Dateien", &[&r.added, &r.updated, &r.files]);
                    if !r.errors.is_empty() {
                        msg.push_str(" · ");
                        msg.push_str(&tf("%lld Hinweise", &[&r.errors.len()]));
                    }
                    st.say_text(&msg);
                    if !r.last.is_empty() && r.added + r.updated == 1 {
                        st.open(&r.last);
                    }
                }
                Err(e) => st.say_text(&e),
            },
        );
    }

    pub fn choose_import(self: &Rc<Self>, folder: bool) {
        let st = self.clone();
        if folder {
            let dialog = gtk::FileDialog::builder().title(t("Ordner importieren …")).modal(true).build();
            dialog.select_multiple_folders(Some(&self.window), None::<&gio::Cancellable>, move |res| {
                if let Ok(list) = res {
                    st.import(paths_of(&list));
                }
            });
            return;
        }
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(&t("Rezeptdateien")));
        for ext in core::IMPORT_EXTENSIONS {
            filter.add_suffix(ext);
        }
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        let dialog = gtk::FileDialog::builder().title(t("Rezepte importieren")).modal(true).filters(&filters).build();
        dialog.open_multiple(Some(&self.window), None::<&gio::Cancellable>, move |res| {
            if let Ok(list) = res {
                st.import(paths_of(&list));
            }
        });
    }

    /// Save recipes as a file (`uids` empty = whole cookbook).
    pub fn export(self: &Rc<Self>, uids: Vec<String>, suggested: &str, format: &str) {
        let count = if uids.is_empty() { self.data.borrow().recipes.len() } else { uids.len() };
        if count == 0 {
            return;
        }
        let ext = core::export_ext(format, count);
        let stem = rezeptbuch_core::recipe::safe_file_stem(suggested);
        let dialog = gtk::FileDialog::builder().title(t("Rezepte exportieren")).initial_name(format!("{stem}.{ext}")).modal(true).build();
        let (st, format) = (self.clone(), format.to_string());
        dialog.save(Some(&self.window), None::<&gio::Cancellable>, move |res| {
            let Ok(f) = res else { return };
            let Some(mut path) = f.path() else { return };
            if path.extension().is_none_or(|e| e.to_string_lossy().to_lowercase() != ext) {
                path.set_extension(&ext);
            }
            match core::call(json!({"cmd": "export", "uids": uids, "path": path, "format": format})) {
                Ok(n) => st.say_text(&tf("%lld Rezepte exportiert", &[&n.as_u64().unwrap_or(count as u64)])),
                Err(e) => st.say_text(&e),
            }
        });
    }

    pub fn set_storage_format(self: &Rc<Self>, id: &str, convert: bool) {
        self.data.borrow_mut().settings.storage_format = id.to_string();
        if convert {
            self.say("Wandle Rezepte um …");
        }
        let id = id.to_string();
        self.background(
            move || core::call(json!({"cmd": "set_format", "format": id, "convert": convert})),
            move |st, r| match r {
                Ok(v) => {
                    st.reload_all();
                    if convert {
                        let n = v.get("converted").and_then(Value::as_u64).unwrap_or(0);
                        st.say_text(&tf("%lld Rezepte umgewandelt", &[&n]));
                    } else {
                        st.say("Speicherformat geändert");
                    }
                }
                Err(e) => st.say_text(&e),
            },
        );
    }

    /// "Paste text → recipe": the core recognises title, ingredients and steps.
    pub fn recipe_from_text(&self, text: &str) -> Option<Recipe> {
        if text.trim().is_empty() {
            self.say("Die Zwischenablage enthält keinen Text");
            return None;
        }
        match core::get::<Recipe>(json!({"cmd": "parse_text", "text": text})) {
            Ok(mut r) => {
                if r.uid.is_empty() {
                    r.uid = core::new_id();
                }
                r.created = core::stamp();
                Some(r)
            }
            Err(e) => {
                self.say_text(&e);
                None
            }
        }
    }

    /// "Paste URL and import": download the page on a worker thread, the core finds the recipe.
    pub fn web_import(self: &Rc<Self>, url: &str, done: impl FnOnce(&Rc<Self>, Result<Recipe, String>) + 'static) {
        let url = url.to_string();
        self.background(move || fetch_recipe(&url), done);
    }

    // ---------- documents (shopping, pantry, meal plan, menus) ----------

    pub fn save_doc(&self, name: &str) {
        let value = {
            let d = self.data.borrow();
            match name {
                "groceries" => core::to_value(&d.groceries),
                "pantry" => core::to_value(&d.pantry),
                "meals" => core::to_value(&d.meals),
                "menus" => core::to_value(&d.menus),
                _ => core::to_value(&d.settings),
            }
        };
        if let Err(e) = core::call(json!({"cmd": "doc_set", "name": name, "value": value})) {
            self.say_text(&e);
        }
    }

    /// Changes a document, saves it and refreshes the pages.
    pub fn edit_doc(&self, name: &str, f: impl FnOnce(&mut Data)) {
        f(&mut self.data.borrow_mut());
        self.save_doc(name);
        self.changed(Kind::Docs);
    }

    pub fn list_index(&self) -> Option<usize> {
        let d = self.data.borrow();
        let sel = self.selected_list.borrow();
        d.groceries.iter().position(|l| Some(&l.id) == sel.as_ref()).or(if d.groceries.is_empty() { None } else { Some(0) })
    }

    pub fn add_to_groceries(&self, uids: &[String], factor: f64) {
        if uids.is_empty() {
            return;
        }
        if self.data.borrow().groceries.is_empty() {
            self.edit_doc("groceries", |d| {
                d.groceries.push(GroceryList { id: core::new_id(), name: t("Einkaufsliste"), items: vec![] });
            });
        }
        let list = self.selected_list.borrow().clone().or_else(|| self.data.borrow().groceries.first().map(|l| l.id.clone())).unwrap_or_default();
        let n: u64 = core::get(json!({"cmd": "grocery_add_recipes", "list_id": list, "uids": uids, "factor": factor})).unwrap_or(0);
        self.reload_docs();
        self.say_text(&tf("%lld Zutaten auf die Einkaufsliste gesetzt", &[&n]));
    }

    pub fn grocery_item(text: &str) -> Option<GroceryItem> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let (q, rest) = core::split_quantity(text);
        let name = if rest.is_empty() { text.to_string() } else { rest };
        let aisle = core::aisle(&name);
        Some(GroceryItem { id: core::new_id(), name, quantity: q, aisle, ..Default::default() })
    }

    pub fn add_grocery_text(&self, text: &str) {
        let Some(item) = Self::grocery_item(text) else { return };
        if self.data.borrow().groceries.is_empty() {
            self.data.borrow_mut().groceries.push(GroceryList { id: core::new_id(), name: t("Einkaufsliste"), items: vec![] });
            *self.selected_list.borrow_mut() = self.data.borrow().groceries.first().map(|l| l.id.clone());
        }
        let Some(li) = self.list_index() else { return };
        self.edit_doc("groceries", |d| d.groceries[li].items.push(item));
    }

    pub fn groceries_from_text(&self, text: &str) {
        let names: Vec<String> = core::get(json!({"cmd": "list_items", "text": text})).unwrap_or_default();
        for line in &names {
            self.add_grocery_text(line);
        }
        self.say_text(&tf("%lld Artikel übernommen", &[&names.len()]));
    }

    pub fn add_pantry_text(&self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let (q, rest) = core::split_quantity(text);
        let name = if rest.is_empty() { text.to_string() } else { rest };
        let aisle = core::aisle(&name);
        self.edit_doc("pantry", |d| d.pantry.push(PantryItem { name, quantity: q, aisle, ..Default::default() }));
    }

    // ---------- timers ----------

    pub fn start_timer(&self, label: &str, seconds: u64) {
        let id = self.next_timer.get() + 1;
        self.next_timer.set(id);
        let total = Duration::from_secs(seconds.max(1));
        self.timers.borrow_mut().push(CookTimer { id, label: label.to_string(), end: Some(Instant::now() + total), left: total, finished: false });
        self.say_text(&tf("Timer „%@“ gestartet", &[&label]));
        self.changed(Kind::Timers);
    }

    pub fn toggle_timer(&self, id: u64) {
        if let Some(tm) = self.timers.borrow_mut().iter_mut().find(|x| x.id == id) {
            if let Some(end) = tm.end {
                tm.left = end.saturating_duration_since(Instant::now());
                tm.end = None;
            } else if !tm.finished {
                tm.end = Some(Instant::now() + tm.left);
            }
        }
        self.changed(Kind::Timers);
    }

    pub fn remove_timer(&self, id: u64) {
        self.timers.borrow_mut().retain(|x| x.id != id);
        self.changed(Kind::Timers);
    }

    /// Every second: finished timers ring through the desktop's notifications.
    pub fn tick_timers(&self) {
        let mut rang = vec![];
        for tm in self.timers.borrow_mut().iter_mut() {
            if !tm.finished && tm.end.is_some_and(|e| e <= Instant::now()) {
                tm.finished = true;
                tm.end = None;
                tm.left = Duration::ZERO;
                rang.push(tm.label.clone());
            }
        }
        for label in &rang {
            let n = gio::Notification::new(label);
            n.set_body(Some(&t("Timer abgelaufen")));
            n.set_priority(gio::NotificationPriority::Urgent);
            self.app.send_notification(None, &n);
            self.say_text(&format!("⏰ {label} – {}", t("Timer abgelaufen")));
        }
        if !self.timers.borrow().is_empty() {
            self.changed(Kind::Timers);
        }
    }

    // ---------- preferences ----------

    pub fn set_lang(&self, lang: Option<&str>) {
        self.prefs.borrow_mut().lang = lang.map(str::to_string);
        self.prefs.borrow().save();
        i18n::set_lang(self.prefs.borrow().language());
        self.say("Die Sprache gilt nach einem Neustart überall");
        self.changed(Kind::All);
    }

    pub fn set_sort(&self, sort: Sort) {
        self.prefs.borrow_mut().sort = sort;
        if !self.demo {
            self.prefs.borrow().save();
        }
        self.changed(Kind::Recipes);
    }
}

fn paths_of(list: &gio::ListModel) -> Vec<std::path::PathBuf> {
    (0..list.n_items()).filter_map(|i| list.item(i).and_downcast::<gio::File>().and_then(|f| f.path())).collect()
}

// ---------- web import and photos (worker threads) ----------

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) Recipe-Journal/0.6 (recipe import)";

fn fetch_bytes(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut resp = agent.get(url).call().map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    resp.body_mut().as_reader().take(limit).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

pub fn normalize_url(input: &str) -> String {
    let u = input.trim();
    if u.starts_with("http://") || u.starts_with("https://") {
        u.to_string()
    } else {
        format!("https://{u}")
    }
}

fn fetch_recipe(url: &str) -> Result<Recipe, String> {
    let url = normalize_url(url);
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(25))).user_agent(USER_AGENT).build().into();
    let bytes = fetch_bytes(&agent, &url, 12 * 1024 * 1024)?;
    let html = String::from_utf8_lossy(&bytes).to_string();
    let found: Vec<Recipe> = core::get(json!({"cmd": "parse_web", "scripts": [], "url": url, "html": html}))?;
    let mut r = found.into_iter().next().ok_or_else(|| "Auf dieser Seite wurden keine Rezeptdaten gefunden".to_string())?;
    if r.photo_data.is_none() && r.image_url.starts_with("http") {
        if let Ok((data, hash)) = fetch_bytes(&agent, &r.image_url, 15 * 1024 * 1024).and_then(|b| encode_photo_bytes(&b)) {
            r.photo_data = Some(data);
            r.photo_hash = hash;
            r.photo = format!("{}.jpg", core::new_id());
        }
    }
    if r.uid.is_empty() {
        r.uid = core::new_id();
    }
    if r.created.is_empty() {
        r.created = core::stamp();
    }
    Ok(r)
}

/// Photo for a recipe: JPEG, at most 1400 px, base64 plus its SHA-256 (as the other apps store it).
pub fn encode_photo_bytes(bytes: &[u8]) -> Result<(String, String), String> {
    use base64::Engine;
    let img = image::load_from_memory(bytes).map_err(|e| format!("{}: {e}", t("Foto nicht lesbar")))?;
    let img = if img.width() > 1400 || img.height() > 1400 { img.resize(1400, 1400, image::imageops::FilterType::Triangle) } else { img };
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode_image(&img.to_rgb8()).map_err(|e| e.to_string())?;
    let hash = rezeptbuch_core::recipe::sha256_hex(&out);
    Ok((base64::engine::general_purpose::STANDARD.encode(&out), hash))
}

/// The recipe's photo as a texture (None if it has none).
pub fn photo_texture(uid: &str) -> Option<gtk::gdk::Texture> {
    use base64::Engine;
    let b64: String = core::get(json!({"cmd": "photo", "uid": uid})).ok()?;
    let clean: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = base64::engine::general_purpose::STANDARD.decode(clean).ok()?;
    gtk::gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).ok()
}

pub fn photo_texture_b64(b64: &str) -> Option<gtk::gdk::Texture> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    gtk::gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).ok()
}

pub fn factor_label(f: f64) -> String {
    if f == 0.5 {
        "½×".into()
    } else if f == 1.5 {
        "1½×".into()
    } else {
        format!("{}×", f as i64)
    }
}
