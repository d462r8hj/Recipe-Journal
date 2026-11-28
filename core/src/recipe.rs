//! Recipe model and the `.paprikarecipe` / `.paprikarecipes` file formats.
//!
//! * `.paprikarecipe`  = one recipe as gzip-compressed JSON.
//! * `.paprikarecipes` = a ZIP archive holding several `.paprikarecipe` entries.
//!
//! Unknown JSON fields are kept in `extra` so files round-trip without loss.

use std::io::{Cursor, Read, Write};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

fn de_string<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Null => String::new(),
        Value::String(s) => s,
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    })
}

fn de_opt_string<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::String(s) if !s.is_empty() => Some(s),
        _ => None,
    })
}

fn de_rating<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Number(n) => n.as_f64().unwrap_or(0.0).round() as i64,
        Value::String(s) => s.trim().parse::<f64>().unwrap_or(0.0).round() as i64,
        _ => 0,
    }
    .clamp(0, 5))
}

fn de_bool<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Bool(b) => b,
        Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        Value::String(s) => matches!(s.as_str(), "1" | "true" | "yes"),
        _ => false,
    })
}

fn de_categories<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Array(a) => a
            .into_iter()
            .filter_map(|v| match v {
                Value::String(s) => Some(s),
                Value::Object(o) => o.get("name").and_then(|n| n.as_str()).map(String::from),
                _ => None,
            })
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        Value::String(s) => s
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => Vec::new(),
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Recipe {
    #[serde(default, deserialize_with = "de_string")]
    pub uid: String,
    #[serde(default, deserialize_with = "de_string")]
    pub name: String,
    #[serde(default, deserialize_with = "de_string")]
    pub ingredients: String,
    #[serde(default, deserialize_with = "de_string")]
    pub directions: String,
    #[serde(default, deserialize_with = "de_string")]
    pub notes: String,
    #[serde(default, deserialize_with = "de_string")]
    pub servings: String,
    #[serde(default, deserialize_with = "de_string")]
    pub prep_time: String,
    #[serde(default, deserialize_with = "de_string")]
    pub cook_time: String,
    #[serde(default, deserialize_with = "de_string")]
    pub total_time: String,
    #[serde(default, deserialize_with = "de_string")]
    pub difficulty: String,
    #[serde(default, deserialize_with = "de_rating")]
    pub rating: i64,
    #[serde(default, deserialize_with = "de_string")]
    pub source: String,
    #[serde(default, deserialize_with = "de_string")]
    pub source_url: String,
    #[serde(default, deserialize_with = "de_string")]
    pub nutritional_info: String,
    #[serde(default, deserialize_with = "de_categories")]
    pub categories: Vec<String>,
    #[serde(default, deserialize_with = "de_string")]
    pub photo: String,
    #[serde(default, deserialize_with = "de_string")]
    pub photo_hash: String,
    #[serde(default, deserialize_with = "de_string")]
    pub image_url: String,
    #[serde(default, deserialize_with = "de_string")]
    pub created: String,
    #[serde(default, deserialize_with = "de_string")]
    pub hash: String,
    #[serde(default, deserialize_with = "de_bool")]
    pub on_favorites: bool,
    #[serde(default, deserialize_with = "de_opt_string")]
    pub photo_data: Option<String>,
    /// Every other field of the original file, kept as-is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

pub fn new_uid() -> String {
    uuid::Uuid::new_v4().to_string().to_uppercase()
}

pub fn now_stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

impl Recipe {
    pub fn new_empty() -> Self {
        let mut extra = Map::new();
        extra.insert("photo_large".into(), Value::Null);
        extra.insert("scale".into(), Value::Null);
        extra.insert("on_grocery_list".into(), Value::Null);
        Recipe {
            uid: new_uid(),
            created: now_stamp(),
            extra,
            ..Default::default()
        }
    }

    /// Fill in what a valid file needs (uid, created date).
    pub fn normalize(&mut self) {
        if self.uid.trim().is_empty() {
            self.uid = new_uid();
        }
        if self.created.trim().is_empty() {
            self.created = now_stamp();
        }
        if self.name.trim().is_empty() {
            self.name = "Unbenanntes Rezept".into();
        }
    }

    /// Recompute the change hash after an edit.
    pub fn touch_hash(&mut self) {
        let mut c = self.clone();
        c.hash.clear();
        c.photo_data = None;
        let json = serde_json::to_vec(&c).unwrap_or_default();
        let mut bytes = json;
        bytes.extend_from_slice(self.photo_hash.as_bytes());
        self.hash = sha256_hex(&bytes);
    }

    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            "Unbenanntes Rezept"
        } else {
            self.name.trim()
        }
    }

    /// Lower-case text used by the search field.
    pub fn search_text(&self) -> String {
        format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            self.name,
            self.ingredients,
            self.directions,
            self.notes,
            self.categories.join(" "),
            self.source
        )
        .to_lowercase()
    }
}

/// Parse one `.paprikarecipe` (gzip JSON; plain JSON is accepted as well).
pub fn read_recipe(bytes: &[u8]) -> Result<Recipe, String> {
    let json: Vec<u8> = if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(bytes)
            .read_to_end(&mut out)
            .map_err(|e| format!("Entpacken fehlgeschlagen: {e}"))?;
        out
    } else {
        bytes.to_vec()
    };
    let mut r: Recipe =
        serde_json::from_slice(&json).map_err(|e| format!("Kein gültiges Rezept: {e}"))?;
    r.normalize();
    Ok(r)
}

/// Encode one recipe as `.paprikarecipe` (gzip JSON).
pub fn write_recipe(r: &Recipe) -> Vec<u8> {
    let json = serde_json::to_vec(r).unwrap_or_default();
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    let _ = enc.write_all(&json);
    enc.finish().unwrap_or_default()
}

/// Parse a `.paprikarecipes` archive (or a single `.paprikarecipe`).
pub fn read_any(bytes: &[u8]) -> Result<Vec<Recipe>, String> {
    if bytes.starts_with(b"PK") {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| format!("Archiv nicht lesbar: {e}"))?;
        let mut out = Vec::new();
        let mut errors = Vec::new();
        for i in 0..zip.len() {
            let mut f = match zip.by_index(i) {
                Ok(f) => f,
                Err(e) => {
                    errors.push(e.to_string());
                    continue;
                }
            };
            if f.is_dir() || f.name().starts_with("__MACOSX") {
                continue;
            }
            let mut data = Vec::new();
            if f.read_to_end(&mut data).is_err() {
                continue;
            }
            match read_recipe(&data) {
                Ok(r) => out.push(r),
                Err(e) => errors.push(e),
            }
        }
        if out.is_empty() && !errors.is_empty() {
            return Err(errors.join("; "));
        }
        Ok(out)
    } else {
        read_recipe(bytes).map(|r| vec![r])
    }
}

/// Encode several recipes as a `.paprikarecipes` archive.
pub fn write_archive(recipes: &[&Recipe]) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);
    let mut used = std::collections::HashSet::new();
    for r in recipes {
        let base = safe_file_stem(r.display_name());
        let mut name = format!("{base}.paprikarecipe");
        let mut n = 2;
        while !used.insert(name.clone()) {
            name = format!("{base} {n}.paprikarecipe");
            n += 1;
        }
        zip.start_file(name, opts).map_err(|e| e.to_string())?;
        zip.write_all(&write_recipe(r)).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

/// A name that works as a file name on every system.
pub fn safe_file_stem(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.').trim();
    let mut s: String = trimmed.chars().take(80).collect();
    s = s.trim().to_string();
    if s.is_empty() {
        "Rezept".into()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut r = Recipe::new_empty();
        r.name = "Markklößchen".into();
        r.categories = vec!["Suppeneinlage".into()];
        r.touch_hash();
        let bytes = write_archive(&[&r]).unwrap();
        let back = read_any(&bytes).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0], r);
    }
}
