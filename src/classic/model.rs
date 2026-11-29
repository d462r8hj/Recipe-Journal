//! Everything the window shows. Data lives in the Rust core; this mirrors it
//! (like AppModel.swift) and turns clicks into core commands.

use std::collections::HashSet;
use std::path::PathBuf;

use eframe::egui;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{self, CategoryCount, CookbookSettings, GroceryItem, GroceryList, Meal, PantryItem, Recipe, RecipeMenu, Status, Step, Summary, TimerHint};
use super::i18n::{self, t, tf, Lang};
use super::jobs::{Done, Jobs, Photos, Pick};
use super::timers::Timers;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Section {
    Recipes,
    Groceries,
    Pantry,
    MealPlan,
    Menus,
    Share,
    Settings,
}

impl Section {
    pub const ALL: [Section; 7] =
        [Section::Recipes, Section::Groceries, Section::Pantry, Section::MealPlan, Section::Menus, Section::Share, Section::Settings];

    pub fn title(self) -> String {
        t(match self {
            Section::Recipes => "Rezepte",
            Section::Groceries => "Einkaufsliste",
            Section::Pantry => "Vorratskammer",
            Section::MealPlan => "Speiseplaner",
            Section::Menus => "Menüs",
            Section::Share => "Teilen & Import",
            Section::Settings => "Einstellungen",
        })
    }

    pub fn icon(self) -> &'static str {
        match self {
            Section::Recipes => "📖",
            Section::Groceries => "cart",
            Section::Pantry => "shelf",
            Section::MealPlan => "📅",
            Section::Menus => "🍽",
            Section::Share => "⇅",
            Section::Settings => "⚙",
        }
    }
}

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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sort {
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ViewMode {
    List,
    Compact,
    Grid,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

/// Settings of this computer (not synced): language, look, list view.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// None = like the system
    pub lang: Option<String>,
    pub theme: ThemeChoice,
    pub view_mode: ViewMode,
    pub sort: Sort,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { lang: None, theme: ThemeChoice::System, view_mode: ViewMode::List, sort: Sort::Name }
    }
}

impl Prefs {
    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("rezeptbuch/desktop.json"))
    }

    pub fn load() -> Self {
        Self::path().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(p) = Self::path() {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, serde_json::to_vec_pretty(self).unwrap_or_default());
        }
    }

    pub fn language(&self) -> Lang {
        match self.lang.as_deref() {
            Some("de") => Lang::De,
            Some("en") => Lang::En,
            _ => i18n::system_lang(),
        }
    }
}

pub struct Draft {
    pub recipe: Recipe,
    pub is_new: bool,
    pub new_category: String,
}

/// One ingredient line, ready to draw.
pub enum IngLine {
    Gap,
    Heading(String),
    Item { qty: String, rest: String },
}

/// The open recipe with everything computed by the core (scaled, split, timers).
pub struct Detail {
    pub uid: String,
    pub hash: String,
    pub factor: f64,
    pub recipe: Recipe,
    pub ingredients: Vec<IngLine>,
    pub steps: Vec<(Step, Vec<TimerHint>)>,
}

impl Detail {
    pub fn build(recipe: Recipe, hash: String, factor: f64) -> Self {
        let scaled = core::scaled(&recipe.ingredients, factor);
        let ingredients = scaled
            .lines()
            .map(|raw| {
                let line = raw.trim();
                if line.is_empty() {
                    IngLine::Gap
                } else if core::is_heading(line) {
                    IngLine::Heading(line.trim_end_matches(':').to_string())
                } else {
                    let (qty, rest) = core::split_quantity(line);
                    IngLine::Item { qty, rest }
                }
            })
            .collect();
        let steps = core::steps(&recipe.directions)
            .into_iter()
            .map(|s| {
                let hints = if s.heading { Vec::new() } else { core::timers(&s.text) };
                (s, hints)
            })
            .collect();
        Detail { uid: recipe.uid.clone(), hash, factor, recipe, ingredients, steps }
    }
}

pub struct Cooking {
    pub index: usize,
    pub factor: f64,
    pub checked: HashSet<usize>,
    pub detail: Detail,
}

pub enum Dialog {
    NewCategory(String),
    NewList(String),
    NewMenu(String),
    NewTimer { label: String, minutes: u32 },
    MealPicker { date: String, slot: usize, query: String },
    MenuAddRecipe { query: String },
    WebImport { url: String, error: Option<String> },
    TextImport { text: String },
    ListFromText { text: String },
    PurgeAll,
    Shortcuts,
}

pub struct Model {
    pub status: Status,
    pub recipes: Vec<Summary>,
    pub trash: Vec<Summary>,
    pub categories: Vec<CategoryCount>,
    pub groceries: Vec<GroceryList>,
    pub pantry: Vec<PantryItem>,
    pub meals: Vec<Meal>,
    pub menus: Vec<RecipeMenu>,
    pub settings: CookbookSettings,

    pub section: Section,
    pub filter: Filter,
    pub search: String,
    search_hits: Option<HashSet<String>>,
    pub selected: Option<String>,
    /// Grid view: a recipe is opened over the grid.
    pub grid_open: bool,
    pub factor: f64,
    pub checked: HashSet<usize>,
    pub detail: Option<Detail>,
    pub editing: Option<Draft>,
    pub cooking: Option<Cooking>,
    pub dialog: Option<Dialog>,

    pub selected_list: Option<String>,
    pub selected_menu: Option<String>,
    pub pantry_filter: String,
    pub week_offset: i64,
    pub share_page: &'static str,
    pub settings_page: &'static str,
    pub grocery_by_recipe: bool,
    pub new_item: String,
    pub new_pantry: String,
    pub export_format: &'static str,
    pub export_scope: String,
    pub copy_on_move: bool,

    pub prefs: Prefs,
    saved_prefs: Prefs,
    pub toast: Option<(String, f64)>,
    pub busy: Option<String>,
    pub jobs: Jobs,
    pub photos: Photos,
    pub timers: Timers,
    pub needs_onboarding: bool,
    pub screenshot_mode: bool,
    pub focus_search: bool,
    pub scroll_to_selection: bool,
    pub pending_files: Vec<PathBuf>,
    /// A system file dialog is open (only one at a time).
    pub picking: bool,
    ctx: egui::Context,
    last_poll: f64,
    pub now: f64,
}

/// "1 Std. 20 Min." -> 80, for sorting by time.
fn minutes(s: &str) -> i64 {
    let nums: Vec<i64> = s.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect();
    let l = s.to_lowercase();
    if l.contains("std") || l.contains("hour") || l.contains('h') && !l.contains("min") {
        if let Some(h) = nums.first() {
            return h * 60 + nums.get(1).copied().unwrap_or(0);
        }
    }
    nums.first().copied().unwrap_or(i64::MAX)
}

fn natural_key(s: &str) -> String {
    s.to_lowercase()
}

impl Model {
    pub fn new(ctx: &egui::Context, demo: bool, files: Vec<PathBuf>) -> Self {
        let prefs = if demo { Prefs::default() } else { Prefs::load() };
        i18n::set_lang(if demo { i18n::system_lang() } else { prefs.language() });
        let mut m = Model {
            status: Status::default(),
            recipes: Vec::new(),
            trash: Vec::new(),
            categories: Vec::new(),
            groceries: Vec::new(),
            pantry: Vec::new(),
            meals: Vec::new(),
            menus: Vec::new(),
            settings: CookbookSettings::default(),
            section: Section::Recipes,
            filter: Filter::All,
            search: String::new(),
            search_hits: None,
            selected: None,
            grid_open: false,
            factor: 1.0,
            checked: HashSet::new(),
            detail: None,
            editing: None,
            cooking: None,
            dialog: None,
            selected_list: None,
            selected_menu: None,
            pantry_filter: "Alle".into(),
            week_offset: 0,
            share_page: "export",
            settings_page: "storage",
            grocery_by_recipe: false,
            new_item: String::new(),
            new_pantry: String::new(),
            export_format: "json",
            export_scope: "Alle".into(),
            copy_on_move: true,
            saved_prefs: prefs.clone(),
            prefs,
            toast: None,
            busy: None,
            jobs: Jobs::new(),
            photos: Photos::new(ctx),
            timers: Timers::default(),
            needs_onboarding: false,
            screenshot_mode: demo,
            focus_search: false,
            scroll_to_selection: false,
            pending_files: files,
            picking: false,
            ctx: ctx.clone(),
            last_poll: 0.0,
            now: 0.0,
        };
        // screenshots use the sample recipes unless REZEPTBUCH_SHOT_DEMO=0 (then the saved cookbook)
        let samples = demo && std::env::var("REZEPTBUCH_SHOT_DEMO").as_deref() != Ok("0");
        let cmd = if samples { "open_demo" } else { "open_saved" };
        match core::get::<Status>(json!({"cmd": cmd})) {
            Ok(s) => m.status = s,
            Err(e) => m.say_text(e),
        }
        m.needs_onboarding = !m.status.open;
        m.reload_all();
        m.selected = m.visible().first().map(|s| s.uid.clone());
        if demo {
            m.screenshot_view();
        }
        m.start_pending_import(ctx);
        m
    }

    /// Screenshots of other screens (docs, checks): REZEPTBUCH_SHOT_VIEW=groceries|pantry|meals|menus|share|settings|cook|edit|grid
    fn screenshot_view(&mut self) {
        let Ok(view) = std::env::var("REZEPTBUCH_SHOT_VIEW") else { return };
        match view.as_str() {
            "groceries" => self.section = Section::Groceries,
            "pantry" => self.section = Section::Pantry,
            "meals" => self.section = Section::MealPlan,
            "menus" => self.section = Section::Menus,
            "share" => self.section = Section::Share,
            "web" => {
                self.section = Section::Share;
                self.share_page = "web";
            }
            "settings" => self.section = Section::Settings,
            "appearance" => {
                self.section = Section::Settings;
                self.settings_page = "appearance";
            }
            "grid" => self.prefs.view_mode = ViewMode::Grid,
            "cook" => {
                if let Some(u) = self.selected.clone() {
                    self.timers.start("Apfelkuchen: Schritt 3", 2400);
                    self.start_cooking(&u);
                    if let Some(c) = &mut self.cooking {
                        c.index = 2.min(c.detail.steps.len().saturating_sub(1));
                    }
                }
            }
            "edit" => {
                if let Some(u) = self.selected.clone() {
                    self.edit(&u);
                }
            }
            _ => {}
        }
    }

    // ---------- messages ----------

    pub fn say(&mut self, german: &str) {
        self.say_text(t(german));
    }

    pub fn say_text(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), self.now));
    }

    // ---------- loading ----------

    pub fn reload_all(&mut self) {
        if !self.status.open {
            return;
        }
        self.reload_recipes();
        self.reload_docs();
    }

    pub fn reload_recipes(&mut self) {
        self.recipes = core::get(json!({"cmd": "recipes"})).unwrap_or_default();
        self.trash = core::get(json!({"cmd": "trash_list"})).unwrap_or_default();
        self.categories = core::get(json!({"cmd": "categories"})).unwrap_or_default();
        if let Ok(s) = core::get(json!({"cmd": "status"})) {
            self.status = s;
        }
        self.update_search();
        // the open recipe changed on disk or was removed -> rebuild
        if let Some(d) = &self.detail {
            match self.summary(&d.uid) {
                Some(s) if s.hash == d.hash => {}
                _ => self.detail = None,
            }
        }
    }

    pub fn reload_docs(&mut self) {
        self.groceries = core::get(json!({"cmd": "doc_get", "name": "groceries"})).unwrap_or_default();
        self.pantry = core::get(json!({"cmd": "doc_get", "name": "pantry"})).unwrap_or_default();
        self.meals = core::get(json!({"cmd": "doc_get", "name": "meals"})).unwrap_or_default();
        self.menus = core::get(json!({"cmd": "doc_get", "name": "menus"})).unwrap_or_default();
        self.settings = core::get(json!({"cmd": "doc_get", "name": "settings"})).unwrap_or_default();
        if self.selected_list.as_ref().is_none_or(|id| !self.groceries.iter().any(|l| &l.id == id)) {
            self.selected_list = self.groceries.first().map(|l| l.id.clone());
        }
        if self.selected_menu.as_ref().is_none_or(|id| !self.menus.iter().any(|m| &m.id == id)) {
            self.selected_menu = self.menus.first().map(|m| m.id.clone());
        }
    }

    /// Every frame: finished background work, sync with other devices.
    pub fn tick(&mut self, ctx: &egui::Context) {
        self.now = ctx.input(|i| i.time);
        for done in self.jobs.finished() {
            self.job_done(ctx, done);
        }
        if self.jobs.running == 0 && self.busy.is_some() {
            self.busy = None;
        }
        // Another device changed the synced folder -> reload (every 3 s, not while editing).
        if !self.screenshot_mode && self.status.open && self.status.demo != Some(true) {
            ctx.request_repaint_after(std::time::Duration::from_secs(3));
            if self.now - self.last_poll >= 3.0 && self.editing.is_none() && self.jobs.running == 0 {
                self.last_poll = self.now;
                self.jobs.poll(ctx);
            }
        }
        // files from "Open with" or drag and drop before a cookbook was open
        if self.status.open && !self.pending_files.is_empty() && self.jobs.running == 0 {
            self.start_pending_import(ctx);
        }
        for label in self.timers.tick() {
            super::platform::notify(&label, &t("Timer abgelaufen"));
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Critical));
            self.say_text(format!("⏰ {label} – {}", t("Timer abgelaufen")));
        }
        if self.timers.running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    fn job_done(&mut self, ctx: &egui::Context, done: Done) {
        match done {
            Done::Picked(what, paths) => self.picked(ctx, what, paths),
            Done::Poll(changed) => {
                if changed {
                    self.photos.clear();
                    self.reload_all();
                    let service = i18n::service(self.status.service.as_deref().unwrap_or(""));
                    self.say_text(tf("Änderungen aus %@ geladen", &[&service]));
                }
            }
            Done::Import(Ok(r)) => {
                self.reload_recipes();
                let mut msg = tf("%lld neu, %lld aktualisiert aus %lld Dateien", &[&r.added, &r.updated, &r.files]);
                if !r.errors.is_empty() {
                    msg.push_str(" · ");
                    msg.push_str(&tf("%lld Hinweise", &[&r.errors.len()]));
                    for e in r.errors.iter().take(3) {
                        eprintln!("Import: {e}");
                    }
                }
                self.say_text(msg);
                if !r.last.is_empty() && r.added + r.updated == 1 {
                    self.open(&r.last);
                }
            }
            Done::Import(Err(e)) => self.say_text(e),
            Done::Format { convert, result } => match result {
                Ok(v) => {
                    let n = v.get("converted").and_then(|x| x.as_u64()).unwrap_or(0);
                    self.photos.clear();
                    self.reload_all();
                    if convert {
                        self.say_text(tf("%lld Rezepte umgewandelt", &[&n]));
                    } else {
                        self.say("Speicherformat geändert");
                    }
                }
                Err(e) => self.say_text(e),
            },
            Done::Web(Ok(r)) => {
                self.dialog = None;
                self.section = Section::Recipes;
                self.editing = Some(Draft { recipe: r, is_new: true, new_category: String::new() });
                self.say("Bitte prüfen: Titel, Zutaten und Schritte wurden erkannt");
            }
            Done::Web(Err(e)) => {
                let msg = if e.starts_with("Auf dieser Seite") { t(&e) } else { tf("Seite konnte nicht geladen werden: %@", &[&e]) };
                if let Some(Dialog::WebImport { error, .. }) = &mut self.dialog {
                    *error = Some(msg);
                } else {
                    self.say_text(msg);
                }
            }
        }
        let _ = ctx;
    }

    // ---------- cookbooks ----------

    pub fn open_cookbook(&mut self, path: &str, copy: bool) {
        match core::get::<Status>(json!({"cmd": "open", "dir": path, "copy": copy})) {
            Ok(s) => {
                self.status = s;
                self.needs_onboarding = false;
                self.photos.clear();
                self.filter = Filter::All;
                self.detail = None;
                self.reload_all();
                self.selected = self.visible().first().map(|s| s.uid.clone());
                let name = self.status.folder.clone().unwrap_or_default();
                self.say_text(tf("Kochbuch „%@“ geöffnet", &[&name]));
            }
            Err(e) => self.say_text(e),
        }
    }

    pub fn open_demo(&mut self) {
        if let Ok(s) = core::get::<Status>(json!({"cmd": "open_demo"})) {
            self.status = s;
            self.needs_onboarding = false;
            self.reload_all();
            self.selected = self.visible().first().map(|s| s.uid.clone());
        }
    }

    /// Start a file dialog on a worker thread; the answer comes back in `job_done`.
    fn start_pick(&mut self, what: Pick, dialog: impl FnOnce() -> Vec<PathBuf> + Send + 'static) {
        if self.picking {
            return;
        }
        self.picking = true;
        let ctx = self.ctx.clone();
        self.busy = Some(t("Warte auf die Dateiauswahl …"));
        self.jobs.pick(&ctx, what, dialog);
    }

    pub fn pick_cookbook_folder(&mut self, copy: bool) {
        let title = t("Ordner für Rezepte wählen");
        let start = self.status.dir.as_ref().and_then(|d| std::path::Path::new(d).parent().map(|p| p.to_path_buf()));
        self.start_pick(Pick::Cookbook { copy }, move || {
            let mut dlg = rfd::FileDialog::new().set_title(title);
            if let Some(dir) = start {
                dlg = dlg.set_directory(dir);
            }
            dlg.pick_folder().into_iter().collect()
        });
    }

    pub fn forget_cookbook(&mut self, path: &str) {
        if let Ok(s) = core::get(json!({"cmd": "forget_cookbook", "dir": path})) {
            self.status = s;
        }
    }

    pub fn cookbook_name(&self) -> String {
        if self.status.demo == Some(true) {
            return t("Mein Kochbuch");
        }
        self.status.folder.clone().unwrap_or_else(|| t("Mein Kochbuch"))
    }

    pub fn rescan(&mut self) {
        if let Ok(s) = core::get(json!({"cmd": "rescan"})) {
            self.status = s;
        }
        self.photos.clear();
        self.reload_all();
        self.say("Synchronisiert");
    }

    pub fn reveal_folder(&self) {
        if let Some(d) = &self.status.dir {
            super::platform::reveal(std::path::Path::new(d));
        }
    }

    // ---------- recipes ----------

    pub fn summary(&self, uid: &str) -> Option<&Summary> {
        self.recipes.iter().find(|s| s.uid == uid).or_else(|| self.trash.iter().find(|s| s.uid == uid))
    }

    pub fn in_trash(&self, uid: &str) -> bool {
        self.trash.iter().any(|s| s.uid == uid)
    }

    pub fn count(&self, f: &Filter) -> usize {
        match f {
            Filter::All => self.recipes.len(),
            Filter::Newest => self.recipes.len().min(50),
            Filter::TopRated => self.recipes.iter().filter(|r| r.rating >= 4).count(),
            Filter::Favorites => self.recipes.iter().filter(|r| r.on_favorites).count(),
            Filter::Uncategorized => self.recipes.iter().filter(|r| r.categories.is_empty()).count(),
            Filter::Trash => self.trash.len(),
            Filter::Category(c) => self.recipes.iter().filter(|r| r.categories.contains(c)).count(),
        }
    }

    pub fn visible(&self) -> Vec<Summary> {
        let mut list: Vec<Summary> = match &self.filter {
            Filter::All => self.recipes.clone(),
            Filter::Newest => {
                let mut v = self.recipes.clone();
                v.sort_by(|a, b| b.created.cmp(&a.created));
                v.truncate(50);
                v
            }
            Filter::TopRated => self.recipes.iter().filter(|r| r.rating >= 4).cloned().collect(),
            Filter::Favorites => self.recipes.iter().filter(|r| r.on_favorites).cloned().collect(),
            Filter::Uncategorized => self.recipes.iter().filter(|r| r.categories.is_empty()).cloned().collect(),
            Filter::Trash => self.trash.clone(),
            Filter::Category(c) => self.recipes.iter().filter(|r| r.categories.contains(c)).cloned().collect(),
        };
        if let Some(hits) = &self.search_hits {
            list.retain(|s| hits.contains(&s.uid) || (self.filter == Filter::Trash && s.name.to_lowercase().contains(&self.search.to_lowercase())));
        }
        match (&self.filter, self.prefs.sort) {
            (Filter::Newest, _) => {}
            (Filter::TopRated, _) => list.sort_by(|a, b| b.rating.cmp(&a.rating).then_with(|| natural_key(&a.name).cmp(&natural_key(&b.name)))),
            (_, Sort::Name) => list.sort_by_key(|s| natural_key(&s.name)),
            (_, Sort::Created) => list.sort_by(|a, b| b.created.cmp(&a.created)),
            (_, Sort::Rating) => list.sort_by(|a, b| b.rating.cmp(&a.rating).then_with(|| natural_key(&a.name).cmp(&natural_key(&b.name)))),
            (_, Sort::Time) => list.sort_by_key(|s| minutes(&s.total_time)),
        }
        list
    }

    pub fn update_search(&mut self) {
        let q = self.search.trim();
        self.search_hits = if q.is_empty() {
            None
        } else {
            Some(core::get::<Vec<String>>(json!({"cmd": "search", "query": q})).unwrap_or_default().into_iter().collect())
        };
    }

    pub fn recipe(&self, uid: &str) -> Option<Recipe> {
        core::get(json!({"cmd": "recipe", "uid": uid})).ok()
    }

    /// The selected recipe, computed once per change (not every frame).
    pub fn ensure_detail(&mut self) {
        let Some(uid) = self.selected.clone() else {
            self.detail = None;
            return;
        };
        let Some(hash) = self.summary(&uid).map(|s| s.hash.clone()) else {
            self.detail = None;
            return;
        };
        let fresh = self.detail.as_ref().is_some_and(|d| d.uid == uid && d.hash == hash && d.factor == self.factor);
        if fresh {
            return;
        }
        // recipes in the trash have no "recipe" in the core -> the trash view shows the summary
        match self.recipe(&uid) {
            Some(r) => self.detail = Some(Detail::build(r, hash, self.factor)),
            None => self.detail = None,
        }
    }

    /// Show another filter; the first recipe in it is selected (three columns, like the Mac).
    pub fn set_filter(&mut self, f: Filter) {
        if self.filter != f {
            self.filter = f;
            self.grid_open = false;
            if let Some(first) = self.visible().first().map(|s| s.uid.clone()) {
                self.select(&first);
            } else {
                self.selected = None;
            }
        }
    }

    pub fn select(&mut self, uid: &str) {
        if self.selected.as_deref() != Some(uid) {
            self.selected = Some(uid.to_string());
            self.factor = 1.0;
            self.checked.clear();
        }
    }

    /// Show a recipe (from a pinned entry, the meal plan, a menu, after import).
    pub fn open(&mut self, uid: &str) {
        self.section = Section::Recipes;
        if !self.visible().iter().any(|s| s.uid == uid) {
            self.filter = if self.in_trash(uid) { Filter::Trash } else { Filter::All };
            self.search.clear();
            self.update_search();
        }
        self.select(uid);
        self.grid_open = true;
    }

    /// Change some fields of a recipe (rating, favourite …) and save it.
    pub fn update(&mut self, uid: &str, mut fields: serde_json::Map<String, serde_json::Value>) {
        fields.insert("uid".into(), json!(uid));
        match core::call(json!({"cmd": "update", "fields": fields})) {
            Ok(_) => self.reload_recipes(),
            Err(e) => self.say_text(e),
        }
    }

    pub fn set_rating(&mut self, uid: &str, stars: i64) {
        let mut f = serde_json::Map::new();
        f.insert("rating".into(), json!(stars));
        self.update(uid, f);
    }

    pub fn toggle_favorite(&mut self, uid: &str) {
        let on = self.summary(uid).is_some_and(|s| s.on_favorites);
        let mut f = serde_json::Map::new();
        f.insert("on_favorites".into(), json!(!on));
        self.update(uid, f);
    }

    pub fn new_recipe(&mut self) {
        let mut r = Recipe::new();
        if let Filter::Category(c) = &self.filter {
            r.categories.push(c.clone());
        }
        self.section = Section::Recipes;
        self.editing = Some(Draft { recipe: r, is_new: true, new_category: String::new() });
    }

    pub fn edit(&mut self, uid: &str) {
        if let Some(r) = self.recipe(uid) {
            self.editing = Some(Draft { recipe: r, is_new: false, new_category: String::new() });
        }
    }

    pub fn save_draft(&mut self) {
        let Some(d) = self.editing.take() else { return };
        let mut r = d.recipe;
        r.name = r.name.trim().to_string();
        if r.name.is_empty() {
            self.editing = Some(Draft { recipe: r, ..d });
            self.say("Bitte gib dem Rezept einen Namen");
            return;
        }
        let mut v = core::to_value(&r);
        if r.photo_data.is_none() {
            v["photo_data"] = serde_json::Value::Null;
        }
        match core::call(json!({"cmd": "update", "fields": v})) {
            Ok(_) => {
                self.reload_recipes();
                self.say_text(tf("„%@“ gespeichert", &[&r.name]));
                self.open(&r.uid);
            }
            Err(e) => {
                self.say_text(e);
                self.editing = Some(Draft { recipe: r, is_new: d.is_new, new_category: d.new_category });
            }
        }
    }

    pub fn move_to_trash(&mut self, uid: &str) {
        let name = self.summary(uid).map(|s| s.name.clone()).unwrap_or_else(|| t("Rezept"));
        let next = self.neighbour(uid);
        if let Err(e) = core::call(json!({"cmd": "trash", "uid": uid})) {
            self.say_text(e);
            return;
        }
        if self.settings.pinned.iter().any(|p| p == uid) {
            self.settings.pinned.retain(|p| p != uid);
            self.save_doc("settings");
        }
        self.reload_recipes();
        self.selected = next;
        self.say_text(tf("„%@“ in den Papierkorb gelegt", &[&name]));
    }

    /// The recipe below (or above) in the list, to select after removing one.
    fn neighbour(&self, uid: &str) -> Option<String> {
        let v = self.visible();
        let i = v.iter().position(|s| s.uid == uid)?;
        v.get(i + 1).or_else(|| i.checked_sub(1).and_then(|j| v.get(j))).map(|s| s.uid.clone())
    }

    pub fn restore(&mut self, uid: &str) {
        let _ = core::call(json!({"cmd": "restore", "uid": uid}));
        self.reload_recipes();
        self.say("Wiederhergestellt");
    }

    pub fn purge(&mut self, uid: Option<&str>) {
        let next = uid.and_then(|u| self.neighbour(u));
        let mut req = json!({"cmd": "purge"});
        if let Some(u) = uid {
            req["uid"] = json!(u);
        }
        let _ = core::call(req);
        self.reload_recipes();
        self.selected = next;
    }

    pub fn toggle_pin(&mut self, uid: &str) {
        if self.settings.pinned.iter().any(|p| p == uid) {
            self.settings.pinned.retain(|p| p != uid);
        } else {
            self.settings.pinned.push(uid.to_string());
        }
        self.save_doc("settings");
    }

    pub fn add_category(&mut self, name: &str) {
        let n = name.trim();
        if n.is_empty() || self.settings.categories.iter().any(|c| c == n) {
            return;
        }
        self.settings.categories.push(n.to_string());
        self.save_doc("settings");
        self.reload_recipes();
    }

    // ---------- import / export ----------

    pub fn choose_import(&mut self, _ctx: &egui::Context) {
        let (title, files, all) = (t("Rezepte importieren"), t("Rezeptdateien"), t("Alle Dateien"));
        self.start_pick(Pick::Import, move || {
            rfd::FileDialog::new()
                .set_title(title)
                .add_filter(files, &core::IMPORT_EXTENSIONS)
                .add_filter(all, &["*"])
                .pick_files()
                .unwrap_or_default()
        });
    }

    pub fn choose_import_folder(&mut self, _ctx: &egui::Context) {
        let title = t("Ordner importieren …");
        self.start_pick(Pick::Import, move || rfd::FileDialog::new().set_title(title).pick_folders().unwrap_or_default());
    }

    pub fn choose_photo(&mut self) {
        let (title, images) = (t("Foto wählen"), t("Bilder"));
        self.start_pick(Pick::Photo, move || {
            rfd::FileDialog::new().set_title(title).add_filter(images, &["jpg", "jpeg", "png", "webp"]).pick_file().into_iter().collect()
        });
    }

    pub fn import(&mut self, ctx: &egui::Context, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        if !self.status.open {
            self.pending_files.extend(paths);
            return;
        }
        self.busy = Some(t("Importiere …"));
        self.jobs.import(ctx, paths);
    }

    /// Files given on the command line (file manager "Open with") once a cookbook is open.
    pub fn start_pending_import(&mut self, ctx: &egui::Context) {
        if self.status.open && !self.pending_files.is_empty() {
            let files = std::mem::take(&mut self.pending_files);
            self.import(ctx, files);
        }
    }

    /// Save recipes as a file (`uids` empty = whole cookbook) via the system save dialog.
    pub fn export(&mut self, uids: Vec<String>, suggested: &str, format: &str) {
        let count = if uids.is_empty() { self.recipes.len() } else { uids.len() };
        if count == 0 {
            return;
        }
        let ext = core::export_ext(format, count);
        let title = core::EXPORT_FORMATS.iter().find(|f| f.0 == format).map(|f| t(f.1)).unwrap_or_else(|| ext.clone());
        let stem = rezeptbuch_core::recipe::safe_file_stem(suggested);
        let dialog_title = t("Rezepte exportieren");
        let filter_ext = ext.clone();
        let what = Pick::Export { uids, format: format.to_string(), ext: ext.clone(), count };
        self.start_pick(what, move || {
            rfd::FileDialog::new()
                .set_title(dialog_title)
                .set_file_name(format!("{stem}.{filter_ext}"))
                .add_filter(title, &[filter_ext.as_str()])
                .save_file()
                .into_iter()
                .collect()
        });
    }

    /// A file dialog closed.
    fn picked(&mut self, ctx: &egui::Context, what: Pick, paths: Vec<PathBuf>) {
        self.picking = false;
        if paths.is_empty() {
            return;
        }
        match what {
            Pick::Cookbook { copy } => {
                let copy = copy && self.status.open && self.status.demo != Some(true);
                self.open_cookbook(&paths[0].to_string_lossy(), copy);
            }
            Pick::Import => self.import(ctx, paths),
            Pick::Export { uids, format, ext, count } => {
                let mut path = paths[0].clone();
                if path.extension().is_none_or(|e| e.to_string_lossy().to_lowercase() != ext) {
                    path.set_extension(&ext);
                }
                match core::call(json!({"cmd": "export", "uids": uids, "path": path, "format": format})) {
                    Ok(n) => {
                        let n = n.as_u64().unwrap_or(count as u64);
                        self.say_text(tf("%lld Rezepte exportiert", &[&n]));
                    }
                    Err(e) => self.say_text(e),
                }
            }
            Pick::Photo => match super::widgets::encode_photo(&paths[0]) {
                Ok((data, hash)) => {
                    if let Some(d) = self.editing.as_mut() {
                        d.recipe.photo = format!("{}.jpg", core::new_id());
                        d.recipe.photo_hash = hash;
                        d.recipe.photo_data = Some(data);
                    }
                }
                Err(e) => self.say_text(e),
            },
        }
    }

    pub fn set_storage_format(&mut self, ctx: &egui::Context, id: &str, convert: bool) {
        self.settings.storage_format = id.to_string();
        if convert {
            self.busy = Some(t("Wandle Rezepte um …"));
        }
        self.jobs.set_format(ctx, id.to_string(), convert);
    }

    /// "Paste text → recipe": the core recognises title, ingredients and steps.
    pub fn recipe_from_text(&mut self, text: &str) {
        if text.trim().is_empty() {
            self.say("Die Zwischenablage enthält keinen Text");
            return;
        }
        match core::get::<Recipe>(json!({"cmd": "parse_text", "text": text})) {
            Ok(mut r) => {
                if r.uid.is_empty() {
                    r.uid = core::new_id();
                }
                r.created = core::stamp();
                self.section = Section::Recipes;
                self.editing = Some(Draft { recipe: r, is_new: true, new_category: String::new() });
                self.say("Bitte prüfen: Titel, Zutaten und Schritte wurden erkannt");
            }
            Err(e) => self.say_text(e),
        }
    }

    pub fn groceries_from_text(&mut self, text: &str) {
        let names: Vec<String> = core::get(json!({"cmd": "list_items", "text": text})).unwrap_or_default();
        let Some(li) = self.list_index() else { return };
        for line in &names {
            let (q, rest) = core::split_quantity(line);
            let name = if rest.is_empty() { line.clone() } else { rest };
            let aisle = core::aisle(&name);
            self.groceries[li].items.push(GroceryItem { id: core::new_id(), name, quantity: q, aisle, ..Default::default() });
        }
        self.save_doc("groceries");
        self.say_text(tf("%lld Artikel übernommen", &[&names.len()]));
    }

    pub fn start_web_import(&mut self, ctx: &egui::Context, url: &str) {
        if url.trim().is_empty() {
            return;
        }
        if let Some(Dialog::WebImport { error, .. }) = &mut self.dialog {
            *error = None;
        }
        self.busy = Some(t("Lade Seite …"));
        self.jobs.web(ctx, url.to_string());
    }

    // ---------- documents (shopping, pantry, meal plan, menus) ----------

    pub fn save_doc(&mut self, name: &str) {
        let value = match name {
            "groceries" => core::to_value(&self.groceries),
            "pantry" => core::to_value(&self.pantry),
            "meals" => core::to_value(&self.meals),
            "menus" => core::to_value(&self.menus),
            _ => core::to_value(&self.settings),
        };
        if let Err(e) = core::call(json!({"cmd": "doc_set", "name": name, "value": value})) {
            self.say_text(e);
        }
    }

    pub fn list_index(&self) -> Option<usize> {
        self.groceries.iter().position(|l| Some(&l.id) == self.selected_list.as_ref()).or(if self.groceries.is_empty() { None } else { Some(0) })
    }

    pub fn add_to_groceries(&mut self, uids: &[String], factor: f64) {
        if uids.is_empty() {
            return;
        }
        let list = self.selected_list.clone().or_else(|| self.groceries.first().map(|l| l.id.clone())).unwrap_or_default();
        let n: u64 = core::get(json!({"cmd": "grocery_add_recipes", "list_id": list, "uids": uids, "factor": factor})).unwrap_or(0);
        self.reload_docs();
        self.say_text(tf("%lld Zutaten auf die Einkaufsliste gesetzt", &[&n]));
    }

    pub fn add_grocery_text(&mut self, text: &str) {
        let text = text.trim();
        let Some(li) = self.list_index() else { return };
        if text.is_empty() {
            return;
        }
        let (q, rest) = core::split_quantity(text);
        let name = if rest.is_empty() { text.to_string() } else { rest };
        let aisle = core::aisle(&name);
        self.groceries[li].items.push(GroceryItem { id: core::new_id(), name, quantity: q, aisle, ..Default::default() });
        self.save_doc("groceries");
    }

    pub fn add_pantry_text(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let (q, rest) = core::split_quantity(text);
        let name = if rest.is_empty() { text.to_string() } else { rest };
        let aisle = core::aisle(&name);
        self.pantry.push(PantryItem { name, quantity: q, aisle, ..Default::default() });
        self.save_doc("pantry");
    }

    // ---------- cooking ----------

    pub fn start_cooking(&mut self, uid: &str) {
        if let Some(r) = self.recipe(uid) {
            let hash = self.summary(uid).map(|s| s.hash.clone()).unwrap_or_default();
            let factor = if self.selected.as_deref() == Some(uid) { self.factor } else { 1.0 };
            let detail = Detail::build(r, hash, factor);
            self.cooking = Some(Cooking { index: 0, factor, checked: HashSet::new(), detail });
        }
    }

    pub fn set_cooking_factor(&mut self, f: f64) {
        if let Some(c) = &mut self.cooking {
            if c.factor != f {
                c.factor = f;
                let r = c.detail.recipe.clone();
                let h = c.detail.hash.clone();
                c.detail = Detail::build(r, h, f);
            }
        }
    }

    // ---------- preferences ----------

    pub fn set_lang(&mut self, ctx: &egui::Context, lang: Option<&str>) {
        self.prefs.lang = lang.map(str::to_string);
        self.prefs.save();
        i18n::set_lang(self.prefs.language());
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(t("Rezeptbuch")));
    }

    pub fn save_prefs_if_changed(&mut self) {
        if !self.screenshot_mode && self.prefs != self.saved_prefs {
            self.prefs.save();
            self.saved_prefs = self.prefs.clone();
        }
    }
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

/// Monday of the week `offset` weeks from now.
pub fn week_start(offset: i64) -> chrono::NaiveDate {
    use chrono::Datelike;
    let today = chrono::Local::now().date_naive();
    let monday = today - chrono::Duration::days(today.weekday().num_days_from_monday() as i64);
    monday + chrono::Duration::days(offset * 7)
}

pub fn day_string(d: chrono::NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

pub fn parse_day(s: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

pub fn week_title(offset: i64) -> String {
    match offset {
        -1 => t("Letzte Woche"),
        0 => t("Diese Woche"),
        1 => t("Nächste Woche"),
        _ => tf("Woche ab %@", &[&short_date(week_start(offset))]),
    }
}

const MONTHS_EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_DE: [&str; 12] = ["Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.", "Dez."];
const DAYS_EN: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_DE: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];
const MONTHS_LONG_DE: [&str; 12] =
    ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const MONTHS_LONG_EN: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn short_date(d: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    let m = d.month0() as usize;
    if i18n::lang() == Lang::En {
        format!("{} {}", MONTHS_EN[m], d.day())
    } else {
        format!("{}. {}", d.day(), MONTHS_DE[m])
    }
}

pub fn long_day(d: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    let w = d.weekday().num_days_from_monday() as usize;
    let m = d.month0() as usize;
    if i18n::lang() == Lang::En {
        format!("{}, {} {}", DAYS_EN[w], MONTHS_LONG_EN[m], d.day())
    } else {
        format!("{}, {}. {}", DAYS_DE[w], d.day(), MONTHS_LONG_DE[m])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_sort_key() {
        assert_eq!(minutes("45 Min."), 45);
        assert_eq!(minutes("1 Std. 20 Min."), 80);
        assert_eq!(minutes(""), i64::MAX);
    }
}
