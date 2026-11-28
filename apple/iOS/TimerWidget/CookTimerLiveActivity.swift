import ActivityKit
import SwiftUI
import WidgetKit

@main
struct TimerWidgetBundle: WidgetBundle {
    var body: some Widget {
        CookTimerLiveActivity()
    }
}

private let paprika = Color(red: 0.86, green: 0.25, blue: 0.20)

/// Kitchen timer on the Lock Screen, in StandBy and in the Dynamic Island.
struct CookTimerLiveActivity: Widget {
    var body: some WidgetConfiguration {
        ActivityConfiguration(for: CookTimerAttributes.self) { context in
            LockScreenTimer(context: context)
                .padding(16)
                .activityBackgroundTint(Color.black.opacity(0.55))
                .activitySystemActionForegroundColor(paprika)
        } dynamicIsland: { context in
            DynamicIsland {
                DynamicIslandExpandedRegion(.leading) {
                    Label {
                        Text(context.attributes.label).lineLimit(1)
                    } icon: {
                        Image(systemName: "timer").foregroundStyle(paprika)
                    }
                    .font(.headline)
                }
                DynamicIslandExpandedRegion(.trailing) {
                    Countdown(state: context.state)
                        .font(.title2.monospacedDigit().weight(.semibold))
                        .frame(maxWidth: 110, alignment: .trailing)
                }
                DynamicIslandExpandedRegion(.bottom) {
                    Progress(context: context).tint(paprika)
                }
            } compactLeading: {
                Image(systemName: context.state.finished ? "bell.fill" : "timer").foregroundStyle(paprika)
            } compactTrailing: {
                Countdown(state: context.state)
                    .monospacedDigit()
                    .frame(maxWidth: 52)
            } minimal: {
                Image(systemName: "timer").foregroundStyle(paprika)
            }
            .keylineTint(paprika)
        }
    }
}

private struct LockScreenTimer: View {
    let context: ActivityViewContext<CookTimerAttributes>

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Image(systemName: context.state.finished ? "bell.badge.fill" : "timer")
                    .font(.title2)
                    .foregroundStyle(paprika)
                VStack(alignment: .leading, spacing: 2) {
                    Text(context.attributes.label).font(.headline).lineLimit(1)
                    Text(context.state.finished ? "Fertig!" : (context.state.end == nil ? "Pausiert" : "Läuft"))
                        .font(.caption).foregroundStyle(.secondary)
                }
                Spacer()
                Countdown(state: context.state)
                    .font(.system(size: 34, weight: .semibold).monospacedDigit())
                    .multilineTextAlignment(.trailing)
            }
            Progress(context: context).tint(paprika)
        }
    }
}

private struct Countdown: View {
    let state: CookTimerAttributes.ContentState

    var body: some View {
        if state.finished {
            Text("0:00")
        } else if let end = state.end {
            Text(timerInterval: Date.now...max(end, Date.now), countsDown: true)
        } else {
            Text(Duration.seconds(state.remaining), format: .time(pattern: state.remaining >= 3600 ? .hourMinuteSecond : .minuteSecond))
        }
    }
}

private struct Progress: View {
    let context: ActivityViewContext<CookTimerAttributes>

    var body: some View {
        if let end = context.state.end, !context.state.finished {
            ProgressView(timerInterval: end.addingTimeInterval(-context.attributes.total)...end, countsDown: true) {
                EmptyView()
            } currentValueLabel: {
                EmptyView()
            }
        } else {
            ProgressView(value: context.state.finished ? 0 : context.state.remaining / max(context.attributes.total, 1))
        }
    }
}
