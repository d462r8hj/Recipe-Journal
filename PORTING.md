# Rezeptbuch – Aufbau und Portierung

```
core/      Rust-Kern (alle Logik, plattformunabhängig, getestet: cargo test -p rezeptbuch-core)
  include/rezeptbuch.h   C-Schnittstelle: rb_call(json) -> json, rb_free
apple/     Native Apple-Apps, gemeinsamer SwiftUI-Code (Liquid Glass) für macOS, iPadOS und iOS
  Sources/Rezeptbuch/   geteilte Oberfläche (+ Localizable.xcstrings, de/en)
  Package.swift         macOS-App – wird von `cargo build` mitgebaut
  iOS/                  Xcode-Projekt (project.yml), Live-Activity-Widget, build-core.sh
src/       Starter `rezeptbuch` (macOS: startet die SwiftUI-App; sonst: Übergangsfenster)
src/classic/  Übergangsfenster (egui) für Windows/Linux, bis die nativen Oberflächen fertig sind
```

## Dateiformate
`.paprikarecipes` ist kein offener Standard: ein ZIP mit gzip-komprimiertem JSON je Rezept, von der
Paprika-App definiert und nicht öffentlich dokumentiert. Deshalb speichert Rezeptbuch offen:

| Zweck | Format |
|---|---|
| Speichern (Standard) | schema.org-Recipe-JSON, ein Ordner je Rezept: `Name/recipe.json` + `full.jpg` (Nextcloud-Kochbuch-Layout; Mealie, Tandoor, KitchenOwl lesen es) |
| Speichern (Alternative) | Markdown mit YAML-Front-Matter `Name.md` + `Name.jpg`, oder Paprika `.paprikarecipe` |
| Teilen/Export | schema.org JSON, Nextcloud-Kochbuch-ZIP, Markdown, Cooklang `.cook`, Paprika `.paprikarecipes` |
| Import | alle obigen + Paprika-Archive/-Dateien, HTML mit schema.org, SQLite-Datenbanken |

Persönliche Angaben ohne schema.org-Feld (Bewertung, Favorit, Notizen …) stehen unter `"x-rezeptbuch"`;
andere Apps ignorieren sie. Das Format wählt man je Kochbuch (Einstellungen › Speicherort);
„Jetzt alle umwandeln“ schreibt vorhandene Rezepte um. Gelesen werden immer alle Formate.

## Was der Kern kann (für jede Oberfläche gleich)
Kochbücher = Ordner (iCloud Drive, Nextcloud, Syncthing, Dropbox, OneDrive, Netzlaufwerk, Git), Rezepte
in offenen Formaten (siehe oben), Erkennen von Änderungen anderer Geräte (`poll`), Papierkorb,
Massenimport (Dateien, Ordner, `.paprikarecipes`, JSON, HTML mit schema.org, SQLite-Datenbanken),
Export, Einkaufslisten mit Gängen, Vorratskammer, Speiseplan, Menüs, angeheftete Rezepte,
Mengen skalieren, Timer aus dem Zubereitungstext erkennen, Webrezepte übernehmen (`parse_web`).
Alle Befehle stehen in `core/include/rezeptbuch.h`.

## iPhone und iPad
- **Layout:** iPad und Mac dreispaltig (NavigationSplitView); iPhone wie das Original mit ausklappbarem
  Hauptmenü (☰), Titel-Knopf für Filter, Suchfeld unten; Listen klappen per `preferredCompactColumn` zusammen.
- **iCloud:** Kein eigener Container nötig – auf iPhone/iPad wählt man im System-Ordnerauswahl denselben
  iCloud-Drive-Ordner wie am Mac. Der Zugriff wird als Lesezeichen (Security-Scoped Bookmark) gemerkt;
  noch nicht geladene iCloud-Dateien werden mit `startDownloadingUbiquitousItem` nachgeholt. Funktioniert
  genauso mit Nextcloud, Dropbox u. a. über die Dateien-App.
- **Timer:** ActivityKit-Live-Activity (Sperrbildschirm, Dynamic Island, StandBy) plus zeitkritische Mitteilung.
- **Scannen:** VisionKit-Dokumentkamera bzw. Fotos → Vision-Texterkennung (de/en) → `parse_text` im Kern.
- **Sprachen:** String Catalog (Quelle Deutsch, Englisch übersetzt); App-Name englisch „Recipe-Journal“,
  deutsch „Rezeptbuch“ (InfoPlist.xcstrings). Für weitere Sprachen den Katalog in Xcode erweitern.

## Windows: WinUI 3 (C#, Windows App SDK)
1. `cargo build -p rezeptbuch-core --release` → `rezeptbuch_core.dll` (crate-type `cdylib` ist gesetzt).
2. Neues WinUI-3-Projekt „Rezeptbuch.Windows“, DLL als Content kopieren.
3. Bindung:
   ```csharp
   [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)] static extern IntPtr rb_call(byte[] utf8Json);
   [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)] static extern void rb_free(IntPtr s);
   // JSON mit System.Text.Json; Antwort: Marshal.PtrToStringUTF8(ptr), danach rb_free(ptr)
   ```
4. Oberfläche wie macOS: `NavigationView` (links Hauptmenü) + `ListView` (Filter) + Inhalt;
   Mica/Acrylic als Material, `CommandBar` für die Werkzeugleiste. Standardordner: OneDrive.
5. Die Modelle in `apple/Sources/Rezeptbuch/Core.swift` zeigen die JSON-Felder.

## Linux: GTK 4 + libadwaita (Rust)
1. Neues Crate `linux/` mit `gtk4`, `libadwaita`, `rezeptbuch-core` (direkt als Rust-Abhängigkeit,
   `rezeptbuch_core::call(json)`).
2. `adw::NavigationSplitView` / `adw::OverlaySplitView` für die drei Spalten, `adw::HeaderBar`.
3. Im Starter `src/main.rs` unter `cfg(target_os = "linux")` statt des Übergangsfensters starten.

Bis dahin öffnet `cargo run` unter Windows/Linux das Übergangsfenster mit demselben Dateiformat.
