//! Shopping lists, pantry, meal plan, menus and cookbook settings.
//!
//! Each is one JSON file in `Rezeptbuch-Daten/` inside the cookbook folder,
//! so it syncs through iCloud Drive / Dropbox / … together with the recipes.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::library::DATA_DIR;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GroceryItem {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub quantity: String,
    #[serde(default)]
    pub aisle: String,
    #[serde(default)]
    pub checked: bool,
    /// Name of the recipe it came from, if any.
    #[serde(default)]
    pub recipe: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GroceryList {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub items: Vec<GroceryItem>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct PantryItem {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub quantity: String,
    #[serde(default)]
    pub aisle: String,
    /// "YYYY-MM-DD" or empty.
    #[serde(default)]
    pub expires: String,
    #[serde(default = "yes")]
    pub in_stock: bool,
}

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Meal {
    pub id: String,
    /// "YYYY-MM-DD"
    pub date: String,
    /// 0 Frühstück, 1 Mittagessen, 2 Abendessen, 3 Snack
    #[serde(default)]
    pub slot: u8,
    #[serde(default)]
    pub recipe_uid: String,
    /// Shown name (recipe name or free text such as "Essen gehen").
    #[serde(default)]
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Menu {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub recipe_uids: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct CookbookSettings {
    /// Recipes pinned to the sidebar.
    #[serde(default)]
    pub pinned: Vec<String>,
    /// Categories created by hand (also those without recipes yet).
    #[serde(default)]
    pub categories: Vec<String>,
    /// How recipes are stored: open schema.org JSON (default), Markdown or Paprika.
    #[serde(default)]
    pub storage_format: crate::formats::StoreFormat,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Docs {
    #[serde(default)]
    pub groceries: Vec<GroceryList>,
    #[serde(default)]
    pub pantry: Vec<PantryItem>,
    #[serde(default)]
    pub meals: Vec<Meal>,
    #[serde(default)]
    pub menus: Vec<Menu>,
    #[serde(default)]
    pub settings: CookbookSettings,
}

pub const DOC_NAMES: [&str; 5] = ["groceries", "pantry", "meals", "menus", "settings"];

fn doc_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(DATA_DIR).join(format!("{name}.json"))
}

impl Docs {
    pub fn load(dir: Option<&Path>) -> Docs {
        let mut d = Docs::default();
        if let Some(dir) = dir {
            for name in DOC_NAMES {
                if let Ok(bytes) = std::fs::read(doc_path(dir, name)) {
                    if let Ok(v) = serde_json::from_slice::<Value>(&bytes) {
                        let _ = d.set(name, v);
                    }
                }
            }
        }
        if d.groceries.is_empty() {
            d.groceries.push(GroceryList { id: crate::recipe::new_uid(), name: "Einkaufsliste".into(), items: vec![] });
        }
        d
    }

    pub fn get(&self, name: &str) -> Result<Value, String> {
        Ok(match name {
            "groceries" => serde_json::to_value(&self.groceries),
            "pantry" => serde_json::to_value(&self.pantry),
            "meals" => serde_json::to_value(&self.meals),
            "menus" => serde_json::to_value(&self.menus),
            "settings" => serde_json::to_value(&self.settings),
            _ => return Err(format!("Unbekanntes Dokument: {name}")),
        }
        .map_err(|e| e.to_string())?)
    }

    pub fn set(&mut self, name: &str, v: Value) -> Result<(), String> {
        let e = |e: serde_json::Error| e.to_string();
        match name {
            "groceries" => self.groceries = serde_json::from_value(v).map_err(e)?,
            "pantry" => self.pantry = serde_json::from_value(v).map_err(e)?,
            "meals" => self.meals = serde_json::from_value(v).map_err(e)?,
            "menus" => self.menus = serde_json::from_value(v).map_err(e)?,
            "settings" => self.settings = serde_json::from_value(v).map_err(e)?,
            _ => return Err(format!("Unbekanntes Dokument: {name}")),
        }
        Ok(())
    }

    /// Write one document (no-op for the in-memory demo cookbook).
    pub fn save(&self, dir: Option<&Path>, name: &str) -> Result<(), String> {
        let Some(dir) = dir else { return Ok(()) };
        let v = self.get(name)?;
        let p = doc_path(dir, name);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&v).unwrap_or_default())
            .and_then(|_| std::fs::rename(&tmp, &p))
            .map_err(|e| format!("Speichern fehlgeschlagen: {e}"))
    }
}
