import AppKit
import CryptoKit
import SwiftUI

struct RecipeEditor: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State var draft: Recipe
    @State private var newCategory = ""

    private var isNew: Bool { model.summary(draft.uid) == nil }

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text(isNew ? "Neues Rezept" : "Rezept bearbeiten").font(.title2.weight(.semibold))
                Spacer()
                Button("Abbrechen") { model.editing = nil }
                    .keyboardShortcut(.cancelAction)
                Button("Sichern") {
                    model.save(draft)
                    model.editing = nil
                    if isNew { model.open(draft.uid) }
                }
                .buttonStyle(.glassProminent)
                .keyboardShortcut("s")
                .disabled(draft.name.trimmingCharacters(in: .whitespaces).isEmpty)
            }
            .padding(18)
            Divider()
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    TextField("Name des Rezepts", text: $draft.name)
                        .font(.title2)
                        .textFieldStyle(.plain)
                        .padding(10)
                        .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
                    HStack(alignment: .top, spacing: 20) {
                        photoBox
                        Form {
                            LabeledContent("Bewertung") {
                                StarRating(rating: draft.rating, size: 16) { draft.rating = $0 }
                            }
                            Toggle("Favorit", isOn: $draft.onFavorites)
                            TextField("Portionen", text: $draft.servings, prompt: Text("z. B. 4"))
                            TextField("Vorbereitung", text: $draft.prepTime, prompt: Text("z. B. 15 Min."))
                            TextField("Kochzeit", text: $draft.cookTime, prompt: Text("z. B. 30 Min."))
                            TextField("Gesamtzeit", text: $draft.totalTime, prompt: Text("z. B. 45 Min."))
                            TextField("Schwierigkeit", text: $draft.difficulty, prompt: Text("z. B. Einfach"))
                            TextField("Quelle", text: $draft.source, prompt: Text("Buch, Website …"))
                            TextField("Link", text: $draft.sourceUrl, prompt: Text("https://…"))
                        }
                        .formStyle(.columns)
                    }
                    categories
                    HStack(alignment: .top, spacing: 16) {
                        editorBox("Zutaten", text: $draft.ingredients, hint: "Eine Zutat pro Zeile · Überschriften mit Doppelpunkt, z. B. „Teig:“")
                        editorBox("Zubereitung", text: $draft.directions, hint: "Ein Schritt pro Zeile · Zeiten wie „20 Min.“ werden zu Timern")
                    }
                    .frame(minHeight: 260)
                    editorBox("Notizen", text: $draft.notes, hint: "").frame(height: 90)
                    editorBox("Nährwerte", text: $draft.nutritionalInfo, hint: "").frame(height: 70)
                }
                .padding(20)
            }
        }
        .frame(minWidth: 820, idealWidth: 900, minHeight: 640, idealHeight: 760)
    }

    private var photoBox: some View {
        VStack(spacing: 8) {
            Group {
                if let b64 = draft.photoData, let data = Data(base64Encoded: b64, options: .ignoreUnknownCharacters),
                   let img = NSImage(data: data) {
                    Image(nsImage: img).resizable().scaledToFill()
                } else {
                    let (a, b) = tileColors(draft.name.isEmpty ? "?" : draft.name)
                    ZStack {
                        LinearGradient(colors: [a, b], startPoint: .topLeading, endPoint: .bottomTrailing)
                        Image(systemName: "photo.badge.plus").font(.system(size: 30)).foregroundStyle(.white.opacity(0.9))
                    }
                }
            }
            .frame(width: 200, height: 150)
            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
            .dropDestination(for: URL.self) { urls, _ in
                if let u = urls.first { setPhoto(u) }
                return true
            }
            HStack {
                Button("Foto wählen …") { pickPhoto() }.buttonStyle(.glass).controlSize(.small)
                if draft.photoData != nil {
                    Button("Entfernen") { draft.photoData = nil; draft.photo = ""; draft.photoHash = "" }
                        .buttonStyle(.glass).controlSize(.small)
                }
            }
        }
    }

    private var categories: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Kategorien").font(.headline)
            let all = Array(Set(model.categories.map(\.name) + draft.categories)).sorted()
            FlowLayout(spacing: 6) {
                ForEach(all, id: \.self) { c in
                    let on = draft.categories.contains(c)
                    Button {
                        if on { draft.categories.removeAll { $0 == c } } else { draft.categories.append(c) }
                    } label: {
                        Label(c, systemImage: on ? "checkmark" : "plus").font(.callout)
                    }
                    .buttonStyle(.glass)
                    .tint(on ? .paprika : nil)
                    .controlSize(.small)
                }
                TextField("Neue Kategorie", text: $newCategory)
                    .textFieldStyle(.roundedBorder)
                    .frame(width: 150)
                    .onSubmit {
                        let c = newCategory.trimmingCharacters(in: .whitespaces)
                        if !c.isEmpty && !draft.categories.contains(c) { draft.categories.append(c) }
                        newCategory = ""
                    }
            }
        }
    }

    private func editorBox(_ title: String, text: Binding<String>, hint: String) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title).font(.headline)
            TextEditor(text: text)
                .font(.body)
                .scrollContentBackground(.hidden)
                .padding(6)
                .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
            if !hint.isEmpty { Text(hint).font(.caption).foregroundStyle(.secondary) }
        }
    }

    private func pickPhoto() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        if panel.runModal() == .OK, let url = panel.url { setPhoto(url) }
    }

    /// Shrink to max 1400 px and store as JPEG (like the original file format).
    private func setPhoto(_ url: URL) {
        guard let img = NSImage(contentsOf: url) else { return }
        var size = img.size
        let maxSide: CGFloat = 1400
        if max(size.width, size.height) > maxSide {
            let s = maxSide / max(size.width, size.height)
            size = NSSize(width: size.width * s, height: size.height * s)
        }
        guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(size.width), pixelsHigh: Int(size.height),
                                         bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                         colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0) else { return }
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
        img.draw(in: NSRect(origin: .zero, size: size))
        NSGraphicsContext.restoreGraphicsState()
        guard let jpeg = rep.representation(using: .jpeg, properties: [.compressionFactor: 0.85]) else { return }
        draft.photoData = jpeg.base64EncodedString()
        draft.photo = UUID().uuidString + ".jpg"
        draft.photoHash = SHA256.hash(data: jpeg).map { String(format: "%02x", $0) }.joined()
    }
}

/// Wraps its children onto new lines when they don't fit.
struct FlowLayout: Layout {
    var spacing: CGFloat = 6

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? 600
        var x: CGFloat = 0, y: CGFloat = 0, rowH: CGFloat = 0
        for s in subviews {
            let sz = s.sizeThatFits(.unspecified)
            if x + sz.width > width && x > 0 { x = 0; y += rowH + spacing; rowH = 0 }
            x += sz.width + spacing
            rowH = max(rowH, sz.height)
        }
        return CGSize(width: width, height: y + rowH)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var x = bounds.minX, y = bounds.minY, rowH: CGFloat = 0
        for s in subviews {
            let sz = s.sizeThatFits(.unspecified)
            if x + sz.width > bounds.maxX && x > bounds.minX { x = bounds.minX; y += rowH + spacing; rowH = 0 }
            s.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(sz))
            x += sz.width + spacing
            rowH = max(rowH, sz.height)
        }
    }
}
