import CoreGraphics

/// Fills the paths of a draw list, each in its colour. The pieces of one cut outline that have one
/// colour go into one fill: filled one by one, two pieces would leave a faint light line along the
/// cut between them. Call `add` for the entries to draw, in the list's order, and `flush` before
/// the transform changes and at the end.
final class QvpInkFiller {
    /// Fills one path in a colour (nil: the colour already set), by the even-odd rule or not.
    private let fill: (CGPath, UInt32?, Bool) -> Void
    // one entry per colour of the outline at hand
    private var fills: [(color: UInt32?, path: CGPath, evenOdd: Bool)] = []
    private var last = -1

    init(fill: @escaping (CGPath, UInt32?, Bool) -> Void) { self.fill = fill }

    /// Path `i` of `page`, built as `path`.
    func add(_ page: QvpPage, _ i: Int, _ path: CGPath, _ color: UInt32?) {
        if !joins(page, i) { flush() }
        last = i
        guard let at = fills.firstIndex(where: { $0.color == color }) else {
            fills.append((color, path, page.pathEvenOdd(i)))
            return
        }
        let joined = CGMutablePath()
        joined.addPath(fills[at].path)
        joined.addPath(path)
        fills[at].path = joined
    }

    /// Whether path `i` is a later piece of the outline the last path was cut from.
    private func joins(_ page: QvpPage, _ i: Int) -> Bool {
        last >= 0 && i > last && ((last + 1)...i).allSatisfy { page.pathContinues($0) }
    }

    func flush() {
        for f in fills { fill(f.path, f.color, f.evenOdd) }
        fills.removeAll(keepingCapacity: true)
    }
}
