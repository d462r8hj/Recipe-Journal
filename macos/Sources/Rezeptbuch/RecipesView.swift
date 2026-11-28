import SwiftUI

/// Middle column in "Rezepte": smart filters and categories.
struct RecipeFiltersView: View {
    @Environment(AppModel.self) private var model
    @State private var newCategory = false
    @State private var categoryName = ""

    private let smart: [(RecipeFilter, String)] = [
        (.all, "house"), (.newest, "clock"), (.topRated, "star"),
        (.favorites, "heart"), (.uncategorized, "tray"), (.trash, "trash"),
    ]

    var body: some View {
        @Bindable var model = model
        List(selection: Binding<RecipeFilter?>(get: { model.filter }, set: {
            if let f = $0 { model.filter = f; model.recipePath = [] }
        })) {
            Section {
                ForEach(smart, id: \.0) { f, icon in
                    row(f.title, icon, f).badge(count(f)).tag(f)
                }
            }
            Section("Kategorien") {
                ForEach(model.categories) { c in
                    row(c.name, "folder", .category(c.name)).badge(c.count).tag(RecipeFilter.category(c.name))
                }
                if model.categories.isEmpty {
                    Text("Noch keine Kategorien").font(.caption).foregroundStyle(.tertiary)
                }
            }
        }
        .toolbar {
            ToolbarItem {
                Menu {
                    Picker("Sortieren nach", selection: $model.sort) {
                        ForEach(SortOrder.allCases, id: \.self) { Text($0.rawValue).tag($0) }
                    }
                    .pickerStyle(.inline)
                } label: {
                    Label("Sortieren", systemImage: "arrow.up.arrow.down")
                }
                .help("Sortieren")
            }
            ToolbarItem {
                Menu {
                    ForEach(model.status.cookbooks) { cb in
                        Button {
                            model.openCookbook(cb.path)
                        } label: {
                            if cb.path == model.status.dir { Label(cb.name, systemImage: "checkmark") } else { Text(cb.name) }
                        }
                    }
                    if !model.status.cookbooks.isEmpty { Divider() }
                    Button("Kochbuch hinzufügen …") { model.pickCookbookFolder() }
                    if model.status.icloudAvailable && !model.status.cookbooks.contains(where: { $0.path == model.status.defaultIcloud }) {
                        Button("iCloud Drive › Rezepte verwenden") { model.useICloud() }
                    }
                } label: {
                    Text(model.cookbookName).lineLimit(2).font(.callout)
                }
                .help("Kochbuch wählen")
            }
            ToolbarItem {
                Button { categoryName = ""; newCategory = true } label: { Label("Neue Kategorie", systemImage: "plus") }
                    .help("Neue Kategorie")
            }
        }
        .alert("Neue Kategorie", isPresented: $newCategory) {
            TextField("Name", text: $categoryName)
            Button("Anlegen") { model.addCategory(categoryName) }
            Button("Abbrechen", role: .cancel) {}
        }
    }

    /// Grey icon, red when selected (like the original).
    private func row(_ title: String, _ icon: String, _ f: RecipeFilter) -> some View {
        Label {
            Text(title)
        } icon: {
            Image(systemName: model.filter == f ? icon + ".fill" : icon)
                .foregroundStyle(model.filter == f ? Color.paprika : Color.secondary)
        }
    }

    private func count(_ f: RecipeFilter) -> Int {
        switch f {
        case .all: model.recipes.count
        case .newest: min(model.recipes.count, 50)
        case .topRated: model.recipes.filter { $0.rating >= 4 }.count
        case .favorites: model.recipes.filter(\.onFavorites).count
        case .uncategorized: model.recipes.filter { $0.categories.isEmpty }.count
        case .trash: model.trash.count
        case .category(let c): model.recipes.filter { $0.categories.contains(c) }.count
        }
    }
}

/// Right column in "Rezepte": the recipes as list, compact list or grid; opens a recipe.
struct RecipeCollectionView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var model = model
        let visible = model.visibleRecipes()
        NavigationStack(path: $model.recipePath) {
            Group {
                if visible.isEmpty {
                    emptyState
                } else {
                    switch model.viewMode {
                    case .list, .compact:
                        List(visible) { s in
                            NavigationLink(value: s.uid) {
                                if model.viewMode == .list { RecipeRow(summary: s) } else { CompactRow(summary: s) }
                            }
                            .contextMenu { RecipeMenuItems(uid: s.uid) }
                        }
                        .listStyle(.inset)
                    case .grid:
                        ScrollView {
                            LazyVGrid(columns: [GridItem(.adaptive(minimum: 170, maximum: 240), spacing: 18)], spacing: 18) {
                                ForEach(visible) { s in
                                    RecipeCard(summary: s)
                                        .onTapGesture { model.recipePath.append(s.uid) }
                                        .contextMenu { RecipeMenuItems(uid: s.uid) }
                                }
                            }
                            .padding(20)
                        }
                    }
                }
            }
            .navigationTitle(model.filter.title)
            .navigationDestination(for: String.self) { uid in RecipeDetailView(uid: uid) }
            .toolbar {
                ToolbarItem(placement: .navigation) {
                    Picker("Ansicht", selection: $model.viewMode) {
                        Image(systemName: "list.bullet").tag(ViewMode.list).help("Liste")
                        Image(systemName: "list.dash").tag(ViewMode.compact).help("Kompakt")
                        Image(systemName: "square.grid.2x2").tag(ViewMode.grid).help("Raster")
                    }
                    .pickerStyle(.segmented)
                }
                ToolbarItem(placement: .principal) {
                    Text("\(visible.count) Rezept\(visible.count == 1 ? "" : "e")").foregroundStyle(.secondary)
                }
                if model.filter == .trash && !model.trash.isEmpty {
                    ToolbarItem {
                        Button("Papierkorb leeren", role: .destructive) { model.purge(nil) }
                    }
                }
                ToolbarItem(placement: .primaryAction) {
                    Button { model.newRecipe() } label: { Label("Neues Rezept", systemImage: "plus") }
                        .help("Neues Rezept (⌘N)")
                }
            }
            .searchable(text: $model.search, placement: .toolbar, prompt: "Suchen")
            .onChange(of: model.search) { model.updateSearch() }
        }
    }

    @ViewBuilder private var emptyState: some View {
        if model.filter == .trash {
            EmptyStateView(title: "Papierkorb ist leer", message: "Gelöschte Rezepte landen hier und können wiederhergestellt werden.", systemImage: "trash")
        } else if !model.search.isEmpty {
            EmptyStateView(title: "Keine Treffer", message: "Kein Rezept passt zu „\(model.search)“.", systemImage: "magnifyingglass")
        } else {
            EmptyStateView(
                title: "Keine Rezepte",
                message: "Erstelle mit dem Button + ein neues Rezept, importiere Rezeptdateien und Datenbanken (⌘I) oder suche online nach Rezepten.",
                action: ("Rezepte suchen", { model.section = .browser })
            )
        }
    }
}

struct RecipeRow: View {
    let summary: Summary
    var body: some View {
        HStack(spacing: 12) {
            RecipeThumb(summary: summary, corner: 8, letterSize: 20).frame(width: 52, height: 52)
            VStack(alignment: .leading, spacing: 3) {
                Text(summary.name).font(.body.weight(.medium)).lineLimit(1)
                HStack(spacing: 6) {
                    if summary.rating > 0 { StarRating(rating: summary.rating, size: 10) }
                    if summary.onFavorites { Image(systemName: "heart.fill").font(.caption2).foregroundStyle(Color.paprika) }
                    Text(summary.categories.joined(separator: ", ")).font(.caption).foregroundStyle(.secondary).lineLimit(1)
                }
                if !summary.totalTime.isEmpty || !summary.servings.isEmpty {
                    Text([summary.totalTime.isEmpty ? nil : "⏱ \(summary.totalTime)", summary.servings.isEmpty ? nil : "\(summary.servings) Portionen"]
                        .compactMap { $0 }.joined(separator: "   "))
                        .font(.caption2).foregroundStyle(.tertiary)
                }
            }
        }
        .padding(.vertical, 3)
    }
}

struct CompactRow: View {
    let summary: Summary
    var body: some View {
        HStack {
            Text(summary.name).lineLimit(1)
            if summary.onFavorites { Image(systemName: "heart.fill").font(.caption2).foregroundStyle(Color.paprika) }
            Spacer()
            if summary.rating > 0 { StarRating(rating: summary.rating, size: 9) }
        }
    }
}

struct RecipeCard: View {
    let summary: Summary
    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            RecipeThumb(summary: summary, corner: 12, letterSize: 40)
                .aspectRatio(4 / 3, contentMode: .fit)
                .overlay(alignment: .topTrailing) {
                    if summary.onFavorites {
                        Image(systemName: "heart.fill").foregroundStyle(.white).padding(7)
                            .glassEffect(.regular, in: .circle).padding(6)
                    }
                }
            Text(summary.name).font(.callout.weight(.medium)).lineLimit(2)
            if summary.rating > 0 { StarRating(rating: summary.rating, size: 10) }
        }
        .contentShape(Rectangle())
    }
}

/// Context menu for a recipe in any list.
struct RecipeMenuItems: View {
    @Environment(AppModel.self) private var model
    @Environment(\.openWindow) private var openWindow
    let uid: String

    var body: some View {
        if model.trash.contains(where: { $0.uid == uid }) {
            Button("Wiederherstellen") { model.restore(uid) }
            Button("Endgültig löschen", role: .destructive) { model.purge(uid) }
        } else if let s = model.summary(uid) {
            Button("Kochen") { openWindow(id: "cook", value: uid) }
            Button("Bearbeiten") { model.edit(uid) }
            Button("Zur Einkaufsliste") { model.addToGroceries([uid]) }
            Button(model.settings.pinned.contains(uid) ? "Lösen" : "Anheften") { model.togglePin(uid) }
            Button(s.onFavorites ? "Aus Favoriten entfernen" : "Zu Favoriten") { model.update(uid, ["on_favorites": !s.onFavorites]) }
            Menu("Exportieren als") {
                ForEach(exportFormats) { f in
                    Button(f.title) { model.export([uid], suggested: s.name, format: f.id) }
                }
            }
            Divider()
            Button("In den Papierkorb", role: .destructive) { model.moveToTrash(uid) }
        }
    }
}
