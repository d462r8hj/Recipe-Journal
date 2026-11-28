//! Open recipe formats.
//!
//! * schema.org `Recipe` JSON – the web standard; a folder per recipe with
//!   `recipe.json` + `full.jpg` is the Nextcloud Cookbook layout and is read by
//!   Mealie, Tandoor, KitchenOwl and many others. Default storage.
//! * Markdown with YAML front matter – readable in any editor / Obsidian / Git.
//! * Cooklang (`.cook`) – open plain-text recipe language (import + export).
//! * Paprika (`.paprikarecipe(s)`) – app-specific, kept for import and compatibility.

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::recipe::{self, Recipe};
use crate::text::{self, iso_duration};

/// How a cookbook stores its recipes on disk.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum StoreFormat {
    #[default]
    Schema,
    Markdown,
    Paprika,
}

impl StoreFormat {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "schema" | "json" => Some(Self::Schema),
            "markdown" | "md" => Some(Self::Markdown),
            "paprika" => Some(Self::Paprika),
            _ => None,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Schema => "schema",
            Self::Markdown => "markdown",
            Self::Paprika => "paprika",
        }
    }
}

/// Where a recipe on disk came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileKind {
    Schema,
    Markdown,
    Paprika,
    Cooklang,
}

impl FileKind {
    pub fn matches(self, f: StoreFormat) -> bool {
        matches!((self, f), (Self::Schema, StoreFormat::Schema) | (Self::Markdown, StoreFormat::Markdown) | (Self::Paprika, StoreFormat::Paprika))
    }
}

// ---------- durations ----------

/// "1 Std. 30 Min." / "45 Min." / "90" -> "PT1H30M". None when it isn't a duration.
pub fn to_iso(s: &str) -> Option<String> {
    let l = s.to_lowercase();
    if l.trim().is_empty() {
        return None;
    }
    if l.trim().starts_with("pt") {
        return Some(s.trim().to_uppercase());
    }
    let hints = text::find_timers(&l);
    let total: u64 = if hints.is_empty() {
        l.trim().parse::<u64>().ok()? * 60
    } else {
        hints.iter().map(|h| h.seconds).sum()
    };
    let (h, m) = (total / 3600, (total % 3600) / 60);
    Some(match (h, m) {
        (0, m) => format!("PT{m}M"),
        (h, 0) => format!("PT{h}H"),
        (h, m) => format!("PT{h}H{m}M"),
    })
}

fn photo_bytes(r: &Recipe) -> Option<Vec<u8>> {
    let d = r.photo_data.as_ref()?;
    let clean: String = d.chars().filter(|c| !c.is_whitespace()).collect();
    base64::engine::general_purpose::STANDARD.decode(clean).ok()
}

pub fn set_photo(r: &mut Recipe, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    r.photo_hash = recipe::sha256_hex(bytes);
    r.photo_data = Some(base64::engine::general_purpose::STANDARD.encode(bytes));
    if r.photo.is_empty() {
        r.photo = format!("{}.jpg", recipe::new_uid());
    }
}

pub fn photo_of(r: &Recipe) -> Option<Vec<u8>> {
    photo_bytes(r)
}

// ---------- schema.org ----------

fn steps_to_schema(directions: &str) -> Value {
    let mut out: Vec<Value> = Vec::new();
    let mut section: Option<(String, Vec<Value>)> = None;
    for line in directions.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if text::is_heading(line) {
            if let Some((name, items)) = section.take() {
                out.push(json!({"@type": "HowToSection", "name": name, "itemListElement": items}));
            }
            section = Some((line.trim_end_matches(':').to_string(), Vec::new()));
            continue;
        }
        let step = json!({"@type": "HowToStep", "text": line});
        match &mut section {
            Some((_, items)) => items.push(step),
            None => out.push(step),
        }
    }
    if let Some((name, items)) = section {
        out.push(json!({"@type": "HowToSection", "name": name, "itemListElement": items}));
    }
    Value::Array(out)
}

/// A recipe as schema.org JSON-LD. Personal data that schema.org has no field
/// for (rating, favourite, notes …) goes into `"x-rezeptbuch"`; other apps ignore it.
pub fn to_schema(r: &Recipe) -> Value {
    let mut o = Map::new();
    o.insert("@context".into(), json!("https://schema.org"));
    o.insert("@type".into(), json!("Recipe"));
    o.insert("identifier".into(), json!(r.uid));
    o.insert("name".into(), json!(r.display_name()));
    let description = r.extra.get("description").and_then(|v| v.as_str()).unwrap_or("");
    o.insert("description".into(), json!(description));
    o.insert("recipeIngredient".into(), json!(r.ingredients.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>()));
    o.insert("recipeInstructions".into(), steps_to_schema(&r.directions));
    if !r.servings.is_empty() {
        o.insert("recipeYield".into(), json!(r.servings));
    }
    for (k, v) in [("prepTime", &r.prep_time), ("cookTime", &r.cook_time), ("totalTime", &r.total_time)] {
        if let Some(iso) = to_iso(v) {
            o.insert(k.into(), json!(iso));
        }
    }
    if let Some(first) = r.categories.first() {
        o.insert("recipeCategory".into(), json!(first));
    }
    o.insert("keywords".into(), json!(r.categories.join(",")));
    if !r.source_url.is_empty() {
        o.insert("url".into(), json!(r.source_url));
    }
    if !r.source.is_empty() {
        o.insert("author".into(), json!({"@type": "Person", "name": r.source}));
    }
    if !r.image_url.is_empty() {
        o.insert("image".into(), json!(r.image_url));
    }
    let created = r.created.replacen(' ', "T", 1);
    o.insert("dateCreated".into(), json!(created));
    o.insert("dateModified".into(), json!(chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()));
    o.insert(
        "x-rezeptbuch".into(),
        json!({
            "rating": r.rating,
            "favorite": r.on_favorites,
            "notes": r.notes,
            "difficulty": r.difficulty,
            "nutrition": r.nutritional_info,
            "categories": r.categories,
            "servings": r.servings,
            "prep_time": r.prep_time,
            "cook_time": r.cook_time,
            "total_time": r.total_time,
            "source": r.source,
            "photo_hash": r.photo_hash,
        }),
    );
    Value::Object(o)
}

fn text_of(v: &Value) -> String {
    match v {
        Value::String(s) => html_unescape(s.trim()),
        Value::Number(n) => n.to_string(),
        Value::Array(a) => a.iter().map(text_of).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
        Value::Object(o) => o.get("name").or_else(|| o.get("text")).map(text_of).unwrap_or_default(),
        _ => String::new(),
    }
}

pub fn html_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
}

fn instructions(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.extend(s.lines().map(|l| html_unescape(l.trim())).filter(|l| !l.is_empty())),
        Value::Array(a) => a.iter().for_each(|x| instructions(x, out)),
        Value::Object(o) => {
            if o.get("@type").and_then(|t| t.as_str()) == Some("HowToSection") {
                if let Some(n) = o.get("name").and_then(|n| n.as_str()) {
                    out.push(format!("{}:", n.trim().trim_end_matches(':')));
                }
                if let Some(items) = o.get("itemListElement") {
                    instructions(items, out);
                }
            } else if let Some(t) = o.get("text") {
                instructions(t, out);
            } else if let Some(n) = o.get("name") {
                instructions(n, out);
            }
        }
        _ => {}
    }
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split("://").nth(1)?;
    let host = rest.split('/').next()?;
    Some(host.trim_start_matches("www.").to_string()).filter(|h| !h.is_empty())
}

/// Read a schema.org `Recipe` (from this app, Nextcloud Cookbook, Mealie, a web page …).
pub fn from_schema(v: &Value, url: &str) -> Option<Recipe> {
    let name = v.get("name").map(text_of).unwrap_or_default();
    if name.is_empty() {
        return None;
    }
    let mut r = Recipe::new_empty();
    r.name = name;
    if let Some(id) = v.get("identifier").map(text_of).filter(|s| !s.is_empty()) {
        r.uid = id;
    }
    if let Some(i) = v.get("recipeIngredient").or_else(|| v.get("ingredients")) {
        r.ingredients = match i {
            Value::Array(a) => a.iter().map(text_of).collect::<Vec<_>>().join("\n"),
            other => text_of(other),
        };
    }
    let mut steps = Vec::new();
    if let Some(i) = v.get("recipeInstructions") {
        instructions(i, &mut steps);
    }
    r.directions = steps.join("\n");
    let description = v.get("description").map(text_of).unwrap_or_default();
    if !description.is_empty() {
        r.extra.insert("description".into(), json!(description));
    }
    r.notes = description;
    r.servings = v
        .get("recipeYield")
        .map(|y| match y {
            Value::Array(a) => a.first().map(text_of).unwrap_or_default(),
            o => text_of(o),
        })
        .unwrap_or_default();
    r.prep_time = v.get("prepTime").map(|x| iso_duration(&text_of(x))).unwrap_or_default();
    r.cook_time = v.get("cookTime").map(|x| iso_duration(&text_of(x))).unwrap_or_default();
    r.total_time = v.get("totalTime").map(|x| iso_duration(&text_of(x))).unwrap_or_default();
    let mut cats: Vec<String> = match v.get("recipeCategory") {
        Some(Value::Array(a)) => a.iter().map(text_of).filter(|s| !s.is_empty()).collect(),
        Some(o) => text_of(o).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        None => Vec::new(),
    };
    if let Some(k) = v.get("keywords") {
        for c in text_of(k).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
            if !cats.contains(&c) && cats.len() < 8 {
                cats.push(c);
            }
        }
    }
    r.categories = cats;
    if let Some(n) = v.get("nutrition").and_then(|n| n.as_object()) {
        let labels = [
            ("calories", "Kalorien"),
            ("fatContent", "Fett"),
            ("carbohydrateContent", "Kohlenhydrate"),
            ("proteinContent", "Eiweiß"),
            ("sugarContent", "Zucker"),
        ];
        r.nutritional_info = labels
            .iter()
            .filter_map(|(k, l)| n.get(*k).map(|x| format!("{l}: {}", text_of(x))))
            .collect::<Vec<_>>()
            .join("\n");
    }
    if let Some(rating) = v.get("aggregateRating").and_then(|a| a.get("ratingValue")) {
        let x = text_of(rating).replace(',', ".").parse::<f64>().unwrap_or(0.0);
        r.rating = x.round().clamp(0.0, 5.0) as i64;
    }
    r.image_url = match v.get("image") {
        Some(Value::String(s)) if s.starts_with("http") => s.clone(),
        Some(Value::Array(a)) => a.first().map(|x| x.get("url").map(text_of).unwrap_or_else(|| text_of(x))).unwrap_or_default(),
        Some(o @ Value::Object(_)) => o.get("url").map(text_of).unwrap_or_default(),
        _ => String::new(),
    };
    r.source_url = v.get("url").map(text_of).filter(|s| !s.is_empty()).unwrap_or_else(|| url.to_string());
    r.source = v
        .get("author")
        .map(text_of)
        .filter(|s| !s.is_empty())
        .or_else(|| host_of(&r.source_url))
        .unwrap_or_default();
    if let Some(c) = v.get("dateCreated").map(text_of).filter(|s| s.len() >= 10) {
        r.created = c.replacen('T', " ", 1).chars().take(19).collect();
    }
    // Our own personal fields win (lossless round trip).
    if let Some(x) = v.get("x-rezeptbuch").and_then(|x| x.as_object()) {
        let s = |k: &str| x.get(k).and_then(|v| v.as_str()).map(String::from);
        if let Some(n) = x.get("rating").and_then(|v| v.as_i64()) {
            r.rating = n.clamp(0, 5);
        }
        if let Some(b) = x.get("favorite").and_then(|v| v.as_bool()) {
            r.on_favorites = b;
        }
        if let Some(t) = s("notes") {
            r.notes = t;
        }
        r.difficulty = s("difficulty").unwrap_or_default();
        r.nutritional_info = s("nutrition").filter(|t| !t.is_empty()).unwrap_or(r.nutritional_info.clone());
        if let Some(Value::Array(a)) = x.get("categories") {
            r.categories = a.iter().filter_map(|c| c.as_str().map(String::from)).collect();
        }
        for (k, field) in [("servings", &mut r.servings), ("prep_time", &mut r.prep_time), ("cook_time", &mut r.cook_time), ("total_time", &mut r.total_time), ("source", &mut r.source)] {
            if let Some(t) = x.get(k).and_then(|v| v.as_str()) {
                *field = t.to_string();
            }
        }
        if let Some(h) = s("photo_hash") {
            r.photo_hash = h;
        }
    }
    r.normalize();
    Some(r)
}

// ---------- Markdown ----------

fn yaml_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// Recipe as Markdown with YAML front matter. `image` is the picture file name, if any.
pub fn to_markdown(r: &Recipe, image: Option<&str>) -> String {
    let mut s = String::from("---\n");
    s.push_str(&format!("title: {}\n", yaml_str(r.display_name())));
    s.push_str(&format!("id: {}\n", yaml_str(&r.uid)));
    s.push_str(&format!("categories: {}\n", serde_json::to_string(&r.categories).unwrap_or_else(|_| "[]".into())));
    s.push_str(&format!("rating: {}\n", r.rating));
    s.push_str(&format!("favorite: {}\n", r.on_favorites));
    for (k, v) in [
        ("servings", &r.servings),
        ("prep_time", &r.prep_time),
        ("cook_time", &r.cook_time),
        ("total_time", &r.total_time),
        ("difficulty", &r.difficulty),
        ("source", &r.source),
        ("source_url", &r.source_url),
        ("created", &r.created),
    ] {
        if !v.is_empty() {
            s.push_str(&format!("{k}: {}\n", yaml_str(v)));
        }
    }
    if let Some(img) = image {
        s.push_str(&format!("image: {}\n", yaml_str(img)));
    }
    s.push_str("---\n\n");
    s.push_str(&format!("# {}\n\n", r.display_name()));
    if let Some(img) = image {
        s.push_str(&format!("![]({})\n\n", img.replace(' ', "%20")));
    }
    s.push_str("## Zutaten\n\n");
    for line in r.ingredients.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if text::is_heading(line) {
            s.push_str(&format!("\n### {}\n\n", line.trim_end_matches(':')));
        } else {
            s.push_str(&format!("- {line}\n"));
        }
    }
    s.push_str("\n## Zubereitung\n\n");
    let mut n = 0;
    for line in r.directions.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if text::is_heading(line) {
            s.push_str(&format!("\n### {}\n\n", line.trim_end_matches(':')));
        } else {
            n += 1;
            let t = line.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')']).trim();
            s.push_str(&format!("{n}. {}\n", if t.is_empty() { line } else { t }));
        }
    }
    for (title, body) in [("Notizen", &r.notes), ("Nährwerte", &r.nutritional_info)] {
        if !body.trim().is_empty() {
            s.push_str(&format!("\n## {title}\n\n{}\n", body.trim()));
        }
    }
    s
}

fn front_value(v: &str) -> Value {
    let v = v.trim();
    if v.starts_with('"') || v.starts_with('[') {
        if let Ok(x) = serde_json::from_str::<Value>(v) {
            return x;
        }
        if v.starts_with('[') {
            let inner = v.trim_start_matches('[').trim_end_matches(']');
            return Value::Array(inner.split(',').map(|s| json!(s.trim().trim_matches(['"', '\'']))).filter(|x| x != "").collect());
        }
    }
    if let Some(t) = v.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
        return json!(t);
    }
    json!(v)
}

/// Simple YAML front matter (key: value, flow lists, "- item" lists). Returns (map, body).
pub fn split_front_matter(s: &str) -> (Map<String, Value>, &str) {
    let mut map = Map::new();
    let t = s.trim_start_matches('\u{feff}');
    let Some(rest) = t.strip_prefix("---") else { return (map, t) };
    let Some(end) = rest.find("\n---") else { return (map, t) };
    let head = &rest[..end];
    let body = rest[end + 4..].trim_start_matches(['-', '\r', '\n']);
    let mut last_key: Option<String> = None;
    for line in head.lines() {
        let l = line.trim_end();
        if l.trim().is_empty() || l.trim_start().starts_with('#') {
            continue;
        }
        if let (Some(item), Some(k)) = (l.trim_start().strip_prefix("- "), last_key.as_ref()) {
            let entry = map.entry(k.clone()).or_insert_with(|| Value::Array(vec![]));
            if !entry.is_array() {
                *entry = Value::Array(vec![]);
            }
            if let Value::Array(a) = entry {
                a.push(front_value(item));
            }
            continue;
        }
        if let Some((k, v)) = l.split_once(':') {
            let key = k.trim().to_lowercase();
            if v.trim().is_empty() {
                map.insert(key.clone(), Value::Null);
            } else {
                map.insert(key.clone(), front_value(v));
            }
            last_key = Some(key);
        }
    }
    (map, body)
}

fn fm_str(m: &Map<String, Value>, keys: &[&str]) -> String {
    keys.iter()
        .find_map(|k| m.get(*k))
        .map(|v| match v {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Array(a) => a.iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).collect::<Vec<_>>().join(", "),
            _ => String::new(),
        })
        .unwrap_or_default()
}

fn fm_list(m: &Map<String, Value>, keys: &[&str]) -> Vec<String> {
    match keys.iter().find_map(|k| m.get(*k)) {
        Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str().map(|s| s.trim().to_string())).filter(|s| !s.is_empty()).collect(),
        Some(Value::String(s)) => s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
        _ => Vec::new(),
    }
}

/// Read a Markdown recipe. Needs front matter with a title, or a "# Title" and an ingredients section.
pub fn from_markdown(s: &str) -> Option<(Recipe, Option<String>)> {
    let (fm, body) = split_front_matter(s);
    let mut r = Recipe::new_empty();
    r.name = fm_str(&fm, &["title", "name"]);
    #[derive(PartialEq)]
    enum Sec {
        None,
        Ing,
        Dir,
        Notes,
        Nutri,
        Other,
    }
    let mut sec = Sec::None;
    let (mut ing, mut dir, mut notes, mut nutri) = (vec![], vec![], vec![], vec![]);
    let mut found_ingredients = false;
    for line in body.lines() {
        let l = line.trim();
        if let Some(h) = l.strip_prefix("# ") {
            if r.name.is_empty() {
                r.name = h.trim().to_string();
            }
            continue;
        }
        if let Some(h) = l.strip_prefix("## ") {
            let h = h.trim().to_lowercase();
            sec = if h.starts_with("zutat") || h.starts_with("ingredient") {
                found_ingredients = true;
                Sec::Ing
            } else if ["zubereitung", "anleitung", "direction", "instruction", "method", "steps", "schritte"].iter().any(|k| h.starts_with(k)) {
                Sec::Dir
            } else if h.starts_with("notiz") || h.starts_with("note") {
                Sec::Notes
            } else if h.starts_with("nährwert") || h.starts_with("nutrition") {
                Sec::Nutri
            } else {
                Sec::Other
            };
            continue;
        }
        if l.starts_with("![") {
            continue;
        }
        let heading = l.strip_prefix("### ").map(|h| format!("{}:", h.trim().trim_end_matches(':')));
        match sec {
            Sec::Ing => {
                if let Some(h) = heading {
                    ing.push(h);
                } else if let Some(x) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("+ ")) {
                    ing.push(x.trim_start_matches("[ ] ").trim_start_matches("[x] ").trim().to_string());
                } else if !l.is_empty() {
                    ing.push(l.to_string());
                }
            }
            Sec::Dir => {
                if let Some(h) = heading {
                    dir.push(h);
                } else if !l.is_empty() {
                    let digits = l.chars().take_while(|c| c.is_ascii_digit()).count();
                    let t = if digits > 0 && l[digits..].starts_with(['.', ')']) { l[digits + 1..].trim() } else { l.trim_start_matches("- ") };
                    dir.push(t.to_string());
                }
            }
            Sec::Notes => notes.push(line.to_string()),
            Sec::Nutri => nutri.push(line.to_string()),
            _ => {}
        }
    }
    if r.name.is_empty() || (fm.is_empty() && !found_ingredients) {
        return None;
    }
    r.ingredients = ing.join("\n");
    r.directions = dir.join("\n");
    r.notes = notes.join("\n").trim().to_string();
    r.nutritional_info = nutri.join("\n").trim().to_string();
    let id = fm_str(&fm, &["id", "uid", "identifier"]);
    if !id.is_empty() {
        r.uid = id;
    }
    r.categories = fm_list(&fm, &["categories", "category", "tags", "kategorien"]);
    r.rating = fm_str(&fm, &["rating"]).parse::<f64>().map(|x| x.round().clamp(0.0, 5.0) as i64).unwrap_or(0);
    r.on_favorites = fm_str(&fm, &["favorite", "favourite"]) == "true";
    r.servings = fm_str(&fm, &["servings", "yield", "portionen"]);
    r.prep_time = fm_str(&fm, &["prep_time", "prep time", "preptime"]);
    r.cook_time = fm_str(&fm, &["cook_time", "cook time", "cooktime"]);
    r.total_time = fm_str(&fm, &["total_time", "total time", "time"]);
    r.difficulty = fm_str(&fm, &["difficulty"]);
    r.source = fm_str(&fm, &["source", "author"]);
    r.source_url = fm_str(&fm, &["source_url", "url", "link"]);
    if r.source_url.is_empty() && r.source.starts_with("http") {
        r.source_url = r.source.clone();
        r.source = host_of(&r.source_url).unwrap_or_default();
    }
    let created = fm_str(&fm, &["created", "date"]);
    if created.len() >= 10 {
        r.created = created;
    }
    let image = Some(fm_str(&fm, &["image", "photo"])).filter(|s| !s.is_empty() && !s.starts_with("http"));
    r.normalize();
    Some((r, image))
}

// ---------- Cooklang ----------

fn cook_quantity(qty: &str) -> String {
    // "250 g" -> "250%g", "1 Pck." -> "1%Pck.", "½" -> "1/2"
    let q = qty.replace('½', "1/2").replace('¼', "1/4").replace('¾', "3/4").replace(',', ".");
    let mut parts = q.splitn(2, ' ');
    let num = parts.next().unwrap_or("").trim();
    match parts.next().map(str::trim).filter(|u| !u.is_empty()) {
        Some(unit) => format!("{num}%{unit}"),
        None => num.to_string(),
    }
}

/// Recipe as Cooklang. Ingredients are marked where a step mentions them;
/// the rest go into a first "Bereitstellen" step.
pub fn to_cooklang(r: &Recipe) -> String {
    let mut s = String::from("---\n");
    s.push_str(&format!("title: {}\n", yaml_str(r.display_name())));
    if !r.servings.is_empty() {
        s.push_str(&format!("servings: {}\n", yaml_str(&r.servings)));
    }
    if !r.categories.is_empty() {
        s.push_str(&format!("tags: {}\n", serde_json::to_string(&r.categories).unwrap_or_default()));
    }
    let src = if r.source_url.is_empty() { &r.source } else { &r.source_url };
    if !src.is_empty() {
        s.push_str(&format!("source: {}\n", yaml_str(src)));
    }
    for (k, v) in [("prep time", &r.prep_time), ("cook time", &r.cook_time), ("time", &r.total_time), ("difficulty", &r.difficulty)] {
        if !v.is_empty() {
            s.push_str(&format!("{k}: {}\n", yaml_str(v)));
        }
    }
    s.push_str("---\n\n");
    let mut items: Vec<(String, String, bool)> = r
        .ingredients
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !text::is_heading(l))
        .map(|l| {
            let (q, rest) = text::split_quantity(l);
            let name = if rest.is_empty() { l } else { rest };
            (name.to_string(), q.to_string(), false)
        })
        .collect();
    let mut steps: Vec<String> = Vec::new();
    for line in r.directions.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if text::is_heading(line) {
            steps.push(format!("== {} ==", line.trim_end_matches(':')));
            continue;
        }
        let mut t = line.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')']).trim().to_string();
        if t.is_empty() {
            t = line.to_string();
        }
        for it in items.iter_mut().filter(|i| !i.2) {
            let key = it.0.split([',', '(']).next().unwrap_or(&it.0).trim().to_string();
            if key.is_empty() {
                continue;
            }
            if let Some(pos) = t.to_lowercase().find(&key.to_lowercase()) {
                if t.is_char_boundary(pos) && t.is_char_boundary(pos + key.len()) {
                    let original = t[pos..pos + key.len()].to_string();
                    t.replace_range(pos..pos + key.len(), &format!("@{original}{{{}}}", cook_quantity(&it.1)));
                    it.2 = true;
                }
            }
        }
        // timers
        for h in text::find_timers(&t.clone()) {
            if let Some(pos) = t.find(&h.label) {
                let mins = (h.seconds as f64 / 60.0).round() as u64;
                t.replace_range(pos..pos + h.label.len(), &format!("~{{{mins}%minutes}}"));
            }
        }
        steps.push(t);
    }
    let rest: Vec<String> = items.iter().filter(|i| !i.2).map(|i| format!("@{}{{{}}}", i.0, cook_quantity(&i.1))).collect();
    if !rest.is_empty() {
        s.push_str(&format!("Bereitstellen: {}.\n\n", rest.join(", ")));
    }
    s.push_str(&steps.join("\n\n"));
    s.push('\n');
    for (title, body) in [("Notizen", &r.notes), ("Nährwerte", &r.nutritional_info)] {
        if !body.trim().is_empty() {
            s.push_str(&format!("\n> {title}: {}\n", body.trim().replace('\n', "\n> ")));
        }
    }
    s
}

/// Parse a Cooklang recipe (front matter or `>> key: value` metadata).
pub fn from_cooklang(src: &str, file_stem: &str) -> Recipe {
    let (mut fm, body) = split_front_matter(src);
    let mut r = Recipe::new_empty();
    let mut ingredients: Vec<String> = Vec::new();
    let mut steps: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut para: Vec<String> = Vec::new();
    let flush = |para: &mut Vec<String>, steps: &mut Vec<String>| {
        if !para.is_empty() {
            steps.push(para.join(" "));
            para.clear();
        }
    };
    // strip block comments
    let mut cleaned = String::new();
    let mut rest = body;
    while let Some(i) = rest.find("[-") {
        cleaned.push_str(&rest[..i]);
        rest = rest[i..].find("-]").map(|j| &rest[i + j + 2..]).unwrap_or("");
    }
    cleaned.push_str(rest);
    for raw in cleaned.lines() {
        let line = raw.split("--").next().unwrap_or("").trim();
        if let Some(meta) = raw.trim().strip_prefix(">>") {
            if let Some((k, v)) = meta.split_once(':') {
                fm.insert(k.trim().to_lowercase(), json!(v.trim()));
            }
            continue;
        }
        if let Some(n) = raw.trim().strip_prefix('>') {
            notes.push(n.trim().to_string());
            continue;
        }
        if line.is_empty() {
            flush(&mut para, &mut steps);
            continue;
        }
        if line.starts_with('=') {
            flush(&mut para, &mut steps);
            steps.push(format!("{}:", line.trim_matches('=').trim()));
            continue;
        }
        para.push(parse_cook_line(line, &mut ingredients));
    }
    flush(&mut para, &mut steps);
    r.name = Some(fm_str(&fm, &["title"])).filter(|s| !s.is_empty()).unwrap_or_else(|| file_stem.to_string());
    r.ingredients = ingredients.join("\n");
    r.directions = steps.join("\n");
    r.notes = notes.join("\n");
    r.servings = fm_str(&fm, &["servings", "serves", "yield"]);
    r.categories = fm_list(&fm, &["tags", "categories", "course"]);
    r.prep_time = fm_str(&fm, &["prep time", "time.prep", "prep_time"]);
    r.cook_time = fm_str(&fm, &["cook time", "time.cook", "cook_time"]);
    r.total_time = fm_str(&fm, &["time", "duration", "total time"]);
    r.difficulty = fm_str(&fm, &["difficulty"]);
    let src = fm_str(&fm, &["source", "source.url", "url"]);
    if src.starts_with("http") {
        r.source = host_of(&src).unwrap_or_default();
        r.source_url = src;
    } else {
        r.source = src;
    }
    r.normalize();
    r.touch_hash();
    r
}

/// Turn one Cooklang line into plain text, collecting its ingredients.
fn parse_cook_line(line: &str, ingredients: &mut Vec<String>) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if (c == '@' || c == '#' || c == '~') && i + 1 < chars.len() && !chars[i + 1].is_whitespace() {
            // find "{" before the next marker on this line
            let mut j = i + 1;
            let mut brace = None;
            while j < chars.len() && !['@', '#', '~'].contains(&chars[j]) {
                if chars[j] == '{' {
                    brace = Some(j);
                    break;
                }
                j += 1;
            }
            let (name, amount, next) = match brace {
                Some(b) => {
                    let close = chars[b..].iter().position(|&x| x == '}').map(|p| b + p).unwrap_or(chars.len() - 1);
                    let name: String = chars[i + 1..b].iter().collect();
                    let amount: String = chars[b + 1..close.min(chars.len())].iter().collect();
                    (name.trim().to_string(), amount, close + 1)
                }
                None => {
                    let mut k = i + 1;
                    while k < chars.len() && (chars[k].is_alphanumeric() || chars[k] == '-' || chars[k] == '_') {
                        k += 1;
                    }
                    (chars[i + 1..k].iter().collect::<String>(), String::new(), k)
                }
            };
            // drop "(prep notes)" right after the token
            let mut next = next;
            if next < chars.len() && chars[next] == '(' {
                if let Some(p) = chars[next..].iter().position(|&x| x == ')') {
                    next += p + 1;
                }
            }
            let amount = amount.replace('%', " ");
            let amount = amount.trim();
            match c {
                '@' => {
                    out.push_str(&name);
                    let line = if amount.is_empty() { name.clone() } else { format!("{amount} {name}") };
                    if !ingredients.iter().any(|x| x == &line) {
                        ingredients.push(line);
                    }
                }
                '#' => out.push_str(&name),
                _ => {
                    let amt = amount.replace("minutes", "Min.").replace("minute", "Min.").replace("hours", "Std.").replace("hour", "Std.");
                    out.push_str(if amt.is_empty() { &name } else { &amt });
                }
            }
            i = next;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------- export ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportFormat {
    SchemaJson,
    NextcloudZip,
    Markdown,
    Cooklang,
    Paprika,
}

impl ExportFormat {
    pub fn parse(s: &str) -> Self {
        match s {
            "nextcloud" | "zip" => Self::NextcloudZip,
            "markdown" | "md" => Self::Markdown,
            "cooklang" | "cook" => Self::Cooklang,
            "paprika" => Self::Paprika,
            _ => Self::SchemaJson,
        }
    }

    /// File extension for `count` recipes.
    pub fn ext(self, count: usize) -> &'static str {
        match (self, count > 1) {
            (Self::SchemaJson, _) => "json",
            (Self::NextcloudZip, _) => "zip",
            (Self::Markdown, false) => "md",
            (Self::Cooklang, false) => "cook",
            (Self::Markdown | Self::Cooklang, true) => "zip",
            (Self::Paprika, _) => "paprikarecipes",
        }
    }
}

fn unique(used: &mut std::collections::HashSet<String>, base: String) -> String {
    let mut name = base.clone();
    let mut n = 2;
    while !used.insert(name.to_lowercase()) {
        name = format!("{base} {n}");
        n += 1;
    }
    name
}

pub fn export(recipes: &[&Recipe], fmt: ExportFormat) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let many = recipes.len() > 1;
    match fmt {
        ExportFormat::Paprika => recipe::write_archive(recipes),
        ExportFormat::SchemaJson => {
            let v: Vec<Value> = recipes.iter().map(|r| to_schema(r)).collect();
            let out = if many { Value::Array(v) } else { v.into_iter().next().unwrap_or(Value::Null) };
            serde_json::to_vec_pretty(&out).map_err(|e| e.to_string())
        }
        ExportFormat::Markdown if !many => Ok(recipes.first().map(|r| to_markdown(r, None)).unwrap_or_default().into_bytes()),
        ExportFormat::Cooklang if !many => Ok(recipes.first().map(|r| to_cooklang(r)).unwrap_or_default().into_bytes()),
        _ => {
            let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            let mut used = std::collections::HashSet::new();
            for r in recipes {
                let stem = unique(&mut used, recipe::safe_file_stem(r.display_name()));
                let photo = photo_bytes(r);
                let mut put = |name: String, bytes: &[u8]| -> Result<(), String> {
                    zip.start_file(name, opts).map_err(|e| e.to_string())?;
                    zip.write_all(bytes).map_err(|e| e.to_string())
                };
                match fmt {
                    ExportFormat::NextcloudZip => {
                        put(format!("{stem}/recipe.json"), &serde_json::to_vec_pretty(&to_schema(r)).unwrap_or_default())?;
                        if let Some(p) = &photo {
                            put(format!("{stem}/full.jpg"), p)?;
                        }
                    }
                    ExportFormat::Markdown => {
                        let img = photo.as_ref().map(|_| format!("{stem}.jpg"));
                        put(format!("{stem}.md"), to_markdown(r, img.as_deref()).as_bytes())?;
                        if let Some(p) = &photo {
                            put(format!("{stem}.jpg"), p)?;
                        }
                    }
                    _ => {
                        put(format!("{stem}.cook"), to_cooklang(r).as_bytes())?;
                        if let Some(p) = &photo {
                            put(format!("{stem}.jpg"), p)?;
                        }
                    }
                }
            }
            Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Recipe {
        let mut r = Recipe::new_empty();
        r.name = "Markklößchen".into();
        r.ingredients = "Teig:\n2 Brötchen (altbacken)\n120 g Rindermark\nSalz".into();
        r.directions = "1. Brötchen einweichen.\n2. Rindermark und Salz verkneten.\n3. Klößchen ca. 10-15 Min. gar ziehen lassen.".into();
        r.categories = vec!["Suppeneinlage".into()];
        r.rating = 4;
        r.on_favorites = true;
        r.notes = "Faustregel: pro Ei ein Brötchen.".into();
        r.prep_time = "20 Min.".into();
        r.servings = "4".into();
        r
    }

    #[test]
    fn schema_round_trip() {
        let r = sample();
        let back = from_schema(&to_schema(&r), "").unwrap();
        assert_eq!(back.uid, r.uid);
        assert_eq!(back.name, r.name);
        assert_eq!(back.ingredients, r.ingredients);
        assert_eq!(back.directions, r.directions);
        assert_eq!((back.rating, back.on_favorites, back.notes.as_str()), (4, true, r.notes.as_str()));
        assert_eq!(back.prep_time, "20 Min.");
        assert_eq!(to_iso("1 Std. 30 Min.").as_deref(), Some("PT1H30M"));
    }

    #[test]
    fn markdown_round_trip() {
        let r = sample();
        let md = to_markdown(&r, Some("Markklößchen.jpg"));
        let (back, img) = from_markdown(&md).unwrap();
        assert_eq!(img.as_deref(), Some("Markklößchen.jpg"));
        assert_eq!(back.uid, r.uid);
        assert_eq!(back.ingredients, r.ingredients);
        assert_eq!(back.directions.lines().count(), 3);
        assert_eq!(back.categories, r.categories);
        assert_eq!((back.rating, back.on_favorites), (4, true));
        assert_eq!(back.notes, r.notes);
    }

    #[test]
    fn cooklang() {
        let src = "---\ntitle: Pfannkuchen\nservings: 2\ntags: [Frühstück]\n---\n\nMix @flour{200%g}, @eggs{3} and @milk{400%ml} in a #bowl{}.\n\nBake for ~{2%minutes} per side.\n";
        let r = from_cooklang(src, "x");
        assert_eq!(r.name, "Pfannkuchen");
        assert_eq!(r.ingredients, "200 g flour\n3 eggs\n400 ml milk");
        assert_eq!(r.directions, "Mix flour, eggs and milk in a bowl.\nBake for 2 Min. per side.");
        assert_eq!(r.categories, vec!["Frühstück"]);
        let out = to_cooklang(&sample());
        assert!(out.contains("@Rindermark{120%g}"), "{out}");
        assert!(out.contains("~{15%minutes}"), "{out}");
    }
}
