//! Rezeptbuch core: everything that is not drawing pixels.
//!
//! Front ends talk to it through one C function that takes and returns JSON
//! (`rb_call`, see `include/rezeptbuch.h`). That keeps the bindings tiny for
//! SwiftUI (macOS), WinUI 3 / C# (Windows) and GTK 4 (Linux).

pub mod demo;
pub mod docs;
pub mod formats;
pub mod importer;
pub mod library;
pub mod recipe;
pub mod scan;
pub mod text;
#[cfg(test)]
mod tests;

use std::ffi::{c_char, CStr, CString};
use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::{json, Value};

use docs::{Docs, GroceryItem};
use library::{Config, Library};
use recipe::Recipe;

pub struct State {
    pub lib: Library,
    pub docs: Docs,
    pub config: Config,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

#[derive(Serialize)]
pub struct Summary {
    pub uid: String,
    pub name: String,
    pub categories: Vec<String>,
    pub rating: i64,
    pub on_favorites: bool,
    pub created: String,
    pub has_photo: bool,
    pub photo_key: String,
    pub servings: String,
    pub prep_time: String,
    pub cook_time: String,
    pub total_time: String,
    pub difficulty: String,
    pub source: String,
    /// Changes whenever the recipe changes.
    pub hash: String,
}

impl Summary {
    pub fn of(r: &Recipe) -> Self {
        Summary {
            uid: r.uid.clone(),
            name: r.display_name().to_string(),
            categories: r.categories.clone(),
            rating: r.rating,
            on_favorites: r.on_favorites,
            created: r.created.clone(),
            has_photo: r.photo_data.is_some(),
            photo_key: format!("{}-{}-{}", r.uid, r.photo_hash, r.photo_data.as_ref().map(|d| d.len()).unwrap_or(0)),
            servings: r.servings.clone(),
            prep_time: r.prep_time.clone(),
            cook_time: r.cook_time.clone(),
            total_time: r.total_time.clone(),
            difficulty: r.difficulty.clone(),
            source: r.source.clone(),
            hash: r.hash.clone(),
        }
    }
}

fn s<'a>(req: &'a Value, k: &str) -> &'a str {
    req.get(k).and_then(|v| v.as_str()).unwrap_or("")
}

fn status(st: Option<&State>) -> Value {
    let config = st.map(|s| s.config.clone()).unwrap_or_else(Config::load);
    let cookbooks: Vec<Value> = config
        .cookbooks
        .iter()
        .map(|p| {
            let (service, name) = library::describe_location(p);
            json!({"path": p, "name": name, "service": service})
        })
        .collect();
    let mut v = json!({
        "open": st.is_some(),
        "icloud_available": library::icloud_drive_root().is_some(),
        "default_icloud": library::default_icloud_dir(),
        "cookbooks": cookbooks,
        "saved_dir": config.library_dir,
    });
    if let Some(st) = st {
        let (service, name) = match &st.lib.dir {
            Some(d) => library::describe_location(d),
            None => ("iCloud Drive".into(), "Mein Kochbuch".into()),
        };
        let synced = chrono::DateTime::<chrono::Local>::from(st.lib.last_sync).format("%H:%M").to_string();
        let o = v.as_object_mut().unwrap();
        o.insert("dir".into(), json!(st.lib.dir));
        o.insert("demo".into(), json!(st.lib.dir.is_none()));
        o.insert("service".into(), json!(service));
        o.insert("folder".into(), json!(name));
        o.insert("count".into(), json!(st.lib.entries.len()));
        o.insert("pending_cloud".into(), json!(st.lib.pending_cloud));
        o.insert("pending_paths".into(), json!(st.lib.pending_paths));
        o.insert("errors".into(), json!(st.lib.errors));
        o.insert("last_sync".into(), json!(synced));
        o.insert("format".into(), json!(st.lib.format.id()));
        o.insert("foreign_count".into(), json!(st.lib.foreign_count()));
    }
    v
}

fn add_cookbook(config: &mut Config, dir: &PathBuf) {
    if !config.cookbooks.contains(dir) {
        config.cookbooks.push(dir.clone());
    }
    config.library_dir = Some(dir.clone());
    config.save();
}

/// Lines of a recipe's ingredients as shopping items.
fn grocery_items(r: &Recipe, factor: f64) -> Vec<GroceryItem> {
    r.ingredients
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !text::is_heading(l))
        .map(|l| {
            let scaled = text::scale_line(l, factor);
            let (q, rest) = text::split_quantity(&scaled);
            let name = if rest.is_empty() { scaled.clone() } else { rest.to_string() };
            GroceryItem {
                id: recipe::new_uid(),
                aisle: text::aisle_for(&name).to_string(),
                name,
                quantity: q.to_string(),
                checked: false,
                recipe: r.display_name().to_string(),
            }
        })
        .collect()
}

fn handle(req: &Value) -> Result<Value, String> {
    let cmd = s(req, "cmd");
    let mut guard = STATE.lock().map_err(|_| "Zustand blockiert".to_string())?;

    // Commands that work without an open cookbook.
    match cmd {
        "status" => return Ok(status(guard.as_ref())),
        "open_demo" => {
            let lib = Library::demo(demo::recipes());
            let mut docs = Docs::load(None);
            demo::fill_docs(&mut docs, &lib);
            *guard = Some(State { lib, docs, config: Config::default() });
            return Ok(status(guard.as_ref()));
        }
        "open_saved" => {
            let config = Config::load();
            if let Some(dir) = config.library_dir.clone() {
                let mut lib = Library::open(dir.clone());
                let docs = Docs::load(Some(&dir));
                lib.format = docs.settings.storage_format;
                *guard = Some(State { lib, docs, config });
            }
            return Ok(status(guard.as_ref()));
        }
        "open" => {
            let dir = PathBuf::from(s(req, "dir"));
            if dir.as_os_str().is_empty() {
                return Err("Kein Ordner angegeben".into());
            }
            let copy = req.get("copy").and_then(|v| v.as_bool()).unwrap_or(false);
            let old: Vec<Recipe> = match (&*guard, copy) {
                (Some(st), true) => st.lib.entries.iter().map(|e| e.recipe.clone()).collect(),
                _ => Vec::new(),
            };
            let mut lib = Library::open(dir.clone());
            let docs = Docs::load(Some(&dir));
            lib.format = docs.settings.storage_format;
            for r in old {
                if lib.get(&r.uid).is_none() {
                    let _ = lib.save(r);
                }
            }
            let mut config = Config::load();
            add_cookbook(&mut config, &dir);
            *guard = Some(State { lib, docs, config });
            return Ok(status(guard.as_ref()));
        }
        "forget_cookbook" => {
            let dir = PathBuf::from(s(req, "dir"));
            let mut config = guard.as_ref().map(|s| s.config.clone()).unwrap_or_else(Config::load);
            config.cookbooks.retain(|d| d != &dir);
            if config.library_dir.as_ref() == Some(&dir) {
                config.library_dir = config.cookbooks.first().cloned();
            }
            config.save();
            if let Some(st) = guard.as_mut() {
                st.config = config;
            }
            return Ok(status(guard.as_ref()));
        }
        "timers" => return Ok(json!(text::find_timers(s(req, "text")))),
        "steps" => return Ok(json!(text::cooking_steps(s(req, "text")))),
        "scale_text" => {
            let f = req.get("factor").and_then(|v| v.as_f64()).unwrap_or(1.0);
            let out: Vec<String> = s(req, "text").lines().map(|l| text::scale_line(l, f)).collect();
            return Ok(json!(out.join("\n")));
        }
        "split_quantity" => {
            let (q, r) = text::split_quantity(s(req, "line"));
            return Ok(json!([q, r]));
        }
        "export_ext" => {
            let n = req.get("count").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
            return Ok(json!(formats::ExportFormat::parse(s(req, "format")).ext(n)));
        }
        "parse_text" => return Ok(json!(scan::recipe_from_text(s(req, "text")))),
        "list_items" => return Ok(json!(scan::list_items(s(req, "text")))),
        "aisle" => return Ok(json!(text::aisle_for(s(req, "name")))),
        "aisles" => return Ok(json!(text::AISLES)),
        "parse_web" => {
            let scripts: Vec<String> = req
                .get("scripts")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            let mut found = importer::recipes_from_jsonld(&scripts, s(req, "url"));
            if found.is_empty() && !s(req, "html").is_empty() {
                found = importer::recipes_from_html(s(req, "html"), s(req, "url"));
            }
            return Ok(json!(found));
        }
        _ => {}
    }

    let st = guard.as_mut().ok_or("Kein Kochbuch geöffnet")?;
    let dir = st.lib.dir.clone();
    match cmd {
        "recipes" => {
            let v: Vec<Summary> = st.lib.entries.iter().map(|e| Summary::of(&e.recipe)).collect();
            Ok(json!(v))
        }
        "recipe" => st.lib.get(s(req, "uid")).map(|r| json!(r)).ok_or_else(|| "Rezept nicht gefunden".into()),
        "photo" => {
            let uid = s(req, "uid");
            let r = st.lib.get(uid).cloned().or_else(|| st.lib.trash_entries().into_iter().map(|e| e.recipe).find(|r| r.uid == uid));
            Ok(json!(r.and_then(|r| r.photo_data)))
        }
        "save" => {
            let mut r: Recipe = serde_json::from_value(req.get("recipe").cloned().unwrap_or(Value::Null))
                .map_err(|e| format!("Rezept ungültig: {e}"))?;
            r.normalize();
            r.touch_hash();
            let summary = Summary::of(&r);
            st.lib.save(r)?;
            Ok(json!(summary))
        }
        "update" => {
            // Overlay the given fields on the stored recipe; unknown fields of the file survive.
            let fields = req.get("fields").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            let uid = fields.get("uid").and_then(|v| v.as_str()).unwrap_or("");
            let base = st.lib.get(uid).cloned().unwrap_or_else(Recipe::new_empty);
            let mut v = serde_json::to_value(&base).map_err(|e| e.to_string())?;
            if let Some(o) = v.as_object_mut() {
                for (k, x) in fields {
                    o.insert(k, x);
                }
            }
            let mut r: Recipe = serde_json::from_value(v).map_err(|e| format!("Rezept ungültig: {e}"))?;
            r.normalize();
            r.touch_hash();
            let summary = Summary::of(&r);
            st.lib.save(r)?;
            Ok(json!(summary))
        }
        "trash" => st.lib.trash(s(req, "uid")).map(|_| Value::Null),
        "restore" => st.lib.restore(s(req, "uid")).map(|_| Value::Null),
        "purge" => {
            let uid = req.get("uid").and_then(|v| v.as_str());
            st.lib.purge(uid).map(|n| json!(n))
        }
        "trash_list" => {
            let v: Vec<Summary> = st.lib.trash_entries().iter().map(|e| Summary::of(&e.recipe)).collect();
            Ok(json!(v))
        }
        "search" => {
            let words: Vec<String> = s(req, "query").to_lowercase().split_whitespace().map(String::from).collect();
            let v: Vec<&str> = st
                .lib
                .entries
                .iter()
                .filter(|e| {
                    let t = e.recipe.search_text();
                    words.iter().all(|w| t.contains(w.as_str()))
                })
                .map(|e| e.recipe.uid.as_str())
                .collect();
            Ok(json!(v))
        }
        "categories" => {
            let mut cats = st.lib.categories();
            for c in &st.docs.settings.categories {
                if !cats.iter().any(|(n, _)| n == c) {
                    cats.push((c.clone(), 0));
                }
            }
            cats.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
            Ok(json!(cats.into_iter().map(|(name, count)| json!({"name": name, "count": count})).collect::<Vec<_>>()))
        }
        "import" => {
            let paths: Vec<PathBuf> = req
                .get("paths")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            let res = importer::import_paths(&paths);
            let (mut added, mut updated) = (0, 0);
            let mut errors = res.errors;
            let mut last = String::new();
            for r in res.recipes {
                let exists = st.lib.get(&r.uid).is_some();
                last = r.uid.clone();
                match st.lib.save(r) {
                    Ok(()) if exists => updated += 1,
                    Ok(()) => added += 1,
                    Err(e) => errors.push(e),
                }
            }
            Ok(json!({"added": added, "updated": updated, "files": res.files, "errors": errors, "last": last}))
        }
        "export" => {
            let uids: Vec<String> = req.get("uids").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
            let recipes: Vec<&Recipe> = if uids.is_empty() {
                st.lib.entries.iter().map(|e| &e.recipe).collect()
            } else {
                uids.iter().filter_map(|u| st.lib.get(u)).collect()
            };
            let fmt = formats::ExportFormat::parse(s(req, "format"));
            let bytes = formats::export(&recipes, fmt)?;
            std::fs::write(s(req, "path"), bytes).map_err(|e| format!("Export fehlgeschlagen: {e}"))?;
            Ok(json!(recipes.len()))
        }
        "set_format" => {
            let f = formats::StoreFormat::parse(s(req, "format")).ok_or("Unbekanntes Format")?;
            st.docs.settings.storage_format = f;
            st.docs.save(dir.as_deref(), "settings")?;
            st.lib.format = f;
            let converted = if req.get("convert").and_then(|v| v.as_bool()).unwrap_or(false) { st.lib.convert_all()? } else { 0 };
            if let Some(d) = &dir {
                st.lib.rescan_signature(d);
            }
            Ok(json!({"converted": converted, "status": status(Some(st))}))
        }
        "poll" => {
            if st.lib.changed_on_disk() {
                st.lib.rescan();
                st.docs = Docs::load(dir.as_deref());
                Ok(json!(true))
            } else {
                Ok(json!(false))
            }
        }
        "rescan" => {
            st.lib.rescan();
            st.docs = Docs::load(dir.as_deref());
            Ok(status(Some(st)))
        }
        "doc_get" => st.docs.get(s(req, "name")),
        "doc_set" => {
            let name = s(req, "name");
            st.docs.set(name, req.get("value").cloned().unwrap_or(Value::Null))?;
            st.docs.save(dir.as_deref(), name)?;
            if let Some(d) = &dir {
                // our own write must not look like a change from another device
                st.lib.rescan_signature(d);
            }
            Ok(Value::Null)
        }
        "grocery_add_recipes" => {
            let uids: Vec<String> = req.get("uids").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
            let factor = req.get("factor").and_then(|v| v.as_f64()).unwrap_or(1.0);
            let list_id = s(req, "list_id").to_string();
            let mut items = Vec::new();
            for u in &uids {
                if let Some(r) = st.lib.get(u) {
                    items.extend(grocery_items(r, factor));
                }
            }
            // Items already in the pantry are added ticked off.
            for it in &mut items {
                let n = it.name.to_lowercase();
                if st.docs.pantry.iter().any(|p| p.in_stock && !p.name.is_empty() && n.contains(&p.name.to_lowercase())) {
                    it.checked = true;
                }
            }
            let count = items.len();
            let list = match st.docs.groceries.iter_mut().find(|l| l.id == list_id) {
                Some(l) => l,
                None => st.docs.groceries.first_mut().ok_or("Keine Einkaufsliste")?,
            };
            list.items.extend(items);
            st.docs.save(dir.as_deref(), "groceries")?;
            if let Some(d) = &dir {
                st.lib.rescan_signature(d);
            }
            Ok(json!(count))
        }
        _ => Err(format!("Unbekannter Befehl: {cmd}")),
    }
}

/// Handle one JSON request and return a JSON response:
/// `{"ok": true, "data": …}` or `{"ok": false, "error": "…"}`.
pub fn call(request: &str) -> String {
    let resp = match serde_json::from_str::<Value>(request) {
        Ok(req) => match std::panic::catch_unwind(|| handle(&req)) {
            Ok(Ok(data)) => json!({"ok": true, "data": data}),
            Ok(Err(e)) => json!({"ok": false, "error": e}),
            Err(_) => json!({"ok": false, "error": "Interner Fehler"}),
        },
        Err(e) => json!({"ok": false, "error": format!("Ungültige Anfrage: {e}")}),
    };
    resp.to_string()
}

/// C entry point. The returned string must be released with `rb_free`.
///
/// # Safety
/// `request` must be a valid NUL-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn rb_call(request: *const c_char) -> *mut c_char {
    let req = if request.is_null() { "" } else { CStr::from_ptr(request).to_str().unwrap_or("") };
    let out = call(req);
    CString::new(out).unwrap_or_default().into_raw()
}

/// Release a string returned by `rb_call`.
///
/// # Safety
/// `s` must come from `rb_call` and be freed only once.
#[no_mangle]
pub unsafe extern "C" fn rb_free(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}
