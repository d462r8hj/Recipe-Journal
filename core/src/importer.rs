//! Bulk import: many files or whole folders at once.
//!
//! Understood: open formats – schema.org JSON (also Nextcloud Cookbook folders
//! and ZIPs with `recipe.json` + `full.jpg`), Markdown with front matter,
//! Cooklang (`.cook`), saved web pages with schema.org data – as well as
//! Paprika files (`.paprikarecipes` archives, single `.paprikarecipe`) and
//! SQLite databases (`.sqlite`, `.db`, …) whose tables look like recipes.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use base64::Engine;
use serde_json::Value;

use crate::formats;
use crate::recipe::{self, Recipe};

#[derive(Default, Debug)]
pub struct ImportResult {
    pub recipes: Vec<Recipe>,
    pub errors: Vec<String>,
    pub files: usize,
}

const EXTS: [&str; 13] = [
    "paprikarecipes", "paprikarecipe", "json", "sqlite", "sqlite3", "db", "html", "htm", "zip", "md", "markdown", "cook", "jsonld",
];

fn collect(path: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if path.is_dir() {
        if depth > 8 {
            return;
        }
        if let Ok(rd) = std::fs::read_dir(path) {
            let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            v.sort();
            for p in v {
                let hidden = p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
                if !hidden {
                    collect(&p, out, depth + 1);
                }
            }
        }
    } else if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTS.contains(&e.to_lowercase().as_str()))
    {
        out.push(path.to_path_buf());
    }
}

pub fn import_paths(paths: &[PathBuf]) -> ImportResult {
    let mut files = Vec::new();
    for p in paths {
        collect(p, &mut files, 0);
    }
    let mut res = ImportResult { files: files.len(), ..Default::default() };
    for f in files {
        let name = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let r = match ext.as_str() {
            "sqlite" | "sqlite3" | "db" => import_sqlite(&f),
            _ => std::fs::read(&f).map_err(|e| e.to_string()).and_then(|b| {
                let mut found = import_bytes_named(&b, &name)?;
                // pictures next to the file (Nextcloud: full.jpg, Markdown/Cooklang: same name)
                for r in found.iter_mut().filter(|r| r.photo_data.is_none()) {
                    let dir = f.parent().unwrap_or(Path::new("."));
                    let candidates = [dir.join("full.jpg"), f.with_extension("jpg"), f.with_extension("jpeg"), f.with_extension("png")];
                    if let Some(bytes) = candidates.iter().find_map(|c| std::fs::read(c).ok()) {
                        formats::set_photo(r, &bytes);
                    }
                }
                Ok(found)
            }),
        };
        match r {
            Ok(mut v) if !v.is_empty() => res.recipes.append(&mut v),
            Ok(_) if ext == "json" || ext == "md" => {} // other JSON/Markdown files in a folder are fine
            Ok(_) => res.errors.push(format!("{name}: keine Rezepte gefunden")),
            Err(e) => res.errors.push(format!("{name}: {e}")),
        }
    }
    res
}

/// Import bytes, choosing the reader by the file name.
pub fn import_bytes_named(bytes: &[u8], name: &str) -> Result<Vec<Recipe>, String> {
    let ext = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if bytes.starts_with(b"PK") {
        return read_zip(bytes);
    }
    if bytes.starts_with(&[0x1f, 0x8b]) {
        return recipe::read_any(bytes);
    }
    if bytes.starts_with(b"SQLite format 3") {
        return Err("Datenbank bitte als Datei importieren".into());
    }
    let text = String::from_utf8_lossy(bytes);
    let stem = Path::new(name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    match ext.as_str() {
        "cook" => return Ok(vec![formats::from_cooklang(&text, &stem)]),
        "md" | "markdown" => return Ok(formats::from_markdown(&text).map(|(r, _)| vec![r]).unwrap_or_default()),
        _ => {}
    }
    if ext == "html" || ext == "htm" || text.trim_start().starts_with('<') {
        let found = recipes_from_html(&text, "");
        return if found.is_empty() { Err("keine Rezeptdaten auf der Seite".into()) } else { Ok(found) };
    }
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("kein gültiges JSON: {e}"))?;
    Ok(recipes_from_json(&v))
}

/// Kept for callers that only know the extension.
pub fn import_bytes(bytes: &[u8], ext: &str) -> Result<Vec<Recipe>, String> {
    import_bytes_named(bytes, &format!("x.{ext}"))
}

/// Any ZIP: Paprika archives, Nextcloud Cookbook exports, Markdown/Cooklang collections.
pub fn read_zip(bytes: &[u8]) -> Result<Vec<Recipe>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Archiv nicht lesbar: {e}"))?;
    let mut files: HashMap<String, Vec<u8>> = HashMap::new();
    let mut order = Vec::new();
    for i in 0..zip.len() {
        let Ok(mut f) = zip.by_index(i) else { continue };
        if f.is_dir() || f.name().contains("__MACOSX") {
            continue;
        }
        let name = f.name().to_string();
        let mut data = Vec::new();
        if f.read_to_end(&mut data).is_ok() {
            order.push(name.clone());
            files.insert(name, data);
        }
    }
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for name in &order {
        let data = &files[name];
        let lower = name.to_lowercase();
        let image_for = |cands: Vec<String>| cands.iter().find_map(|c| files.get(c)).cloned();
        let base = name.rsplit_once('.').map(|(b, _)| b.to_string()).unwrap_or_else(|| name.clone());
        let dir = name.rsplit_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_default();
        let result = if lower.ends_with(".paprikarecipe") {
            recipe::read_recipe(data).map(|r| vec![r])
        } else if lower.ends_with(".json") || lower.ends_with(".md") || lower.ends_with(".cook") || lower.ends_with(".html") {
            import_bytes_named(data, name).map(|mut v| {
                let img = image_for(vec![format!("{dir}full.jpg"), format!("{base}.jpg"), format!("{base}.png")]);
                if let Some(img) = img {
                    for r in v.iter_mut().filter(|r| r.photo_data.is_none()) {
                        formats::set_photo(r, &img);
                    }
                }
                v
            })
        } else {
            continue;
        };
        match result {
            Ok(mut v) => out.append(&mut v),
            Err(e) => errors.push(format!("{name}: {e}")),
        }
    }
    if out.is_empty() && !errors.is_empty() {
        return Err(errors.join("; "));
    }
    Ok(out)
}

/// A plain recipe object, a list, `{ "recipes": [...] }`, or schema.org data.
pub fn recipes_from_json(v: &Value) -> Vec<Recipe> {
    let mut out = Vec::new();
    match v {
        Value::Array(a) => a.iter().for_each(|x| out.extend(recipes_from_json(x))),
        Value::Object(o) => {
            if is_schema_recipe(v) || (o.contains_key("recipeIngredient") && o.contains_key("name")) {
                if let Some(mut r) = formats::from_schema(v, "") {
                    r.touch_hash();
                    out.push(r);
                }
            } else if let Some(list) = o.get("recipes").or_else(|| o.get("@graph")) {
                out.extend(recipes_from_json(list));
            } else if o.contains_key("name") && (o.contains_key("ingredients") || o.contains_key("directions")) {
                if let Ok(mut r) = serde_json::from_value::<Recipe>(v.clone()) {
                    r.normalize();
                    out.push(r);
                }
            }
        }
        _ => {}
    }
    out
}

fn is_schema_recipe(v: &Value) -> bool {
    match v.get("@type") {
        Some(Value::String(s)) => s == "Recipe",
        Some(Value::Array(a)) => a.iter().any(|x| x == "Recipe"),
        _ => false,
    }
}

fn find_schema_recipes(v: &Value, out: &mut Vec<Value>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| find_schema_recipes(x, out)),
        Value::Object(o) => {
            if is_schema_recipe(v) {
                out.push(v.clone());
            } else {
                for x in o.values() {
                    if x.is_array() || x.is_object() {
                        find_schema_recipes(x, out);
                    }
                }
            }
        }
        _ => {}
    }
}

/// Turn one schema.org `Recipe` object into a recipe (web pages get a fresh id).
pub fn recipe_from_schema(v: &Value, url: &str) -> Option<Recipe> {
    let mut r = formats::from_schema(v, url)?;
    if v.get("x-rezeptbuch").is_none() {
        r.uid = recipe::new_uid();
    }
    r.touch_hash();
    Some(r)
}

/// Recipes described by `<script type="application/ld+json">` blocks of a page.
pub fn recipes_from_html(html: &str, url: &str) -> Vec<Recipe> {
    let mut scripts = Vec::new();
    let lower = html.to_lowercase();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find("application/ld+json") {
        let at = pos + i;
        let Some(open_end) = lower[at..].find('>').map(|x| at + x + 1) else { break };
        let Some(close) = lower[open_end..].find("</script").map(|x| open_end + x) else { break };
        scripts.push(html[open_end..close].to_string());
        pos = close;
    }
    recipes_from_jsonld(&scripts, url)
}

pub fn recipes_from_jsonld(scripts: &[String], url: &str) -> Vec<Recipe> {
    let mut found = Vec::new();
    for s in scripts {
        if let Ok(v) = serde_json::from_str::<Value>(s.trim()) {
            find_schema_recipes(&v, &mut found);
        }
    }
    found.iter().filter_map(|v| recipe_from_schema(v, url)).collect()
}

// ---------- databases ----------

fn sql_text(v: rusqlite::types::ValueRef<'_>) -> String {
    use rusqlite::types::ValueRef::*;
    match v {
        Null => String::new(),
        Integer(i) => i.to_string(),
        Real(f) => f.to_string(),
        Text(t) => String::from_utf8_lossy(t).trim().to_string(),
        Blob(_) => String::new(),
    }
}

fn pick(cols: &[String], f: impl Fn(&str) -> bool) -> Option<usize> {
    cols.iter().position(|c| f(c))
}

/// Read every table that looks like a recipe table.
pub fn import_sqlite(path: &Path) -> Result<Vec<Recipe>, String> {
    let conn = rusqlite::Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| format!("Datenbank nicht lesbar: {e}"))?;
    let tables: Vec<String> = {
        let mut st = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")
            .map_err(|e| e.to_string())?;
        let rows = st.query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
        rows.flatten().collect()
    };
    let mut out = Vec::new();
    for t in tables {
        let raw_cols: Vec<String> = {
            let Ok(mut st) = conn.prepare(&format!("PRAGMA table_info(\"{}\")", t.replace('"', "\"\""))) else { continue };
            let Ok(rows) = st.query_map([], |r| r.get::<_, String>(1)) else { continue };
            rows.flatten().collect()
        };
        if raw_cols.is_empty() {
            continue;
        }
        // Core Data style columns ("ZNAME") lose their prefix.
        let core_data = raw_cols.iter().filter(|c| c.starts_with('Z') || c.starts_with('z')).count() * 2 > raw_cols.len();
        let cols: Vec<String> = raw_cols
            .iter()
            .map(|c| {
                let l = c.to_lowercase();
                if core_data && l.len() > 1 && l.starts_with('z') { l[1..].to_string() } else { l }
            })
            .collect();
        let name = pick(&cols, |c| ["name", "title", "recipe_name", "recipename", "titel"].contains(&c));
        let ing = pick(&cols, |c| c.contains("ingredient") || c.contains("zutat"));
        let dir = pick(&cols, |c| {
            ["direction", "instruction", "method", "steps", "zubereitung", "preparation"].iter().any(|k| c.contains(k))
        });
        let (Some(name), true) = (name, ing.is_some() || dir.is_some()) else { continue };
        let col = |f: &dyn Fn(&str) -> bool| pick(&cols, |c| f(c));
        let notes = col(&|c| ["notes", "note", "description", "notiz"].contains(&c));
        let servings = col(&|c| c.contains("serving") || c.contains("yield") || c.contains("portion"));
        let prep = col(&|c| c.contains("prep") && c.contains("time"));
        let cook = col(&|c| c.contains("cook") && c.contains("time"));
        let total = col(&|c| c.contains("total") && c.contains("time"));
        let source = col(&|c| c == "source" || c == "quelle" || c == "author");
        let url = col(&|c| ["source_url", "sourceurl", "url", "link"].contains(&c));
        let rating = col(&|c| c == "rating" || c == "bewertung");
        let uid = col(&|c| c == "uid" || c == "uuid");
        let cats = col(&|c| c == "categories" || c == "category" || c == "kategorie");
        let created = col(&|c| c == "created" || c.starts_with("created"));
        let nutrition = col(&|c| c.contains("nutrition"));
        let difficulty = col(&|c| c == "difficulty");
        let trashed = col(&|c| ["in_trash", "trashed", "deleted", "intrash"].contains(&c));
        let photo = col(&|c| (c.contains("photo") || c.contains("image")) && !c.contains("url") && !c.contains("hash"));

        let sql = format!("SELECT * FROM \"{}\"", t.replace('"', "\"\""));
        let Ok(mut st) = conn.prepare(&sql) else { continue };
        let Ok(mut rows) = st.query([]) else { continue };
        while let Ok(Some(row)) = rows.next() {
            let get = |i: Option<usize>| i.and_then(|i| row.get_ref(i).ok()).map(sql_text).unwrap_or_default();
            let n = get(Some(name));
            if n.is_empty() || matches!(get(trashed).as_str(), "1" | "true") {
                continue;
            }
            let mut r = Recipe::new_empty();
            r.name = n;
            r.ingredients = get(ing);
            r.directions = get(dir);
            r.notes = get(notes);
            r.servings = get(servings);
            r.prep_time = get(prep);
            r.cook_time = get(cook);
            r.total_time = get(total);
            r.source = get(source);
            r.source_url = get(url);
            r.difficulty = get(difficulty);
            r.nutritional_info = get(nutrition);
            r.rating = get(rating).parse::<f64>().map(|x| x.round().clamp(0.0, 5.0) as i64).unwrap_or(0);
            let u = get(uid);
            if !u.is_empty() {
                r.uid = u;
            }
            let c = get(created);
            if c.len() >= 10 && c.contains('-') {
                r.created = c;
            }
            r.categories = get(cats).split([',', ';', '\n']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            if let Some(Ok(rusqlite::types::ValueRef::Blob(b))) = photo.map(|i| row.get_ref(i)) {
                if b.starts_with(&[0xFF, 0xD8]) || b.starts_with(&[0x89, b'P', b'N', b'G']) {
                    r.photo_data = Some(base64::engine::general_purpose::STANDARD.encode(b));
                    r.photo_hash = recipe::sha256_hex(b);
                    r.photo = format!("{}.jpg", recipe::new_uid());
                }
            }
            r.normalize();
            r.touch_hash();
            out.push(r);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_org() {
        let html = r#"<html><script type="application/ld+json">{"@context":"https://schema.org","@graph":[{"@type":"Recipe",
          "name":"Testkuchen","recipeIngredient":["200 g Mehl","2 Eier"],"recipeInstructions":[{"@type":"HowToStep","text":"Rühren."},
          {"@type":"HowToStep","text":"Backen."}],"prepTime":"PT20M","recipeYield":["8"],"recipeCategory":"Backen"}]}</script></html>"#;
        let r = recipes_from_html(html, "https://www.example.org/kuchen");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].ingredients, "200 g Mehl\n2 Eier");
        assert_eq!(r[0].directions, "Rühren.\nBacken.");
        assert_eq!(r[0].prep_time, "20 Min.");
        assert_eq!(r[0].source, "example.org");
    }

    #[test]
    fn sqlite_table() {
        let p = std::env::temp_dir().join(format!("rb-import-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&p);
        let c = rusqlite::Connection::open(&p).unwrap();
        c.execute_batch(
            "CREATE TABLE ZRECIPE (Z_PK INTEGER, ZNAME TEXT, ZINGREDIENTS TEXT, ZDIRECTIONS TEXT, ZRATING INTEGER, ZINTRASH INTEGER);
             INSERT INTO ZRECIPE VALUES (1,'Suppe','1 l Brühe','Kochen.',4,0),(2,'Alt','x','y',0,1);",
        )
        .unwrap();
        drop(c);
        let r = import_sqlite(&p).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].name, "Suppe");
        assert_eq!(r[0].rating, 4);
        let _ = std::fs::remove_file(&p);
    }
}
