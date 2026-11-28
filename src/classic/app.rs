//! App state, the actions the screens ask for, and the frame loop.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Margin, RichText, Stroke, TextureHandle, Vec2};

use rezeptbuch_core::demo;
use rezeptbuch_core::library::{self, Config, Library};
use rezeptbuch_core::recipe::{self, Recipe};
use super::widgets::*;

#[derive(PartialEq, Clone)]
pub(crate) enum Filter {
    All,
    Favorites,
    Category(String),
    Uncategorized,
}

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Sort {
    Name,
    Newest,
    Rating,
}

impl Sort {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Sort::Name => "Name",
            Sort::Newest => "Neueste zuerst",
            Sort::Rating => "Bewertung",
        }
    }
}

pub(crate) enum Action {
    Select(String),
    New,
    Edit(String),
    AskDelete(String),
    Delete(String),
    Import,
    Export(Vec<String>),
    SetRating(String, i64),
    ToggleFavorite(String),
    SaveDraft,
    CancelDraft,
    OpenStorage,
    UseFolder(PathBuf),
    PickFolder,
    Rescan,
    RevealFolder,
    PickPhoto,
}

pub(crate) struct Draft {
    pub(crate) recipe: Recipe,
    pub(crate) is_new: bool,
    pub(crate) new_category: String,
}

struct Shot {
    path: PathBuf,
    frames: u32,
    requested: bool,
    done: Arc<AtomicBool>,
}

pub struct App {
    pub(crate) config: Config,
    pub(crate) lib: Option<Library>,
    pub(crate) filter: Filter,
    pub(crate) sort: Sort,
    pub(crate) search: String,
    pub(crate) selected: Option<String>,
    pub(crate) draft: Option<Draft>,
    pub(crate) photos: HashMap<String, Option<TextureHandle>>,
    pub(crate) checked: HashSet<(String, usize)>,
    pub(crate) toast: Option<(String, f64)>,
    pub(crate) confirm_delete: Option<String>,
    pub(crate) show_storage: bool,
    pub(crate) copy_on_move: bool,
    pub(crate) last_check: f64,
    pub(crate) actions: Vec<Action>,
    shot: Option<Shot>,
}

fn first_by_name(lib: &Library) -> Option<String> {
    let mut v: Vec<&Recipe> = lib.entries.iter().map(|e| &e.recipe).collect();
    v.sort_by_key(|r| r.display_name().to_lowercase());
    v.first().map(|r| r.uid.clone())
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>, open_files: Vec<PathBuf>) -> Self {
        setup_style(&cc.egui_ctx);
        let (config, lib) = if shot.is_some() {
            // Checks run with sample recipes in memory and never touch the person's files.
            (Config::default(), Some(Library::demo(demo::recipes())))
        } else {
            let config = Config::load();
            let lib = config.library_dir.clone().map(Library::open);
            (config, lib)
        };
        let selected = lib.as_ref().and_then(first_by_name);
        let mut app = App {
            config,
            lib,
            filter: Filter::All,
            sort: Sort::Name,
            search: String::new(),
            selected,
            draft: None,
            photos: HashMap::new(),
            checked: HashSet::new(),
            toast: None,
            confirm_delete: None,
            show_storage: false,
            copy_on_move: true,
            last_check: 0.0,
            actions: Vec::new(),
            shot: shot.map(|path| Shot { path, frames: 0, requested: false, done: Arc::new(AtomicBool::new(false)) }),
        };
        if !open_files.is_empty() && app.lib.is_some() {
            app.import_paths(open_files, 0.0);
        }
        app
    }

    pub(crate) fn say(&mut self, msg: impl Into<String>, now: f64) {
        self.toast = Some((msg.into(), now));
    }

    // ---------- import / export ----------

    fn import_paths(&mut self, paths: Vec<PathBuf>, now: f64) {
        let Some(lib) = self.lib.as_mut() else { return };
        let (mut added, mut updated, mut failed) = (0usize, 0usize, Vec::new());
        let mut last = None;
        // Same importer as the native apps: open formats, folders, Paprika files, databases.
        let res = rezeptbuch_core::importer::import_paths(&paths);
        failed.extend(res.errors);
        for r in res.recipes {
            let exists = lib.get(&r.uid).is_some();
            let uid = r.uid.clone();
            match lib.save(r) {
                Ok(()) => {
                    if exists {
                        updated += 1
                    } else {
                        added += 1
                    }
                    last = Some(uid);
                }
                Err(e) => failed.push(e),
            }
        }
        if let Some(uid) = last {
            self.selected = Some(uid);
            self.filter = Filter::All;
            self.search.clear();
        }
        let mut msg = match (added, updated) {
            (0, 0) => String::from("Keine Rezepte importiert"),
            (a, 0) => format!("{a} {} importiert", plural(a, "Rezept", "Rezepte")),
            (0, u) => format!("{u} {} aktualisiert", plural(u, "Rezept", "Rezepte")),
            (a, u) => format!("{a} neu, {u} aktualisiert"),
        };
        if !failed.is_empty() {
            msg.push_str(&format!(" · Fehler: {}", failed.join(", ")));
        }
        self.say(msg, now);
    }

    fn export(&mut self, uids: Vec<String>, now: f64) {
        let Some(lib) = self.lib.as_ref() else { return };
        let recipes: Vec<&Recipe> = uids.iter().filter_map(|u| lib.get(u)).collect();
        if recipes.is_empty() {
            return;
        }
        let stem = if recipes.len() == 1 {
            recipe::safe_file_stem(recipes[0].display_name())
        } else {
            format!("Rezepte ({})", recipes.len())
        };
        let Some(mut path) = rfd::FileDialog::new()
            .set_title("Rezepte exportieren")
            .set_file_name(format!("{stem}.json"))
            .add_filter("schema.org JSON (offen)", &["json"])
            .add_filter("Nextcloud Kochbuch (ZIP)", &["zip"])
            .add_filter("Markdown", &["md"])
            .add_filter("Cooklang", &["cook"])
            .add_filter("Paprika", &["paprikarecipes"])
            .save_file()
        else {
            return;
        };
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("json").to_lowercase();
        let fmt = match ext.as_str() {
            "zip" => "nextcloud",
            "md" => "markdown",
            "cook" => "cooklang",
            "paprikarecipes" => "paprika",
            _ => "json",
        };
        let fmt = rezeptbuch_core::formats::ExportFormat::parse(fmt);
        path.set_extension(fmt.ext(recipes.len()));
        let n = recipes.len();
        let res = rezeptbuch_core::formats::export(&recipes, fmt).and_then(|b| std::fs::write(&path, b).map_err(|e| e.to_string()));
        match res {
            Ok(()) => self.say(format!("{n} {} exportiert", plural(n, "Rezept", "Rezepte")), now),
            Err(e) => self.say(format!("Export fehlgeschlagen: {e}"), now),
        }
    }

    fn use_folder(&mut self, dir: PathBuf, now: f64) {
        let old: Vec<Recipe> = if self.copy_on_move {
            self.lib.as_ref().map(|l| l.entries.iter().map(|e| e.recipe.clone()).collect()).unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut lib = Library::open(dir.clone());
        let mut copied = 0;
        for r in old {
            if lib.get(&r.uid).is_none() && lib.save(r).is_ok() {
                copied += 1;
            }
        }
        let (service, name) = library::describe_location(&dir);
        self.selected = first_by_name(&lib);
        self.lib = Some(lib);
        self.photos.clear();
        self.filter = Filter::All;
        if self.shot.is_none() {
            self.config.library_dir = Some(dir);
            self.config.save();
        }
        self.show_storage = false;
        let extra = if copied > 0 { format!(" · {copied} Rezepte übernommen") } else { String::new() };
        self.say(format!("Speicherort: {service} › {name}{extra}"), now);
    }

    fn modify(&mut self, uid: &str, now: f64, f: impl FnOnce(&mut Recipe)) {
        let Some(lib) = self.lib.as_mut() else { return };
        if let Some(r) = lib.get(uid) {
            let mut r = r.clone();
            f(&mut r);
            r.touch_hash();
            if let Err(e) = lib.save(r) {
                self.say(e, now);
            }
        }
    }

    fn apply(&mut self, action: Action, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        match action {
            Action::Select(uid) => {
                if self.draft.is_none() {
                    self.selected = Some(uid);
                }
            }
            Action::New => {
                let mut r = Recipe::new_empty();
                if let Filter::Category(c) = &self.filter {
                    r.categories.push(c.clone());
                }
                self.draft = Some(Draft { recipe: r, is_new: true, new_category: String::new() });
            }
            Action::Edit(uid) => {
                if let Some(r) = self.lib.as_ref().and_then(|l| l.get(&uid)) {
                    self.draft = Some(Draft { recipe: r.clone(), is_new: false, new_category: String::new() });
                }
            }
            Action::AskDelete(uid) => self.confirm_delete = Some(uid),
            Action::Delete(uid) => {
                self.confirm_delete = None;
                if let Some(lib) = self.lib.as_mut() {
                    let name = lib.get(&uid).map(|r| r.display_name().to_string()).unwrap_or_default();
                    match lib.delete(&uid) {
                        Ok(()) => {
                            self.selected = None;
                            self.say(format!("„{name}“ gelöscht"), now);
                        }
                        Err(e) => self.say(e, now),
                    }
                }
            }
            Action::Import => {
                if let Some(paths) = rfd::FileDialog::new()
                    .set_title("Rezepte importieren")
                    .add_filter("Rezeptdateien", &["json", "zip", "md", "cook", "html", "paprikarecipes", "paprikarecipe", "sqlite", "db"])
                    .pick_files()
                {
                    self.import_paths(paths, now);
                }
            }
            Action::Export(uids) => self.export(uids, now),
            Action::SetRating(uid, stars) => self.modify(&uid, now, |r| r.rating = stars),
            Action::ToggleFavorite(uid) => self.modify(&uid, now, |r| r.on_favorites = !r.on_favorites),
            Action::SaveDraft => {
                if let (Some(d), Some(lib)) = (self.draft.take(), self.lib.as_mut()) {
                    let mut r = d.recipe;
                    r.name = r.name.trim().to_string();
                    r.touch_hash();
                    let uid = r.uid.clone();
                    let name = r.display_name().to_string();
                    match lib.save(r) {
                        Ok(()) => {
                            self.selected = Some(uid);
                            self.say(format!("„{name}“ gespeichert"), now);
                        }
                        Err(e) => self.say(e, now),
                    }
                }
            }
            Action::CancelDraft => self.draft = None,
            Action::OpenStorage => self.show_storage = true,
            Action::UseFolder(dir) => self.use_folder(dir, now),
            Action::PickFolder => {
                let mut dlg = rfd::FileDialog::new().set_title("Ordner für Rezepte wählen");
                if let Some(root) = library::icloud_drive_root() {
                    dlg = dlg.set_directory(root);
                }
                if let Some(dir) = dlg.pick_folder() {
                    self.use_folder(dir, now);
                }
            }
            Action::Rescan => {
                if let Some(lib) = self.lib.as_mut() {
                    lib.rescan();
                    let n = lib.entries.len();
                    self.photos.clear();
                    self.say(format!("Aktualisiert · {n} {}", plural(n, "Rezept", "Rezepte")), now);
                }
            }
            Action::RevealFolder => {
                if let Some(dir) = self.lib.as_ref().and_then(|l| l.dir.clone()) {
                    let opener = if cfg!(target_os = "macos") {
                        "open"
                    } else if cfg!(target_os = "windows") {
                        "explorer"
                    } else {
                        "xdg-open"
                    };
                    let _ = std::process::Command::new(opener).arg(dir).spawn();
                }
            }
            Action::PickPhoto => {
                if let Some(p) = rfd::FileDialog::new()
                    .set_title("Foto wählen")
                    .add_filter("Bilder", &["jpg", "jpeg", "png"])
                    .pick_file()
                {
                    match encode_photo(&p) {
                        Ok((data, hash)) => {
                            if let Some(d) = self.draft.as_mut() {
                                d.recipe.photo = format!("{}.jpg", recipe::new_uid());
                                d.recipe.photo_hash = hash;
                                d.recipe.photo_data = Some(data);
                            }
                        }
                        Err(e) => self.say(e, now),
                    }
                }
            }
        }
    }

    /// Indices of the recipes shown in the list (filter + search + sort).
    pub(crate) fn visible(&self) -> Vec<usize> {
        let Some(lib) = &self.lib else { return Vec::new() };
        let words: Vec<String> = self.search.to_lowercase().split_whitespace().map(String::from).collect();
        let mut v: Vec<usize> = lib
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                let r = &e.recipe;
                let ok = match &self.filter {
                    Filter::All => true,
                    Filter::Favorites => r.on_favorites,
                    Filter::Category(c) => r.categories.iter().any(|x| x == c),
                    Filter::Uncategorized => r.categories.is_empty(),
                };
                ok && (words.is_empty() || {
                    let t = r.search_text();
                    words.iter().all(|w| t.contains(w.as_str()))
                })
            })
            .map(|(i, _)| i)
            .collect();
        let name = |i: &usize| lib.entries[*i].recipe.display_name().to_lowercase();
        match self.sort {
            Sort::Name => v.sort_by_key(name),
            Sort::Newest => v.sort_by(|a, b| lib.entries[*b].recipe.created.cmp(&lib.entries[*a].recipe.created)),
            Sort::Rating => v.sort_by(|a, b| {
                lib.entries[*b].recipe.rating.cmp(&lib.entries[*a].recipe.rating).then_with(|| name(a).cmp(&name(b)))
            }),
        }
        v
    }

    pub(crate) fn filter_title(&self) -> String {
        match &self.filter {
            Filter::All => "Alle Rezepte".into(),
            Filter::Favorites => "Favoriten".into(),
            Filter::Category(c) => c.clone(),
            Filter::Uncategorized => "Ohne Kategorie".into(),
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let Some((msg, t)) = self.toast.clone() else { return };
        if now - t > 4.5 {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(200));
        egui::Area::new(egui::Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -24.0))
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(52, 44, 38))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(Margin::symmetric(16, 9))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).color(Color32::WHITE));
                    });
            });
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else { return };
        shot.frames += 1;
        ctx.request_repaint();
        if shot.frames >= 120 && !shot.requested {
            shot.requested = true;
            let path = shot.path.clone();
            let done = shot.done.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for p in &img.pixels {
                    let [r, g, b, _] = p.to_srgba_unmultiplied();
                    buf.extend_from_slice(&[r, g, b, 255]);
                }
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match image::RgbaImage::from_raw(w as u32, h as u32, buf) {
                    Some(im) => {
                        if let Err(e) = im.save(&path) {
                            eprintln!("Screenshot konnte nicht gespeichert werden: {e}");
                        }
                    }
                    None => eprintln!("Screenshot hatte eine ungültige Größe"),
                }
                done.store(true, Ordering::SeqCst);
            });
        }
        if shot.done.load(Ordering::SeqCst) || shot.frames > 1200 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Reload when another device changed files in the synced folder.
    fn auto_sync(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        ctx.request_repaint_after(Duration::from_secs(3));
        if now - self.last_check < 3.0 || self.draft.is_some() {
            return;
        }
        self.last_check = now;
        if self.lib.as_ref().is_some_and(|l| l.changed_on_disk()) {
            if let Some(lib) = self.lib.as_mut() {
                lib.rescan();
                self.photos.clear();
                let service = lib.dir.as_ref().map(|d| library::describe_location(d).0).unwrap_or_default();
                self.say(format!("Änderungen aus {service} geladen"), now);
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_screenshot(&ctx);

        // Files dropped onto the window are imported.
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !dropped.is_empty() && self.lib.is_some() && self.draft.is_none() {
            let now = ctx.input(|i| i.time);
            self.import_paths(dropped, now);
        }

        if self.lib.is_none() {
            self.welcome(ui);
        } else {
            self.auto_sync(&ctx);
            if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) && self.draft.is_none() {
                self.actions.push(Action::New);
            }
            egui::Panel::top("toolbar")
                .frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(14, 9)))
                .show(ui, |ui| self.toolbar(ui));
            egui::Panel::left("sidebar")
                .resizable(false)
                .exact_size(212.0)
                .frame(egui::Frame::new().fill(SIDEBAR).inner_margin(Margin { left: 10, right: 10, top: 12, bottom: 0 }))
                .show(ui, |ui| self.sidebar(ui));
            egui::Panel::left("list")
                .resizable(true)
                .default_size(300.0)
                .size_range(240.0..=460.0)
                .frame(egui::Frame::new().fill(LIST_BG))
                .show(ui, |ui| self.list(ui));
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ui, |ui| {
                if self.draft.is_some() {
                    self.editor(ui);
                } else {
                    self.detail(ui);
                }
            });
            if self.show_storage {
                self.storage_dialog(&ctx);
            }
            self.delete_dialog(&ctx);
        }
        self.show_toast(&ctx);
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) && self.lib.is_some() {
            let rect = ctx.content_rect();
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop")));
            p.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(90));
            p.rect_stroke(rect.shrink(12.0), CornerRadius::same(16), Stroke::new(3.0, Color32::WHITE), egui::StrokeKind::Inside);
            p.text(rect.center(), Align2::CENTER_CENTER, "Loslassen zum Importieren", FontId::proportional(24.0), Color32::WHITE);
        }

        for a in std::mem::take(&mut self.actions) {
            self.apply(a, &ctx);
        }
    }
}
