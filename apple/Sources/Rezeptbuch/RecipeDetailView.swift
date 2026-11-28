import SwiftUI

struct RecipeDetailView: View {
    @Environment(AppModel.self) private var model
    let uid: String
    @State private var recipe: Recipe?
    @State private var factor: Double = 1
    @State private var checked: Set<Int> = []
    @State private var width: CGFloat = 900
    @State private var phoneTab = 0
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var sizeClass
    private var compact: Bool { sizeClass == .compact }
    #else
    private let compact = false
    #endif

    private var summary: Summary? { model.summary(uid) }

    var body: some View {
        Group {
            if let r = recipe, let s = summary {
                ScrollView {
                    VStack(alignment: .leading, spacing: 22) {
                        header(r, s)
                        Divider()
                        if compact {
                            // iPhone: one at a time, like the original
                            Picker("Ansicht", selection: $phoneTab) {
                                Text("Zutaten").tag(0)
                                Text("Zubereitung").tag(1)
                            }
                            .pickerStyle(.segmented)
                            .controlSize(.large)
                            if phoneTab == 0 { ingredients(r) } else { directions(r) }
                        } else if width > 720 {
                            HStack(alignment: .top, spacing: 36) {
                                ingredients(r).frame(width: 300, alignment: .leading)
                                directions(r).frame(maxWidth: .infinity, alignment: .leading)
                            }
                        } else {
                            VStack(alignment: .leading, spacing: 26) {
                                ingredients(r)
                                directions(r)
                            }
                        }
                        notes(r)
                    }
                    .padding(compact ? 16 : 28)
                    .frame(maxWidth: 1000, alignment: .leading)
                    .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
                    .frame(maxWidth: .infinity)
                }
            } else {
                EmptyStateView(title: "Rezept nicht gefunden", message: "Es wurde vielleicht auf einem anderen Gerät gelöscht.")
            }
        }
        .navigationTitle(recipe?.name ?? String(localized: "Rezept"))
        .toolbar {
            if compact { phoneToolbar } else { toolbar }
        }
        #if os(iOS)
        .navigationBarTitleDisplayMode(.inline)
        #endif
        .task(id: summary) { recipe = model.recipe(uid) }
    }

    @ToolbarContentBuilder private var toolbar: some ToolbarContent {
        if let s = summary, !model.trash.contains(where: { $0.uid == uid }) {
            ToolbarItem {
                Menu {
                    ForEach([0.5, 1, 1.5, 2, 3, 4], id: \.self) { f in
                        Button { factor = f } label: {
                            if f == factor { Label(factorLabel(f), systemImage: "checkmark") } else { Text(factorLabel(f)) }
                        }
                    }
                } label: { Label(factorLabel(factor), systemImage: "arrow.up.left.and.arrow.down.right") }
                    .help("Menge anpassen")
            }
            ToolbarItem {
                Button { model.addToGroceries([uid], factor: factor) } label: { Label("Zur Einkaufsliste", systemImage: "cart.badge.plus") }
                    .help("Zutaten auf die Einkaufsliste")
            }
            ToolbarItem {
                Button { model.togglePin(uid) } label: {
                    Label("Anheften", systemImage: model.settings.pinned.contains(uid) ? "pin.fill" : "pin")
                }
                .help(model.settings.pinned.contains(uid) ? "Lösen" : "In der Seitenleiste anheften")
            }
            ToolbarItem {
                Menu {
                    Section("Teilen als") {
                        ForEach(exportFormats.filter { ["json", "markdown", "cooklang"].contains($0.id) }) { f in
                            if let url = model.shareFile([uid], name: s.name, format: f.id) {
                                ShareLink(f.title, item: url)
                            }
                        }
                    }
                    Section("Sichern als") {
                        ForEach(exportFormats) { f in
                            Button("\(f.title) …") { model.export([uid], suggested: s.name, format: f.id) }
                        }
                    }
                } label: { Label("Teilen", systemImage: "square.and.arrow.up") }
                    .help("Teilen oder exportieren – offene Formate oder Paprika")
            }
            ToolbarItem {
                Button { model.edit(uid) } label: { Label("Bearbeiten", systemImage: "pencil") }.help("Bearbeiten")
            }
            ToolbarItem {
                Button(role: .destructive) { model.moveToTrash(uid) } label: { Label("Löschen", systemImage: "trash") }
                    .help("In den Papierkorb")
            }
            ToolbarSpacer(.fixed)
            ToolbarItem {
                CookButton(uid: uid) { Label("Kochen", systemImage: "frying.pan").labelStyle(.titleAndIcon) }
                    .buttonStyle(.glassProminent)
                    .help("Zubereitungsansicht mit Timern")
            }
        }
    }

    /// iPhone: few buttons, the rest in the ⋯ menu.
    @ToolbarContentBuilder private var phoneToolbar: some ToolbarContent {
        if let s = summary, !model.trash.contains(where: { $0.uid == uid }) {
            ToolbarItem {
                Button { model.addToGroceries([uid], factor: factor) } label: { Label("Zur Einkaufsliste", systemImage: "cart.badge.plus") }
            }
            ToolbarItem {
                Button { model.update(uid, ["on_favorites": !s.onFavorites]) } label: {
                    Label("Favorit", systemImage: s.onFavorites ? "heart.fill" : "heart")
                }
            }
            ToolbarItem {
                Menu {
                    Picker("Menge", selection: $factor) {
                        ForEach([0.5, 1, 1.5, 2, 3, 4], id: \.self) { Text(factorLabel($0)).tag($0) }
                    }
                    Button { model.togglePin(uid) } label: {
                        Label(model.settings.pinned.contains(uid) ? "Lösen" : "Anheften", systemImage: "pin")
                    }
                    Menu("Teilen als") {
                        ForEach(exportFormats.filter { ["json", "markdown", "cooklang"].contains($0.id) }) { f in
                            if let url = model.shareFile([uid], name: s.name, format: f.id) { ShareLink(f.title, item: url) }
                        }
                    }
                    Menu("Sichern als") {
                        ForEach(exportFormats) { f in Button("\(f.title) …") { model.export([uid], suggested: s.name, format: f.id) } }
                    }
                    Divider()
                    Button(role: .destructive) { model.moveToTrash(uid) } label: { Label("Löschen", systemImage: "trash") }
                } label: { Label("Mehr", systemImage: "ellipsis") }
            }
            ToolbarItem {
                Button { model.edit(uid) } label: { Label("Bearbeiten", systemImage: "pencil") }
            }
        }
    }

    private func metaIcon(_ key: String) -> String {
        switch key {
        case "Portionen": "person.2.fill"
        case "Vorbereitung": "fork.knife"
        case "Kochzeit": "flame.fill"
        case "Gesamt": "clock"
        default: "chart.bar.fill"
        }
    }

    private func factorLabel(_ f: Double) -> String {
        f == 0.5 ? "½×" : f == 1.5 ? "1½×" : "\(Int(f))×"
    }

    private func header(_ r: Recipe, _ s: Summary) -> some View {
        HStack(alignment: .top, spacing: 22) {
            RecipeThumb(summary: s, corner: 16, letterSize: 64)
                .frame(width: compact ? 110 : (s.hasPhoto ? 260 : 150), height: compact ? 110 : (s.hasPhoto ? 195 : 150))
                .shadow(color: .black.opacity(0.15), radius: 10, y: 4)
            VStack(alignment: .leading, spacing: 9) {
                Text(r.name).font(.system(size: compact ? 22 : 30, weight: .bold)).textSelection(.enabled)
                HStack(spacing: 14) {
                    StarRating(rating: r.rating, size: 17) { model.update(uid, ["rating": $0]) }
                    Button { model.update(uid, ["on_favorites": !r.onFavorites]) } label: {
                        Label("Favorit", systemImage: r.onFavorites ? "heart.fill" : "heart")
                            .foregroundStyle(r.onFavorites ? Color.paprika : .secondary)
                    }
                    .buttonStyle(.borderless)
                }
                if !r.categories.isEmpty {
                    HStack { ForEach(r.categories, id: \.self) { Chip(text: $0) } }
                }
                let meta = [("Portionen", r.servings), ("Vorbereitung", r.prepTime), ("Kochzeit", r.cookTime),
                            ("Gesamt", r.totalTime), ("Schwierigkeit", r.difficulty)].filter { !$0.1.isEmpty }
                if !meta.isEmpty && compact {
                    // iPhone: compact icon line like the original (wraps instead of squeezing)
                    FlowLayout(spacing: 12) {
                        ForEach(meta, id: \.0) { k, v in
                            Label(k == "Portionen" && factor != 1 ? "\(v) × \(factorLabel(factor))" : v, systemImage: metaIcon(k))
                                .font(.caption.weight(.medium))
                                .labelStyle(.titleAndIcon)
                                .fixedSize()
                        }
                    }
                } else if !meta.isEmpty {
                    HStack(spacing: 18) {
                        ForEach(meta, id: \.0) { k, v in
                            VStack(alignment: .leading, spacing: 1) {
                                Text(LocalizedStringKey(k)).font(.caption).foregroundStyle(.secondary)
                                Text(k == "Portionen" && factor != 1 ? "\(v) × \(factorLabel(factor))" : v).font(.callout.weight(.medium))
                            }
                        }
                    }
                    .padding(.horizontal, 14).padding(.vertical, 9)
                    .glassEffect(.regular, in: .rect(cornerRadius: 14))
                }
                if !r.source.isEmpty || !r.sourceUrl.isEmpty {
                    HStack(spacing: 6) {
                        Text("Quelle").foregroundStyle(.secondary)
                        if let url = URL(string: r.sourceUrl), !r.sourceUrl.isEmpty {
                            Link(r.source.isEmpty ? r.sourceUrl : r.source, destination: url)
                        } else {
                            Text(r.source)
                        }
                    }
                    .font(.callout)
                }
            }
        }
    }

    private func ingredients(_ r: Recipe) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text("Zutaten").font(.title2.weight(.semibold))
                if factor != 1 { Chip(text: factorLabel(factor)) }
            }
            let lines = model.scaled(r.ingredients, factor).components(separatedBy: "\n")
            if r.ingredients.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                Text("Keine Zutaten eingetragen").foregroundStyle(.secondary)
            }
            ForEach(Array(lines.enumerated()), id: \.offset) { i, raw in
                let line = raw.trimmingCharacters(in: .whitespaces)
                if line.isEmpty {
                    Spacer().frame(height: 4)
                } else if line.hasSuffix(":") && line.count < 48 {
                    Text(String(line.dropLast())).font(.headline).foregroundStyle(Color.paprika).padding(.top, 4)
                } else {
                    IngredientLine(line: line, done: checked.contains(i)) {
                        if checked.contains(i) { checked.remove(i) } else { checked.insert(i) }
                    }
                }
            }
        }
    }

    private func directions(_ r: Recipe) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Zubereitung").font(.title2.weight(.semibold))
            if compact {
                CookButton(uid: uid) { Label("Kochen starten", systemImage: "play.fill") }
                    .buttonStyle(.glassProminent)
            }
            let steps = cookingSteps(r.directions)
            if steps.isEmpty { Text("Keine Zubereitung eingetragen").foregroundStyle(.secondary) }
            ForEach(Array(steps.enumerated()), id: \.offset) { _, step in
                if step.isHeading {
                    Text(step.text).font(.headline).foregroundStyle(Color.paprika)
                } else {
                    HStack(alignment: .firstTextBaseline, spacing: 12) {
                        Text("\(step.number)")
                            .font(.callout.weight(.bold)).foregroundStyle(Color.paprika)
                            .frame(width: 26, height: 26)
                            .background(Color.paprika.opacity(0.13), in: Circle())
                        VStack(alignment: .leading, spacing: 6) {
                            Text(step.text).font(.body).textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
                            let hints = model.timerHints(step.text)
                            if !hints.isEmpty {
                                HStack {
                                    ForEach(hints, id: \.self) { h in
                                        Button { model.timers.start("\(r.name): Schritt \(step.number)", seconds: h.seconds) } label: {
                                            Label(h.label, systemImage: "timer")
                                        }
                                        .buttonStyle(.glass).controlSize(.small)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    @ViewBuilder private func notes(_ r: Recipe) -> some View {
        ForEach([("Notizen", r.notes), ("Nährwerte", r.nutritionalInfo)].filter { !$0.1.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }, id: \.0) { title, text in
            VStack(alignment: .leading, spacing: 6) {
                Text(LocalizedStringKey(title)).font(.headline)
                Text(text).textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
            }
            .padding(16)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 14, style: .continuous))
        }
        if !r.created.isEmpty {
            Text("Angelegt am \(String(r.created.prefix(10)))").font(.caption).foregroundStyle(.tertiary)
        }
    }
}

struct IngredientLine: View {
    @Environment(AppModel.self) private var model
    let line: String
    let done: Bool
    let toggle: () -> Void

    var body: some View {
        let (q, rest) = model.quantity(line)
        Button(action: toggle) {
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                Image(systemName: done ? "checkmark.circle.fill" : "circle")
                    .foregroundStyle(done ? Color.paprika : Color.secondary.opacity(0.6))
                Text("\(Text(q.isEmpty ? "" : q + " ").fontWeight(.semibold).foregroundColor(done ? .secondary : .paprika))\(Text(rest).foregroundColor(done ? .secondary : .primary))")
                    .strikethrough(done)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .buttonStyle(.plain)
    }
}

struct CookingStep {
    var number: Int
    var text: String
    var isHeading: Bool
}

/// Split directions into numbered steps (headings like "Teig:" are kept apart).
func cookingSteps(_ directions: String) -> [CookingStep] {
    var out: [CookingStep] = []
    var n = 0
    for raw in directions.components(separatedBy: .newlines) {
        var line = raw.trimmingCharacters(in: .whitespaces)
        if line.isEmpty { continue }
        if line.hasSuffix(":") && line.count < 48 {
            out.append(CookingStep(number: 0, text: String(line.dropLast()), isHeading: true))
            continue
        }
        // drop "1." / "2)" prefixes, we number ourselves
        if let r = line.range(of: #"^\d{1,2}[.)]\s*"#, options: .regularExpression) { line.removeSubrange(r) }
        n += 1
        out.append(CookingStep(number: n, text: line, isHeading: false))
    }
    return out
}
