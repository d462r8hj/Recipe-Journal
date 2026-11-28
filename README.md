# Recipe-Journal (Rezeptbuch)

Rezeptmanager für Mac, iPad und iPhone – native SwiftUI-Oberfläche mit Liquid Glass auf
einem plattformunabhängigen Rust-Kern. Deutsch und Englisch (deutscher Name: „Rezeptbuch“).

- Rezepte in offenen Formaten (schema.org JSON im Nextcloud-Kochbuch-Layout, Markdown, Cooklang)
- Import von Paprika-Dateien (`.paprikarecipes`, `.paprikarecipe`), JSON, HTML, SQLite-Datenbanken – auch ganze Ordner
- Speicherort frei wählbar: iCloud Drive, Nextcloud, Syncthing, Dropbox, OneDrive, Netzlaufwerk, Git
- Einkaufslisten, Vorratskammer, Speiseplaner, Menüs, Kochmodus mit Timern, Browser mit Rezeptübernahme
- iPhone/iPad: Timer als Live Activity (Sperrbildschirm, Dynamic Island) mit Mitteilung beim Ablauf,
  Rezepte und Einkaufslisten mit der Kamera scannen (Texterkennung auf dem Gerät), Text aus der Zwischenablage
- Synchronisation über iCloud Drive: auf allen Geräten denselben Ordner wählen

## Bauen

```sh
cargo build            # baut Kern + macOS-App (target/Recipe-Journal.app)
cargo run              # startet die App
cargo test -p rezeptbuch-core
```

iPhone/iPad:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
apple/iOS/build-core.sh                                   # Kern als XCFramework
xcodegen generate --spec apple/iOS/project.yml            # optional, Projekt liegt bei
open apple/iOS/RecipeJournal.xcodeproj                    # Team eintragen, auf Gerät starten
```

Voraussetzungen: Rust, Xcode 26 oder neuer (macOS/iOS 26+). Windows/Linux: siehe [PORTING.md](PORTING.md).

## Lizenz

MIT – siehe [LICENSE](LICENSE).
