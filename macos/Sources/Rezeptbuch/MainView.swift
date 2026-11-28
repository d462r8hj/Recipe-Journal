import SwiftUI

/// Three columns like the original: main menu · filters/lists · content.
struct MainView: View {
    @Environment(AppModel.self) private var model
    @State private var columns: NavigationSplitViewVisibility = .all

    var body: some View {
        @Bindable var model = model
        NavigationSplitView(columnVisibility: $columns) {
            SidebarView()
                .listItemTint(.secondary)
                .navigationSplitViewColumnWidth(min: 210, ideal: 250, max: 320)
        } content: {
            contentColumn
                .listItemTint(.secondary)
                .navigationSplitViewColumnWidth(min: 220, ideal: 250, max: 360)
        } detail: {
            detailColumn
        }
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
                    .padding(.horizontal, 18).padding(.vertical, 10)
                    .glassEffect(.regular, in: .capsule)
                    .padding(.bottom, 22)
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
    }

    @ViewBuilder private var contentColumn: some View {
        switch model.section {
        case .recipes: RecipeFiltersView()
        case .groceries: GroceryListsView()
        case .pantry: PantryFiltersView()
        case .mealPlan: MealWeeksView()
        case .menus: MenuListView()
        case .browser: BrowserBookmarksView()
        case .share: ShareOptionsView()
        case .settings: SettingsPagesView()
        }
    }

    @ViewBuilder private var detailColumn: some View {
        switch model.section {
        case .recipes: RecipeCollectionView()
        case .groceries: GroceryItemsView()
        case .pantry: PantryItemsView()
        case .mealPlan: MealPlanView()
        case .menus: MenuDetailView()
        case .browser: BrowserView()
        case .share: ShareDetailView()
        case .settings: SettingsDetailView()
        }
    }
}

struct SidebarView: View {
    @Environment(AppModel.self) private var model
    @State private var addTimer = false

    var body: some View {
        @Bindable var model = model
        List(selection: Binding<AppSection?>(get: { model.section }, set: { if let s = $0 { model.section = s } })) {
            Section("Hauptmenü") {
                ForEach(AppSection.allCases) { s in
                    Label(s.title, systemImage: s.icon).tag(s)
                }
            }
            Section("Angeheftete Rezepte") {
                let pinned = model.settings.pinned.compactMap { model.summary($0) }
                if pinned.isEmpty {
                    Text("Rezepte über „Anheften“ hier ablegen").font(.caption).foregroundStyle(.tertiary)
                }
                ForEach(pinned) { s in
                    Button { model.open(s.uid) } label: {
                        HStack(spacing: 8) {
                            RecipeThumb(summary: s, corner: 4, letterSize: 9).frame(width: 18, height: 18)
                            Text(s.name).lineLimit(1)
                        }
                    }
                    .buttonStyle(.plain)
                    .contextMenu { Button("Lösen") { model.togglePin(s.uid) } }
                }
            }
            Section("Timer") {
                ForEach(model.timers.timers) { t in TimerPill(timer: t).listRowSeparator(.hidden) }
                Button { addTimer = true } label: { Label("Timer hinzufügen", systemImage: "plus.circle") }
                    .buttonStyle(.plain)
                    .popover(isPresented: $addTimer) { AddTimerView().environment(model) }
            }
        }
        .listStyle(.sidebar)
        .safeAreaInset(edge: .bottom) { syncStatus }
    }

    private var syncStatus: some View {
        Button { model.section = .settings } label: {
            HStack(spacing: 8) {
                Image(systemName: model.status.service == "iCloud Drive" ? "icloud" : "folder")
                    .foregroundStyle(Color.paprika)
                VStack(alignment: .leading, spacing: 1) {
                    Text(model.status.open ? "\(model.status.service ?? "") · \(model.cookbookName)" : "Speicherort einrichten")
                        .font(.callout).lineLimit(1)
                    if let pending = model.status.pendingCloud, pending > 0 {
                        Text("\(pending) werden aus der Cloud geladen …").font(.caption2).foregroundStyle(.secondary)
                    } else if let t = model.status.lastSync, model.status.open {
                        Text("Synchron · \(t) Uhr").font(.caption2).foregroundStyle(.secondary)
                    }
                }
                Spacer()
            }
            .padding(.horizontal, 16).padding(.vertical, 10)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}
