import SwiftUI

extension Color {
    static let paprika = Color(red: 0.86, green: 0.25, blue: 0.20)
}

private let tilePalette: [(Color, Color)] = [
    (Color(red: 0.89, green: 0.45, blue: 0.32), Color(red: 0.78, green: 0.27, blue: 0.22)),
    (Color(red: 0.95, green: 0.68, blue: 0.33), Color(red: 0.86, green: 0.47, blue: 0.20)),
    (Color(red: 0.55, green: 0.70, blue: 0.43), Color(red: 0.36, green: 0.55, blue: 0.32)),
    (Color(red: 0.47, green: 0.62, blue: 0.74), Color(red: 0.31, green: 0.45, blue: 0.60)),
    (Color(red: 0.74, green: 0.50, blue: 0.65), Color(red: 0.56, green: 0.33, blue: 0.50)),
    (Color(red: 0.70, green: 0.56, blue: 0.43), Color(red: 0.52, green: 0.39, blue: 0.29)),
]

func tileColors(_ name: String) -> (Color, Color) {
    let h = name.unicodeScalars.reduce(7) { ($0 &* 31 &+ Int($1.value)) & 0x7fffffff }
    return tilePalette[h % tilePalette.count]
}

/// Recipe photo, or a coloured tile with the first letter when there is none.
struct RecipeThumb: View {
    @Environment(AppModel.self) private var model
    let summary: Summary
    var corner: CGFloat = 8
    var letterSize: CGFloat = 20

    var body: some View {
        GeometryReader { geo in
            Group {
                if let img = model.photo(for: summary) {
                    Image(platformImage: img).resizable().scaledToFill()
                } else {
                    let (a, b) = tileColors(summary.name)
                    ZStack {
                        LinearGradient(colors: [a, b], startPoint: .topLeading, endPoint: .bottomTrailing)
                        Text(String(summary.name.prefix(1)).uppercased())
                            .font(.system(size: letterSize, weight: .semibold, design: .rounded))
                            .foregroundStyle(.white.opacity(0.92))
                    }
                }
            }
            .frame(width: geo.size.width, height: geo.size.height)
            .clipped()
        }
        .clipShape(RoundedRectangle(cornerRadius: corner, style: .continuous))
    }
}

/// Five stars; click a star to rate, click the same star again to clear.
struct StarRating: View {
    let rating: Int
    var size: CGFloat = 13
    var onSet: ((Int) -> Void)?

    var body: some View {
        HStack(spacing: 2) {
            ForEach(1...5, id: \.self) { i in
                Image(systemName: i <= rating ? "star.fill" : "star")
                    .font(.system(size: size))
                    .foregroundStyle(i <= rating ? Color.orange : Color.secondary.opacity(0.5))
                    .contentShape(Rectangle())
                    .onTapGesture { onSet?(i == rating ? 0 : i) }
            }
        }
        .accessibilityElement()
        .accessibilityLabel("\(rating) von 5 Sternen")
    }
}

struct Chip: View {
    let text: String
    var tint: Color = .paprika
    var body: some View {
        Text(text)
            .font(.caption.weight(.medium))
            .padding(.horizontal, 9)
            .padding(.vertical, 3)
            .foregroundStyle(tint)
            .background(tint.opacity(0.13), in: Capsule())
    }
}

struct EmptyStateView: View {
    let title: LocalizedStringKey
    let message: LocalizedStringKey
    var systemImage: String = "fork.knife"
    var action: (LocalizedStringKey, () -> Void)?

    var body: some View {
        VStack(spacing: 10) {
            Image(systemName: systemImage).font(.system(size: 40)).foregroundStyle(.tertiary)
            Text(title).font(.title2.weight(.medium)).foregroundStyle(.secondary)
            Text(message).multilineTextAlignment(.center).foregroundStyle(.secondary).frame(maxWidth: 520)
            if let action {
                Button(action.0, action: action.1).buttonStyle(.glass).padding(.top, 6)
            }
        }
        .padding(30)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// Supermarket aisles come from the core in German; show them in the app language.
func localizedAisle(_ aisle: String) -> String {
    switch aisle {
    case "Obst & Gemüse": String(localized: "Obst & Gemüse")
    case "Brot & Backwaren": String(localized: "Brot & Backwaren")
    case "Milchprodukte & Eier": String(localized: "Milchprodukte & Eier")
    case "Fleisch & Fisch": String(localized: "Fleisch & Fisch")
    case "Backen": String(localized: "Backen")
    case "Nudeln, Reis & Getreide": String(localized: "Nudeln, Reis & Getreide")
    case "Gewürze & Öle": String(localized: "Gewürze & Öle")
    case "Konserven & Saucen": String(localized: "Konserven & Saucen")
    case "Tiefkühl": String(localized: "Tiefkühl")
    case "Getränke": String(localized: "Getränke")
    case "Sonstiges": String(localized: "Sonstiges")
    default: aisle
    }
}

/// Storage service names from the core ("Ordner", "Netzlaufwerk" …) in the app language.
func localizedService(_ service: String?) -> String {
    switch service ?? "" {
    case "Ordner": String(localized: "Ordner")
    case "Netzlaufwerk": String(localized: "Netzlaufwerk")
    default: service ?? ""
    }
}

/// The app mark drawn in SwiftUI (used on every platform).
struct AppIconView: View {
    var body: some View {
        GeometryReader { g in
            let w = g.size.width
            ZStack {
                RoundedRectangle(cornerRadius: w * 0.225, style: .continuous)
                    .fill(LinearGradient(colors: [Color(red: 0.95, green: 0.42, blue: 0.30), Color(red: 0.74, green: 0.17, blue: 0.14)],
                                         startPoint: .top, endPoint: .bottom))
                let cream = Color(red: 1, green: 0.95, blue: 0.9)
                VStack(spacing: w * 0.02) {
                    Circle().fill(cream).frame(width: w * 0.08)
                    Capsule().fill(cream).frame(width: w * 0.5, height: w * 0.055)
                    UnevenRoundedRectangle(bottomLeadingRadius: w * 0.07, bottomTrailingRadius: w * 0.07)
                        .fill(cream).frame(width: w * 0.42, height: w * 0.28)
                }
                .offset(y: w * 0.03)
            }
        }
        .aspectRatio(1, contentMode: .fit)
    }
}

#if os(macOS)
import AppKit

/// App icon drawn in code (no image files needed).
@MainActor
func makeAppIcon() -> NSImage {
    let size = NSSize(width: 512, height: 512)
    let img = NSImage(size: size)
    img.lockFocus()
    let rect = NSRect(origin: .zero, size: size).insetBy(dx: 40, dy: 40)
    let path = NSBezierPath(roundedRect: rect, xRadius: 96, yRadius: 96)
    NSGradient(colors: [NSColor(red: 0.95, green: 0.42, blue: 0.30, alpha: 1), NSColor(red: 0.74, green: 0.17, blue: 0.14, alpha: 1)])?
        .draw(in: path, angle: -90)
    let cream = NSColor(red: 1, green: 0.95, blue: 0.9, alpha: 1)
    cream.setFill()
    NSBezierPath(roundedRect: NSRect(x: 150, y: 150, width: 212, height: 140), xRadius: 30, yRadius: 30).fill()
    NSBezierPath(roundedRect: NSRect(x: 130, y: 300, width: 252, height: 28), xRadius: 14, yRadius: 14).fill()
    NSBezierPath(ovalIn: NSRect(x: 236, y: 330, width: 40, height: 40)).fill()
    img.unlockFocus()
    return img
}
#endif
