//! The recipe library: a folder of recipes in open formats.
//!
//! Default layout (Nextcloud Cookbook compatible):
//!   Kochbuch/Apfelkuchen/recipe.json   schema.org Recipe
//!   Kochbuch/Apfelkuchen/full.jpg      photo
//! Also read (and written when chosen): `Name.md` (+ `Name.jpg`) Markdown,
//! `Name.paprikarecipe`; read only: `Name.cook` (Cooklang).
//!
//! The folder can live in iCloud Drive, Dropbox, OneDrive, Nextcloud, a NAS or
//! a Git repository; the app reads and writes files there and notices when
//! another device changed them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::formats::{self, FileKind, StoreFormat};
use crate::recipe::{self, Recipe};

pub const EXT: &str = "paprikarecipe";
/// Sub-folder holding deleted recipes (restorable).
pub const TRASH_DIR: &str = "Papierkorb";
/// Sub-folder holding shopping lists, pantry, meal plan, menus and settings.
pub const DATA_DIR: &str = "Rezeptbuch-Daten";

#[derive(Clone)]
pub struct Entry {
    pub recipe: Recipe,
    /// Main file (`None` for recipes that only live in memory, demo mode).
    pub path: Option<PathBuf>,
    /// Everything on disk that belongs to the recipe (a folder, or file + photo).
    pub parts: Vec<PathBuf>,
    pub kind: Option<FileKind>,
}

impl Entry {
    fn memory(recipe: Recipe) -> Self {
        Entry { recipe, path: None, parts: Vec::new(), kind: None }
    }
}

pub struct Library {
    /// `None` = in-memory demo library, nothing is written.
    pub dir: Option<PathBuf>,
    pub entries: Vec<Entry>,
    /// Format new and edited recipes are written in.
    pub format: StoreFormat,
    /// iCloud files that exist but are not downloaded to this device yet.
    pub pending_cloud: usize,
    /// Those placeholder files, so a front end can ask the system to download them.
    pub pending_paths: Vec<PathBuf>,
    pub errors: Vec<String>,
    signature: Vec<(String, u64, SystemTime)>,
    pub last_sync: SystemTime,
    /// Trash of the in-memory demo library.
    pub mem_trash: Vec<Entry>,
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// `~/Library/Mobile Documents/com~apple~CloudDocs` when iCloud Drive is on.
pub fn icloud_drive_root() -> Option<PathBuf> {
    let p = home().join("Library/Mobile Documents/com~apple~CloudDocs");
    p.is_dir().then_some(p)
}

pub fn default_icloud_dir() -> Option<PathBuf> {
    icloud_drive_root().map(|p| p.join("Rezepte"))
}

/// Friendly description of where a folder lives.
pub fn describe_location(dir: &Path) -> (String, String) {
    let s = dir.to_string_lossy();
    let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| s.to_string());
    let service = if s.contains("com~apple~CloudDocs") || s.contains("Mobile Documents") {
        "iCloud Drive"
    } else if s.contains("Dropbox") {
        "Dropbox"
    } else if s.contains("OneDrive") {
        "OneDrive"
    } else if s.contains("GoogleDrive") || s.contains("Google Drive") {
        "Google Drive"
    } else if s.contains("Nextcloud") || s.contains("ownCloud") {
        "Nextcloud"
    } else if s.starts_with("/Volumes/")
        || s.starts_with("/mnt/")
        || s.starts_with("/media/")
        || s.starts_with("/run/media/")
        || s.contains("/gvfs/")
        || s.contains("/kio-fuse-")
    {
        "Netzlaufwerk"
    } else if dir.components().any(|c| c.as_os_str() == "Sync" || c.as_os_str() == "Syncthing") {
        "Syncthing"
    } else {
        "Ordner"
    };
    (service.to_string(), name)
}

fn mtime(p: &Path) -> Option<(u64, SystemTime)> {
    std::fs::metadata(p).ok().map(|m| (m.len(), m.modified().unwrap_or(SystemTime::UNIX_EPOCH)))
}

fn folder_signature(dir: &Path) -> Vec<(String, u64, SystemTime)> {
    let mut sig = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return sig };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let path = e.path();
        if path.is_dir() {
            let watch: Vec<PathBuf> = if name == DATA_DIR {
                std::fs::read_dir(&path).map(|r| r.flatten().map(|x| x.path()).collect()).unwrap_or_default()
            } else if name == TRASH_DIR {
                std::fs::read_dir(&path).map(|r| r.flatten().map(|x| x.path()).collect()).unwrap_or_default()
            } else {
                vec![path.join("recipe.json"), path.join("full.jpg"), path.join(".recipe.json.icloud")]
            };
            for w in watch {
                if let Some((len, t)) = mtime(&w) {
                    sig.push((w.strip_prefix(dir).unwrap_or(&w).to_string_lossy().to_string(), len, t));
                }
            }
        } else if let Some((len, t)) = mtime(&path) {
            sig.push((name, len, t));
        }
    }
    sig.sort();
    sig
}

/// Same id on every device for files that carry none (Cooklang, foreign JSON/Markdown).
fn stable_uid(p: &Path) -> String {
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let h = recipe::sha256_hex(name.as_bytes());
    format!("F-{}", h[..24].to_uppercase())
}

fn sibling_image(p: &Path) -> Option<PathBuf> {
    ["jpg", "jpeg", "png", "webp"].iter().map(|e| p.with_extension(e)).find(|x| x.exists())
}

/// Read one recipe unit (folder with recipe.json, or a recipe file).
/// `None` = not a recipe (other files are simply ignored).
pub fn load_unit(path: &Path) -> Option<Result<Entry, String>> {
    let name = path.file_name()?.to_string_lossy().to_string();
    if path.is_dir() {
        let rj = path.join("recipe.json");
        if !rj.exists() {
            return None;
        }
        let res = (|| {
            let text = std::fs::read_to_string(&rj).map_err(|e| e.to_string())?;
            let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("recipe.json ungültig: {e}"))?;
            let mut r = formats::from_schema(&v, "").ok_or("recipe.json ohne Namen")?;
            if !text.contains(&r.uid) {
                r.uid = stable_uid(path);
            }
            if let Ok(bytes) = std::fs::read(path.join("full.jpg")) {
                let keep = r.photo_hash.clone();
                formats::set_photo(&mut r, &bytes);
                if !keep.is_empty() {
                    r.photo_hash = keep;
                }
            }
            r.touch_hash();
            Ok(Entry { recipe: r, path: Some(rj.clone()), parts: vec![path.to_path_buf()], kind: Some(FileKind::Schema) })
        })();
        return Some(res);
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "paprikarecipe" => Some(
            std::fs::read(path)
                .map_err(|e| e.to_string())
                .and_then(|b| recipe::read_recipe(&b))
                .map(|r| Entry { recipe: r, path: Some(path.to_path_buf()), parts: vec![path.to_path_buf()], kind: Some(FileKind::Paprika) }),
        ),
        "md" | "markdown" => {
            let text = std::fs::read_to_string(path).ok()?;
            let (mut r, image) = formats::from_markdown(&text)?;
            if !text.contains(&r.uid) {
                r.uid = stable_uid(path);
            }
            let mut parts = vec![path.to_path_buf()];
            let img = image
                .map(|i| path.parent().unwrap_or(Path::new(".")).join(i.replace("%20", " ")))
                .filter(|p| p.exists())
                .or_else(|| sibling_image(path));
            if let Some(img) = img {
                if let Ok(bytes) = std::fs::read(&img) {
                    formats::set_photo(&mut r, &bytes);
                }
                parts.push(img);
            }
            r.touch_hash();
            Some(Ok(Entry { recipe: r, path: Some(path.to_path_buf()), parts, kind: Some(FileKind::Markdown) }))
        }
        "cook" => {
            let text = std::fs::read_to_string(path).ok()?;
            let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or(name);
            let mut r = formats::from_cooklang(&text, &stem);
            r.uid = stable_uid(path);
            let mut parts = vec![path.to_path_buf()];
            if let Some(img) = sibling_image(path) {
                if let Ok(bytes) = std::fs::read(&img) {
                    formats::set_photo(&mut r, &bytes);
                }
                parts.push(img);
            }
            r.touch_hash();
            Some(Ok(Entry { recipe: r, path: Some(path.to_path_buf()), parts, kind: Some(FileKind::Cooklang) }))
        }
        _ => None,
    }
}

fn remove_part(p: &Path) -> std::io::Result<()> {
    if p.is_dir() {
        std::fs::remove_dir_all(p)
    } else if p.exists() {
        std::fs::remove_file(p)
    } else {
        Ok(())
    }
}

fn write_atomic(p: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = p.with_file_name(format!(".{}.tmp", p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
    std::fs::write(&tmp, bytes)
        .and_then(|_| std::fs::rename(&tmp, p))
        .map_err(|e| format!("Speichern fehlgeschlagen: {e}"))
}

/// Recipes in the trash folder. Each lives in its own box `Papierkorb/<id>/`.
pub fn read_trash(dir: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir.join(TRASH_DIR)) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() && !p.join("recipe.json").exists() {
            if let Ok(inner) = std::fs::read_dir(&p) {
                for c in inner.flatten() {
                    if let Some(Ok(mut entry)) = load_unit(&c.path()) {
                        entry.parts = vec![p.clone()];
                        out.push(entry);
                    }
                }
            }
        } else if let Some(Ok(entry)) = load_unit(&p) {
            out.push(entry);
        }
    }
    out
}

impl Library {
    pub fn demo(recipes: Vec<Recipe>) -> Self {
        Library {
            dir: None,
            entries: recipes.into_iter().map(Entry::memory).collect(),
            format: StoreFormat::Schema,
            pending_cloud: 0,
            pending_paths: Vec::new(),
            errors: Vec::new(),
            signature: Vec::new(),
            last_sync: SystemTime::now(),
            mem_trash: Vec::new(),
        }
    }

    pub fn open(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        let mut lib = Library {
            dir: Some(dir),
            entries: Vec::new(),
            format: StoreFormat::Schema,
            pending_cloud: 0,
            pending_paths: Vec::new(),
            errors: Vec::new(),
            signature: Vec::new(),
            last_sync: SystemTime::now(),
            mem_trash: Vec::new(),
        };
        lib.rescan();
        lib
    }

    /// Read every recipe in the folder again.
    pub fn rescan(&mut self) {
        let Some(dir) = self.dir.clone() else { return };
        let mut entries: Vec<Entry> = Vec::new();
        let mut by_uid: HashMap<String, usize> = HashMap::new();
        let mut errors = Vec::new();
        let mut pending = Vec::new();
        match std::fs::read_dir(&dir) {
            Ok(rd) => {
                let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
                paths.sort();
                for path in paths {
                    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    if name.ends_with(".icloud") {
                        pending.push(path);
                        continue;
                    }
                    if name.starts_with('.') || name == DATA_DIR || name == TRASH_DIR {
                        continue;
                    }
                    if path.is_dir() && path.join(".recipe.json.icloud").exists() {
                        pending.push(path.join(".recipe.json.icloud"));
                        continue;
                    }
                    match load_unit(&path) {
                        Some(Ok(entry)) => {
                            // Same recipe twice (sync conflict copy, old + new format): keep the newest.
                            if let Some(&i) = by_uid.get(&entry.recipe.uid) {
                                let newer = |e: &Entry| e.path.as_deref().and_then(mtime).map(|m| m.1);
                                if newer(&entry) > newer(&entries[i]) {
                                    entries[i] = entry;
                                }
                            } else {
                                by_uid.insert(entry.recipe.uid.clone(), entries.len());
                                entries.push(entry);
                            }
                        }
                        Some(Err(err)) => errors.push(format!("{name}: {err}")),
                        None => {}
                    }
                }
            }
            Err(_) => errors.push(format!("Ordner nicht lesbar: {}", dir.display())),
        }
        // Ask iCloud to download files that are only in the cloud so far.
        #[cfg(target_os = "macos")]
        for p in &pending {
            let _ = std::process::Command::new("/usr/bin/brctl")
                .arg("download")
                .arg(p)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
        self.pending_cloud = pending.len();
        self.pending_paths = pending.clone();
        self.entries = entries;
        self.errors = errors;
        self.signature = folder_signature(&dir);
        self.last_sync = SystemTime::now();
    }

    /// Remember the folder as it is now (after our own writes).
    pub fn rescan_signature(&mut self, d: &Path) {
        self.signature = folder_signature(d);
    }

    /// True when files in the folder changed since the last scan (another device synced).
    pub fn changed_on_disk(&self) -> bool {
        match &self.dir {
            Some(d) => folder_signature(d) != self.signature,
            None => false,
        }
    }

    pub fn get(&self, uid: &str) -> Option<&Recipe> {
        self.entries.iter().find(|e| e.recipe.uid == uid).map(|e| &e.recipe)
    }

    /// How many recipes are stored in a different format than the chosen one.
    pub fn foreign_count(&self) -> usize {
        self.entries.iter().filter(|e| e.kind.is_some_and(|k| !k.matches(self.format))).count()
    }

    /// Write every recipe in the chosen format (old files are replaced).
    pub fn convert_all(&mut self) -> Result<usize, String> {
        let todo: Vec<Recipe> = self
            .entries
            .iter()
            .filter(|e| e.kind.is_some_and(|k| !k.matches(self.format)))
            .map(|e| e.recipe.clone())
            .collect();
        let n = todo.len();
        for r in todo {
            self.save(r)?;
        }
        Ok(n)
    }

    /// Write `r` in the chosen format; returns (main file, parts).
    fn write_unit(&self, dir: &Path, r: &Recipe, old: Option<&Entry>) -> Result<(PathBuf, Vec<PathBuf>), String> {
        let old_parts: Vec<PathBuf> = old.map(|e| e.parts.clone()).unwrap_or_default();
        let stem = recipe::safe_file_stem(r.display_name());
        let short: String = r.uid.chars().filter(|c| c.is_alphanumeric()).take(6).collect();
        let free = |p: &Path| !p.exists() || old_parts.iter().any(|o| o == p);
        let photo = formats::photo_of(r);
        match self.format {
            StoreFormat::Schema => {
                let mut folder = dir.join(&stem);
                if !free(&folder) {
                    folder = dir.join(format!("{stem} {short}"));
                }
                // Renamed recipe: move its folder instead of copying.
                if !folder.exists() {
                    if let Some(old_dir) = old_parts.iter().find(|p| p.is_dir() && p.join("recipe.json").exists()) {
                        let _ = std::fs::rename(old_dir, &folder);
                    }
                }
                std::fs::create_dir_all(&folder).map_err(|e| format!("Ordner anlegen fehlgeschlagen: {e}"))?;
                let json = serde_json::to_vec_pretty(&formats::to_schema(r)).map_err(|e| e.to_string())?;
                let main = folder.join("recipe.json");
                write_atomic(&main, &json)?;
                match &photo {
                    Some(p) => write_atomic(&folder.join("full.jpg"), p)?,
                    None => {
                        for f in ["full.jpg", "thumb.jpg", "thumb16.jpg"] {
                            let _ = std::fs::remove_file(folder.join(f));
                        }
                    }
                }
                Ok((main, vec![folder]))
            }
            StoreFormat::Markdown => {
                let mut base = stem.clone();
                if !free(&dir.join(format!("{base}.md"))) {
                    base = format!("{stem} {short}");
                }
                let md = dir.join(format!("{base}.md"));
                let img = dir.join(format!("{base}.jpg"));
                let image_name = photo.as_ref().map(|_| format!("{base}.jpg"));
                write_atomic(&md, formats::to_markdown(r, image_name.as_deref()).as_bytes())?;
                let mut parts = vec![md.clone()];
                if let Some(p) = &photo {
                    write_atomic(&img, p)?;
                    parts.push(img);
                }
                Ok((md, parts))
            }
            StoreFormat::Paprika => {
                let mut file = dir.join(format!("{stem}.{EXT}"));
                if !free(&file) {
                    file = dir.join(format!("{stem} {short}.{EXT}"));
                }
                write_atomic(&file, &recipe::write_recipe(r))?;
                Ok((file.clone(), vec![file]))
            }
        }
    }

    /// Add or replace a recipe (matched by uid) and write it to the folder.
    pub fn save(&mut self, mut r: Recipe) -> Result<(), String> {
        r.normalize();
        let idx = self.entries.iter().position(|e| e.recipe.uid == r.uid);
        let entry = match self.dir.clone() {
            Some(dir) => {
                let old = idx.map(|i| self.entries[i].clone());
                let (main, parts) = self.write_unit(&dir, &r, old.as_ref())?;
                if let Some(old) = &old {
                    for p in &old.parts {
                        if !parts.contains(p) && !parts.iter().any(|n| p.starts_with(n)) {
                            let _ = remove_part(p);
                        }
                    }
                }
                let kind = Some(match self.format {
                    StoreFormat::Schema => FileKind::Schema,
                    StoreFormat::Markdown => FileKind::Markdown,
                    StoreFormat::Paprika => FileKind::Paprika,
                });
                Entry { recipe: r, path: Some(main), parts, kind }
            }
            None => Entry::memory(r),
        };
        match idx {
            Some(i) => self.entries[i] = entry,
            None => self.entries.push(entry),
        }
        if let Some(d) = &self.dir {
            self.signature = folder_signature(d);
        }
        self.last_sync = SystemTime::now();
        Ok(())
    }

    pub fn delete(&mut self, uid: &str) -> Result<(), String> {
        if let Some(i) = self.entries.iter().position(|e| e.recipe.uid == uid) {
            for p in &self.entries[i].parts {
                remove_part(p).map_err(|e| format!("Löschen fehlgeschlagen: {e}"))?;
            }
            self.entries.remove(i);
        }
        if let Some(d) = &self.dir {
            self.signature = folder_signature(d);
        }
        Ok(())
    }

    /// Move a recipe into the trash folder (it syncs like everything else).
    pub fn trash(&mut self, uid: &str) -> Result<(), String> {
        let Some(i) = self.entries.iter().position(|e| e.recipe.uid == uid) else { return Ok(()) };
        let entry = self.entries.remove(i);
        match &self.dir {
            Some(dir) if !entry.parts.is_empty() => {
                let bx = dir.join(TRASH_DIR).join(recipe::safe_file_stem(&entry.recipe.uid));
                std::fs::create_dir_all(&bx).map_err(|e| e.to_string())?;
                for p in &entry.parts {
                    if let Some(n) = p.file_name() {
                        std::fs::rename(p, bx.join(n)).map_err(|e| format!("Verschieben fehlgeschlagen: {e}"))?;
                    }
                }
                self.signature = folder_signature(dir);
            }
            _ => self.mem_trash.push(entry),
        }
        Ok(())
    }

    pub fn trash_entries(&self) -> Vec<Entry> {
        match &self.dir {
            Some(d) => read_trash(d),
            None => self.mem_trash.clone(),
        }
    }

    pub fn restore(&mut self, uid: &str) -> Result<(), String> {
        let Some(e) = self.trash_entries().into_iter().find(|e| e.recipe.uid == uid) else { return Ok(()) };
        self.save(e.recipe.clone())?;
        for p in &e.parts {
            let _ = remove_part(p);
        }
        self.mem_trash.retain(|x| x.recipe.uid != uid);
        if let Some(d) = &self.dir {
            self.signature = folder_signature(d);
        }
        Ok(())
    }

    /// Delete trashed recipes for good (`None` = empty the whole trash).
    pub fn purge(&mut self, uid: Option<&str>) -> Result<usize, String> {
        let mut n = 0;
        for e in self.trash_entries() {
            if uid.is_some_and(|u| u != e.recipe.uid) {
                continue;
            }
            for p in &e.parts {
                remove_part(p).map_err(|e| e.to_string())?;
            }
            n += 1;
        }
        match uid {
            Some(u) => self.mem_trash.retain(|x| x.recipe.uid != u),
            None => self.mem_trash.clear(),
        }
        if let Some(d) = &self.dir {
            self.signature = folder_signature(d);
        }
        Ok(n)
    }

    /// All category names with how many recipes use each, sorted by name.
    pub fn categories(&self) -> Vec<(String, usize)> {
        let mut map: HashMap<String, usize> = HashMap::new();
        for e in &self.entries {
            for c in &e.recipe.categories {
                *map.entry(c.clone()).or_default() += 1;
            }
        }
        let mut v: Vec<_> = map.into_iter().collect();
        v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        v
    }
}

// ---------- settings ----------

#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
pub struct Config {
    /// The cookbook that is open.
    pub library_dir: Option<PathBuf>,
    /// Every cookbook folder the person added (shown in the cookbook picker).
    #[serde(default)]
    pub cookbooks: Vec<PathBuf>,
}

fn config_path() -> PathBuf {
    // tests (and portable setups) can point the config somewhere else on every system
    if let Some(dir) = std::env::var_os("REZEPTBUCH_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir).join("config.json");
    }
    if cfg!(target_os = "macos") {
        home().join("Library/Application Support/Rezeptbuch/config.json")
    } else if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(home).join("Rezeptbuch/config.json")
    } else {
        // XDG base directories (inside a Flatpak this is ~/.var/app/<id>/config)
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home().join(".config"))
            .join("rezeptbuch/config.json")
    }
}

impl Config {
    pub fn load() -> Self {
        std::fs::read(config_path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let p = config_path();
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(p, serde_json::to_vec_pretty(self).unwrap_or_default());
    }
}

#[cfg(test)]
mod location_tests {
    use super::describe_location;
    use std::path::Path;

    #[test]
    fn linux_locations() {
        let d = |p: &str| describe_location(Path::new(p)).0;
        assert_eq!(d("/home/a/Nextcloud/Rezepte"), "Nextcloud");
        assert_eq!(d("/home/a/Sync/Rezepte"), "Syncthing");
        assert_eq!(d("/run/user/1000/gvfs/smb-share:server=nas,share=k/Rezepte"), "Netzlaufwerk");
        assert_eq!(d("/mnt/nas/Rezepte"), "Netzlaufwerk");
        assert_eq!(d("/home/a/Dropbox/Rezepte"), "Dropbox");
        assert_eq!(describe_location(Path::new("/home/a/Rezepte")), ("Ordner".into(), "Rezepte".into()));
    }
}
