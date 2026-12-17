// SPDX-License-Identifier: GPL-3.0-or-later
import MomentumMobile
import SwiftUI
import UIKit

struct InteractionMotionPresentation: Equatable {
    let duration: TimeInterval
    let pressedScale: CGFloat
    let usesScaleTransition: Bool
    let usesSymbolTransition: Bool

    var animation: Animation { .easeOut(duration: duration) }

    var transition: AnyTransition {
        usesScaleTransition ? .scale(scale: 0.96).combined(with: .opacity) : .opacity
    }
}

enum InteractionMotionPolicy {
    static func presentation(reduceMotion: Bool) -> InteractionMotionPresentation {
        reduceMotion
            ? InteractionMotionPresentation(duration: 0.1, pressedScale: 1,
                                            usesScaleTransition: false, usesSymbolTransition: false)
            : InteractionMotionPresentation(duration: 0.18, pressedScale: 0.96,
                                            usesScaleTransition: true, usesSymbolTransition: true)
    }
}

struct FloatingAddTaskButton: View {
    var voiceHold: VoiceAddButtonInput.Hold?
    @Environment(\.dynamicTypeSize) private var textSize
    let action: () -> Void
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @AppStorage(AccentChoice.preferenceKey) private var selected = AccentChoice.momentum.id
    @State private var pressed = false
    @State private var releaseTask: Task<Void, Never>?

    var body: some View {
        let motion = InteractionMotionPolicy.presentation(reduceMotion: reduceMotion)
        let button = Button(action: activate) {
            // Symbol only. The name lives in the accessibility label, the Large Content
            // Viewer (long-press at accessibility text sizes), and the hover tooltip; the
            // symbol itself follows Dynamic Type, and the hit target never drops below 44 pt.
            Image(systemName: "plus")
                .font(.title2.weight(.semibold))
                .foregroundStyle(AccentTheme.onAccent(AccentChoice.resolve(selected)))
                .frame(minWidth: 26, minHeight: 26)
                .contentShape(Circle())
        }
        .buttonStyle(.borderedProminent)
        .buttonBorderShape(.circle)
        .controlSize(.large)
        .help("Add task")
        .shadow(color: .black.opacity(0.16), radius: 4, x: 0, y: 2)
        .scaleEffect(pressed ? motion.pressedScale : 1)
        .opacity(pressed && reduceMotion ? 0.78 : 1)
        .animation(motion.animation, value: pressed)
        .accessibilityLabel("Add task")
        .accessibilityIdentifier("floating-add-task")
        .onDisappear {
            releaseTask?.cancel()
            pressed = false
        }

        if let voiceHold, !textSize.isAccessibilitySize {
            button.overlay {
                VoiceAddButtonInput(tap: activate, hold: voiceHold)
                    .accessibilityHidden(true)
            }
        } else {
            button.accessibilityShowsLargeContentViewer { Label("Add task", systemImage: "plus") }
        }
    }

    private func activate() {
        releaseTask?.cancel()
        pressed = true
        action()
        releaseTask = Task { @MainActor in
            try? await Task.sleep(for: .milliseconds(90))
            guard !Task.isCancelled else { return }
            pressed = false
        }
    }
}

/// One UIKit control owns both touch paths so a long press cancels its normal
/// touch-up action instead of competing with SwiftUI's Button gesture.
struct VoiceAddButtonInput: UIViewRepresentable {
    struct Hold {
        let start: () -> Void
        let stop: () -> Void
        let cancel: () -> Void
    }

    let tap: () -> Void
    let hold: Hold
    @Environment(\.isEnabled) private var isEnabled

    func makeCoordinator() -> Coordinator { Coordinator(input: self) }

    func makeUIView(context: Context) -> UIButton {
        let button = TouchButton(type: .custom)
        button.isAccessibilityElement = false
        button.addTarget(context.coordinator, action: #selector(Coordinator.tapped), for: .touchUpInside)
        let press = UILongPressGestureRecognizer(target: context.coordinator, action: #selector(Coordinator.pressed))
        press.minimumPressDuration = 0.35
        press.allowableMovement = 12
        press.cancelsTouchesInView = true
        button.addGestureRecognizer(press)
        return button
    }

    func updateUIView(_ button: UIButton, context: Context) {
        context.coordinator.input = self
        button.isEnabled = isEnabled
        button.gestureRecognizers?.forEach { $0.isEnabled = isEnabled }
    }

    final class TouchButton: UIButton {}

    @MainActor final class Coordinator: NSObject {
        var input: VoiceAddButtonInput

        init(input: VoiceAddButtonInput) { self.input = input }

        @objc func tapped() { input.tap() }

        @objc func pressed(_ recognizer: UILongPressGestureRecognizer) {
            switch recognizer.state {
            case .began: input.hold.start()
            case .ended: input.hold.stop()
            case .cancelled: input.hold.cancel()
            default: break
            }
        }
    }
}
