//! Bridge to the Rust core: one JSON request in, one JSON answer out
//! (`rezeptbuch_core::call`, the same commands the SwiftUI app sends through `rb_call`).
//! The models mirror the core's JSON (see apple/Sources/Rezeptbuch/Core.swift).

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Send one command to the core. `Err` carries the core's (German) message.
pub fn call(req: Value) -> Result<Value, String> {
    let out = rezeptbuch_core::call(&req.to_string());
    let v: Value = serde_json::from_str(&out).map_err(|e| e.to_string())?;
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(v.get("data").cloned().unwrap_or(Value::Null))
    } else {
        Err(v.get("error").and_then(Value::as_str).unwrap_or("Unbekannter Fehler").to_string())
    }
}

/// Send a command and decode the answer.
pub fn get<T: DeserializeOwned>(req: Value) -> Result<T, String> {
    serde_json::from_value(call(req)?).map_err(|e| e.to_string())
}

pub fn to_value<T: Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

pub fn new_id() -> String {
    rezeptbuch_core::recipe::new_uid()
}

pub fn stamp() -> String {
    rezeptbuch_core::recipe::now_stamp()
}

// ---------- models ----------

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct CookbookRef {
    pub path: String,
    pub name: String,
    pub service: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Status {
    pub open: bool,
    pub icloud_available: bool,
    pub default_icloud: Option<String>,
    pub cookbooks: Vec<CookbookRef>,
    pub saved_dir: Option<String>,
    pub dir: Option<String>,
    pub demo: Option<bool>,
    pub service: Option<String>,
    pub folder: Option<String>,
    pub count: Option<usize>,
    pub pending_cloud: Option<usize>,
    pub errors: Option<Vec<String>>,
    pub last_sync: Option<String>,
    pub format: Option<String>,
    pub foreign_count: Option<usize>,
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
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
    pub hash: String,
}

/// A whole recipe as the core sends it. Unknown fields are kept so nothing is lost on save.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Recipe {
    pub uid: String,
    pub name: String,
    pub ingredients: String,
    pub directions: String,
    pub notes: String,
    pub servings: String,
    pub prep_time: String,
    pub cook_time: String,
    pub total_time: String,
    pub difficulty: String,
    pub rating: i64,
    pub source: String,
    pub source_url: String,
    pub nutritional_info: String,
    pub categories: Vec<String>,
    pub photo: String,
    pub photo_hash: String,
    pub image_url: String,
    pub created: String,
    pub on_favorites: bool,
    pub photo_data: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

impl Recipe {
    pub fn new() -> Self {
        Recipe { uid: new_id(), created: stamp(), ..Default::default() }
    }
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct CategoryCount {
    pub name: String,
    pub count: usize,
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct TimerHint {
    pub label: String,
    pub seconds: u64,
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Step {
    pub number: usize,
    pub text: String,
    pub heading: bool,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct ImportReport {
    pub added: usize,
    pub updated: usize,
    pub files: usize,
    pub errors: Vec<String>,
    pub last: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct GroceryItem {
    pub id: String,
    pub name: String,
    pub quantity: String,
    pub aisle: String,
    pub checked: bool,
    pub recipe: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct GroceryList {
    pub id: String,
    pub name: String,
    pub items: Vec<GroceryItem>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct PantryItem {
    pub id: String,
    pub name: String,
    pub quantity: String,
    pub aisle: String,
    pub expires: String,
    pub in_stock: bool,
}

impl Default for PantryItem {
    fn default() -> Self {
        PantryItem { id: new_id(), name: String::new(), quantity: String::new(), aisle: String::new(), expires: String::new(), in_stock: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Meal {
    pub id: String,
    pub date: String,
    pub slot: usize,
    pub recipe_uid: String,
    pub name: String,
}

impl Default for Meal {
    fn default() -> Self {
        Meal { id: new_id(), date: String::new(), slot: 2, recipe_uid: String::new(), name: String::new() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct RecipeMenu {
    pub id: String,
    pub name: String,
    pub notes: String,
    pub recipe_uids: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct CookbookSettings {
    pub pinned: Vec<String>,
    pub categories: Vec<String>,
    pub storage_format: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

impl Default for CookbookSettings {
    fn default() -> Self {
        CookbookSettings { pinned: Vec::new(), categories: Vec::new(), storage_format: "schema".into(), extra: Default::default() }
    }
}

// ---------- small helpers that ask the core ----------

pub fn split_quantity(line: &str) -> (String, String) {
    let v: Vec<String> = get(json!({"cmd": "split_quantity", "line": line})).unwrap_or_default();
    match v.as_slice() {
        [q, r] => (q.clone(), r.clone()),
        _ => (String::new(), line.to_string()),
    }
}

pub fn aisle(name: &str) -> String {
    get(json!({"cmd": "aisle", "name": name})).unwrap_or_else(|_| "Sonstiges".into())
}

pub fn timers(text: &str) -> Vec<TimerHint> {
    get(json!({"cmd": "timers", "text": text})).unwrap_or_default()
}

pub fn steps(text: &str) -> Vec<Step> {
    get(json!({"cmd": "steps", "text": text})).unwrap_or_default()
}

pub fn scaled(text: &str, factor: f64) -> String {
    if factor == 1.0 {
        return text.to_string();
    }
    get(json!({"cmd": "scale_text", "text": text, "factor": factor})).unwrap_or_else(|_| text.to_string())
}

pub fn export_ext(format: &str, count: usize) -> String {
    get(json!({"cmd": "export_ext", "format": format, "count": count})).unwrap_or_else(|_| "json".into())
}

/// Lines of ingredients like "Teig:" are headings.
pub fn is_heading(line: &str) -> bool {
    let l = line.trim();
    l.ends_with(':') && l.chars().count() < 48
}

/// Formats for sharing / exporting (open ones first): id, title, detail.
pub const EXPORT_FORMATS: [(&str, &str, &str); 5] = [
    ("json", "schema.org JSON", "Offener Web-Standard – lesen Nextcloud Kochbuch, Mealie, Tandoor, KitchenOwl u. v. m."),
    ("nextcloud", "Nextcloud Kochbuch (ZIP)", "Ordner je Rezept mit recipe.json und Foto"),
    ("markdown", "Markdown", "Lesbar in jedem Editor, Obsidian oder Git"),
    ("cooklang", "Cooklang", "Offene Rezept-Auszeichnungssprache (.cook)"),
    ("paprika", "Paprika (.paprikarecipes)", "App-spezifisch, für Paprika-kompatible Apps"),
];

pub const STORAGE_FORMATS: [(&str, &str, &str); 3] = [
    ("schema", "schema.org JSON (empfohlen)", "Ein Ordner je Rezept mit recipe.json und full.jpg – dasselbe Format wie Nextcloud Kochbuch; Mealie, Tandoor und viele andere lesen es."),
    ("markdown", "Markdown", "Eine .md-Datei je Rezept plus Foto – ideal für Obsidian, Git oder jeden Texteditor."),
    ("paprika", "Paprika (.paprikarecipe)", "App-spezifisches, nicht offen dokumentiertes Format – nur für Kompatibilität."),
];

pub const MEAL_SLOTS: [&str; 4] = ["Frühstück", "Mittagessen", "Abendessen", "Snack"];

/// File types the import dialog offers.
pub const IMPORT_EXTENSIONS: [&str; 11] =
    ["json", "zip", "md", "cook", "html", "htm", "paprikarecipes", "paprikarecipe", "sqlite", "db", "sqlite3"];
