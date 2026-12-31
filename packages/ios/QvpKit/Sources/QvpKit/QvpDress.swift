// Dress: another mushaf's ornaments on a page, and labels around its text, over the C ABI in
// qvp.h. The engine lays the page out with them and hands back a display list. This file only
// marshals it and paints it. Mirrors `QvpOrnaments` and `QvpPage.dress` in web/qvp.js. See
// docs/API.md, "Dress".
//
// The binding calls qvp_ornaments_load, qvp_ornaments_add, qvp_ornaments_free, qvp_ornament_count,
// qvp_ornament_info, qvp_ornament_find, qvp_ornament_part, qvp_dress, qvp_undress,
// qvp_dress_info, qvp_dress_draw_list, qvp_dress_outline and qvp_dress_labels.
import Foundation
import CoreGraphics
import QvpFFI

/// What an ornament replaces, or for a lettering the labels it draws (QVP_ORNAMENT_*).
public enum OrnamentKind: Int, CaseIterable, Hashable {
    /// The medallion of an ayah, the band of a surah, the border of a page, the frame around the
    /// words of a margin mark, and the labels.
    case ayahMark = 0, surahHeader, pageFrame, marginFrame, lettering
    /// The decorated frame of the two opening pages, from a file of its own: see `QvpOrnaments.add`.
    case openingFrame
    /// The web wrapper's string for it.
    public var name: String { ["ayah_mark", "surah_header", "page_frame", "margin_frame", "lettering", "opening_frame"][rawValue] }
    /// The QVP_LINE_ART_* bit of this kind. A lettering has none.
    var lineArtBit: UInt32 { self == .lettering || self == .openingFrame ? 0 : 1 << UInt32(truncatingIfNeeded: rawValue) }
}

/// Where an ornament's artwork came from (QVP_LINEAGE_*).
public enum OrnamentLineage: Int, Hashable {
    /// A scan of a print, a font, or the publisher's own outlines.
    case scan = 0, font, vector
    /// The web wrapper's string for it.
    public var name: String { ["scan", "font", "vector"][rawValue] }
}

/// What an ornament may be published under. Read it before you publish a page wearing it.
public struct OrnamentLicence: Equatable {
    /// The licence's key, `confirmed` or `provisional`, whether it allows a copy, and who to name.
    public let id: String, status: String, redistributable: Bool, attribution: String
}

/// One printed colour of an ornament. A part with alpha 0 is a window the design leaves open.
public struct OrnamentPart: Equatable {
    /// Its place in the ornament's list, its colour as 0xRRGGBBAA, whether it is pen lines, and
    /// its name in the catalogue.
    public let index: Int, color: UInt32, stroke: Bool, name: String
}

/// One ornament of a set: a medallion, a band, a border, a margin frame or a lettering.
public struct Ornament: Equatable {
    /// Its number in the set, what it replaces, and where its artwork came from.
    public let index: Int, kind: OrnamentKind, lineage: OrnamentLineage
    /// The catalogue's name for the mushaf or the font, and the riwayah of the mushaf. A font has
    /// none.
    public let style: String, riwayah: String
    /// True for a border that holds the labels inside itself.
    public let hasPlaques: Bool
    /// What it may be published under.
    public let licence: OrnamentLicence
    /// Its colours. `OrnamentColor.part` is an index into this list.
    public let parts: [OrnamentPart]
}

/// Every style in a set, with the ornament it has of each kind, or nil. The letterings are no
/// part of a style: `QvpOrnaments.ofKind(.lettering)` lists them.
public struct OrnamentStyle: Equatable {
    /// The catalogue's name, the riwayah, and where the artwork came from.
    public let style: String, riwayah: String, lineage: OrnamentLineage
    /// The style's medallion, band, border and margin frame.
    public var ayahMark: Ornament?, surahHeader: Ornament?, pageFrame: Ornament?, marginFrame: Ornament?
}

/// The ornaments of other mushafs and fonts, from `ornaments.qvo`, and the labels printed
/// around their pages. None of these outlines is part of a QVP page. Each ornament says what it
/// may be redistributed under.
public final class QvpOrnaments {
    private var h: OpaquePointer?
    /// How many ornaments the set holds.
    public private(set) var count: Int = 0
    /// Every ornament, in the set's order. `list[i].index == i`.
    public private(set) var list: [Ornament] = []
    /// The paths built from the set so far, shared by every page that wears it.
    let paths = OrnamentPaths()

    /// Load an ornament set. The engine copies the bytes.
    public init(bytes: Data) throws {
        h = bytes.withUnsafeBytes { qvp_ornaments_load($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        guard let h else { throw QvpError.badOrnaments }
        read(h)
    }
    /// Add the ornaments of another file, at any time: the small files of a mushaf, one kind each,
    /// or a style's `opening-<style>.qvo`, the decorated frame of its pages 1 and 2. An ornament
    /// the set has already is left as it is, and no index changes. A page that wears the set keeps
    /// its look until it is dressed again. Call it on the thread that dresses pages with the set,
    /// which in an app is the main thread; pages that wear the set can draw on other threads
    /// meanwhile. Throws when the bytes are refused; the set then stays as it was.
    public func add(bytes: Data) throws {
        let s = p
        let ok = bytes.withUnsafeBytes { qvp_ornaments_add(s, $0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        guard ok != 0 else { throw QvpError.badOrnaments }
        read(s)
    }
    private func read(_ h: OpaquePointer) {
        count = Int(qvp_ornament_count(h))
        var out: [Ornament] = []
        for i in 0..<count {
            var o = QvpOrnament()
            guard qvp_ornament_info(h, UInt32(truncatingIfNeeded: i), &o) != 0 else { continue }
            // the strings point into the set and live as long as it: copy them now
            let parts: [OrnamentPart] = (0..<Int(o.n_parts)).compactMap { k in
                var q = QvpOrnamentPart()
                guard qvp_ornament_part(h, UInt32(truncatingIfNeeded: i), UInt32(truncatingIfNeeded: k), &q) != 0 else { return nil }
                return OrnamentPart(index: k, color: q.color, stroke: q.stroke != 0, name: q.name.string)
            }
            out.append(Ornament(index: i, kind: OrnamentKind(rawValue: Int(o.kind)) ?? .ayahMark, lineage: OrnamentLineage(rawValue: Int(o.lineage)) ?? .scan,
                                style: o.style.string, riwayah: o.riwayah.string, hasPlaques: o.has_plaques != 0,
                                licence: OrnamentLicence(id: o.license_id.string, status: o.license_status.string, redistributable: o.redistributable != 0, attribution: o.attribution.string),
                                parts: parts))
        }
        list = out
    }
    /// Load an ornament set from a file.
    public convenience init(path: String) throws { try self.init(bytes: try Data(contentsOf: URL(fileURLWithPath: path))) }
    deinit { close() }
    /// Free the native set. A second call does nothing. A page dressed from it keeps its dress.
    public func close() { if let s = h { qvp_ornaments_free(s); h = nil } }
    /// False once the set is closed.
    public var isOpen: Bool { h != nil }
    /// The engine handle. Internal: the wrapper marshals through it, no app ever sees it.
    /// A call on a closed set stops the program with the fatal error `QvpOrnaments is closed`.
    var p: OpaquePointer { guard let h else { fatalError("QvpOrnaments is closed") }; return h }

    /// The ornament of `kind` in `style`, or nil.
    public func find(_ kind: OrnamentKind, _ style: String) -> Ornament? {
        let s = p
        let i = withBytes(style) { sp, sn in qvp_ornament_find(s, UInt32(truncatingIfNeeded: kind.rawValue), sp, sn) }
        return i < 0 ? nil : list.first { $0.index == Int(i) }
    }
    /// The ornaments of one kind.
    public func ofKind(_ kind: OrnamentKind) -> [Ornament] { list.filter { $0.kind == kind } }
    /// Every style in the set, in the set's order, with the ornament it has of each kind.
    public func styles() -> [OrnamentStyle] {
        guard let h else { return [] }
        func ornament(_ i: UInt32) -> Ornament? { i == QVP_NONE ? nil : list[Int(i)] }
        return (0..<qvp_ornament_style_count(h)).compactMap { i in
            var s = QvpOrnamentStyle()
            guard qvp_ornament_style(h, i, &s) != 0, let lineage = OrnamentLineage(rawValue: Int(s.lineage)) else { return nil }
            var out = OrnamentStyle(style: s.style.string, riwayah: s.riwayah.string, lineage: lineage)
            out.ayahMark = ornament(s.ayah_mark); out.surahHeader = ornament(s.surah_header)
            out.pageFrame = ornament(s.page_frame); out.marginFrame = ornament(s.margin_frame)
            return out
        }
    }
}

/// The paths of an ornament set, by outline number, each built the first time a draw names it.
/// A number is one outline for as long as the set is loaded, so a page turn builds no path. A
/// border has other outlines at other counts of repeats, and a margin frame at another height:
/// past `limit` every path is dropped and the next draws build theirs again. The lock lets pages
/// on different threads wear one set.
final class OrnamentPaths {
    /// How many points the set keeps: 5 borders of the deepest design.
    static let limit = 1_000_000
    private let lock = NSLock()
    private var paths: [UInt32: CGPath] = [:]
    private var points = 0

    /// The path of one outline. `read` asks the engine for it and answers 0 when it has none.
    func path(_ number: UInt32, _ read: (UInt32, UnsafeMutablePointer<QvpOutline>) -> Int32) -> CGPath? {
        lock.lock(); defer { lock.unlock() }
        if let p = paths[number] { return p }
        var o = QvpOutline()
        guard read(number, &o) != 0 else { return nil }
        let n = Int(o.pts_len) / 2
        if points + n > OrnamentPaths.limit { paths.removeAll(); points = 0 }
        let path = OrnamentPaths.build(o)
        points += n; paths[number] = path
        return path
    }

    private static func build(_ o: QvpOutline) -> CGPath {
        let m = CGMutablePath()
        guard let ops = o.ops, let pts = o.pts else { return m }
        var k = 0
        func pt(_ j: Int) -> CGPoint { CGPoint(x: CGFloat(pts[k + j]), y: CGFloat(pts[k + j + 1])) }
        for i in 0..<Int(o.ops_len) {
            switch ops[i] {
            case 0: m.move(to: pt(0)); k += 2
            case 1: m.addLine(to: pt(0)); k += 2
            case 2: m.addQuadCurve(to: pt(2), control: pt(0)); k += 4
            case 3: m.addCurve(to: pt(4), control1: pt(0), control2: pt(2)); k += 6
            case 4: m.closeSubpath()
            default: break
            }
        }
        return m
    }
}

/// Which ornament a dress puts on one kind: an ornament of the set, its index, a style name
/// (the ornament of that kind in that style), or `.absent` for none.
public enum OrnamentChoice: Equatable, ExpressibleByStringLiteral, ExpressibleByIntegerLiteral {
    /// An ornament of the set, its number, a style's name, or none.
    case ornament(Ornament), index(Int), style(String), absent
    /// Takes a string as a style's name.
    public init(stringLiteral value: String) { self = .style(value) }
    /// Takes an integer as an ornament's number.
    public init(integerLiteral value: Int) { self = .index(value) }
}

/// A repaint of one part of one ornament.
public struct OrnamentColor: Equatable {
    /// The ornament's number in the set, the part's number in the ornament, and the colour as
    /// 0xRRGGBBAA.
    public var ornament: Int, part: Int, color: UInt32
    /// Repaints a part of the ornament with this number.
    public init(ornament: Int, part: Int, color: UInt32) { self.ornament = ornament; self.part = part; self.color = color }
    /// Repaints a part of an ornament of the set.
    public init(_ ornament: Ornament, part: Int, color: UInt32) { self.init(ornament: ornament.index, part: part, color: color) }
}

/// The labels a dress can show around the text (QVP_LABELS_*). `Set(DressLabel.allCases)` shows
/// everything.
public enum DressLabel: Int, CaseIterable, Hashable {
    /// The surah's name and its number, the juz, the page number, and the marks in the margin.
    /// `juz` is the hizb in a mushaf that names hizbs.
    case surahName = 0, surahNumber, juz, pageNumber, marginMark
    /// The web wrapper's string for it.
    public var name: String { ["surah_name", "surah_number", "juz", "page_number", "margin_mark"][rawValue] }
    /// The QVP_LABELS_* bit of this label.
    var bit: UInt32 { 1 << UInt32(truncatingIfNeeded: rawValue) }
}

/// What to dress a page in. Mirrors the web wrapper's dress options.
///
/// A border and labels are part of the page: its layout holds them inside the padding, and fits,
/// fills and scrolls with them as it does without.
public struct DressSpec: Equatable {
    /// A mushaf name: its medallion, band, border and margin frame together. A kind set below
    /// overrides it.
    public var style: String?
    /// One ornament per kind. nil takes the kind from `style`; `.absent` leaves it out.
    public var ayahMark: OrnamentChoice?, surahHeader: OrnamentChoice?, pageFrame: OrnamentChoice?
    /// The ornament around the words of a margin mark, as the kinds above. It shows with
    /// `DressLabel.marginMark`. Without one the words stand in the plain medallion of the lettering.
    public var marginFrame: OrnamentChoice?
    /// What the labels are drawn in. nil takes the lettering printed with the border, or the
    /// the worn mushaf's, or `hafs-kfgqpc-1441`'s, or the first by style id.
    public var lettering: OrnamentChoice?
    /// The labels around the text. They work with a border and without one, and pages 1 and 2
    /// show none, as in print.
    public var labels: Set<DressLabel>
    /// The air between the text and the border, the same on all four sides, in page units.
    public var gap: Float
    /// The air above the text and below it, in page units. 0 takes the default, and a negative value is none.
    public var gapY: Float
    /// How far a surah band stays inside the text column on each side, in page units.
    public var bandGap: Float
    /// The medallion's size against the printed ring. 0 takes the design's own:
    /// `QvpDefaults.AYAH_MARK_SCALE_SCAN` for a scanned mushaf, 1 for a font marker.
    public var ayahMarkScale: Float
    /// The border's size against the printed proportion. The pattern scales as a whole, so a
    /// bigger border has fewer flowers along each side, and nothing is stretched. 0 is the
    /// printed proportion, but no more than a narrow screen has room for.
    public var pageFrameScale: Float
    /// The size of the labels outside a border, and of the margin frame, against the print's.
    /// 0 is 1.
    public var labelScale: Float
    /// The page is one of an open mushaf: it stands at the binding, on the left of an odd page and
    /// on the right of an even one. The room for the margin marks, and what a border leaves blank
    /// beside itself, are then on the outer side of every page, with a mark or without one, so the
    /// text keeps its place as the reader turns the pages. false stands the page in the middle of
    /// its room.
    public var atBinding: Bool
    /// The kinds drawn as line art, their constant-width strokes alone, in the page's ink.
    /// `Set(OrnamentKind.allCases)` for all.
    public var lineArt: Set<OrnamentKind>
    /// The page is dark: every colour of a design keeps its hue, its pen lines turn light, its
    /// pale tints dark, and its strong colours take a middle lightness.
    public var dark: Bool
    /// Repaints, used as they are. Every part left out keeps the design's own colour. A
    /// lettering has two parts: 0 is the labels, in the page's ink, and 1 the plain medallion of
    /// a margin mark, in a tint of the colour the border is mostly painted in.
    public var colors: [OrnamentColor]
    /// A dress with nothing set leaves the page as printed.
    public init(style: String? = nil, ayahMark: OrnamentChoice? = nil, surahHeader: OrnamentChoice? = nil, pageFrame: OrnamentChoice? = nil,
                marginFrame: OrnamentChoice? = nil, lettering: OrnamentChoice? = nil, labels: Set<DressLabel> = [],
                gap: Float = QvpDefaults.BORDER_GAP, bandGap: Float = 0, ayahMarkScale: Float = 0, pageFrameScale: Float = 0, labelScale: Float = 0,
                atBinding: Bool = false, lineArt: Set<OrnamentKind> = [], dark: Bool = false, colors: [OrnamentColor] = [],
                gapY: Float = 0) {
        self.style = style; self.ayahMark = ayahMark; self.surahHeader = surahHeader; self.pageFrame = pageFrame
        self.marginFrame = marginFrame; self.lettering = lettering; self.labels = labels
        self.gap = gap; self.gapY = gapY; self.bandGap = bandGap
        self.ayahMarkScale = ayahMarkScale; self.pageFrameScale = pageFrameScale; self.labelScale = labelScale
        self.atBinding = atBinding; self.lineArt = lineArt; self.dark = dark; self.colors = colors
    }
}

/// The readout of a dressed page.
public struct DressInfo: Equatable {
    /// The ornament dressed on each kind, or nil.
    public let ayahMark: Int?, surahHeader: Int?, pageFrame: Int?, marginFrame: Int?
    /// The lettering the labels are drawn in, or nil when the page shows none.
    public let lettering: Int?
    /// How many medallions and bands were placed, how many repeats the border has, and how many
    /// labels the page shows.
    public let ayahMarks: Int, surahHeaders: Int, frameRepeats: Int, labels: Int
    /// How many draws the display list holds.
    public let draws: Int
    /// Counts up when what the ornament layer shows can have changed: a new dress, a layout
    /// that differs from the one before it, or a new page ink, which the labels and the line art
    /// take. Cache the ornament raster on the page and on this: each page counts its own.
    public let revision: Int
    /// x, y, w, h in page units, the border and the room for the labels included.
    public let viewBox: [Float]
}

/// One stop of a gradient.
public struct OrnamentStop: Equatable {
    /// Where the stop is, 0 to 1, and its colour, 0xRRGGBBAA.
    public let offset: Float, color: UInt32
}

/// The gradient of one draw, in the units of its path.
public struct OrnamentGradient: Equatable {
    /// True: from (0, 0) out to the unit circle. False: from (0, 0) to (1, 0).
    public let radial: Bool
    /// Its colours, in order of offset. One stop is one colour for the whole path.
    public let stops: [OrnamentStop]
}

/// One draw of the ornament display list. Paint it behind the page ink.
public struct OrnamentDraw: Equatable {
    /// The outline, in units of its own. Every page that wears the set shares it.
    public let path: CGPath
    /// From the path's units into page units.
    public let transform: CGAffineTransform
    /// The colour, 0xRRGGBBAA. With a gradient it is the gradient's middle colour.
    public let color: UInt32
    /// The gradient to paint with, or nil for `color`.
    public let gradient: OrnamentGradient?
    /// The kind of ornament the draw belongs to.
    public let kind: OrnamentKind
    /// Fill with the even-odd rule.
    public let evenOdd: Bool
    /// Stroke with `strokeWidth` and round caps, instead of filling.
    public let stroke: Bool
    /// The width of a stroke, in the path's units.
    public let strokeWidth: Float
    /// The stroke has mitred joins, up to 8 times its width. Round joins without.
    public let mitre: Bool
    /// The part of the ornament's design the draw paints.
    public let part: Int
    /// The index into `QvpPage.layoutPlacements()` the draw goes under, as a page draw does.
    /// nil for the border, the labels and their frames, which are drawn in layout space with the
    /// identity placement.
    public let placement: Int?
}

/// What a label around the text says (QVP_LABEL_*).
public enum PageLabelKind: Int, CaseIterable, Hashable {
    /// A surah's name or number, a juz, a hizb, the page number, or a mark in the margin.
    case surahName = 0, surahNumber, juz, hizb, pageNumber, marginMark
    /// The web wrapper's string for it.
    public var name: String { ["surah_name", "surah_number", "juz", "hizb", "page_number", "margin_mark"][rawValue] }
}

/// The side of its place a label is set at (QVP_SIDE_*).
public enum LabelSide: Int, Hashable {
    /// At the left end, in the middle, or at the right end.
    case left = 0, center, right
    /// The web wrapper's string for it.
    public var name: String { ["left", "center", "right"][rawValue] }
}

/// What a mark in the margin says (QVP_MARGIN_MARK_*).
public enum MarginMark: Int, CaseIterable, Hashable {
    /// A quarter, a half or three quarters of a hizb, a new hizb or juz, a sajdah, or a saktah.
    case rubuAlHizb = 0, nisfAlHizb, thalathatArbaAlHizb, hizb, juz, sajdah, saktah
    /// The web wrapper's string for it.
    public var name: String { ["rubu_al_hizb", "nisf_al_hizb", "thalathat_arba_al_hizb", "hizb", "juz", "sajdah", "saktah"][rawValue] }
}

/// One label around the text, in viewport px through the current layout.
public struct PageLabel: Equatable {
    /// What the label says.
    public let label: PageLabelKind
    /// The surah, juz, hizb or page the label names. For a margin mark, the raw value of `marginMark`.
    public let number: Int
    /// What a margin mark says. nil for every other label.
    public let marginMark: MarginMark?
    /// The free place the label stands in, for a host that writes it in a font of its own. The
    /// labels on one side of the running head share a place, and a margin mark has the place
    /// inside its frame, or its plain medallion.
    public let x0: Float, y0: Float, x1: Float, y1: Float
    /// The side of the place the label is set at.
    public let side: LabelSide
    /// False when the set has no drawing for the label. Its ink box is then empty.
    public let isDrawn: Bool
    /// The box of the words.
    public let inkX0: Float, inkY0: Float, inkX1: Float, inkY1: Float
    /// The label's baseline, or for a margin mark the middle of the line it is level with.
    public let baseline: Float
}

extension QvpPage {
    /// Put other ornaments on the page, up to one per kind, and labels around its text. Returns
    /// the readout, or nil when the engine refused the spec (an index the set does not hold, a name
    /// it does not have, an ornament of another kind, a band with no slot, a frame with no pieces, or nothing asked for).
    /// Replaces any previous dress. The engine lays the page out again: `currentLayout` is the
    /// new layout. A closed set is a fatal error, `QvpOrnaments is closed`.
    @discardableResult
    public func dress(_ set: QvpOrnaments, _ spec: DressSpec = DressSpec()) -> DressInfo? {
        let ornaments = set.p
        let ok = spec.withC(set) { s in qvp_dress(p, ornaments, s) }
        wornPaths = ok != 0 ? set.paths : nil; dressDraws = nil
        readLayout()
        return ok != 0 ? dressInfo() : nil
    }
    /// Take the ornaments and the labels off: the printed rings and bands come back, and the
    /// page is laid out again without them.
    public func undress() { qvp_undress(p); wornPaths = nil; dressDraws = nil; readLayout() }
    /// The readout, or nil when the page is not dressed.
    public func dressInfo() -> DressInfo? {
        var d = QvpDressInfo()
        guard qvp_dress_info(p, &d) != 0 else { return nil }
        let id = { (v: UInt32) -> Int? in v == QVP_NONE ? nil : Int(v) }
        return DressInfo(ayahMark: id(d.ayah_mark), surahHeader: id(d.surah_header), pageFrame: id(d.page_frame),
                         marginFrame: id(d.margin_frame), lettering: id(d.lettering),
                         ayahMarks: Int(d.n_ayah_marks), surahHeaders: Int(d.n_surah_headers), frameRepeats: Int(d.n_frame_repeats), labels: Int(d.n_labels),
                         draws: Int(d.n_draws), revision: Int(d.revision),
                         viewBox: [d.view_box.0, d.view_box.1, d.view_box.2, d.view_box.3])
    }
    /// `DressInfo.revision`, or 0 when undressed.
    public func dressRevision() -> Int { dressInfo()?.revision ?? 0 }
    /// The ornament display list, in drawing order. Read once per revision.
    public func dressDrawList() -> [OrnamentDraw] {
        let rev = dressRevision()
        if let c = dressDraws, c.revision == rev { return c.draws }
        var out: [OrnamentDraw] = []
        if let paths = wornPaths {
            var d = QvpDressDraws()
            qvp_dress_draw_list(p, &d)
            out = ornamentDraws(d, paths) { qvp_dress_outline(p, $0, $1) }
        }
        dressDraws = (rev, out)
        return out
    }
    /// The labels around the text, from the top down. Empty when the page shows none.
    public func dressLabels() -> [PageLabel] {
        collect(8) { o, c in qvp_dress_labels(p, o, c) }.map { (l: QvpPageLabel) in
            let label = PageLabelKind(rawValue: Int(l.label)) ?? .surahName, number = Int(l.number)
            return PageLabel(label: label, number: number, marginMark: label == .marginMark ? MarginMark(rawValue: number) : nil,
                             x0: l.x0, y0: l.y0, x1: l.x1, y1: l.y1, side: LabelSide(rawValue: Int(l.side)) ?? .center, isDrawn: l.is_drawn != 0,
                             inkX0: l.ink_x0, inkY0: l.ink_y0, inkX1: l.ink_x1, inkY1: l.ink_y1, baseline: l.baseline)
        }
    }
}

extension DressSpec {
    /// The spec as the engine takes it, alive across `body`. Every style name is resolved first.
    func withC<T>(_ set: QvpOrnaments, _ body: (UnsafeMutablePointer<QvpFFI.QvpDressSpec>) -> T) -> T {
        // an index no set has: the engine refuses the whole dress, as it does for a wrong number
        let wrong = QVP_NONE - 1
        func index(_ own: OrnamentChoice?, _ kind: OrnamentKind, else whole: OrnamentChoice = .absent) -> UInt32 {
            // a style that lacks one kind leaves that kind off; a name of its own that the set
            // lacks is a mistake
            if let own, case .style(let s) = own, set.find(kind, s) == nil { return wrong }
            let choice = own ?? whole
            switch choice {
            case .ornament(let o): return UInt32(truncatingIfNeeded: o.index)
            case .index(let i): return i < 0 ? wrong : UInt32(truncatingIfNeeded: i)
            case .style(let s): return set.find(kind, s).map { UInt32(truncatingIfNeeded: $0.index) } ?? QVP_NONE
            case .absent: return QVP_NONE
            }
        }
        // the style takes four kinds together; a lettering is chosen by itself
        let whole = style.map { OrnamentChoice.style($0) } ?? .absent
        let known = style.map { s in OrnamentKind.allCases.contains { $0 != .lettering && set.find($0, s) != nil } } ?? true
        let ayah = known ? index(ayahMark, .ayahMark, else: whole) : wrong, header = index(surahHeader, .surahHeader, else: whole)
        let frame = index(pageFrame, .pageFrame, else: whole)
        let margin = index(marginFrame, .marginFrame, else: whole), letters = index(lettering, .lettering)
        let shown = labels.reduce(UInt32(0)) { $0 | $1.bit }, lines = lineArt.reduce(UInt32(0)) { $0 | $1.lineArtBit }
        let triples: [UInt32] = colors.flatMap { [UInt32(truncatingIfNeeded: $0.ornament), UInt32(truncatingIfNeeded: $0.part), $0.color] }
        // the triples stay alive across the call
        return triples.withUnsafeBufferPointer { tp in
            var s = QvpFFI.QvpDressSpec()
            s.struct_size = UInt32(MemoryLayout<QvpFFI.QvpDressSpec>.stride)
            s.ayah_mark = ayah; s.surah_header = header; s.page_frame = frame; s.margin_frame = margin; s.lettering = letters; s.labels = shown
            s.gap = gap; s.gap_y = gapY; s.band_gap = bandGap; s.ayah_mark_scale = ayahMarkScale; s.page_frame_scale = pageFrameScale; s.label_scale = labelScale
            s.line_art = lines; s.dark = dark ? 1 : 0; s.at_binding = atBinding ? 1 : 0
            s.colors = triples.isEmpty ? nil : tp.baseAddress; s.n_colors = UInt32(truncatingIfNeeded: triples.count / 3)
            return body(&s)
        }
    }
}

/// The draws of an ornament display list. `outline` asks the engine for the outline of a number.
func ornamentDraws(_ d: QvpDressDraws, _ paths: OrnamentPaths, _ outline: (UInt32, UnsafeMutablePointer<QvpOutline>) -> Int32) -> [OrnamentDraw] {
    guard d.n_draws > 0, let draws = d.draws else { return [] }
    let stops = UnsafeBufferPointer(start: d.stops, count: Int(d.n_stops))
    return UnsafeBufferPointer(start: draws, count: Int(d.n_draws)).compactMap { o in
        guard let path = paths.path(o.outline, outline) else { return nil }
        let has = { (bit: Int) in o.flags & UInt32(truncatingIfNeeded: bit) != 0 }
        let first = Int(o.first_stop), t = o.transform
        let gradient = o.n_stops == 0 ? nil
            : OrnamentGradient(radial: has(QVP_DRAW_RADIAL), stops: stops[first..<first + Int(o.n_stops)].map { OrnamentStop(offset: $0.offset, color: $0.color) })
        return OrnamentDraw(path: path, transform: CGAffineTransform(a: CGFloat(t.0), b: CGFloat(t.1), c: CGFloat(t.2), d: CGFloat(t.3), tx: CGFloat(t.4), ty: CGFloat(t.5)),
                            color: o.color, gradient: gradient, kind: OrnamentKind(rawValue: Int(o.flags & 0xff)) ?? .ayahMark,
                            evenOdd: has(QVP_DRAW_EVENODD), stroke: has(QVP_DRAW_STROKE), strokeWidth: o.stroke_width, mitre: has(QVP_DRAW_MITRE),
                            part: Int(o.part), placement: o.placement == QVP_NONE ? nil : Int(o.placement))
    }
}

// ── what every renderer shares: how a draw is painted, and the raster of a dressed page ──

extension OrnamentDraw {
    /// Paint the draw into `c`, whose transform takes page units to the bitmap or the view. For a
    /// host that draws the ornaments itself, for example in a small picture of a page: paint
    /// `page.dressDrawList()` in order, before the ink. The state of `c` stays as it was.
    ///
    /// On a page that is laid out, first concatenate the transform of the draw's `placement`.
    public func paint(in c: CGContext) {
        c.saveGState(); defer { c.restoreGState() }
        c.concatenate(transform)
        c.addPath(path)
        if stroke {
            c.setLineWidth(CGFloat(strokeWidth)); c.setLineCap(.round)
            c.setLineJoin(mitre ? .miter : .round); c.setMiterLimit(8)
        }
        guard let gradient, let shade = gradient.cgGradient else {
            if stroke { c.setStrokeColor(QvpColor.cgColor(color)); c.strokePath() }
            else { c.setFillColor(QvpColor.cgColor(color)); c.fillPath(using: evenOdd ? .evenOdd : .winding) }
            return
        }
        // Core Graphics paints a gradient over the clip
        if stroke { c.replacePathWithStrokedPath(); c.clip() } else { c.clip(using: evenOdd ? .evenOdd : .winding) }
        let past: CGGradientDrawingOptions = [.drawsBeforeStartLocation, .drawsAfterEndLocation]
        if gradient.radial { c.drawRadialGradient(shade, startCenter: .zero, startRadius: 0, endCenter: .zero, endRadius: 1, options: past) }
        else { c.drawLinearGradient(shade, start: .zero, end: CGPoint(x: 1, y: 0), options: past) }
    }
}

extension OrnamentGradient {
    /// The gradient as Core Graphics takes it, in the colour space `QvpColor` paints in.
    var cgGradient: CGGradient? {
        CGGradient(colorsSpace: QvpColor.cgColor(0).colorSpace, colors: stops.map { QvpColor.cgColor($0.color) } as CFArray, locations: stops.map { CGFloat($0.offset) })
    }
}

extension QvpPage {
    /// The paper behind the page, at the view transform given: the content, which holds the
    /// border and the labels of a dressed page. Sizing only: the fit and the clamp are the engine's.
    func paperRect(_ l: QvpLayout, scale s: CGFloat, ox: CGFloat, oy: CGFloat) -> CGRect {
        CGRect(x: ox, y: oy, width: CGFloat(l.contentW) * s, height: CGFloat(l.contentH) * s)
    }

    /// Paint the ornament layer into `c`, behind the ink. `transform` is the renderer's own
    /// transform for one placement: each draw goes under the placement its page ink goes under,
    /// and the border and the labels go under the identity placement.
    /// With `withSurround` false the draws with no placement, the border and the labels, are
    /// left out: a fading renderer draws those on their own.
    func paintOrnaments(in c: CGContext, withSurround: Bool = true, transform: (QvpPlacement) -> CGAffineTransform) {
        let places = layoutPlacements()
        for d in dressDrawList() where withSurround || d.placement != nil {
            c.saveGState()
            c.concatenate(transform(d.placement.map { $0 < places.count ? places[$0] : .identity } ?? .identity))
            d.paint(in: c)
            c.restoreGState()
        }
    }

    /// The ornament layer as a bitmap of `width` × `height` pixels, y-down like the ink bitmap.
    func rasterizeOrnaments(width W: Int, height H: Int, scale: CGFloat,
                            transform: (QvpPlacement) -> CGAffineTransform) -> CGImage? {
        guard W > 0, H > 0, !dressDrawList().isEmpty,
              let oc = CGContext(data: nil, width: W, height: H, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(),
                                 bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)
        else { return nil }
        // flip to y-down page space so `makeImage()` comes out upright
        oc.translateBy(x: 0, y: CGFloat(H)); oc.scaleBy(x: scale, y: -scale)
        oc.setAllowsAntialiasing(true); oc.setShouldAntialias(true)
        paintOrnaments(in: oc, transform: transform)
        return oc.makeImage()
    }
}

/// The ornament layer of one page, rasterised once per dress revision, view transform and
/// band. Nothing in it moves while a highlight animates, so a frame that draws the ink again
/// takes this image as it is. One image per slot: a page drawn as a stack of canvases keeps one
/// per canvas.
final class QvpOrnamentRaster {
    private var slots: [Int: (key: String, image: CGImage)] = [:]
    /// The last image this cache handed out, for tests and a HUD.
    private(set) var last: CGImage?
    func clear() { slots.removeAll(); last = nil }
    /// The layer of `p` for one band, or nil when the page is not dressed. `key` says where the
    /// band is and at what view transform. The page, its dress revision and the pixel size
    /// are added here.
    func image(_ p: QvpPage, slot: Int = 0, key: String, width W: Int, height H: Int, scale: CGFloat,
               transform: (QvpPlacement) -> CGAffineTransform) -> CGImage? {
        guard p.isOpen, let dress = p.dressInfo() else { slots[slot] = nil; last = nil; return nil }
        let k = "\(p.serial)|\(dress.revision)|\(key)|\(W)x\(H)|\(scale)"
        if let e = slots[slot], e.key == k { last = e.image; return e.image }
        guard let image = p.rasterizeOrnaments(width: W, height: H, scale: scale, transform: transform) else { slots[slot] = nil; return nil }
        slots[slot] = (k, image); last = image
        return image
    }
}
