# Rezeptbuch

Rezeptmanager mit nativer macOS-Oberfläche (SwiftUI, Liquid Glass) auf einem
plattformunabhängigen Rust-Kern.

- Rezepte in offenen Formaten (schema.org JSON im Nextcloud-Kochbuch-Layout, Markdown, Cooklang)
- Import von Paprika-Dateien (`.paprikarecipes`, `.paprikarecipe`), JSON, HTML, SQLite-Datenbanken – auch ganze Ordner
- Speicherort frei wählbar: iCloud Drive, Nextcloud, Syncthing, Dropbox, OneDrive, Netzlaufwerk, Git
- Einkaufslisten, Vorratskammer, Speiseplaner, Menüs, Kochmodus mit Timern, Browser mit Rezeptübernahme

## Bauen

```sh
cargo build            # baut Kern + macOS-App (target/Rezeptbuch.app)
cargo run              # startet die App
cargo test -p rezeptbuch-core
```

Voraussetzungen macOS: Rust, Xcode 26 oder neuer (macOS 26+). Windows/Linux: siehe [PORTING.md](PORTING.md).

## Lizenz

MIT – siehe [LICENSE](LICENSE).
