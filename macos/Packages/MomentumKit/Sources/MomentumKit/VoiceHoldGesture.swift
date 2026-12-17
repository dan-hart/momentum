// SPDX-License-Identifier: GPL-3.0-or-later
import SwiftUI

public struct VoiceHoldGesture: ViewModifier {
    @Environment(\.dynamicTypeSize) private var textSize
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
        #if os(iOS)
        // At accessibility sizes the existing Large Content Viewer owns the hold.
        if enabled && !textSize.isAccessibilitySize {
            content.gesture(NativeVoiceHold(start: start, stop: stop, cancel: cancel))
        } else {
            content
        }
        #else
        if enabled {
            content.gesture(NativeVoiceHold(start: start, stop: stop, cancel: cancel))
        } else {
            content
        }
        #endif
    }
}

#if os(iOS)
private struct NativeVoiceHold: UIGestureRecognizerRepresentable {
    let start: () -> Void
    let stop: () -> Void
    let cancel: () -> Void

    func makeUIGestureRecognizer(context: Context) -> UILongPressGestureRecognizer {
        let recognizer = UILongPressGestureRecognizer()
        recognizer.minimumPressDuration = 0.35
        recognizer.allowableMovement = 12
        recognizer.cancelsTouchesInView = true
        return recognizer
    }

    func handleUIGestureRecognizerAction(_ recognizer: UILongPressGestureRecognizer, context: Context) {
        switch recognizer.state {
        case .began: start()
        case .ended: stop()
        case .cancelled: cancel()
        default: break
        }
    }
}
#elseif os(macOS)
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
