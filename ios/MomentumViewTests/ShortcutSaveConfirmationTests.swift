// SPDX-License-Identifier: GPL-3.0-or-later
import UserNotifications
import XCTest

final class ShortcutSaveConfirmationTests: XCTestCase {
    func testConfirmationIsImmediatePrivateAndDistinctFromReminders() {
        let first = ShortcutSaveConfirmation.request()
        let second = ShortcutSaveConfirmation.request()
        XCTAssertNotEqual(first.identifier, second.identifier)
        XCTAssertNil(first.trigger)
        XCTAssertTrue(first.content.userInfo.isEmpty)
        XCTAssertNil(first.content.badge)
        XCTAssertTrue(ShortcutSaveConfirmation.matches(first))

        let reminder = UNMutableNotificationContent()
        reminder.categoryIdentifier = SystemNotificationCenter.reminderCategory
        XCTAssertFalse(ShortcutSaveConfirmation.matches(
            UNNotificationRequest(identifier: first.identifier, content: reminder, trigger: nil)
        ))
    }
}
