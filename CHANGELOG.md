# Changelog

## 0.4.0-alpha.1 – 28.11.2026 (frühe Alpha)

Erste Testversion für **macOS, iPadOS und iOS** (jeweils Version 26 oder neuer).

### Neu
- Native SwiftUI-App mit Liquid Glass für Mac, iPad und iPhone auf einem gemeinsamen Rust-Kern
- Rezepte in offenen Formaten (schema.org JSON im Nextcloud-Kochbuch-Layout, Markdown); Import von
  Paprika-Dateien, Cooklang, JSON, Webseiten und SQLite-Datenbanken – auch ganze Ordner
- Synchronisation über iCloud Drive (oder Nextcloud, Dropbox …): auf allen Geräten denselben Ordner wählen
- Einkaufslisten, Vorratskammer, Speiseplaner, Menüs, Kochmodus mit Timern, Browser mit Rezeptübernahme
- iPhone/iPad: Timer als Live Activity, Rezepte und Einkaufslisten mit der Kamera scannen
- Deutsch und Englisch (englisch „Recipe-Journal“, deutsch „Rezeptbuch“)

### Dateien
| Datei | Für |
|---|---|
| `Recipe-Journal-0.4.0-alpha.1-macOS.dmg` | Mac mit Apple-Chip, macOS 26+ |
| `Recipe-Journal-0.4.0-alpha.1-iOS.ipa` | iPhone/iPad, iOS/iPadOS 26+ |
| `SHA256SUMS-0.4.0-alpha.1.txt` | Prüfsummen |

### Bekannte Einschränkungen dieser Alpha
- **Mac:** nicht notarisiert (nur Ad-hoc-signiert). Beim ersten Start im Finder mit Rechtsklick › „Öffnen“
  starten bzw. unter Systemeinstellungen › Datenschutz & Sicherheit erlauben.
- **iPhone/iPad:** Die IPA ist **unsigniert**. Installation nur über eigenes Signieren (z. B. Xcode mit
  eigenem Entwickler-Team oder ein Sideloading-Werkzeug). Ein TestFlight-Build folgt, sobald ein
  Apple-Entwicklerkonto eingerichtet ist.
- Live Activities, Dokumentkamera und iCloud-Synchronisation zwischen zwei Geräten sind nur im
  Simulator bzw. einzeln getestet, noch nicht auf echten Geräten.
- Windows und Linux: noch kein Paket (siehe `BACKLOG.md`).
- Daten bitte vorher sichern – das Format ist offen, aber es ist eine frühe Testversion.

## 0.3.0
- Native macOS-App, offene Rezeptformate, Paprika-Import (erster Stand mit Git-Historie)
