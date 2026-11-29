import SwiftUI

// MARK: - Teilen & Import

struct ShareOptionsView: View {
    @Environment(AppModel.self) private var model
    var body: some View {
        List(selection: Binding<String?>(get: { model.sharePage }, set: { if let p = $0 { model.sharePage = p } })) {
            Section {
                Label("Exportieren", systemImage: "square.and.arrow.up").tag("export")
                Label("Massenimport", systemImage: "square.and.arrow.down.on.square").tag("import")
                Label("Mit anderen teilen", systemImage: "person.2").tag("share")
            }
        }
    }
}

struct ShareDetailView: View {
    @Environment(AppModel.self) private var model
    @State private var scope = "Alle"
    @State private var format = "json"
    @State private var dropping = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                switch model.sharePage {
                case "import": importPage
                case "share": sharePage
                default: exportPage
                }
            }
            .padding(28)
            .frame(maxWidth: 760, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .navigationTitle("Teilen & Import")
    }

    private var scopeUids: [String] {
        switch scope {
        case "Alle": return model.recipes.map(\.uid)
        case "Favoriten": return model.recipes.filter(\.onFavorites).map(\.uid)
        default: return model.recipes.filter { $0.categories.contains(scope) }.map(\.uid)
        }
    }

    private var exportPage: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Exportieren").font(.largeTitle.weight(.bold))
            Text("Teile deine Rezepte in offenen Formaten, die viele freie Rezept-Apps lesen – oder für Paprika-kompatible Apps.")
                .foregroundStyle(.secondary)
            Picker("Format", selection: $format) {
                ForEach(exportFormats) { Text($0.title).tag($0.id) }
            }
            .radioPickerStyle()
            Text(exportFormats.first { $0.id == format }?.detail ?? "").font(.callout).foregroundStyle(.secondary)
            Picker("Rezepte", selection: $scope) {
                Text("Alle Rezepte").tag("Alle")
                Text("Favoriten").tag("Favoriten")
                ForEach(model.categories) { Text($0.name).tag($0.name) }
            }
            .frame(maxWidth: 360)
            Text("\(scopeUids.count) Rezepte ausgewählt").foregroundStyle(.secondary)
            HStack {
                Button("Exportieren …") { model.export(scopeUids, suggested: scope == "Alle" ? model.cookbookName : scope, format: format) }
                    .buttonStyle(.glassProminent)
                    .disabled(scopeUids.isEmpty)
                if !scopeUids.isEmpty, let url = model.shareFile(scopeUids, name: scope == "Alle" ? model.cookbookName : scope, format: format) {
                    ShareLink("Teilen …", item: url).buttonStyle(.glass)
                }
            }
        }
    }

    private var importPage: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Massenimport").font(.largeTitle.weight(.bold))
            Text("Wähle beliebig viele Dateien oder ganze Ordner – Unterordner werden mit durchsucht. Gleiche Rezepte werden aktualisiert statt doppelt angelegt.")
                .foregroundStyle(.secondary)
            VStack(spacing: 12) {
                Image(systemName: "tray.and.arrow.down").font(.system(size: 42)).foregroundStyle(Color.paprika)
                Text("Dateien, Ordner oder Datenbanken hierher ziehen").font(.title3)
                Button("Auswählen …") { model.chooseImport() }.buttonStyle(.glassProminent)
            }
            .frame(maxWidth: .infinity, minHeight: 200)
            .glassEffect(dropping ? .regular.tint(Color.paprika.opacity(0.3)) : .regular, in: .rect(cornerRadius: 22))
            .dropDestination(for: URL.self) { urls, _ in
                model.importItems(urls)
                return true
            } isTargeted: { dropping = $0 }
            Text("Unterstützte Formate").font(.headline)
            Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 6) {
                formatRow(".json", "schema.org-Rezepte – auch Exporte aus Nextcloud Kochbuch, Mealie, Tandoor")
                formatRow("Ordner / .zip", "Nextcloud-Kochbuch-Ordner (recipe.json + full.jpg) und ZIP-Sammlungen")
                formatRow(".md", "Markdown-Rezepte mit Front Matter (z. B. aus Obsidian)")
                formatRow(".cook", "Cooklang-Rezepte")
                formatRow(".html", "Gespeicherte Webseiten mit Rezeptdaten")
                formatRow(".paprikarecipes", "Paprika-Archiv mit vielen Rezepten")
                formatRow(".paprikarecipe", "Einzelnes Paprika-Rezept")
                formatRow(".sqlite / .db", "Rezept-Datenbanken: Tabellen mit Name und Zutaten oder Zubereitung werden erkannt, inklusive Fotos")
            }
        }
    }

    private func formatRow(_ ext: String, _ text: String) -> some View {
        GridRow {
            Text(ext).font(.body.monospaced()).foregroundStyle(Color.paprika)
            Text(text).foregroundStyle(.secondary)
        }
    }

    private var sharePage: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Mit anderen teilen").font(.largeTitle.weight(.bold))
            Text("Dein Kochbuch ist ein normaler Ordner mit offenen Dateien. Teile ihn in iCloud Drive (Finder › Rechtsklick › Teilen), über Nextcloud, Syncthing, Dropbox/OneDrive oder ein Git-Repository – alle sehen dieselben Rezepte, Einkaufslisten und den Speiseplan und dürfen mitbearbeiten. Liegt der Ordner in Nextcloud, kann die Nextcloud-Kochbuch-App dieselben Rezepte direkt anzeigen.")
                .foregroundStyle(.secondary)
            HStack {
                Button(Platform.isMac ? "Ordner im Finder zeigen" : "In der Dateien-App zeigen") {
                    if let d = model.status.dir { Platform.reveal(d) }
                }
                .buttonStyle(.glassProminent)
                .disabled(model.status.dir == nil)
            }
            Text("Einzelne Rezepte teilst du über das Teilen-Symbol in der Rezeptansicht.").foregroundStyle(.secondary)
        }
    }
}

// MARK: - Einstellungen

struct SettingsPagesView: View {
    @Environment(AppModel.self) private var model
    var body: some View {
        List(selection: Binding<String?>(get: { model.settingsPage }, set: { if let p = $0 { model.settingsPage = p } })) {
            Section {
                Label("Speicherort", systemImage: "icloud").tag("storage")
                Label("Kochbücher", systemImage: "books.vertical").tag("cookbooks")
                Label("Kategorien", systemImage: "folder").tag("categories")
                Label("Über", systemImage: "info.circle").tag("about")
            }
        }
    }
}

struct SettingsDetailView: View {
    @Environment(AppModel.self) private var model
    @State private var copy = true

    var body: some View {
        Form {
            switch model.settingsPage {
            case "cookbooks": cookbooks
            case "categories": categories
            case "about": about
            default: storage
            }
        }
        .formStyle(.grouped)
        .navigationTitle("Einstellungen")
    }

    @ViewBuilder private var storage: some View {
        Section("Aktuelles Kochbuch") {
            LabeledContent("Dienst", value: model.status.open ? localizedService(model.status.service) : "–")
            LabeledContent("Ordner", value: model.status.demo == true ? "Beispielrezepte (nicht gespeichert)" : (model.status.dir ?? "–"))
            LabeledContent("Rezepte", value: "\(model.status.count ?? 0)")
            LabeledContent("Zuletzt synchronisiert", value: model.status.lastSync.map { "\($0) Uhr" } ?? "–")
            if let e = model.status.errors, !e.isEmpty {
                ForEach(e.prefix(5), id: \.self) { Text($0).foregroundStyle(.red).font(.caption) }
            }
            HStack {
                Button("Jetzt synchronisieren") {
                    _ = try? Core.call(["cmd": "rescan"])
                    model.reloadAll()
                    model.say("Synchronisiert")
                }
                Button(Platform.isMac ? "Im Finder zeigen" : "In der Dateien-App zeigen") {
                    if let d = model.status.dir { Platform.reveal(d) }
                }
                .disabled(model.status.dir == nil)
            }
        }
        Section("Speicherformat") {
            Picker("Rezepte speichern als", selection: Binding(get: { model.settings.storageFormat }, set: { id in
                model.settings.storageFormat = id
                model.setStorageFormat(id, convert: false)
            })) {
                ForEach(storageFormats) { Text($0.title).tag($0.id) }
            }
            .radioPickerStyle()
            Text(storageFormats.first { $0.id == model.settings.storageFormat }?.detail ?? "")
                .font(.caption).foregroundStyle(.secondary)
            if let n = model.status.foreignCount, n > 0 {
                HStack {
                    Text("\(n) Rezepte liegen noch in einem anderen Format (z. B. Paprika).")
                    Spacer()
                    Button("Jetzt alle umwandeln") { model.setStorageFormat(model.settings.storageFormat, convert: true) }
                }
            } else {
                Text("Neue und bearbeitete Rezepte werden in diesem Format gespeichert; andere Formate im Ordner werden weiterhin gelesen.")
                    .font(.caption).foregroundStyle(.secondary)
            }
        }
        Section("Speicherort wechseln") {
            Toggle("Vorhandene Rezepte mitnehmen", isOn: $copy)
            HStack {
                Button(Platform.isMac ? "iCloud Drive › Rezepte" : "iCloud Drive-Ordner wählen …") {
                    if Platform.isMac, let d = model.status.defaultIcloud { model.openCookbook(d, copy: copy) } else { model.pickCookbookFolder(copy: copy) }
                }
                    .disabled(!model.iCloudAvailableHere)
                Button("Anderen Ordner wählen …") { model.pickCookbookFolder(copy: copy) }
            }
            Text("Funktioniert mit jedem Ordner: iCloud Drive, Nextcloud, Syncthing, Dropbox, OneDrive, Netzlaufwerk oder Git. Einkaufslisten, Vorräte, Speiseplan und Menüs liegen als JSON im Unterordner „Rezeptbuch-Daten“. Änderungen von anderen Geräten werden automatisch geladen.")
                .font(.caption).foregroundStyle(.secondary)
        }
    }

    @ViewBuilder private var cookbooks: some View {
        Section("Kochbücher") {
            ForEach(model.status.cookbooks) { cb in
                HStack {
                    Image(systemName: cb.service == "iCloud Drive" ? "icloud" : "folder")
                    VStack(alignment: .leading) {
                        Text(cb.name)
                        Text(cb.path).font(.caption).foregroundStyle(.secondary).lineLimit(1).truncationMode(.middle)
                    }
                    Spacer()
                    if cb.path == model.status.dir { Text("Geöffnet").foregroundStyle(.secondary) } else {
                        Button("Öffnen") { model.openCookbook(cb.path) }
                    }
                    Button { model.forgetCookbook(cb.path) } label: { Image(systemName: "minus.circle") }
                        .buttonStyle(.borderless)
                        .help("Aus der Liste entfernen (Dateien bleiben erhalten)")
                }
            }
            Button("Kochbuch hinzufügen …") { model.pickCookbookFolder() }
        }
    }

    @ViewBuilder private var categories: some View {
        Section("Kategorien") {
            ForEach(model.categories) { c in
                LabeledContent { Text("\(c.count) Rezepte") } label: { Text(verbatim: c.name) }
            }
        }
    }

    @ViewBuilder private var about: some View {
        Section("Rezeptbuch") {
            LabeledContent("Version", value: "0.2")
            Text("Native macOS-Oberfläche (SwiftUI, Liquid Glass) auf einem plattformunabhängigen Kern. Derselbe Kern ist für Windows (WinUI 3) und Linux (GTK 4) vorbereitet. Rezepte liegen in offenen Formaten (schema.org JSON, Markdown, Cooklang); Paprika-Dateien werden weiterhin importiert.")
                .foregroundStyle(.secondary)
        }
    }
}

// MARK: - Erster Start

struct OnboardingView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        ScrollView {
            VStack(spacing: 16) {
                AppIconView().frame(width: 88, height: 88)
                Text("Willkommen im Rezeptbuch")
                    .font(.largeTitle.weight(.bold))
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
                Text("Wo sollen deine Rezepte liegen? Jedes Rezept wird offen als schema.org-JSON gespeichert (kompatibel mit Nextcloud Kochbuch, Mealie, Tandoor) und über deinen Speicher mit all deinen Geräten synchronisiert. Paprika-Dateien kannst du jederzeit importieren.")
                    .multilineTextAlignment(.center)
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
                GlassEffectContainer(spacing: 12) {
                    VStack(spacing: 12) {
                        Button { model.useICloud() } label: {
                            Label("iCloud Drive verwenden", systemImage: "icloud").frame(maxWidth: .infinity)
                        }
                        .buttonStyle(.glassProminent)
                        // iPhone/iPad: the system picker shows iCloud Drive itself whenever it is available
                        .disabled(Platform.isMac && !model.iCloudAvailableHere)
                        Button { model.pickCookbookFolder() } label: {
                            Label("Anderen Ordner wählen …", systemImage: "folder").frame(maxWidth: .infinity)
                        }
                        .buttonStyle(.glass)
                    }
                    .controlSize(.extraLarge)
                }
                .frame(maxWidth: 320)
                .padding(.top, 6)
                Text(model.iCloudAvailableHere
                     ? (Platform.isMac ? "Ordner „Rezepte“ in iCloud Drive" : "Wähle in iCloud Drive einen Ordner, z. B. „Rezepte“ – denselben wie auf deinem Mac.")
                     : "iCloud Drive ist auf diesem Gerät nicht eingeschaltet")
                    .font(.caption).foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
                Text("Auch Nextcloud, Syncthing, Dropbox, OneDrive, ein Netzlaufwerk oder ein Git-Ordner funktionieren.")
                    .font(.caption).foregroundStyle(.tertiary)
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
                Button("Erst mit Beispielrezepten ausprobieren") { model.tryWithSamples() }
                    .buttonStyle(.borderless)
                    .padding(.top, 8)
                Text("Nichts wird gespeichert – den Speicherort kannst du später in den Einstellungen wählen.")
                    .font(.caption2).foregroundStyle(.tertiary)
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.horizontal, 24)
            .padding(.vertical, 40)
            .frame(maxWidth: 520)
            .frame(maxWidth: .infinity)
        }
        .scrollBounceBehavior(.basedOnSize)
        #if os(macOS)
        .frame(minWidth: 560, minHeight: 520)
        #endif
    }
}

extension View {
    /// Radio buttons on the Mac, an inline list on iPhone/iPad.
    @ViewBuilder func radioPickerStyle() -> some View {
        #if os(macOS)
        pickerStyle(.radioGroup)
        #else
        pickerStyle(.inline)
        #endif
    }
}
