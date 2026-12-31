// A range of complete ayahs, or a surah's basmalah, laid out on rows away from its page, over the
// C ABI in qvp.h.
// The engine measures and places every word; this file marshals the calls. See docs/API.md.
import Foundation
import CoreGraphics
import QvpFFI

/// Where the rows of a passage start.
public enum QvpPassageAlign: UInt8, Sendable {
    /// At the right edge, as Arabic text starts.
    case right = 0
    /// In the middle of the width.
    case center = 1
    /// Across the width: every row but the last opens its word gaps until it reaches both edges,
    /// never past `QvpPassageSpec.maxStretch`. What is left over is split between the two sides,
    /// so the last row, a one-word row and a capped row are centred.
    case justified = 2
}

/// What a layout of a passage asks for. Lengths are layout points.
public struct QvpPassageSpec: Equatable, Sendable {
    /// The width of the rows. Zero or less puts the whole passage on one row, as wide as it is.
    public var width: Float
    /// Layout points per page unit. It shrinks only when one word and its signs are wider than
    /// the rows. To size a passage by its printed line, divide by `QvpPassage.lineSpacing`.
    public var scale: Float
    /// The distance between two rows' baselines, as a multiple of the printed one. At least 1.
    public var lineSpacing: Float
    /// The empty margin on every side.
    public var padding: Float
    /// Where each row starts.
    public var align: QvpPassageAlign
    /// The most rows to show. Zero shows every row.
    public var maxRows: Int
    /// After a cut, place the medallion of the passage's last ayah after the ellipsis.
    public var keepAyahMark: Bool
    /// The width that the host needs for its ellipsis after a cut.
    public var ellipsisWidth: Float
    /// How far a justified row's gaps may open, as a multiple of the passage's usual air between
    /// two words. A negative value lifts the cap.
    public var maxStretch: Float
    /// Lay the words out with no ayah medallions, and no room kept for them. A division mark and a
    /// sajdah sign stay. `QvpPassage(ayahMarkOf:surah:pages:)` gives the medallion of an ayah alone.
    public var omitAyahMarks: Bool

    /// Make a spec; the defaults put the passage on one row at the printed size.
    public init(width: Float = 0, scale: Float = 1, lineSpacing: Float = 1, padding: Float = 2, align: QvpPassageAlign = .right,
                maxRows: Int = 0, keepAyahMark: Bool = false, ellipsisWidth: Float = 0,
                maxStretch: Float = QvpDefaults.REFLOW_MAX_STRETCH, omitAyahMarks: Bool = false) {
        self.width = width; self.scale = scale; self.lineSpacing = lineSpacing; self.padding = padding; self.align = align
        self.maxRows = maxRows; self.keepAyahMark = keepAyahMark; self.ellipsisWidth = ellipsisWidth
        self.maxStretch = maxStretch; self.omitAyahMarks = omitAyahMarks
    }
}

/// One row of a laid-out passage, in layout points.
public struct QvpPassageRow: Equatable {
    /// The box of the row's ink, and the height its words sit on.
    public let x0: Float, y0: Float, x1: Float, y1: Float, baseline: Float
}

/// One word of a laid-out passage with the signs that go with it, in layout points.
public struct QvpPassageWord: Equatable {
    /// The word's key and the page it is printed on.
    public let surah: Int, ayah: Int, word: Int, page: Int
    /// The row the word is on, from 0.
    public let row: Int
    /// The box of the word and its signs.
    public let x0: Float, y0: Float, x1: Float, y1: Float
    /// The box of the word alone, without its signs: the word that closes an ayah leaves its
    /// medallion out. An underline under the word reads this box.
    public let wordX0: Float, wordY0: Float, wordX1: Float, wordY1: Float
    /// The word's key, `surah:ayah:word`, as Kotlin's `QvpPassageWord.wordKey`.
    public var wordKey: String { "\(surah):\(ayah):\(word)" }
}

/// The bounds of one ayah that a layout shows, in layout points.
public struct QvpPassageAyah: Equatable {
    /// The ayah, and the box of its shown words.
    public let surah: Int, ayah: Int, x0: Float, y0: Float, x1: Float, y1: Float
}

/// One path that a passage layout draws: its page, its index on that page, and which of
/// `QvpPassageLayout.placements` it goes under.
public struct QvpPassageDraw: Equatable {
    /// The page number. Draw the path with that page's geometry (`QvpPage.buildPaths()`).
    public let page: Int
    /// The path's index on its page.
    public let path: Int
    /// The index of its placement.
    public let placement: Int
}

/// A laid-out passage. A point `(x, y)` of a path draws at
/// `scale · (kx · x + dx), scale · (ky · y + dy)`, with the path's placement.
public struct QvpPassageLayout: Equatable {
    /// The size of the layout, padding included, and the scale it was laid out at.
    public let width: Float, height: Float, scale: Float
    /// The distance between two rows' baselines, page units, before a row moves down for its ink.
    public let lineSpacing: Float
    /// The rows, top to bottom.
    public let rows: [QvpPassageRow]
    /// The words shown, in reading order.
    public let words: [QvpPassageWord]
    /// The ayahs with at least one word shown.
    public let ayahs: [QvpPassageAyah]
    /// Every path to draw, in drawing order.
    public let draws: [QvpPassageDraw]
    /// What `QvpPassageDraw.placement` indexes.
    public let placements: [QvpPlacement]
    /// The layout shows fewer words than the passage has.
    public let isTruncated: Bool
    /// Where the host draws its ellipsis after a cut: from the last row's top to its baseline.
    public let ellipsis: CGRect?
    /// A dressed passage's medallions (`QvpPassage.dress`): paint them behind the ink, each
    /// under the placement its `OrnamentDraw.placement` indexes. Empty when the passage is not
    /// dressed.
    public let ornaments: [OrnamentDraw]

    /// Fill the layout into `ctx` with its top-left corner at (`x`, `y`), in the context's fill
    /// colour. `pages` maps a page number to the open page the passage was loaded from, which
    /// holds the outlines. Throws `QvpError.missingPage`, with nothing drawn,
    /// when a page is not in the map or is closed: an excerpt is never shown with words left out. The
    /// ellipsis after a cut is the host's to draw, at `ellipsis`.
    ///
    /// `draws` replaces the layout's own list: pass `QvpPassage.styledDrawList(pages:)` with
    /// `pageColors` true to fill each path in its page's colour (`QvpPage.colors()`), so the
    /// letters the pages colour show in the passage. Without `pageColors` every path takes the
    /// context's fill colour.
    ///
    /// A dressed passage's medallions (`ornaments`) are painted first, behind the ink, in their
    /// own colours. The context's fill colour is kept for the ink.
    public func draw(in ctx: CGContext, pages: [Int: QvpPage], x: CGFloat = 0, y: CGFloat = 0,
                     draws: [QvpPassageDraw]? = nil, pageColors: Bool = false) throws {
        let s = CGFloat(scale)
        // A point p of a path lands at scale · (k · p + d): the placement first, then the scale.
        func transform(_ placement: Int) -> CGAffineTransform {
            let q = placement < placements.count ? placements[placement] : .identity
            return CGAffineTransform(a: s * CGFloat(q.kx), b: 0, c: 0, d: s * CGFloat(q.ky),
                                     tx: x + s * CGFloat(q.dx), ty: y + s * CGFloat(q.dy))
        }
        // an excerpt is never shown with words left out: every page is there before anything is drawn
        var seen = -1
        for d in draws ?? self.draws where d.page != seen {
            seen = d.page
            if pages[seen]?.isOpen != true { throw QvpError.missingPage }
        }
        for o in ornaments {
            guard let placement = o.placement else { continue }
            ctx.saveGState()
            ctx.concatenate(transform(placement))
            o.paint(in: ctx)
            ctx.restoreGState()
        }
        var cur = -1
        var colors: [Int: [UInt32]] = [:]
        var drawn = -1
        let filler = QvpInkFiller { path, col, evenOdd in
            if let col { ctx.setFillColor(QvpColor.cgColor(col)) }
            ctx.addPath(path); ctx.fillPath(using: evenOdd ? .evenOdd : .winding)
        }
        ctx.saveGState()
        for d in draws ?? self.draws {
            let page = pages[d.page]!
            // a fill ends with its page and its placement
            if d.page != drawn || d.placement != cur { filler.flush() }
            drawn = d.page
            if d.placement != cur {
                ctx.restoreGState(); ctx.saveGState()
                ctx.concatenate(transform(d.placement))
                cur = d.placement
            }
            let paths = page.buildPaths()
            guard d.path < paths.count else { continue }
            var color: UInt32?
            if pageColors {
                let c = colors[d.page] ?? page.colors()
                colors[d.page] = c
                if d.path < c.count { color = c[d.path] }
            }
            filler.add(page, d.path, paths[d.path], color)
        }
        filler.flush()
        ctx.restoreGState()
    }
}

/// One ayah of a passage, with its text from the page's own word records.
public struct QvpPassageText: Equatable {
    /// The ayah and its text.
    public let surah: Int, ayah: Int, text: String
}

/// A contiguous range of complete ayahs, ready to lay out at any width. It copies what it
/// needs from its pages, so the pages can be closed after it is made.
public final class QvpPassage {
    private var h: OpaquePointer?

    /// The ayahs in reading order.
    public let ayahs: [QvpPassageText]
    /// The printed line spacing of the passage's first word, in page units. Every word of the
    /// passage has that size.
    public let lineSpacing: Float
    /// The last layout.
    public private(set) var currentLayout: QvpPassageLayout?

    /// Load the ayahs `from` to `to` of `surah` from the pages that print them, in any order.
    /// Throws when an ayah is missing or incomplete, a page is given twice, or the range has more
    /// than 4,096 words.
    public convenience init(pages: [QvpPage], surah: Int, from: Int, to: Int? = nil) throws {
        let to = to ?? from
        // Every engine call on a closed page traps; the engine checks the range itself.
        guard pages.allSatisfy(\.isOpen), (1...Int(UInt16.max)).contains(surah), (1...Int(UInt16.max)).contains(from),
              (1...Int(UInt16.max)).contains(to) else { throw QvpError.badPassage }
        let handles: [OpaquePointer?] = pages.map { $0.p }
        let h = handles.withUnsafeBufferPointer {
            qvp_passage_load($0.baseAddress, UInt32(truncatingIfNeeded: $0.count), UInt32(clamping: surah), UInt32(clamping: from), UInt32(clamping: to))
        }
        guard let h else { throw QvpError.badPassage }
        self.init(h, surah: surah, from: from)
    }

    /// Load the basmalah printed above `surah` from whichever of the pages prints it. It lays out
    /// as one piece on one row and has no ayahs and no words; its line spacing is its page's, so
    /// it is sized by the printed line as an ayah is. Throws for surah 1, whose basmalah is its
    /// first ayah, for surah 9, which has none, and when no page given prints it.
    public convenience init(basmalahOf surah: Int, pages: [QvpPage]) throws {
        guard pages.allSatisfy(\.isOpen), (1...Int(UInt16.max)).contains(surah) else { throw QvpError.badPassage }
        let handles: [OpaquePointer?] = pages.map { $0.p }
        let h = handles.withUnsafeBufferPointer {
            qvp_passage_load_basmalah($0.baseAddress, UInt32(truncatingIfNeeded: $0.count), UInt32(clamping: surah))
        }
        guard let h else { throw QvpError.badPassage }
        self.init(h, surah: surah, from: 1)
    }

    /// Load the medallion that closes ayah `ayah` of `surah` from whichever of the pages prints it.
    /// It lays out as one piece on one row and has no ayahs and no words. It sits on the baseline
    /// of the line its ayah ends on, so at the scale of the ayah's own layout it has the size it has
    /// after the ayah's last word. Lay the ayah out with `QvpPassageSpec.omitAyahMarks` to show it
    /// apart. It is the page's printed medallion, or the design `dress(_:_:)` puts on it. Throws
    /// when no page given prints it.
    public convenience init(ayahMarkOf ayah: Int, surah: Int, pages: [QvpPage]) throws {
        guard pages.allSatisfy(\.isOpen), (1...Int(UInt16.max)).contains(surah), (1...Int(UInt16.max)).contains(ayah)
        else { throw QvpError.badPassage }
        let handles: [OpaquePointer?] = pages.map { $0.p }
        let h = handles.withUnsafeBufferPointer {
            qvp_passage_load_ayah_mark($0.baseAddress, UInt32(truncatingIfNeeded: $0.count), UInt32(clamping: surah),
                                       UInt32(clamping: ayah))
        }
        guard let h else { throw QvpError.badPassage }
        self.init(h, surah: surah, from: ayah)
    }

    private init(_ h: OpaquePointer, surah: Int, from: Int) {
        self.h = h
        ayahs = (0..<Int(qvp_passage_ayah_count(h))).map { i in
            var s = QvpStr(); qvp_passage_ayah_text(h, UInt32(truncatingIfNeeded: i), &s)
            return QvpPassageText(surah: surah, ayah: from + i, text: s.string)
        }
        lineSpacing = qvp_passage_line_spacing(h)
    }
    deinit { close() }
    /// Free the native passage. A second call does nothing.
    public func close() { if let p = h { qvp_passage_free(p); h = nil } }
    /// False once `close()` has run.
    public var isOpen: Bool { h != nil }
    /// The engine handle. Internal: the wrapper marshals through it, no app ever sees it.
    /// A call on a closed passage stops the program with the fatal error `QvpPassage is closed`.
    var p: OpaquePointer { guard let h else { fatalError("QvpPassage is closed") }; return h }

    /// Lay the passage out. `nil` when the spec is out of range; the last layout then stays.
    @discardableResult
    public func layout(_ spec: QvpPassageSpec) -> QvpPassageLayout? {
        let p = self.p
        guard spec.maxRows >= 0 else { return nil }
        var s = QvpFFI.QvpPassageSpec(struct_size: UInt32(MemoryLayout<QvpFFI.QvpPassageSpec>.stride), width: spec.width, scale: spec.scale, line_spacing: spec.lineSpacing, padding: spec.padding,
                                       align: spec.align.rawValue, keep_ayah_mark: spec.keepAyahMark ? 1 : 0,
                                       omit_ayah_marks: spec.omitAyahMarks ? 1 : 0, _pad: (0),
                                       max_rows: UInt32(truncatingIfNeeded: spec.maxRows), ellipsis_width: spec.ellipsisWidth, max_stretch: spec.maxStretch)
        var out = QvpFFI.QvpPassageLayout()
        guard qvp_passage_layout(p, &s, &out) != 0 else { return nil }
        let rows: [QvpFFI.QvpPassageRow] = collect(max(1, Int(out.n_rows))) { o, c in qvp_passage_rows(p, o, c) }
        let words: [QvpFFI.QvpPassageWord] = collect(max(1, Int(out.n_words))) { o, c in qvp_passage_words(p, o, c) }
        let ayahs: [QvpFFI.QvpPassageAyah] = collect(max(1, Int(out.n_ayahs))) { o, c in qvp_passage_ayahs(p, o, c) }
        let draws: [UInt32] = collect(max(3, Int(out.n_draws) * 3)) { o, c in qvp_passage_draw_list(p, o, c / 3) * 3 }
        let placements: [Float] = collect(64) { o, c in qvp_passage_placements(p, o, c / 4) * 4 }
        let layout = QvpPassageLayout(
            width: out.width, height: out.height, scale: out.scale, lineSpacing: out.line_spacing,
            rows: rows.map { QvpPassageRow(x0: $0.x0, y0: $0.y0, x1: $0.x1, y1: $0.y1, baseline: $0.baseline) },
            words: words.map { QvpPassageWord(surah: Int($0.surah), ayah: Int($0.ayah), word: Int($0.word), page: Int($0.page), row: Int($0.row),
                                              x0: $0.x0, y0: $0.y0, x1: $0.x1, y1: $0.y1,
                                              wordX0: $0.word_x0, wordY0: $0.word_y0, wordX1: $0.word_x1, wordY1: $0.word_y1) },
            ayahs: ayahs.map { QvpPassageAyah(surah: Int($0.surah), ayah: Int($0.ayah), x0: $0.x0, y0: $0.y0, x1: $0.x1, y1: $0.y1) },
            draws: stride(from: 0, to: draws.count, by: 3).map { QvpPassageDraw(page: Int(draws[$0]), path: Int(draws[$0 + 1]), placement: Int(draws[$0 + 2])) },
            placements: stride(from: 0, to: placements.count, by: 4).map {
                QvpPlacement(dx: placements[$0], dy: placements[$0 + 1], kx: placements[$0 + 2], ky: placements[$0 + 3])
            },
            isTruncated: out.is_truncated != 0,
            ellipsis: out.is_truncated != 0
                ? CGRect(x: CGFloat(out.ellipsis_x0), y: CGFloat(out.ellipsis_y0),
                         width: CGFloat(out.ellipsis_x1 - out.ellipsis_x0), height: CGFloat(out.ellipsis_y1 - out.ellipsis_y0))
                : nil,
            ornaments: dressDrawList())
        currentLayout = layout
        return layout
    }

    /// The paths of the set the passage wears.
    private var wornPaths: OrnamentPaths?

    /// The medallions of a dressed passage's last layout.
    private func dressDrawList() -> [OrnamentDraw] {
        guard let paths = wornPaths else { return [] }
        let p = self.p
        var d = QvpDressDraws()
        qvp_passage_dress_draw_list(p, &d)
        return ornamentDraws(d, paths) { qvp_passage_dress_outline(p, $0, $1) }
    }

    /// Put the ayah medallion of another mushaf on the passage, as `QvpPage.dress(_:_:)` puts it
    /// on a page. It takes the same set and spec and uses only the medallion: `ayahMark` (or the
    /// style's medallion), `ayahMarkScale`, line art for `.ayahMark` and the colours. Each design
    /// goes on its printed ring as on the page. The ring leaves the draw list and the numeral
    /// stays. The layout makes room for the design, the same in colour and as line art, so dark
    /// mode moves no row break. Returns false, and leaves the passage undressed, when the spec
    /// names no medallion. A change of dress drops the layout: call `layout(_:)` again, whose
    /// `ornaments` are the medallions to draw. A closed set is a fatal error,
    /// `QvpOrnaments is closed`.
    @discardableResult
    public func dress(_ set: QvpOrnaments, _ spec: DressSpec = DressSpec()) -> Bool {
        let p = self.p, ornaments = set.p
        let ok = spec.withC(set) { s in qvp_passage_dress(p, ornaments, s) }
        wornPaths = ok != 0 ? set.paths : nil
        currentLayout = nil
        return ok != 0
    }

    /// Take the dress off: the printed medallions come back. Lay the passage out again.
    public func undress() {
        qvp_passage_undress(p)
        wornPaths = nil
        currentLayout = nil
    }

    /// The draw list of the last layout as its pages style it now. With a letter layer, a cut path
    /// whose pieces differ in colour on its page is listed as its pieces, in its place and under its
    /// placement. Draw each path in its page's colour to show a letter coloured on its own:
    /// `QvpPassageLayout.draw(in:pages:x:y:draws:pageColors:)` with `pageColors` true does.
    /// `pages` are the open pages the passage was loaded from; a draw whose page is not given is
    /// listed as the layout has it. Empty with no layout.
    public func styledDrawList(pages: [QvpPage]) -> [QvpPassageDraw] {
        let p = self.p
        let handles: [OpaquePointer?] = pages.filter(\.isOpen).map { $0.p }
        let flat: [UInt32] = handles.withUnsafeBufferPointer { hs in
            let n = UInt32(truncatingIfNeeded: hs.count)
            let total = Int(qvp_passage_styled_draw_list(p, hs.baseAddress, n, nil, 0))
            return collect(max(3, total * 3)) { o, c in qvp_passage_styled_draw_list(p, hs.baseAddress, n, o, c / 3) * 3 }
        }
        return stride(from: 0, to: flat.count - flat.count % 3, by: 3).map {
            QvpPassageDraw(page: Int(flat[$0]), path: Int(flat[$0 + 1]), placement: Int(flat[$0 + 2]))
        }
    }
}
