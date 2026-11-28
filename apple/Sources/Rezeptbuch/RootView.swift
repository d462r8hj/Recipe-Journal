import PhotosUI
import SwiftUI
import UniformTypeIdentifiers

/// Picks the layout: three columns on Mac and iPad, a phone layout like the
/// original (slide-out main menu, title button, floating bars) on iPhone.
struct RootView: View {
    @Environment(AppModel.self) private var model
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var sizeClass
    #endif

    var body: some View {
        Group {
            #if os(iOS)
            if sizeClass == .compact { PhoneRootView() } else { MainView() }
            #else
            MainView()
            #endif
        }
        .modifier(AppChrome())
        // Files opened from the Files app, AirDrop or Mail (.paprikarecipes, .json, .cook …)
        .onOpenURL { url in
            guard url.isFileURL else { return }
            model.importPicked([url])
        }
    }
}

private struct CookingID: Identifiable {
    let id: String
}

/// Sheets, dialogs and messages shared by every layout.
struct AppChrome: ViewModifier {
    @Environment(AppModel.self) private var model

    func body(content: Content) -> some View {
        @Bindable var model = model
        content
            .sheet(item: $model.editing) { r in
                RecipeEditor(draft: r).environment(model)
            }
            .sheet(isPresented: Binding(get: { model.needsOnboarding && !model.screenshotMode },
                                        set: { model.needsOnboarding = $0 })) {
                OnboardingView().environment(model).interactiveDismissDisabled()
            }
            .overlay(alignment: .bottom) {
                if let t = model.toast {
                    Text(t)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 18).padding(.vertical, 10)
                        .glassEffect(.regular, in: .capsule)
                        .padding(.bottom, 80)
                        .padding(.horizontal, 20)
                        .transition(.move(edge: .bottom).combined(with: .opacity))
                }
            }
            .overlay {
                if let b = model.busy {
                    HStack(spacing: 12) { ProgressView().controlSize(.small); Text(b) }
                        .padding(18)
                        .glassEffect(.regular, in: .rect(cornerRadius: 18))
                }
            }
            .animation(.snappy, value: model.toast)
            .dropDestination(for: URL.self) { urls, _ in
                model.importItems(urls)
                return true
            }
            // Each system picker lives on its own (invisible) view, so they don't block each other.
            .background {
                Color.clear
                    .fileImporter(isPresented: $model.importerShown, allowedContentTypes: importTypes, allowsMultipleSelection: true) { result in
                        if case .success(let urls) = result { model.importPicked(urls) }
                    }
            }
            .background {
                Color.clear
                    .fileImporter(isPresented: $model.folderPickerShown, allowedContentTypes: [.folder]) { result in
                        if case .success(let url) = result { model.folderPicked(url) }
                    }
            }
            .background {
                Color.clear
                    .fileExporter(isPresented: Binding(get: { model.exportDocument != nil }, set: { if !$0 { model.exportDocument = nil } }),
                                  document: model.exportDocument,
                                  contentType: model.exportDocument?.type ?? .data,
                                  defaultFilename: model.exportDocument?.filename) { result in
                        model.exportFinished(result)
                    }
            }
            #if os(iOS)
            .fullScreenCover(isPresented: $model.scannerShown) {
                ScanSourceView().environment(model)
            }
            .fullScreenCover(item: Binding(get: { model.cooking.map(CookingID.init) }, set: { model.cooking = $0?.id })) { c in
                NavigationStack {
                    CookModeView(uid: c.id)
                        .toolbar {
                            ToolbarItem(placement: .cancellationAction) {
                                Button { model.cooking = nil } label: { Label("Schließen", systemImage: "xmark") }
                            }
                        }
                }
                .environment(model)
                .tint(Color.paprika)
            }
            #else
            .background {
                Color.clear
                    .fileImporter(isPresented: $model.scannerShown, allowedContentTypes: [.image], allowsMultipleSelection: true) { result in
                        if case .success(let urls) = result {
                            let images = withSecurityScope(urls) { urls.compactMap { PlatformImage(contentsOf: $0) } }
                            model.handleScanned(images)
                        }
                    }
            }
            #endif
    }
}

/// "+" menu like the original: new recipe, scan from a photo, extract copied text.
struct AddRecipeMenu: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Menu {
            Button { model.section = .recipes; model.newRecipe() } label: { Label("Neues Rezept erstellen", systemImage: "square.and.pencil") }
            Button { model.startScan(.recipe) } label: {
                Label(Platform.isMac ? "Aus Foto übernehmen …" : "Aus Foto scannen", systemImage: "doc.viewfinder")
            }
            Button { model.recipeFromClipboard() } label: { Label("Kopierten Text extrahieren", systemImage: "doc.on.clipboard") }
            Divider()
            Button { model.chooseImport() } label: { Label("Importieren …", systemImage: "square.and.arrow.down") }
        } label: {
            Label("Neues Rezept", systemImage: "plus")
        }
        .help("Neues Rezept, Scan oder Text aus der Zwischenablage")
    }
}

#if os(iOS)
/// Document camera when the device has one, otherwise photos from the library.
struct ScanSourceView: View {
    @Environment(AppModel.self) private var model
    @State private var items: [PhotosPickerItem] = []

    var body: some View {
        if DocumentScannerView.isAvailable {
            DocumentScannerView { images in
                model.scannerShown = false
                model.handleScanned(images)
            }
            .ignoresSafeArea()
        } else {
            NavigationStack {
                VStack(spacing: 18) {
                    Image(systemName: "doc.viewfinder").font(.system(size: 56)).foregroundStyle(Color.paprika)
                    Text("Rezept aus Foto").font(.title2.weight(.semibold))
                    Text("Wähle Fotos von Rezeptseiten – der Text wird auf dem Gerät erkannt.")
                        .multilineTextAlignment(.center).foregroundStyle(.secondary)
                    PhotosPicker(selection: $items, maxSelectionCount: 6, matching: .images) {
                        Label("Fotos auswählen", systemImage: "photo.on.rectangle")
                    }
                    .buttonStyle(.glassProminent)
                    .controlSize(.large)
                }
                .padding(30)
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) { Button("Abbrechen") { model.scannerShown = false } }
                }
            }
            .onChange(of: items) {
                let picked = items
                Task {
                    var images: [UIImage] = []
                    for item in picked {
                        if let d = try? await item.loadTransferable(type: Data.self), let img = UIImage(data: d) { images.append(img) }
                    }
                    model.scannerShown = false
                    model.handleScanned(images)
                }
            }
        }
    }
}

// MARK: - iPhone layout

struct PhoneRootView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var model = model
        ZStack(alignment: .leading) {
            section
                .disabled(model.drawerOpen)
            if model.drawerOpen {
                Color.black.opacity(0.4)
                    .ignoresSafeArea()
                    .onTapGesture { model.drawerOpen = false }
                    .transition(.opacity)
                VStack(alignment: .leading, spacing: 0) {
                    HStack(spacing: 10) {
                        AppIconView().frame(width: 30, height: 30)
                        Text("Rezeptbuch").font(.title2.weight(.semibold))
                    }
                    .padding(.horizontal, 20).padding(.top, 12).padding(.bottom, 4)
                    SidebarView()
                        .listItemTint(.secondary)
                        .scrollContentBackground(.hidden)
                }
                .frame(width: 310)
                .frame(maxHeight: .infinity)
                .background(.regularMaterial)
                .transition(.move(edge: .leading))
            }
        }
        .animation(.snappy, value: model.drawerOpen)
        .onChange(of: model.section) { model.drawerOpen = false }
        .gesture(DragGesture(minimumDistance: 30).onEnded { g in
            if g.translation.width > 80 && g.startLocation.x < 40 { model.drawerOpen = true }
            if g.translation.width < -80 { model.drawerOpen = false }
        })
    }

    @ViewBuilder private var section: some View {
        switch model.section {
        case .recipes: PhoneRecipesView()
        case .groceries: PhoneSplit(start: .detail) { GroceryListsView() } detail: { GroceryItemsView() }
        case .pantry: PhoneSplit(start: .detail) { PantryFiltersView() } detail: { PantryItemsView() }
        case .mealPlan: PhoneSplit(start: .detail) { MealWeeksView() } detail: { MealPlanView() }
        case .menus: PhoneSplit(start: .sidebar) { MenuListView() } detail: { MenuDetailView() }
        case .browser: PhoneSplit(start: .detail) { BrowserBookmarksView() } detail: { BrowserView() }
        case .share: PhoneSplit(start: .sidebar) { ShareOptionsView() } detail: { ShareDetailView() }
        case .settings: PhoneSplit(start: .sidebar) { SettingsPagesView() } detail: { SettingsDetailView() }
        }
    }
}

/// A list + detail pair that collapses into one stack on iPhone.
struct PhoneSplit<Sidebar: View, Detail: View>: View {
    @State private var column: NavigationSplitViewColumn
    let sidebar: Sidebar
    let detail: Detail

    init(start: NavigationSplitViewColumn, @ViewBuilder _ sidebar: () -> Sidebar, @ViewBuilder detail: () -> Detail) {
        _column = State(initialValue: start)
        self.sidebar = sidebar()
        self.detail = detail()
    }

    var body: some View {
        NavigationSplitView(preferredCompactColumn: $column) {
            sidebar.drawerButton()
        } detail: {
            detail.drawerButton()
        }
    }
}

extension View {
    /// The ☰ button that opens the main menu (iPhone).
    func drawerButton() -> some View { modifier(DrawerButton()) }
}

private struct DrawerButton: ViewModifier {
    @Environment(AppModel.self) private var model
    @Environment(\.horizontalSizeClass) private var sizeClass

    func body(content: Content) -> some View {
        content.toolbar {
            if sizeClass == .compact {
                ToolbarItem(placement: .topBarLeading) {
                    Button { model.drawerOpen.toggle() } label: { Label("Hauptmenü", systemImage: "line.3.horizontal") }
                }
            }
        }
    }
}

/// Recipes on iPhone: a photo grid, filters behind the title button, search at the bottom.
struct PhoneRecipesView: View {
    @Environment(AppModel.self) private var model
    @State private var filtersShown = false

    var body: some View {
        @Bindable var model = model
        let visible = model.visibleRecipes()
        NavigationStack(path: $model.recipePath) {
            ScrollView {
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 104), spacing: 12, alignment: .top)], alignment: .leading, spacing: 16) {
                    ForEach(visible) { s in
                        NavigationLink(value: s.uid) {
                            VStack(alignment: .leading, spacing: 4) {
                                RecipeThumb(summary: s, corner: 12, letterSize: 34)
                                    .aspectRatio(1, contentMode: .fit)
                                Text(s.name).font(.footnote.weight(.medium)).lineLimit(2).foregroundStyle(.primary)
                                StarRating(rating: s.rating, size: 9)
                            }
                            .frame(maxWidth: .infinity, alignment: .topLeading)
                        }
                        .buttonStyle(.plain)
                        .contextMenu { RecipeMenuItems(uid: s.uid) }
                    }
                }
                .padding(16)
            }
            .overlay {
                if visible.isEmpty {
                    EmptyStateView(title: "Keine Rezepte",
                                   message: "Erstelle mit + ein neues Rezept, scanne eines aus einem Foto oder importiere Dateien.",
                                   action: ("Rezepte suchen", { model.section = .browser }))
                }
            }
            .navigationDestination(for: String.self) { uid in RecipeDetailView(uid: uid) }
            .navigationBarTitleDisplayMode(.inline)
            .drawerButton()
            .toolbar {
                ToolbarItem(placement: .principal) {
                    Button { filtersShown = true } label: {
                        VStack(spacing: 0) {
                            HStack(spacing: 4) {
                                Text(model.filter.title).font(.subheadline.weight(.semibold))
                                Image(systemName: "chevron.down").font(.caption2.weight(.bold))
                            }
                            Text("\(visible.count) Rezepte").font(.caption2).foregroundStyle(.secondary)
                        }
                        .foregroundStyle(Color.paprika)
                        .padding(.horizontal, 6)
                    }
                }
                ToolbarItem(placement: .topBarTrailing) { AddRecipeMenu() }
                DefaultToolbarItem(kind: .search, placement: .bottomBar)
                ToolbarSpacer(.flexible, placement: .bottomBar)
                ToolbarItem(placement: .bottomBar) {
                    Menu {
                        Picker("Sortieren nach", selection: $model.sort) {
                            ForEach(SortOrder.allCases, id: \.self) { Text($0.label).tag($0) }
                        }
                        Divider()
                        Button { model.chooseImport() } label: { Label("Importieren …", systemImage: "square.and.arrow.down") }
                        Button { model.export(model.visibleRecipes().map(\.uid), suggested: model.cookbookName, format: "json") } label: {
                            Label("Exportieren …", systemImage: "square.and.arrow.up")
                        }
                    } label: { Label("Mehr", systemImage: "ellipsis") }
                }
            }
            .searchable(text: $model.search, prompt: "Suche")
            .onChange(of: model.search) { model.updateSearch() }
            .sheet(isPresented: $filtersShown) {
                NavigationStack {
                    RecipeFiltersView()
                        .navigationTitle(model.cookbookName)
                        .navigationBarTitleDisplayMode(.inline)
                        .toolbar {
                            ToolbarItem(placement: .cancellationAction) {
                                Button { filtersShown = false } label: { Label("Schließen", systemImage: "xmark") }
                            }
                        }
                }
                .presentationDetents([.medium, .large])
                .environment(model)
                .onChange(of: model.filter) { filtersShown = false }
            }
        }
    }
}
#endif
