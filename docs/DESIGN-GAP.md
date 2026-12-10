# Design-Gap: Recipe-Journal

Dieses Dokument gleicht Recipe-Journal mit dem gemeinsamen Designsystem ab (`~/Projects/DesignSystem`, Quelle `tokens/tokens.json`, Übersicht `out/TOKENS.md`). Stand: 09.12.2026. Es beschreibt nur, was sich ändern müsste; am Code ist noch nichts umgebaut.

**Akzent-Set:** `paprika`. Das ist das bisherige Rot, an die Kontrastregeln angepasst: `accent #C43E28` / `#EC684E`, `link` und `accentStrong` `#B23A24`.

## Ist-Stand

| Bereich | Heute | Designsystem |
|---|---|---|
| Oberflächen | SwiftUI (Mac/iPad/iPhone, `apple/`), egui 0.37 für Linux (`src/classic/`), WinUI 3 im Zweig `windows-winui` | SwiftUI, WinUI 3, GTK 4; egui nur Übergang |
| Erscheinung | egui: hell und dunkel (folgt `ctx.theme()`); SwiftUI: Systemfarben | wie heute, zusätzlich „Kontrast erhöhen“ |
| Akzent | egui `#C43E28`/`#EC684E`; Asset-Katalog `AccentColor` nur eine Variante (`#DB4033`); Swift `Color.paprika` | Set `paprika` in vier Varianten; `AccentColor` im Asset-Katalog mit Hell-, Dunkel- und HC-Werten |
| Neutrale Farben | **warme Creme- und Brauntöne** (`bg #FCF9F5`, `sidebar #F3ECE3`, `text #2C2520`, dunkel `#1E1B19`) | Schiefer-Töne `canvas`, `card`, `sidebar` usw. (kühl) |
| Weitere Farben | `gold` (Sterne), `danger`, `toast_bg`, 6 `TILE_COLORS`; in Swift 6 Verlaufspaare für Rezeptkacheln | `warning` für Sterne oder App-Token `rating`; `negative`; Diagrammfarben für Kategorien. **Keine Verläufe.** |
| Schrift | egui: Body 14,5, Button 14, Heading 22, Small 11,5; Swift: 8 Stellen mit `.system(size:)` | `body` 13, `title2` 17, `largeTitle` 26, `caption` 10; Swift über Systemtextstile |
| Radien | egui 7 und 12; Swift 6, 10, 12, 14, 16, 18, 22 | 6/8/12 |
| Symbole | egui: Unicode-Zeichen (`✕`, `…`), keine Symbolschrift; Swift: SF Symbols | egui: egui-phosphor über `design_system_icons.rs`; Swift: `DS.Icon` |
| WinUI-Zweig | nur `XamlControlsResources`, Mica; feste Kachelfarben (`#D9694A`, `#E0A24A`, …), Schriftgrößen 12 und 40, Radius 8 | `DesignSystem.xaml` + `DesignSystem.Accent.Paprika.xaml` |

## Was sich ändern müsste

### SwiftUI (`apple/`), Hauptplattform
1. `DesignSystem.swift` übernehmen und beim Start `DS.Accent.current = .paprika` setzen. `AccentColor` im Asset-Katalog auf die vier Paprika-Werte stellen.
2. `Color.paprika` und die 19 `Color(red:…)`-Stellen durch `DS.Color.*` ersetzen.
3. **Rezeptkacheln ohne Verlauf** (3× `LinearGradient` in `Components.swift`). Stattdessen gibt es eine flache Fläche aus den Diagrammfarben oder, besser, das Rezeptfoto. Das App-Symbol ist davon nicht betroffen.
4. Die 8 festen Schriftgrößen auf `DS.Font.*` umstellen. Die Radien (sieben verschiedene) auf 6/8/12 vereinheitlichen. Den einen Schatten entfernen.
5. Für Zahlen (Mengen, Zeiten, Timer) `.dsValue()` verwenden.

### egui (Linux, Übergang)
1. `src/classic/theme.rs` (`Palette`, `LIGHT`/`DARK`) durch `design_system.rs` ersetzen, mit `apply(ctx, AccentSet::Paprika)`.
2. Schrift von 14,5 auf 13 umstellen. Das wird dichter; danach Rezeptansicht und Kochmodus auf Lesbarkeit prüfen.
3. Die Unicode-Symbole durch egui-phosphor ersetzen (neue Abhängigkeit).
4. Ziel laut BACKLOG ist ohnehin GTK. In egui deshalb nur das Nötigste umbauen.

### WinUI 3 (Zweig `windows-winui`)
1. Nach dem Merge `DesignSystem.xaml` und `DesignSystem.Accent.Paprika.xaml` einbinden.
2. Kachelfarben durch Diagrammfarben (`DsChart1Brush` …) ersetzen und Schriftgrößen durch `Ds…TextBlockStyle`.

### GTK 4 (neu, ersetzt egui)
- `out/gtk/*.css` + `out/gtk/accent-paprika/*.css` einbinden, Klassen `ds-*` nutzen.

## Reihenfolge
1. Erst die Grundsatzfrage zu den warmen Neutraltönen klären (unten).
2. SwiftUI umstellen; es ist die Hauptplattform.
3. `windows-winui` mergen und anpassen.
4. GTK-Oberfläche direkt auf dem Designsystem bauen, danach egui entfernen.

## Offene Fragen
- **Warme Neutraltöne behalten?** Das Designsystem sieht kühle Schiefertöne für alle Apps vor. Recipe-Journal lebt heute stark von Creme und Braun. Es gibt zwei Möglichkeiten:
  - (a) Die Neutraltöne übernehmen, die Eigenart trägt dann nur noch der Paprika-Akzent.
  - (b) Ein zweites, warmes Neutral-Set ins Designsystem aufnehmen.

  Empfehlung: (a), weil es einheitlicher ist und Fotos die Wärme liefern.
- Sterne: `warning` (Bernstein) oder ein eigenes App-Token `rating` (Gold)?
