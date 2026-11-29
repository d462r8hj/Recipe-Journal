//! Work that must not freeze the window: importing, converting, fetching web pages,
//! decoding photos. Each runs on its own thread and reports back through a channel.

use std::collections::HashMap;
use std::io::Read;
use std::sync::mpsc::{channel, Receiver, Sender};

use base64::Engine;
use eframe::egui;
use serde_json::{json, Value};

use super::core::{self, ImportReport, Recipe};

/// What a file dialog was opened for.
pub enum Pick {
    Cookbook { copy: bool },
    Import,
    Export { uids: Vec<String>, format: String, ext: String, count: usize },
    Photo,
}

pub enum Done {
    /// A system file dialog closed (empty = cancelled).
    Picked(Pick, Vec<std::path::PathBuf>),
    Import(Result<ImportReport, String>),
    Format { convert: bool, result: Result<Value, String> },
    Web(Result<Recipe, String>),
    Poll(bool),
}

pub struct Jobs {
    tx: Sender<Done>,
    rx: Receiver<Done>,
    pub running: usize,
}

impl Jobs {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Jobs { tx, rx, running: 0 }
    }

    fn spawn(&mut self, ctx: &egui::Context, f: impl FnOnce() -> Done + Send + 'static) {
        self.running += 1;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(f());
            ctx.request_repaint();
        });
    }

    /// Show a system file dialog without freezing the window. The portal dialog can stay open
    /// as long as the person likes; a blocked window would make the desktop ask
    /// "not responding – wait or force quit?". (macOS needs dialogs on the main thread.)
    pub fn pick(&mut self, ctx: &egui::Context, what: Pick, dialog: impl FnOnce() -> Vec<std::path::PathBuf> + Send + 'static) {
        if cfg!(target_os = "macos") {
            self.running += 1;
            let paths = dialog();
            let _ = self.tx.send(Done::Picked(what, paths));
            ctx.request_repaint();
        } else {
            self.spawn(ctx, move || Done::Picked(what, dialog()));
        }
    }

    pub fn import(&mut self, ctx: &egui::Context, paths: Vec<std::path::PathBuf>) {
        self.spawn(ctx, move || Done::Import(core::get(json!({"cmd": "import", "paths": paths}))));
    }

    pub fn set_format(&mut self, ctx: &egui::Context, id: String, convert: bool) {
        self.spawn(ctx, move || Done::Format {
            convert,
            result: core::call(json!({"cmd": "set_format", "format": id, "convert": convert})),
        });
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        self.spawn(ctx, || Done::Poll(core::call(json!({"cmd": "poll"}))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)));
    }

    /// "Paste URL and import": download the page, let the core find the recipe.
    pub fn web(&mut self, ctx: &egui::Context, url: String) {
        self.spawn(ctx, move || Done::Web(fetch_recipe(&url)));
    }

    pub fn finished(&mut self) -> Vec<Done> {
        let out: Vec<Done> = self.rx.try_iter().collect();
        self.running = self.running.saturating_sub(out.len());
        out
    }
}

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) Recipe-Journal/0.5 (recipe import)";

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(25)))
        .user_agent(USER_AGENT)
        .build()
        .into()
}

fn fetch_bytes(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>, String> {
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
    let agent = agent();
    let bytes = fetch_bytes(&agent, &url, 12 * 1024 * 1024)?;
    let html = String::from_utf8_lossy(&bytes).to_string();
    let found: Vec<Recipe> = core::get(json!({"cmd": "parse_web", "scripts": [], "url": url, "html": html}))?;
    let mut r = found.into_iter().next().ok_or_else(|| "Auf dieser Seite wurden keine Rezeptdaten gefunden".to_string())?;
    // fetch the photo the page names, like the browser import on the Mac
    if r.photo_data.is_none() && r.image_url.starts_with("http") {
        if let Ok(img) = fetch_bytes(&agent, &r.image_url, 15 * 1024 * 1024) {
            if let Ok((data, hash)) = super::widgets::encode_photo_bytes(&img) {
                r.photo_data = Some(data);
                r.photo_hash = hash;
                r.photo = format!("{}.jpg", core::new_id());
            }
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

// ---------- photos ----------

enum PhotoState {
    Loading,
    Ready(Option<egui::TextureHandle>),
}

/// Recipe photos, decoded on a worker thread and kept as textures.
pub struct Photos {
    map: HashMap<String, PhotoState>,
    req: Sender<(String, String)>,
    rx: Receiver<(String, Option<egui::ColorImage>)>,
}

impl Photos {
    pub fn new(ctx: &egui::Context) -> Self {
        let (req, req_rx) = channel::<(String, String)>();
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("photos".into())
            .spawn(move || {
                for (uid, key) in req_rx {
                    let img = decode_photo(&uid);
                    if tx.send((key, img)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
            .ok();
        Photos { map: HashMap::new(), req, rx }
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// The texture for a recipe, or None while loading / without photo.
    pub fn get(&mut self, ctx: &egui::Context, uid: &str, key: &str, has_photo: bool) -> Option<egui::TextureHandle> {
        if !has_photo {
            return None;
        }
        for (k, img) in self.rx.try_iter() {
            let tex = img.map(|ci| ctx.load_texture(k.clone(), ci, egui::TextureOptions::LINEAR));
            self.map.insert(k, PhotoState::Ready(tex));
        }
        match self.map.get(key) {
            Some(PhotoState::Ready(t)) => t.clone(),
            Some(PhotoState::Loading) => None,
            None => {
                self.map.insert(key.to_string(), PhotoState::Loading);
                let _ = self.req.send((uid.to_string(), key.to_string()));
                None
            }
        }
    }
}

fn decode_photo(uid: &str) -> Option<egui::ColorImage> {
    let b64: String = core::get(json!({"cmd": "photo", "uid": uid})).ok()?;
    decode_b64(&b64, 900)
}

pub fn decode_b64(b64: &str, max: u32) -> Option<egui::ColorImage> {
    let clean: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = base64::engine::general_purpose::STANDARD.decode(clean).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    let img = if img.width() > max || img.height() > max { img.thumbnail(max, max) } else { img };
    let rgba = img.to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    /// "Paste URL and import" against a local web server: download, then the core finds the recipe.
    #[test]
    fn web_import_from_a_page() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let page = r#"<html><head><script type="application/ld+json">
                {"@context":"https://schema.org","@type":"Recipe","name":"Ofenkartoffeln",
                 "recipeIngredient":["1 kg Kartoffeln","2 EL Öl"],
                 "recipeInstructions":[{"@type":"HowToStep","text":"40 Minuten backen."}]}
                </script></head><body></body></html>"#;
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 2048];
                let _ = s.read(&mut buf);
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}", page.len());
            }
        });
        let r = super::fetch_recipe(&format!("http://127.0.0.1:{port}/rezept")).expect("recipe found");
        assert_eq!(r.name, "Ofenkartoffeln");
        assert!(r.ingredients.contains("1 kg Kartoffeln"));
        assert!(!r.uid.is_empty() && !r.created.is_empty());
        assert_eq!(super::normalize_url("example.org/x"), "https://example.org/x");
    }
}
