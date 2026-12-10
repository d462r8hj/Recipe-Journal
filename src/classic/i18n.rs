//! English and German UI text.
//!
//! The source language is German, like the SwiftUI app. Translations come from the
//! same String Catalog the Apple apps use (apple/Sources/Rezeptbuch/Localizable.xcstrings),
//! plus a short table for texts only the desktop (egui) app shows.
//! Language: the system locale (LANGUAGE / LC_ALL / LC_MESSAGES / LANG), or the choice in
//! Settings › Language.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use serde_json::Value;

static LANG: AtomicU8 = AtomicU8::new(0); // 0 = German (source), 1 = English

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
}

pub fn set_lang(l: Lang) {
    LANG.store(if l == Lang::En { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::De
    }
}

/// The language of the desktop session (German for `de*`, English otherwise).
pub fn system_lang() -> Lang {
    let mut candidates: Vec<String> = Vec::new();
    for var in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() && v != "C" && v != "POSIX" {
                candidates.extend(v.split(':').map(str::to_string));
                break;
            }
        }
    }
    if candidates.is_empty() {
        if let Some(l) = sys_locale::get_locale() {
            candidates.push(l);
        }
    }
    match candidates.first() {
        Some(l) if l.to_lowercase().starts_with("de") => Lang::De,
        _ => Lang::En,
    }
}

struct Entry {
    one: Option<String>,
    other: String,
}

/// German key -> English entry (and German plural forms where the catalog has them).
struct Catalog {
    en: HashMap<String, Entry>,
    de: HashMap<String, Entry>,
}

const XCSTRINGS: &str = include_str!("../../apple/Sources/Rezeptbuch/Localizable.xcstrings");

/// Texts only the desktop app shows (German, English).
const EXTRA: &[(&str, &str)] = &[
    ("Neues Rezept", "New Recipe"),
    ("%lld Dateien nicht lesbar", "%lld files unreadable"),
    ("Beispielrezepte (nicht gespeichert)", "Sample recipes (not saved)"),
    ("Bibliothek", "Library"),
    ("Ordner importieren …", "Import Folder …"),
    ("%@: Schritt %lld", "%@: step %lld"),
    ("Füge Rezepte hinzu: neues Rezept, Import von Dateien, eine Webseite oder kopierter Text.", "Add recipes: a new recipe, imported files, a web page or copied text."),
    ("Timer starten", "Start timer"),
    ("Wähle links ein Rezept aus", "Choose a recipe on the left"),
    ("Bilder", "Images"),
    ("Foto wählen", "Choose Photo"),
    ("Alle Dateien", "All Files"),
    ("Ordner für Rezepte wählen", "Choose a Folder for Your Recipes"),
    ("Rezeptdateien", "Recipe Files"),
    ("Rezepte exportieren", "Export Recipes"),
    ("Rezepte importieren", "Import Recipes"),
    ("%@ Uhr", "%@"),
    ("Dateien auswählen …", "Choose Files …"),
    ("Gericht hinzufügen", "Add Dish"),
    ("Menü", "Menu"),
    ("Leeren", "Empty"),
    ("Entf", "Del"),
    ("Warte auf die Dateiauswahl …", "Waiting for the file dialog …"),
    ("Ordner / .zip", "Folder / .zip"),
    ("schema.org-Rezepte – auch Exporte aus Nextcloud Kochbuch, Mealie, Tandoor", "schema.org recipes – also exports from Nextcloud Cookbook, Mealie, Tandoor"),
    ("Nextcloud-Kochbuch-Ordner (recipe.json + full.jpg) und ZIP-Sammlungen", "Nextcloud Cookbook folders (recipe.json + full.jpg) and ZIP collections"),
    ("Markdown-Rezepte mit Front Matter (z. B. aus Obsidian)", "Markdown recipes with front matter (e.g. from Obsidian)"),
    ("Cooklang-Rezepte", "Cooklang recipes"),
    ("Gespeicherte Webseiten mit Rezeptdaten", "Saved web pages with recipe data"),
    ("Paprika-Archiv mit vielen Rezepten", "Paprika archive with many recipes"),
    ("Einzelnes Paprika-Rezept", "Single Paprika recipe"),
    ("Rezept-Datenbanken: Tabellen mit Name und Zutaten oder Zubereitung werden erkannt, inklusive Fotos", "Recipe databases: tables with a name and ingredients or directions are recognised, including photos"),
    ("Foto nicht lesbar", "Photo not readable"),
    ("Bitte gib dem Rezept einen Namen", "Please give the recipe a name"),
    ("Text als Rezept einfügen …", "Paste Text as Recipe …"),
    ("Webseite importieren …", "Import Web Page …"),
    ("Rezept von einer Webseite", "Recipe from a Web Page"),
    ("Füge die Adresse einer Rezeptseite ein. Die Seite wird geladen und das Rezept zum Prüfen im Editor geöffnet.", "Paste the address of a recipe page. The page is downloaded and the recipe opens in the editor for you to check."),
    ("Seiten mit Anmeldung oder viel JavaScript funktionieren so eventuell nicht.", "Pages behind a login or built with a lot of JavaScript may not work this way."),
    ("Laden und importieren", "Download and Import"),
    ("Lade Seite …", "Downloading page …"),
    ("Seite konnte nicht geladen werden: %@", "The page could not be loaded: %@"),
    ("Rezept aus Text", "Recipe from Text"),
    ("Füge einen kopierten Rezepttext ein – Titel, Zutaten und Schritte werden erkannt.", "Paste a copied recipe text – title, ingredients and steps are recognised."),
    ("Erkennen", "Recognise"),
    ("Aus Zwischenablage einfügen", "Paste from Clipboard"),
    ("Abbrechen", "Cancel"),
    ("Schließen", "Close"),
    ("Sprache", "Language"),
    ("Erscheinungsbild", "Appearance"),
    ("Wie das System", "Follow System"),
    ("Hell", "Light"),
    ("Dunkel", "Dark"),
    ("Tastatur", "Keyboard"),
    ("Tastenkürzel", "Keyboard Shortcuts"),
    ("Im Dateimanager zeigen", "Show in File Manager"),
    ("Ordner im Dateimanager zeigen", "Show Folder in File Manager"),
    ("Dein Kochbuch ist ein normaler Ordner mit offenen Dateien. Teile ihn über Nextcloud, Syncthing, Dropbox/OneDrive, ein Netzlaufwerk oder ein Git-Repository – alle sehen dieselben Rezepte, Einkaufslisten und den Speiseplan und dürfen mitbearbeiten. Liegt der Ordner in Nextcloud, kann die Nextcloud-Kochbuch-App dieselben Rezepte direkt anzeigen.", "Your cookbook is a normal folder with open files. Share it through Nextcloud, Syncthing, Dropbox/OneDrive, a network drive or a Git repository – everyone sees the same recipes, shopping lists and meal plan and can edit them. If the folder is in Nextcloud, the Nextcloud Cookbook app can show the same recipes directly."),
    ("Einzelne Rezepte exportierst du über „Teilen“ in der Rezeptansicht.", "To export a single recipe, use “Share” in the recipe view."),
    ("Wo sollen deine Rezepte liegen? Jedes Rezept wird offen als schema.org-JSON gespeichert (kompatibel mit Nextcloud Kochbuch, Mealie, Tandoor). Wähle einen Ordner in Nextcloud, Syncthing, Dropbox oder auf einem Netzlaufwerk, damit es auf all deinen Geräten verfügbar ist.", "Where should your recipes live? Each recipe is stored openly as schema.org JSON (compatible with Nextcloud Cookbook, Mealie, Tandoor). Choose a folder in Nextcloud, Syncthing, Dropbox or on a network drive so it is available on all your devices."),
    ("Ordner wählen …", "Choose Folder …"),
    ("Beispielrezepte ansehen", "Look at Sample Recipes"),
    ("Funktioniert mit jedem Ordner: Nextcloud, Syncthing, Dropbox, OneDrive, Netzlaufwerk oder Git. Einkaufslisten, Vorräte, Speiseplan und Menüs liegen als JSON im Unterordner „Rezeptbuch-Daten“. Änderungen von anderen Geräten werden automatisch geladen.", "Works with any folder: Nextcloud, Syncthing, Dropbox, OneDrive, a network drive or Git. Shopping lists, pantry, meal plan and menus are stored as JSON in the “Rezeptbuch-Daten” subfolder. Changes from other devices are loaded automatically."),
    ("Desktop-Oberfläche (egui) auf demselben plattformunabhängigen Kern wie die Apps für Mac, iPhone und iPad. Rezepte liegen in offenen Formaten (schema.org JSON, Markdown, Cooklang); Paprika-Dateien werden weiterhin importiert.", "Desktop interface (egui) on the same platform-independent core as the Mac, iPhone and iPad apps. Recipes are stored in open formats (schema.org JSON, Markdown, Cooklang); Paprika files can still be imported."),
    ("Loslassen zum Importieren", "Drop to Import"),
    ("Timer abgelaufen", "Timer finished"),
    ("Rezept öffnen", "Open Recipe"),
    ("Zurück zur Liste", "Back to List"),
    ("Vorrätig", "In Stock"),
    ("Kein Datum", "No Date"),
    ("Datum entfernen", "Remove Date"),
    ("Datum (JJJJ-MM-TT)", "Date (YYYY-MM-DD)"),
    ("Neuer Timer", "New Timer"),
    ("Minuten", "Minutes"),
    ("Starten", "Start"),
    ("Pause", "Pause"),
    ("Fortsetzen", "Resume"),
    ("Entfernen", "Remove"),
    ("Kochmodus beenden", "Leave Cooking Mode"),
    ("Pfeiltasten oder Leertaste: nächster Schritt · Esc: schließen", "Arrow keys or Space: next step · Esc: close"),
    ("Suche fokussieren", "Focus search"),
    ("Neues Rezept anlegen", "Create a new recipe"),
    ("Dateien importieren", "Import files"),
    ("Alle Rezepte exportieren", "Export all recipes"),
    ("Ausgewähltes Rezept bearbeiten", "Edit the selected recipe"),
    ("Ausgewähltes Rezept kochen", "Cook the selected recipe"),
    ("In den Papierkorb legen", "Move to trash"),
    ("Rezept wählen", "Choose a recipe"),
    ("Bereich wechseln", "Switch section"),
    ("Rezept sichern / abbrechen", "Save / cancel a recipe"),
    ("Webseite importieren", "Import a web page"),
    ("Text als Rezept einfügen", "Paste text as a recipe"),
    ("Schrift größer / kleiner", "Larger / smaller text"),
    ("Ansicht", "View"),
    ("Liste", "List"),
    ("Kompakt", "Compact"),
    ("Raster", "Grid"),
    ("Gruppieren", "Group"),
    ("Gang", "Aisle"),
    ("Rezept", "Recipe"),
    ("Mahlzeit", "Meal"),
    ("Name", "Name"),
    ("Kein Kochbuch geöffnet", "No cookbook open"),
    ("Speicherformat geändert", "Storage format changed"),
    ("Synchronisiert", "Synced"),
    ("Exportiert", "Exported"),
    ("%lld Rezepte exportiert", "%lld recipes exported"),
    ("%lld Rezepte im Papierkorb", "%lld recipes in the trash"),
    ("Es wurde kein Rezept erkannt", "No recipe was recognised"),
    ("Liste als Text kopieren", "Copy List as Text"),
    ("In die Zwischenablage kopiert", "Copied to the clipboard"),
    ("Liste aus Text …", "List from Text …"),
    ("Artikel aus Text", "Items from Text"),
    ("Füge eine Einkaufsliste als Text ein – eine Zeile pro Artikel.", "Paste a shopping list as text – one line per item."),
    ("Übernehmen", "Add"),
    ("%lld Artikel übernommen", "%lld items added"),
    ("Die Zwischenablage enthält keinen Text", "The clipboard contains no text"),
    ("Kochbuch", "Cookbook"),
    ("Rezepte laden …", "Loading recipes …"),
    ("Dateien werden gelesen …", "Reading files …"),
    // texts of the GTK 4 app (linux/)
    ("%lld Sterne", "%lld stars"),
    ("Abgehakte entfernen", "Remove Checked Items"),
    ("Alle umwandeln", "Convert All"),
    ("Allgemein", "General"),
    ("Andere Kochbücher", "Other Cookbooks"),
    ("Angaben", "Details"),
    ("Angeheftet", "Pinned"),
    ("Artikel hinzufügen, z. B. „2 Zwiebeln“", "Add an item, e.g. “2 onions”"),
    ("Aus Text", "From Text"),
    ("Aus Text übernehmen …", "Add from Copied Text …"),
    ("Aus dem Web", "From the Web"),
    ("Aus der Liste entfernen", "Remove from the List"),
    ("Bearbeiten (Strg+E)", "Edit (Ctrl+E)"),
    ("Beispielrezepte – nichts wird gespeichert", "Sample recipes – nothing is saved"),
    ("Das kann nicht rückgängig gemacht werden.", "This cannot be undone."),
    ("Dateien wählen …", "Choose Files …"),
    ("Die Liste ist leer", "The List Is Empty"),
    ("Die Sprache gilt nach einem Neustart überall", "The language applies everywhere after a restart"),
    ("Die Vorratskammer ist leer", "The Pantry Is Empty"),
    ("Dieses Rezept hat keine Schritte.", "This recipe has no steps."),
    ("Dieses Rezept liegt im Papierkorb.", "This recipe is in the trash."),
    ("Eine Zutat pro Zeile. Zeilen mit Doppelpunkt am Ende sind Zwischenüberschriften.", "One ingredient per line. Lines ending in a colon are headings."),
    ("Einfügen", "Paste"),
    ("Fasse Rezepte zu einem Menü zusammen, etwa für ein Fest.", "Group recipes into a menu, for a party for example."),
    ("Foto wählen …", "Choose Photo …"),
    ("Füge Artikel hinzu oder setze Zutaten eines Rezepts darauf.", "Add items or put a recipe’s ingredients on it."),
    ("Füge den Link einer Rezeptseite ein. Titel, Zutaten, Schritte und Foto werden übernommen.", "Paste the link to a recipe page. Title, ingredients, steps and photo are taken over."),
    ("Gelöschtes Rezept", "Deleted Recipe"),
    ("Gericht planen", "Plan a Dish"),
    ("In dieser Woche sind keine Rezepte geplant", "No recipes are planned this week"),
    ("Jetzt neu einlesen", "Reload Now"),
    ("Kein Rezept ausgewählt", "No Recipe Selected"),
    ("Keine Einkaufsliste", "No Shopping List"),
    ("Keine Menüs", "No Menus"),
    ("Kochmodus", "Cooking Mode"),
    ("Kochmodus (F11)", "Cooking Mode (F11)"),
    ("Lege ein Rezept an oder importiere welche.", "Create a recipe or import some."),
    ("Lege eine Liste an oder setze Zutaten eines Rezepts darauf.", "Create a list or put a recipe’s ingredients on one."),
    ("Link zum Rezept", "Link to the Recipe"),
    ("Liste löschen", "Delete List"),
    ("Menü löschen", "Delete Menu"),
    ("Mit Beispielrezepten ausprobieren", "Try with Sample Recipes"),
    ("Neu einlesen", "Reload"),
    ("Neue und geänderte Rezepte speichern als", "Save new and changed recipes as"),
    ("Neue und geänderte Rezepte werden im gewählten Format gespeichert. Sollen auch alle vorhandenen Rezepte umgewandelt werden?", "New and changed recipes are saved in the chosen format. Convert all existing recipes too?"),
    ("Nicht mehr anheften", "Unpin"),
    ("Nichts gefunden für „%@“", "Nothing found for “%@”"),
    ("Noch keine Rezepte", "No recipes yet"),
    ("Papierkorb leeren?", "Empty the Trash?"),
    ("Paprika (.paprikarecipes), schema.org JSON, Nextcloud-Kochbuch (ZIP), Markdown, Cooklang und weitere.", "Paprika (.paprikarecipes), schema.org JSON, Nextcloud Cookbook (ZIP), Markdown, Cooklang and more."),
    ("Planen", "Plan"),
    ("Rezept aus der Zwischenablage", "Recipe from the Clipboard"),
    ("Rezepte durchsuchen", "Search Recipes"),
    ("Rezepte in einem Ordner von Nextcloud, Syncthing oder Dropbox teilen sich alle Geräte.", "Recipes in a Nextcloud, Syncthing or Dropbox folder are shared by all your devices."),
    ("Tastaturkurzbefehle", "Keyboard Shortcuts"),
    ("Timer „%@“ gestartet", "Timer “%@” started"),
    ("Titel, Zutaten und Schritte werden erkannt", "Title, ingredients and steps are recognised"),
    ("Trage ein, was du zu Hause hast.", "Note down what you have at home."),
    ("Vorhandene Rezepte umwandeln?", "Convert Existing Recipes?"),
    ("Vorherige Woche", "Previous Week"),
    ("Vorrat hinzufügen, z. B. „500 g Mehl“", "Add a supply, e.g. “500 g flour”"),
    ("Willkommen bei Rezeptbuch", "Welcome to Recipe-Journal"),
    ("Wähle einen Ordner für deine Rezepte – am besten einen, den Nextcloud, Syncthing oder Dropbox mit deinen anderen Geräten teilt.", "Choose a folder for your recipes – ideally one that Nextcloud, Syncthing or Dropbox shares with your other devices."),
    ("Wählen …", "Choose …"),
    ("Zutaten aller Rezepte dieser Woche auf die Einkaufsliste", "Put the ingredients of this week’s recipes on the shopping list"),
    ("haltbar bis %@", "use by %@"),
    ("„%@“ endgültig löschen?", "Delete “%@” Permanently?"),
    ("„%@“ löschen?", "Delete “%@”?"),
];

fn parse_catalog() -> Catalog {
    let mut en = HashMap::new();
    let mut de = HashMap::new();
    if let Ok(v) = serde_json::from_str::<Value>(XCSTRINGS) {
        if let Some(strings) = v.get("strings").and_then(Value::as_object) {
            for (key, entry) in strings {
                for (lang, map) in [("en", &mut en), ("de", &mut de)] {
                    let Some(loc) = entry.pointer(&format!("/localizations/{lang}")) else { continue };
                    let unit = |v: &Value| v.pointer("/stringUnit/value").and_then(Value::as_str).map(str::to_string);
                    if let Some(s) = unit(loc) {
                        map.insert(key.clone(), Entry { one: None, other: s });
                    } else if let Some(p) = loc.pointer("/variations/plural") {
                        if let Some(other) = p.get("other").and_then(unit) {
                            map.insert(key.clone(), Entry { one: p.get("one").and_then(unit), other });
                        }
                    }
                }
            }
        }
    }
    for (d, e) in EXTRA {
        en.entry(d.to_string()).or_insert(Entry { one: None, other: e.to_string() });
    }
    Catalog { en, de }
}

fn catalog() -> &'static Catalog {
    static CAT: OnceLock<Catalog> = OnceLock::new();
    CAT.get_or_init(parse_catalog)
}

/// Is there a translation for this German text?
#[cfg(test)]
pub fn known(key: &str) -> bool {
    catalog().en.contains_key(key)
}

fn lookup(key: &str, count: Option<i64>) -> String {
    let c = catalog();
    let map = if lang() == Lang::En { &c.en } else { &c.de };
    match map.get(key) {
        Some(e) => match (count, &e.one) {
            (Some(1), Some(one)) => one.clone(),
            _ => e.other.clone(),
        },
        None => key.to_string(),
    }
}

/// Translate a German UI text.
pub fn t(key: &str) -> String {
    lookup(key, None)
}

/// Translate a text with `%@` / `%lld` placeholders, filled in order.
/// The first number decides between singular and plural.
pub fn tf(key: &str, args: &[&dyn Display]) -> String {
    let strs: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let count = strs.iter().find_map(|s| s.parse::<i64>().ok());
    let template = lookup(key, count);
    fill(&template, &strs)
}

fn fill(template: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut rest = template;
    let mut next = 0;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        // optional position "1$"
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        let (pos, after) = match after[digits.len()..].strip_prefix('$') {
            Some(a) if !digits.is_empty() => (digits.parse::<usize>().ok().map(|n| n - 1), a),
            _ => (None, after),
        };
        let spec = ["lld", "ld", "d", "@", "f"].into_iter().find(|s| after.starts_with(s));
        match spec {
            Some(s) => {
                let idx = pos.unwrap_or_else(|| {
                    next += 1;
                    next - 1
                });
                out.push_str(args.get(idx).map(String::as_str).unwrap_or(""));
                rest = &after[s.len()..];
            }
            None if after.starts_with('%') => {
                out.push('%');
                rest = &after[1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Aisle names come from the core in German.
pub fn aisle(name: &str) -> String {
    if name.is_empty() {
        t("Sonstiges")
    } else {
        t(name)
    }
}

/// Service names from the core ("Ordner", "Netzlaufwerk" …).
pub fn service(name: &str) -> String {
    t(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_and_plurals() {
        set_lang(Lang::En);
        assert_eq!(t("Alle Rezepte"), "All Recipes");
        assert_eq!(tf("%lld Artikel auf die Einkaufsliste gesetzt", &[&1]), "1 item added to the shopping list");
        assert_eq!(tf("%lld Artikel auf die Einkaufsliste gesetzt", &[&3]), "3 items added to the shopping list");
        assert_eq!(fill("%1$@ and %2$@", &["a".into(), "b".into()]), "a and b");
        set_lang(Lang::De);
        assert_eq!(t("Alle Rezepte"), "Alle Rezepte");
        assert_eq!(tf("„%@“ gespeichert", &[&"Brot"]), "„Brot“ gespeichert");
    }

    /// Every text the desktop app shows has an English translation.
    #[test]
    fn every_text_is_translated() {
        // this file is also compiled into the GTK app (linux/), which checks its own texts
        if env!("CARGO_PKG_NAME") != "rezeptbuch" {
            return;
        }
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/classic");
        let mut missing = Vec::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let src = std::fs::read_to_string(e.path()).unwrap();
            for pat in ["t(\"", "tf(\""] {
                let mut rest = src.as_str();
                while let Some(i) = rest.find(pat) {
                    let ok_prefix = i == 0 || !rest[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                    let after = &rest[i + pat.len()..];
                    let end = after.find('"').unwrap_or(0);
                    let key = after[..end].replace("\\\"", "\"").replace("\\n", "\n");
                    if ok_prefix && !key.is_empty() && !known(&key) {
                        missing.push(format!("{}: {key}", e.file_name().to_string_lossy()));
                    }
                    rest = &after[end..];
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "texts without English translation:\n{}", missing.join("\n"));
    }
}
