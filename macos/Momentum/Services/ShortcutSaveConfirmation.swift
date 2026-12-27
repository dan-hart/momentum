// SPDX-License-Identifier: GPL-3.0-or-later
import AppIntents
import Foundation
import UserNotifications

/// Separate from Create Task so reporting a save can never delay or undo it.
struct NotifyTaskAddedIntent: AppIntent {
    static let title: LocalizedStringResource = "Notify Task Added"
    static let description = IntentDescription("After Create Task, show a confirmation that opens Momentum when tapped. Returns false if Momentum could not post it.")
    #if os(iOS)
    static var authenticationPolicy: IntentAuthenticationPolicy { .requiresAuthentication }
    #endif
    static var supportedModes: IntentModes { .background }

    @MainActor func perform() async throws -> some IntentResult & ReturnsValue<Bool> {
        .result(value: await ShortcutSaveConfirmation.post())
    }
}

enum ShortcutSaveConfirmation {
    static let category = "momentum.notification.shortcut-save.v1"

    static func matches(_ request: UNNotificationRequest) -> Bool {
        request.content.categoryIdentifier == category
    }

    static func request() -> UNNotificationRequest {
        let content = UNMutableNotificationContent()
        content.title = "Momentum"
        // Don't expose a task title or the shared URL on the lock screen.
        content.body = String(localized: "Task added to Momentum.")
        content.categoryIdentifier = category
        return UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)
    }

    static func post() async -> Bool {
        let center = UNUserNotificationCenter.current()
        let settings = await center.notificationSettings()
        // Don't interrupt a background save with a permission prompt.
        guard settings.alertSetting == .enabled || settings.notificationCenterSetting == .enabled else {
            return false
        }
        do {
            try await center.add(request())
            return true
        } catch {
            return false
        }
    }
}
