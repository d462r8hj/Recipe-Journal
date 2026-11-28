import SwiftUI
import Vision
#if os(iOS)
import VisionKit
#endif

/// What a scan / photo / copied text should become.
enum ScanTarget {
    case recipe, groceries
}

/// On-device text recognition (Vision), German and English.
enum TextRecognizer {
    static func recognize(_ images: [CGImage]) async -> String {
        await withCheckedContinuation { cont in
            DispatchQueue.global(qos: .userInitiated).async {
                var pages: [String] = []
                for img in images {
                    let request = VNRecognizeTextRequest()
                    request.recognitionLevel = .accurate
                    request.usesLanguageCorrection = true
                    request.recognitionLanguages = ["de-DE", "en-US"]
                    try? VNImageRequestHandler(cgImage: img).perform([request])
                    let lines = (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }
                    pages.append(lines.joined(separator: "\n"))
                }
                cont.resume(returning: pages.joined(separator: "\n\n"))
            }
        }
    }
}

extension AppModel {
    /// Scanned pages or photos -> recipe draft in the editor (or items on the shopping list).
    func handleScanned(_ images: [PlatformImage]) {
        guard !images.isEmpty else { return }
        busy = String(localized: "Text wird erkannt …")
        let target = scanTarget
        Task {
            let text = await TextRecognizer.recognize(images.compactMap(\.cgImageForVision))
            busy = nil
            guard !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                say("Kein Text erkannt")
                return
            }
            switch target {
            case .recipe: recipeFromText(text, photo: nil)
            case .groceries: groceriesFromText(text)
            }
        }
    }

    /// Like the original's "Kopierten Text extrahieren".
    func recipeFromClipboard() {
        guard let text = Platform.pasteboardText, !text.isEmpty else {
            say("Die Zwischenablage enthält keinen Text")
            return
        }
        if text.hasPrefix("http"), let url = URL(string: text.trimmingCharacters(in: .whitespacesAndNewlines)) {
            browserURL = url
            section = .browser
            return
        }
        recipeFromText(text, photo: nil)
    }

    func recipeFromText(_ text: String, photo: Data?) {
        guard var r = try? Core.decode(Recipe.self, ["cmd": "parse_text", "text": text]) else { return }
        r.created = Self.stamp()
        if let photo {
            r.photoData = photo.base64EncodedString()
            r.photo = UUID().uuidString + ".jpg"
        }
        editing = r
        say("Bitte prüfen: Titel, Zutaten und Schritte wurden erkannt")
    }

    func groceriesFromText(_ text: String) {
        let names = (try? Core.decode([String].self, ["cmd": "list_items", "text": text])) ?? []
        guard let li = groceries.firstIndex(where: { $0.id == selectedList }) ?? groceries.indices.first else { return }
        for line in names {
            let (q, rest) = quantity(line)
            let name = rest.isEmpty ? line : rest
            groceries[li].items.append(GroceryItem(name: name, quantity: q, aisle: aisle(for: name)))
        }
        saveDoc("groceries")
        say("\(names.count) Artikel aus dem Scan übernommen")
    }

    func startScan(_ target: ScanTarget) {
        scanTarget = target
        scannerShown = true
    }
}

#if os(iOS)
/// System document camera (edge detection, perspective correction, multiple pages).
struct DocumentScannerView: UIViewControllerRepresentable {
    let onFinish: ([UIImage]) -> Void

    static var isAvailable: Bool { VNDocumentCameraViewController.isSupported }

    func makeUIViewController(context: Context) -> VNDocumentCameraViewController {
        let vc = VNDocumentCameraViewController()
        vc.delegate = context.coordinator
        return vc
    }

    func updateUIViewController(_ vc: VNDocumentCameraViewController, context: Context) {}

    func makeCoordinator() -> Coordinator { Coordinator(onFinish: onFinish) }

    final class Coordinator: NSObject, VNDocumentCameraViewControllerDelegate {
        let onFinish: ([UIImage]) -> Void
        init(onFinish: @escaping ([UIImage]) -> Void) { self.onFinish = onFinish }

        func documentCameraViewController(_ controller: VNDocumentCameraViewController, didFinishWith scan: VNDocumentCameraScan) {
            onFinish((0..<scan.pageCount).map { scan.imageOfPage(at: $0) })
        }

        func documentCameraViewControllerDidCancel(_ controller: VNDocumentCameraViewController) { onFinish([]) }

        func documentCameraViewController(_ controller: VNDocumentCameraViewController, didFailWithError error: Error) { onFinish([]) }
    }
}
#endif
