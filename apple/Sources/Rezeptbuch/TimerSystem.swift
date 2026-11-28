import Foundation
import SwiftUI

#if os(iOS) && canImport(ActivityKit)
import ActivityKit
import UserNotifications

/// Kitchen timers on the Lock Screen and in the Dynamic Island (Live Activities),
/// plus a notification when a timer rings while the app is in the background.
extension TimerStore {
    func liveActivityChanged(_ t: CookTimer) {
        let state = CookTimerAttributes.ContentState(end: t.end, remaining: t.left(at: .now), finished: t.finished)
        let content = ActivityContent(state: state, staleDate: t.end.map { $0.addingTimeInterval(600) })
        if let activity = Activity<CookTimerAttributes>.activities.first(where: { $0.attributes.timerID == t.id.uuidString }) {
            let alert = t.finished ? AlertConfiguration(title: "\(t.label)", body: "Timer abgelaufen", sound: .default) : nil
            Task { await activity.update(content, alertConfiguration: alert) }
        } else if !t.finished, ActivityAuthorizationInfo().areActivitiesEnabled {
            let attributes = CookTimerAttributes(timerID: t.id.uuidString, label: t.label, total: t.total)
            _ = try? Activity.request(attributes: attributes, content: content, pushType: nil)
        }
        Self.scheduleNotification(for: t)
    }

    func liveActivityEnded(_ id: UUID) {
        for activity in Activity<CookTimerAttributes>.activities where activity.attributes.timerID == id.uuidString {
            Task { await activity.end(nil, dismissalPolicy: .immediate) }
        }
        UNUserNotificationCenter.current().removePendingNotificationRequests(withIdentifiers: [id.uuidString])
    }

    private static func scheduleNotification(for t: CookTimer) {
        let center = UNUserNotificationCenter.current()
        center.removePendingNotificationRequests(withIdentifiers: [t.id.uuidString])
        guard let end = t.end, end.timeIntervalSinceNow > 1 else { return }
        center.requestAuthorization(options: [.alert, .sound, .badge]) { granted, _ in
            guard granted else { return }
            let content = UNMutableNotificationContent()
            content.title = t.label
            content.body = "Timer abgelaufen"
            content.sound = .default
            content.interruptionLevel = .timeSensitive
            let trigger = UNTimeIntervalNotificationTrigger(timeInterval: end.timeIntervalSinceNow, repeats: false)
            center.add(UNNotificationRequest(identifier: t.id.uuidString, content: content, trigger: trigger))
        }
    }
}

/// Show timer notifications as banners even while the app is open.
final class NotificationPresenter: NSObject, UNUserNotificationCenterDelegate {
    static let shared = NotificationPresenter()
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
        [.banner, .sound]
    }
}
#else
extension TimerStore {
    func liveActivityChanged(_ t: CookTimer) {}
    func liveActivityEnded(_ id: UUID) {}
}
#endif

/// Opens the cooking view: its own window on the Mac, full screen on iPhone/iPad.
struct CookButton<Label: View>: View {
    @Environment(AppModel.self) private var model
    #if os(macOS)
    @Environment(\.openWindow) private var openWindow
    #endif
    let uid: String
    @ViewBuilder let label: () -> Label

    var body: some View {
        Button {
            #if os(macOS)
            openWindow(id: "cook", value: uid)
            #else
            model.cooking = uid
            #endif
        } label: { label() }
    }
}
