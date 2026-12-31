import Foundation
import CoreGraphics
#if canImport(UIKit)
import UIKit
#elseif canImport(AppKit)
import AppKit
#endif

/// The fade of what stands around the text of a dressed page, its border and its labels, when the
/// reader enlarges the page past the printed size or comes back to it. The surround goes, or comes
/// back, while the text grows from the size it had to its new one. It is interruptible: a turn back
/// starts from where the fade has got to. A renderer asks it once a frame.
struct SurroundFade {
    /// One frame: the surround's `alpha`, the size of the text against its new size (`grown`), the
    /// alpha of its ink, and the size the surround is drawn at against the size it had when the fade
    /// began. `comes` is true when the surround comes back; `began` on the first frame.
    struct Frame: Equatable {
        let alpha: CGFloat, grown: CGFloat, ink: CGFloat, surroundScale: CGFloat
        let comes: Bool, began: Bool
    }

    private struct Seen: Equatable { let page: ObjectIdentifier; let size: CGSize; let shown: Bool; let reflowed: Bool; let unit: CGFloat }
    private var seen: Seen?
    private var start: Double?
    private var from: CGFloat = 0, to: CGFloat = 0, grow: CGFloat = 1

    private static var duration: Double { Double(QvpDefaults.SURROUND_FADE_MS) }

    /// True while a fade begun is not over at `nowMs`.
    func running(_ nowMs: Double) -> Bool { start.map { nowMs - $0 < Self.duration } ?? false }

    /// What this frame draws, or nil when nothing fades. `shown`: the page has a surround in the
    /// layout in hand. `reflowed`: its text is enlarged. `unit`: the points of one page unit on the
    /// screen. `still`: the reader asked for reduced motion.
    mutating func frame(page: ObjectIdentifier, size: CGSize, shown: Bool, reflowed: Bool, unit: CGFloat, nowMs: Double, still: Bool) -> Frame? {
        var began = false
        let last = seen
        seen = Seen(page: page, size: size, shown: shown, reflowed: reflowed, unit: unit)
        if still || last == nil || last?.page != page || last?.size != size { start = nil }
        else if let last, last.shown != shown, last.reflowed != reflowed {
            let at = running(nowMs) ? frameAt(nowMs, began: false) : nil
            from = at?.alpha ?? (last.shown ? 1 : 0)
            to = shown ? 1 : 0
            grow = last.unit * (at?.grown ?? 1) / unit
            start = nowMs; began = true
        }
        guard running(nowMs) else { start = nil; return nil }
        return frameAt(nowMs, began: began)
    }

    private func frameAt(_ nowMs: Double, began: Bool) -> Frame {
        let t = CGFloat(min(1, max(0, (nowMs - (start ?? nowMs)) / Self.duration)))
        let p = 1 - (1 - t) * (1 - t)
        let grown = grow + (1 - grow) * p
        let ink = CGFloat(QvpDefaults.SURROUND_FADE_INK)
        return Frame(alpha: from + (to - from) * p, grown: grown, ink: ink + (1 - ink) * p,
                     surroundScale: to > 0.5 ? grown : grown / grow, comes: to > 0.5, began: began)
    }
}

/// `k` about the point `c`.
func qvpScale(_ k: CGFloat, about c: CGPoint) -> CGAffineTransform {
    CGAffineTransform(a: k, b: 0, c: 0, d: k, tx: c.x * (1 - k), ty: c.y * (1 - k))
}

/// A renderer's `SurroundFade`, with the surround it draws while the fade runs: the one that comes
/// back, or the last one shown, where it stood.
@MainActor
final class QvpSurroundStage {
    private(set) var fade = SurroundFade()
    private var last: (draws: [OrnamentDraw], at: CGAffineTransform) = ([], .identity)
    private var held: (draws: [OrnamentDraw], at: CGAffineTransform) = ([], .identity)

    private static var reducedMotion: Bool {
        #if canImport(UIKit)
        UIAccessibility.isReduceMotionEnabled
        #else
        NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        #endif
    }

    /// `at` takes page units to view points, for a draw with no placement.
    func frame(_ p: QvpPage, layout l: QvpLayout, size: CGSize, viewScale: CGFloat, at: CGAffineTransform, nowMs: Double) -> SurroundFade.Frame? {
        let draws = p.dressInfo() == nil ? [] : p.dressDrawList().filter { $0.placement == nil }
        let f = fade.frame(page: ObjectIdentifier(p), size: size, shown: !draws.isEmpty, reflowed: l.reflowed,
                           unit: viewScale * CGFloat(l.scale), nowMs: nowMs, still: Self.reducedMotion)
        if let f, f.began { held = f.comes ? (draws, at) : last }
        last = (draws, at)
        return f
    }

    /// Paint the surround of one frame into `c`, whose units are view points.
    func paintSurround(_ f: SurroundFade.Frame, in c: CGContext, center: CGPoint) {
        c.saveGState(); defer { c.restoreGState() }
        c.setAlpha(f.alpha)
        c.beginTransparencyLayer(auxiliaryInfo: nil); defer { c.endTransparencyLayer() }
        c.concatenate(qvpScale(f.surroundScale, about: center))
        c.concatenate(held.at)
        for d in held.draws { d.paint(in: c) }
    }
}
