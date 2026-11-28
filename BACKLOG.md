# Backlog – Recipe-Journal (Rezeptbuch)

Stand: 28.11.2026 · aktuelle Version: 0.4.0-alpha.1 (macOS, iPadOS, iOS)

## Offen

### P1 · Windows-Build
- **Anforderung:** Recipe-Journal läuft unter Windows mit einer Windows-typischen Oberfläche (Ziel: WinUI 3)
  auf dem bestehenden Rust-Kern (`core/`, C-Schnittstelle `rb_call`).
- **Heute:** Unter Windows startet nur das egui-Übergangsfenster (`src/classic/`), das deutlich weniger kann
  als die SwiftUI-App.
- **Fertig, wenn:** Installierbares Paket (MSIX oder Installer) im Release; Rezepte, Import/Export, Einkaufsliste,
  Speiseplan, Timer, synchronisierte Ordner (OneDrive, iCloud für Windows, Nextcloud) funktionieren;
  Deutsch/Englisch; Tastatur, Screenreader, Hoch-DPI, helles/dunkles Design geprüft.
- **Entscheidung offen:** egui ausbauen vs. WinUI 3 (`windows-reactor` in Rust oder C#) – siehe Analyse unten.

### P1 · Linux-Build
- **Anforderung:** Recipe-Journal läuft unter Linux (GNOME und KDE) auf demselben Rust-Kern.
- **Heute:** egui-Übergangsfenster; kein Paket.
- **Fertig, wenn:** Paket (Flatpak oder AppImage) im Release; gleiche Funktionen wie unter Windows;
  Dateizuordnung für `.paprikarecipes`, `.cook`, `.json`; Timer-Mitteilungen über den Desktop.
- **Entscheidung offen:** egui ausbauen vs. GTK 4/libadwaita vs. Kirigami – Lizenzfrage beachten (siehe unten).

### P2 · Weitere Punkte
- Speiseplaner mit Tag/Woche/Monat wie im Original.
- Mac-Rezeptansicht: Zutatenspalte links wie im Original.
- iOS-Release über TestFlight (Apple-Entwicklerkonto, Signierung, Notarisierung der Mac-DMG).
- Webimport ohne eingebauten Browser („URL einfügen und importieren“) für Windows/Linux.

---

## Analyse und Empfehlung zu Windows und Linux

**Meine Empfehlung: Baue deine vorhandene egui-Oberfläche für Windows und Linux aus.** Craft Anything nutzt selbst [egui und eframe](https://github.com/storytold/craft-anything), und du pflegst so für beide Systeme nur eine Oberfläche in Rust. macOS, iPadOS und iOS bleiben bei SwiftUI.

| Weg | Nähe zu Craft | Wirkt nativ | Hauptnachteil |
|---|---|---|---|
| **egui** | hoch | wenig | eigener Look auf jedem System |
| **WinUI 3 mit `windows-reactor`** | teilweise, Rust | ja, unter Windows | noch jung |
| **WinUI 3 mit C#** | gering | ja, unter Windows | zweite Sprache, Anbindung an den Kern |
| **GTK 4 + libadwaita** | gering wegen Lizenz | ja, vor allem unter GNOME | unter KDE ein Fremdkörper |
| **Kirigami + `cxx-qt`** | gering | ja, unter KDE | QML, C++/Qt-Werkzeuge, Lizenz |

### Craft-Standard
Ihre [Regeln](https://github.com/storytold/craft-contrib/tree/main/standards) verlangen für native Apps reines Rust, ohne Webview-Hülle. Außerdem verbieten die Clean-Room-Regeln, **GPL-, LGPL- oder AGPL-Code zu linken**. GTK, libadwaita, Kirigami und Qt (in der freien Variante) bringen LGPL-Code mit, auch wenn die Rust-Anbindung freier lizenziert sein kann. Die LGPL verbietet dir die Veröffentlichung nicht, es geht um die strengere Regel von ArtCraft. Deren README nennt allerdings `libgtk-3-dev` als Linux-Bauvoraussetzung. Wofür, habe ich nicht geprüft.

### Native Alternativen
- **Windows:** Für einen nativen Look in Rust würde ich [`windows-reactor`](https://docs.rs/windows-reactor/latest/windows_reactor/) mit einem kleinen Prototyp testen. Es ist deklarativ und baut auf WinUI 3 auf. Die gefundene Dokumentation bezeichnete es als Vorschau, APIs können sich also ändern. C# ist vermutlich der erprobtere Weg und steht bisher in deiner `PORTING.md`.
- **KDE:** KDE dokumentiert für Rust den Weg [Kirigami mit `cxx-qt`](https://develop.kde.org/docs/getting-started/rust/). Die Logik bleibt in Rust, die Oberfläche schreibst du in QML.
- **GNOME:** Hier passen `gtk4-rs` und libadwaita, optional mit Relm4. Das ist bisher dein Plan für Linux.

Native Oberflächen für Windows, GNOME **und** KDE wären zusammen mit SwiftUI vier Oberflächen. Für ein Hobby- oder Ein-Personen-Projekt rate ich davon ab.

### Was bei egui zu prüfen ist
Aus dem „Übergangsfenster“ müsste eine vollwertige App werden. Wie weit es hinter der SwiftUI-Version liegt, habe ich nicht verglichen. Teste auf beiden Systemen früh:
- **Bedienung:** Tastatur, Screenreader (egui unterstützt dafür AccessKit), Skalierung und helles wie dunkles Design.
- **Text:** lange Rezepte bearbeiten, markieren und kopieren, Eingabemethoden und Sonderzeichen.
- **Systemfunktionen:** Dateidialoge, Drag-and-drop, Timer-Mitteilungen, Zuordnung der Rezeptdateien und synchronisierte Ordner.
- **Webimport:** egui bringt keinen Browser mit. Für Craft-Nähe wäre „URL einfügen und Rezept importieren“ naheliegend; Seiten mit Anmeldung oder viel JavaScript funktionieren damit eventuell nicht.

Dein Projekt nutzt eframe und egui **0.37**, Craft Anything **0.36**. Deswegen würde ich nicht zurückstufen. Für den Look kannst du dich an der Idee ihres [Designsystems](https://github.com/storytold/craft-anything/blob/main/docs/design-system.md) orientieren: zentrale Größen, Farben und Bedienelemente. Gestalte dabei deinen eigenen Stil.

Quellen: [Craft Anything](https://github.com/storytold/craft-anything), [ArtCraft-Standards](https://github.com/storytold/craft-contrib/tree/main/standards), [windows-rs, Stand November 2026](https://github.com/microsoft/windows-rs/issues/5445), [windows-reactor](https://docs.rs/windows-reactor/latest/windows_reactor/), [KDE: Rust mit Kirigami](https://develop.kde.org/docs/getting-started/rust/), [Relm4](https://docs.rs/relm4)
