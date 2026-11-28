import Observation
import SwiftUI

struct CookTimer: Identifiable, Hashable {
    let id = UUID()
    var label: String
    var total: TimeInterval
    var end: Date?            // running
    var pausedLeft: TimeInterval?
    var finished = false

    func left(at now: Date) -> TimeInterval {
        if let end { return max(0, end.timeIntervalSince(now)) }
        return pausedLeft ?? total
    }
}

/// Kitchen timers shown in the sidebar and in the cooking view.
@MainActor @Observable
final class TimerStore {
    var timers: [CookTimer] = []
    private var ticker: Task<Void, Never>?

    func start(_ label: String, seconds: Int) {
        let t = CookTimer(label: label, total: TimeInterval(seconds), end: Date().addingTimeInterval(TimeInterval(seconds)))
        timers.append(t)
        liveActivityChanged(t)
        ensureTicker()
    }

    func toggle(_ id: UUID) {
        guard let i = timers.firstIndex(where: { $0.id == id }) else { return }
        if let end = timers[i].end {
            timers[i].pausedLeft = max(0, end.timeIntervalSinceNow)
            timers[i].end = nil
        } else if !timers[i].finished {
            timers[i].end = Date().addingTimeInterval(timers[i].pausedLeft ?? timers[i].total)
            timers[i].pausedLeft = nil
            ensureTicker()
        }
        liveActivityChanged(timers[i])
    }

    func remove(_ id: UUID) {
        timers.removeAll { $0.id == id }
        liveActivityEnded(id)
    }

    private func ensureTicker() {
        guard ticker == nil else { return }
        ticker = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .milliseconds(500))
                guard let self else { return }
                let now = Date()
                for i in self.timers.indices where !self.timers[i].finished {
                    if let end = self.timers[i].end, end <= now {
                        self.timers[i].finished = true
                        self.timers[i].end = nil
                        self.timers[i].pausedLeft = 0
                        Platform.timerFinishedAlert()
                        self.liveActivityChanged(self.timers[i])
                    }
                }
                if !self.timers.contains(where: { $0.end != nil }) {
                    self.ticker = nil
                    return
                }
            }
        }
    }
}

func formatClock(_ t: TimeInterval) -> String {
    let s = Int(t.rounded(.up))
    let h = s / 3600, m = (s % 3600) / 60, sec = s % 60
    return h > 0 ? String(format: "%d:%02d:%02d", h, m, sec) : String(format: "%d:%02d", m, sec)
}

/// One running timer as a compact glass pill.
struct TimerPill: View {
    @Environment(AppModel.self) private var model
    let timer: CookTimer
    var large = false

    var body: some View {
        TimelineView(.periodic(from: .now, by: 0.5)) { ctx in
            let left = timer.left(at: ctx.date)
            HStack(spacing: 8) {
                ZStack {
                    Circle().stroke(.quaternary, lineWidth: 3)
                    Circle()
                        .trim(from: 0, to: timer.total > 0 ? left / timer.total : 0)
                        .stroke(timer.finished ? Color.red : Color.accentColor, style: StrokeStyle(lineWidth: 3, lineCap: .round))
                        .rotationEffect(.degrees(-90))
                }
                .frame(width: large ? 26 : 16, height: large ? 26 : 16)
                VStack(alignment: .leading, spacing: 0) {
                    (timer.finished ? Text("Fertig!") : Text(verbatim: formatClock(left)))
                        .font(large ? .title3.monospacedDigit().weight(.semibold) : .callout.monospacedDigit().weight(.medium))
                        .foregroundStyle(timer.finished ? .red : .primary)
                    Text(timer.label).font(.caption).foregroundStyle(.secondary).lineLimit(1)
                }
                Spacer(minLength: 4)
                Button { model.timers.toggle(timer.id) } label: {
                    Image(systemName: timer.end == nil ? "play.fill" : "pause.fill")
                }
                .buttonStyle(.borderless)
                .disabled(timer.finished)
                Button { model.timers.remove(timer.id) } label: { Image(systemName: "xmark") }
                    .buttonStyle(.borderless)
            }
            .padding(.horizontal, 10)
            .padding(.vertical, large ? 8 : 5)
            .glassEffect(timer.finished ? .regular.tint(.red.opacity(0.35)) : .regular, in: .capsule)
        }
    }
}

/// "Timer hinzufügen" popover.
struct AddTimerView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var minutes = 10
    @State private var label = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Neuer Timer").font(.headline)
            TextField("Bezeichnung (z. B. Nudeln)", text: $label)
                .textFieldStyle(.roundedBorder)
            Stepper(value: $minutes, in: 1...600) {
                Text("\(minutes) Minuten").monospacedDigit()
            }
            HStack {
                ForEach([3, 5, 10, 15, 30, 60], id: \.self) { m in
                    Button("\(m)") { minutes = m }.buttonStyle(.glass).controlSize(.small)
                }
            }
            HStack {
                Spacer()
                Button("Starten") {
                    model.timers.start(label.isEmpty ? "Timer" : label, seconds: minutes * 60)
                    dismiss()
                }
                .buttonStyle(.glassProminent)
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(16)
        .frame(width: 300)
    }
}
