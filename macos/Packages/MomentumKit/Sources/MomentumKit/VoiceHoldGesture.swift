// SPDX-License-Identifier: GPL-3.0-or-later
import SwiftUI

#if os(macOS)

public struct VoiceHoldGesture: ViewModifier {
    let enabled: Bool
    let start: () -> Void
    let stop: () -> Void
    let cancel: () -> Void

    public init(enabled: Bool, start: @escaping () -> Void, stop: @escaping () -> Void, cancel: @escaping () -> Void) {
        self.enabled = enabled
        self.start = start
        self.stop = stop
        self.cancel = cancel
    }

    public func body(content: Content) -> some View {
        if enabled {
            content.gesture(NativeVoiceHold(start: start, stop: stop, cancel: cancel))
        } else {
            content
        }
    }
}

private struct NativeVoiceHold: NSGestureRecognizerRepresentable {
    let start: () -> Void
    let stop: () -> Void
    let cancel: () -> Void

    func makeNSGestureRecognizer(context: Context) -> NSPressGestureRecognizer {
        let recognizer = NSPressGestureRecognizer()
        recognizer.minimumPressDuration = 0.35
        recognizer.allowableMovement = 12
        return recognizer
    }

    func handleNSGestureRecognizerAction(_ recognizer: NSPressGestureRecognizer, context: Context) {
        switch recognizer.state {
        case .began: start()
        case .ended: stop()
        case .cancelled: cancel()
        default: break
        }
    }
}
#endif
