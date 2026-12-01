// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
import Foundation
import SwiftUI

/// A short, silent procession across the content area. The still version shows
/// the same band and pennants without travel, flashing or bouncing.
struct AccomplishmentsParade: View {
    static let duration = 4.0
    let start: Date
    let reduceMotion: Bool

    private let band = ["🚩", "🥁", "🎺", "🎷", "🥁", "🎺", "🚩"]
    private let colors: [Color] = [.accentColor, .pink, .yellow, .teal, .purple, .orange]

    var body: some View {
        GeometryReader { geometry in
            if reduceMotion {
                Group {
                    if geometry.size.width >= 450 { lineup(elapsed: 0) }
                    else { lineup(elapsed: 0, compact: true) }
                }
                .position(x: geometry.size.width / 2, y: geometry.size.height / 2)
            } else {
                TimelineView(.animation(minimumInterval: 1 / 30)) { context in
                    let elapsed = min(Self.duration, max(0, context.date.timeIntervalSince(start)))
                    let progress = elapsed / Self.duration
                    let compact = geometry.size.width < 450
                    let span = compact ? 240.0 : 385.0
                    let x = -span + (geometry.size.width + 2 * span) * progress
                    let y = geometry.size.height * 0.48
                    ZStack {
                        Canvas { canvas, _ in
                            for index in 0..<36 {
                                let phase = Double(index % 12) / 12
                                let origin = x - Double(index) * 6
                                let drop = (elapsed + phase).truncatingRemainder(dividingBy: 1)
                                let position = CGPoint(x: origin + sin(elapsed * 2 + Double(index)) * 35,
                                                       y: y - 82 + drop * (138 + Double(index % 6) * 12))
                                let particle = CGRect(x: position.x, y: position.y,
                                                      width: 5 + Double(index % 4), height: 4 + Double(index % 3))
                                canvas.fill(Path(roundedRect: particle, cornerRadius: 1.5),
                                            with: .color(colors[index % colors.count].opacity(0.9 - drop * 0.6)))
                            }
                        }
                        lineup(elapsed: elapsed, compact: compact)
                            .position(x: x, y: y)
                    }
                }
            }
        }
    }

    private func lineup(elapsed: Double, compact: Bool = false) -> some View {
        let instruments = compact ? Array(band.prefix(5)) : band
        return HStack(spacing: compact ? 4 : 7) {
            ForEach(instruments.indices, id: \.self) { index in
                let beat = elapsed * 11 - Double(index) * 0.8
                Marcher(instrument: instruments[index], uniform: colors[index % colors.count],
                        stride: reduceMotion ? 3 : sin(beat) * 9, compact: compact)
                    .offset(y: reduceMotion ? 0 : -abs(sin(beat)) * 4)
            }
        }
        .fixedSize()
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .background(.regularMaterial, in: Capsule())
        .overlay { Capsule().strokeBorder(Color.accentColor, lineWidth: 2) }
        .shadow(color: .black.opacity(0.17), radius: 8, y: 4)
    }

    private struct Marcher: View {
        let instrument: String
        let uniform: Color
        let stride: Double
        let compact: Bool

        var body: some View {
            Canvas { context, size in
                let scale = size.height / 68
                let center = size.width * 0.42
                func point(_ x: CGFloat, _ y: CGFloat) -> CGPoint {
                    CGPoint(x: center + x * scale, y: y * scale)
                }
                func rect(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) -> CGRect {
                    CGRect(origin: point(x, y), size: CGSize(width: w * scale, height: h * scale))
                }
                // Boots and the two alternating steps.
                for step in [-stride, stride] {
                    var leg = Path()
                    leg.move(to: point(-2, 40))
                    leg.addLine(to: point(step / 2, 52 - abs(step) * 0.15))
                    leg.addLine(to: point(step, 61))
                    leg.addLine(to: point(step + 4, 61))
                    context.stroke(leg, with: .color(.primary),
                                   style: StrokeStyle(lineWidth: 4 * scale, lineCap: .round, lineJoin: .round))
                }
                // Jacket, sash, head and the tall parade cap.
                context.fill(Path(roundedRect: rect(-9, 24, 16, 21), cornerRadius: 4 * scale), with: .color(uniform))
                var sash = Path()
                sash.move(to: point(-5, 27))
                sash.addLine(to: point(4, 40))
                context.stroke(sash, with: .color(.white.opacity(0.9)), lineWidth: 1.65 * scale)
                context.fill(Path(ellipseIn: rect(-8, 13, 14, 15)), with: .color(Color(red: 0.92, green: 0.67, blue: 0.51)))
                context.fill(Path(roundedRect: rect(-9, 5, 16, 11), cornerRadius: 2 * scale), with: .color(uniform))
                context.fill(Path(roundedRect: rect(-10, 14, 20, 3), cornerRadius: scale), with: .color(.primary))
                context.fill(Path(ellipseIn: rect(-6, 1, 4, 7)), with: .color(.yellow))
                var arm = Path()
                arm.move(to: point(2, 30))
                arm.addLine(to: point(10, 33))
                arm.addLine(to: point(15, 30))
                context.stroke(arm, with: .color(uniform),
                               style: StrokeStyle(lineWidth: 4 * scale, lineCap: .round, lineJoin: .round))
                context.draw(Text(instrument).font(.system(size: 18 * scale)), at: point(17, 29))
            }
            .frame(width: compact ? 33 : 47, height: compact ? 57 : 68)
        }
    }

}
