import SwiftUI

/// Large, step-by-step cooking view in its own window: ingredients to tick off,
/// one step at a time, and one-click timers for every time found in the text.
struct CookModeView: View {
    @Environment(AppModel.self) private var model
    let uid: String
    @State private var recipe: Recipe?
    @State private var index = 0
    @State private var factor: Double = 1
    @State private var checked: Set<Int> = []
    @State private var awake: NSObjectProtocol?
    @State private var ingredientsShown = false
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var sizeClass
    private var compact: Bool { sizeClass == .compact }
    #else
    private let compact = false
    #endif

    private var steps: [CookingStep] { cookingSteps(recipe?.directions ?? "").filter { !$0.isHeading } }

    var body: some View {
        Group {
            if let r = recipe {
                if compact {
                    // iPhone: steps fill the screen, ingredients in a sheet
                    stepPanel(r)
                        .sheet(isPresented: $ingredientsShown) {
                            ingredientPanel(r).presentationDetents([.medium, .large])
                        }
                } else {
                    HStack(spacing: 0) {
                        ingredientPanel(r)
                            .frame(width: 300)
                        Divider()
                        stepPanel(r)
                    }
                }
            } else {
                EmptyStateView(title: "Kein Rezept", message: "Öffne ein Rezept und wähle „Kochen“.")
            }
        }
        .navigationTitle(recipe.map { "Kochen: \($0.name)" } ?? "Zubereitung")
        #if os(iOS)
        .navigationBarTitleDisplayMode(.inline)
        #endif
        .toolbar {
            if compact {
                ToolbarItem {
                    Button { ingredientsShown = true } label: { Label("Zutaten", systemImage: "list.bullet") }
                }
            }
            ToolbarItem {
                if compact {
                    Menu {
                        Picker("Menge", selection: $factor) {
                            Text("½×").tag(0.5); Text("1×").tag(1.0); Text("2×").tag(2.0); Text("3×").tag(3.0)
                        }
                    } label: { Label("Menge", systemImage: "arrow.up.left.and.arrow.down.right") }
                } else {
                    Picker("Menge", selection: $factor) {
                        Text("½×").tag(0.5); Text("1×").tag(1.0); Text("2×").tag(2.0); Text("3×").tag(3.0)
                    }
                    .pickerStyle(.segmented)
                    .help("Menge anpassen")
                }
            }
        }
        .task(id: uid) {
            recipe = model.recipe(uid)
            index = 0
        }
        .onAppear { Platform.keepScreenOn(true, token: &awake) }  // keep the screen on while cooking
        .onDisappear { Platform.keepScreenOn(false, token: &awake) }
        .onKeyPress(.rightArrow) { next(); return .handled }
        .onKeyPress(.leftArrow) { prev(); return .handled }
        .onKeyPress(.space) { next(); return .handled }
    }

    private func next() { if index < steps.count - 1 { withAnimation(.snappy) { index += 1 } } }
    private func prev() { if index > 0 { withAnimation(.snappy) { index -= 1 } } }

    private func ingredientPanel(_ r: Recipe) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 10) {
                Text("Zutaten").font(.title2.weight(.semibold))
                if !r.servings.isEmpty {
                    Text("\(r.servings)\(factor == 1 ? "" : " × \(factor == 0.5 ? "½" : String(Int(factor)))")")
                        .foregroundStyle(.secondary)
                }
                let lines = model.scaled(r.ingredients, factor).components(separatedBy: "\n")
                ForEach(Array(lines.enumerated()), id: \.offset) { i, raw in
                    let line = raw.trimmingCharacters(in: .whitespaces)
                    if line.hasSuffix(":") && line.count < 48 {
                        Text(String(line.dropLast())).font(.headline).foregroundStyle(Color.paprika).padding(.top, 6)
                    } else if !line.isEmpty {
                        IngredientLine(line: line, done: checked.contains(i)) {
                            if checked.contains(i) { checked.remove(i) } else { checked.insert(i) }
                        }
                        .font(.title3)
                    }
                }
            }
            .padding(22)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .background(.background.secondary)
    }

    private func stepPanel(_ r: Recipe) -> some View {
        VStack(spacing: 0) {
            if steps.isEmpty {
                EmptyStateView(title: "Keine Schritte", message: "Dieses Rezept hat noch keine Zubereitung.")
            } else {
                let step = steps[min(index, steps.count - 1)]
                // progress dots
                HStack(spacing: 6) {
                    ForEach(steps.indices, id: \.self) { i in
                        Capsule()
                            .fill(i == index ? Color.paprika : (i < index ? Color.paprika.opacity(0.4) : Color.secondary.opacity(0.25)))
                            .frame(width: i == index ? 26 : 9, height: 9)
                            .onTapGesture { withAnimation(.snappy) { index = i } }
                    }
                }
                .padding(.top, 22)
                Spacer(minLength: 20)
                VStack(alignment: .leading, spacing: 18) {
                    Text("Schritt \(step.number) von \(steps.count)")
                        .font(.headline).foregroundStyle(Color.paprika)
                    Text(step.text)
                        .font(.system(size: compact ? 24 : 30, weight: .regular))
                        .lineSpacing(6)
                        .fixedSize(horizontal: false, vertical: true)
                        .textSelection(.enabled)
                        .id(index)
                        .transition(.asymmetric(insertion: .move(edge: .trailing).combined(with: .opacity),
                                                removal: .move(edge: .leading).combined(with: .opacity)))
                    let hints = model.timerHints(step.text)
                    if !hints.isEmpty {
                        HStack(spacing: 10) {
                            ForEach(hints, id: \.self) { h in
                                Button {
                                    model.timers.start("\(r.name): Schritt \(step.number)", seconds: h.seconds)
                                } label: {
                                    Label("Timer \(h.label)", systemImage: "timer").font(.title3)
                                }
                                .buttonStyle(.glassProminent)
                                .controlSize(.large)
                            }
                        }
                    }
                }
                .frame(maxWidth: 760, alignment: .leading)
                .padding(.horizontal, compact ? 20 : 40)
                Spacer(minLength: 20)
                // running timers + navigation, floating on glass
                GlassEffectContainer(spacing: 14) {
                    VStack(spacing: 12) {
                        if !model.timers.timers.isEmpty {
                            HStack(spacing: 10) {
                                ForEach(model.timers.timers) { t in TimerPill(timer: t, large: true).frame(maxWidth: 260) }
                            }
                        }
                        HStack(spacing: 14) {
                            Button(action: prev) {
                                Label("Zurück", systemImage: "chevron.left").frame(minWidth: 110)
                            }
                            .buttonStyle(.glass)
                            .disabled(index == 0)
                            Button(action: next) {
                                Label(index == steps.count - 1 ? "Fertig" : "Weiter", systemImage: "chevron.right").frame(minWidth: 110)
                            }
                            .buttonStyle(.glassProminent)
                            .disabled(index == steps.count - 1)
                        }
                        .controlSize(.extraLarge)
                    }
                }
                .padding(.bottom, 26)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
