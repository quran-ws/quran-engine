// Constants, selectors, targets and record types mirroring qvp.h / the Kotlin wrapper
// (packages/android/qvp/.../Types.kt). Colours everywhere are 0xRRGGBBAA (see QvpColor).
import Foundation
import CoreGraphics
import QvpFFI

/// Absent index in the C ABI.
public let QVP_NONE: UInt32 = 0xFFFF_FFFF

/// The path kinds (QVP_KIND_*): what a path draws.
public enum QvpKind {
    /// The ids by name, as qvp.h numbers them.
    public static let BODY = 0, MARK = 1, AYAH_NUMBER = 2, AYAH_MARK_ORNAMENT = 3, HEADER_INK = 4, ORNAMENT = 5, PAGE_NUMBER = 6, RUNNING_HEAD = 7, OTHER = 255
}
/// The mark families (QVP_FAMILY_*) that a theme colours as one.
public enum QvpFamily {
    /// The ids by name, as qvp.h numbers them.
    public static let NONE = 0, DIACRITIC = 1, TANWIN = 2, DOTS = 3, WAQF = 4, SIFR = 5, SAJDAH = 6, READING_SIGN = 7
}
/// The mark categories (QVP_CATEGORY_*). `QvpEngine.markCategory` gives a mark's.
public enum QvpCategory {
    /// The ids by name, as qvp.h numbers them.
    public static let NONE = 0, HARAKAH = 1, TANWIN = 2, LETTER_DOT = 3, ORTHOGRAPHIC = 4, DABT = 5, WAQF = 6, READING_SIGN = 7, STANDALONE = 8
}
/// The decoration kinds (QVP_DECORATION_*): the page's ornaments and furniture.
public enum QvpDecorationKind {
    /// The ids by name, as qvp.h numbers them.
    public static let AYAH_MARK = 0, SURAH_NAME = 1, BASMALAH = 2, DIVISION_MARK = 3, SAJDAH_MARK = 4, PAGE_NUMBER = 5, RUNNING_HEAD = 6, OTHER = 255
}
/// The style layers (QVP_LAYER_*). A rule on a higher layer wins over one below it.
public enum QvpLayer {
    /// The ids by name, as qvp.h numbers them.
    public static let BASE = 0, THEME = 10, HIGHLIGHT = 50, SELECTION = 60, TOP = 100
}
/// What part of a letter a letter selector or a letter query takes (QVP_LETTER_PART_*). ALL
/// takes every member of the letter. BODY_AND_DOTS takes each member at the letter's own offset:
/// the body, its dots, and a sign that is part of the code point, such as a hamzah. MARKS takes
/// every other member.
public enum QvpLetterPart {
    /// The ids by name, as qvp.h numbers them.
    public static let ALL = 0, BODY_AND_DOTS = 1, MARKS = 2
}

/// What a sign written beside a word is (QVP_SIGN_*), in the order of the codes.
public enum QvpSignKind: Int, CaseIterable { case division = 0, waqf, sajdah, sajdahLine }
/// On which side of its word a sign is written.
public enum QvpSignSide: Int, CaseIterable { case before = 0, after }
/// A sign written beside a word (`QvpPage.wordSigns`); `sign` is its character.
public struct QvpSign: Equatable {
    public let kind: QvpSignKind, side: QvpSignSide, sign: String
    public init(kind: QvpSignKind, side: QvpSignSide, sign: String) { self.kind = kind; self.side = side; self.sign = sign }
}
/// The sign a path draws (`QvpPage.pathSign`): `index` as `QvpPage.wordSigns` counts them.
public struct QvpPathSign: Equatable {
    public let word: Int, index: Int
    public init(word: Int, index: Int) { self.word = word; self.index = index }
}
public enum SearchMode: Int { case includes = 0, exact, prefix }
public enum HighlightMode: Int { case ink = 0, band, both }
public enum BandHeight: Int { case lineSpacing = 0, ink }
public enum MaskMode: Int { case hide = 0, block, blur }
public enum Division: Int, CaseIterable { case juz = 0, hizb, nisf, rubuAlHizb }

/// The defaults every wrapper shares (QVP_DEFAULT_* in qvp.h; the parity check compares them). Colours 0xRRGGBBAA.
public enum QvpDefaults {
    /// The ink of a page before any style rule, and the highlight ink and band.
    public static let INK: UInt32 = 0x231f20ff, HIGHLIGHT_INK: UInt32 = 0x1a73e8ff, HIGHLIGHT_BAND: UInt32 = 0xd6a3264d
    /// The padding of a highlight band and the overlap of its seams, in page units.
    public static let HIGHLIGHT_PAD_X: Float = 1.2, HIGHLIGHT_PAD_Y: Float = 0, HIGHLIGHT_SEAM: Float = 0.25
    /// The selection band and its side padding, the share of the gap between two words that
    /// belongs to the preceding word, and how far a tap may land from the ink, in page units.
    public static let SELECTION_BAND: UInt32 = 0x2d6fd640, SELECTION_PAD_X: Float = 0.6, GAP_BIAS: Float = 0.6, TAP_DISTANCE: Float = 6
    /// The line grid this mushaf is designed on, and the content-width bound the examples pass as
    /// `maxAspectSlack`.
    public static let GRID_LINES = 15, ASPECT_SLACK: Float = 1.15
    /// The block colour of a mask, and its padding and corner radius in page units.
    public static let MASK_BLOCK: UInt32 = 0xd9d4c8ff, MASK_PAD: Float = 0.6, MASK_RADIUS: Float = 0.8
    /// How many steps a reveal lights at once and the grey of the rest, and the padding around a
    /// crop in page units.
    public static let REVEAL_LIT = 1, REVEAL_GREY: UInt32 = 0xc9c4b8ff, CROP_PAD: Float = 2
    /// The size of a dressed scanned medallion against the printed ring when `ayahMarkScale` is 0,
    /// and the air between the text and a page border, in page units.
    public static let AYAH_MARK_SCALE_SCAN: Float = 1.5, BORDER_GAP: Float = 12, BORDER_GAP_Y: Float = 1
    /// How far a short reflowed row opens towards its neighbours, as a share of the difference, and
    /// how far a reflowed row's gaps may open, in word gaps.
    public static let REFLOW_RELAX: Float = 0.5, REFLOW_MAX_STRETCH: Float = 2
    /// The pinch limits, as multiples of the layout's own scale, and the point at which a page counts
    /// as zoomed in.
    public static let MIN_ZOOM: Float = 0.5, MAX_ZOOM: Float = 12, ZOOMED_THRESHOLD: Float = 1.02
    /// How far past the midpoint between two zoom steps a pinch must reach to commit to the next one,
    /// and the smallest change in reflow zoom that a free pinch asks for.
    public static let ZOOM_SNAP_HYSTERESIS: Float = 0.03, ZOOM_QUANTUM: Float = 0.01
    /// A released drag is a page swipe when it is this much more sideways than up and down, and
    /// either this far (viewport px) or this fast (px per second).
    public static let SWIPE_AXIS_RATIO: Float = 1.5, SWIPE_DISTANCE: Float = 40, SWIPE_VELOCITY: Float = 500
    /// The tallest band of ink a view draws at once, in viewport px: what `QvpPage.layoutInkBand`
    /// holds a band to by default.
    public static let MAX_INK_HEIGHT: Float = 4096
    /// How long a view takes to fade the surround of an enlarged page out, and back, and the ink
    /// the text has at the start of it.
    public static let SURROUND_FADE_MS: Float = 220, SURROUND_FADE_INK: Float = 0.4

    /// Every default by its camelCase name, as the decimals the header states, for a host that
    /// reads the table whole (the React Native module's constants). A Float goes through its
    /// shortest decimal string, so 0.6 stays 0.6 as a Double; a colour is unsigned 0xRRGGBBAA.
    /// Member references only: the numbers live above, where the parity check reads them.
    public static let decimal: [String: Double] = {
        let all: [String: Any] = [
            "ink": INK, "highlightInk": HIGHLIGHT_INK, "highlightBand": HIGHLIGHT_BAND,
            "highlightPadX": HIGHLIGHT_PAD_X, "highlightPadY": HIGHLIGHT_PAD_Y, "highlightSeam": HIGHLIGHT_SEAM,
            "selectionBand": SELECTION_BAND, "selectionPadX": SELECTION_PAD_X, "gapBias": GAP_BIAS, "tapDistance": TAP_DISTANCE,
            "gridLines": GRID_LINES, "aspectSlack": ASPECT_SLACK,
            "maskBlock": MASK_BLOCK, "maskPad": MASK_PAD, "maskRadius": MASK_RADIUS,
            "revealLit": REVEAL_LIT, "revealGrey": REVEAL_GREY, "cropPad": CROP_PAD,
            "ayahMarkScaleScan": AYAH_MARK_SCALE_SCAN, "borderGap": BORDER_GAP, "borderGapY": BORDER_GAP_Y,
            "minZoom": MIN_ZOOM, "maxZoom": MAX_ZOOM, "zoomedThreshold": ZOOMED_THRESHOLD,
            "swipeAxisRatio": SWIPE_AXIS_RATIO, "swipeDistance": SWIPE_DISTANCE, "swipeVelocity": SWIPE_VELOCITY,
            "zoomSnapHysteresis": ZOOM_SNAP_HYSTERESIS, "zoomQuantum": ZOOM_QUANTUM,
            "reflowRelax": REFLOW_RELAX, "reflowMaxStretch": REFLOW_MAX_STRETCH, "maxInkHeight": MAX_INK_HEIGHT,
            "surroundFadeMs": SURROUND_FADE_MS, "surroundFadeInk": SURROUND_FADE_INK,
        ]
        return all.mapValues { v in
            switch v {
            case let f as Float: return Double("\(f)") ?? Double(f)
            case let u as UInt32: return Double(u)
            case let i as Int: return Double(i)
            default: return 0
            }
        }
    }()
}

/// How a reflowed row fills the width, how the words are broken onto rows, and where the air
/// between two words comes from.
public enum QvpFill: Int { case ragged = 0, justified, centered }
public enum QvpBreaks: Int { case greedy = 0, even, fitted, printed }
public enum QvpGapMode: Int { case printed = 0, uniform }

/// Ask for a reflowed page: the same page width with bigger ink, so fewer words fit a row and
/// the rest move down. `zoom` is the ink size as a multiple of fit-to-width; 1 is the printed
/// page. Every other field has a default the engine picked and a reader never needs to change.
public struct QvpReflowSpec: Equatable {
    public var zoom: Float, fill: QvpFill, breaks: QvpBreaks, gaps: QvpGapMode
    public var wordGap: Float, relax: Float, maxStretch: Float
    public init(zoom: Float, fill: QvpFill = .centered, breaks: QvpBreaks = .fitted, gaps: QvpGapMode = .uniform,
                wordGap: Float = 1, relax: Float = QvpDefaults.REFLOW_RELAX, maxStretch: Float = QvpDefaults.REFLOW_MAX_STRETCH) {
        self.zoom = zoom; self.fill = fill; self.breaks = breaks; self.gaps = gaps
        self.wordGap = wordGap; self.relax = relax; self.maxStretch = maxStretch
    }
}

/// A mark id by its name, from the engine. A name the engine does not have is a fatal error;
/// `QvpEngine.markFromName` answers 255 for one.
public func markId(_ name: String) -> Int {
    let id = QvpEngine.markFromName(name)
    precondition(id != 255 || name == "unknown", "no mark is called \(name)")
    return id
}

/// 0xRRGGBBAA helpers.
public enum QvpColor {
    /// 0...1 → 0...255, rounded to the nearest step, as in every wrapper. NaN and out-of-range
    /// values clamp first, so a bad alpha is 0 or 255, never a trap.
    public static func alpha8(_ alpha: Float) -> UInt32 { UInt32(((alpha.isNaN ? 0 : min(max(alpha, 0), 1)) * 255).rounded()) }
    /// "#rgb", "#rgba", "#rrggbb" or "#rrggbbaa" → 0xRRGGBBAA (alpha applies to the forms without one).
    /// Any other string is a fatal error; `parsing(_:alpha:)` returns nil for one.
    public static func parse(_ hex: String, alpha: Float = 1) -> UInt32 {
        guard let c = parsing(hex, alpha: alpha) else { preconditionFailure("bad colour \(hex)") }
        return c
    }
    /// Parse a colour as `parse` does, or nil when the string is not in one of its forms.
    public static func parsing(_ hex: String, alpha: Float = 1) -> UInt32? {
        var c: UInt32 = 0
        let found = withBytes(hex) { p, n in qvp_color_parse(p, n, &c) }
        if found == 0 { return nil }
        return found == 1 ? c : withAlpha(c, alpha)
    }
    /// Replace the alpha of a 0xRRGGBBAA colour with `alpha`, 0 to 1.
    public static func withAlpha(_ rgba: UInt32, _ alpha: Float) -> UInt32 {
        (rgba & 0xFFFF_FF00) | alpha8(alpha)
    }
    /// Split a 0xRRGGBBAA colour into its channels, each 0 to 1.
    public static func components(_ rgba: UInt32) -> (r: CGFloat, g: CGFloat, b: CGFloat, a: CGFloat) {
        (CGFloat((rgba >> 24) & 255) / 255, CGFloat((rgba >> 16) & 255) / 255, CGFloat((rgba >> 8) & 255) / 255, CGFloat(rgba & 255) / 255)
    }
    /// Make an sRGB `CGColor` from a 0xRRGGBBAA colour.
    public static func cgColor(_ rgba: UInt32) -> CGColor {
        let c = components(rgba)
        return CGColor(srgbRed: c.r, green: c.g, blue: c.b, alpha: c.a)
    }
    /// CGColor (sRGB / RGB / grey) → 0xRRGGBBAA.
    public static func rgba(_ color: CGColor) -> UInt32 {
        let c = color.converted(to: CGColorSpace(name: CGColorSpace.sRGB)!, intent: .defaultIntent, options: nil) ?? color
        let k = c.components ?? [0, 0, 0, 1]
        let (r, g, b, a) = k.count >= 4 ? (k[0], k[1], k[2], k[3]) : (k[0], k[0], k[0], k.count > 1 ? k[1] : 1)
        func u(_ v: CGFloat) -> UInt32 { UInt32(truncatingIfNeeded: Int((v * 255).rounded()).clamped(0, 255)) }
        return (u(r) << 24) | (u(g) << 16) | (u(b) << 8) | u(a)
    }
}

extension Int { func clamped(_ lo: Int, _ hi: Int) -> Int { Swift.min(Swift.max(self, lo), hi) } }

/// What a style rule applies to (mirrors Sel in web/qvp.js and Selector in Kotlin).
public struct Selector {
    let c: QvpSelector
    init(_ kind: Int, _ a: Int = 0, _ b: Int = 0, _ cc: Int = 0) { c = QvpSelector(selector: UInt8(truncatingIfNeeded: kind), a: UInt32(truncatingIfNeeded: a), b: UInt32(truncatingIfNeeded: b), c: UInt32(truncatingIfNeeded: cc)) }
    /// Every path of the page.
    public static func page() -> Selector { Selector(0) }
    /// One path, by its index on the page.
    public static func path(_ i: Int) -> Selector { Selector(1, i) }
    /// The nth path of a word, counting from 0.
    public static func wordPath(_ w: Int, _ nth: Int) -> Selector { Selector(2, w, nth) }
    /// nth mark of the word (0-based, marks only)
    public static func wordMark(_ w: Int, _ nth: Int) -> Selector { Selector(3, w, nth) }
    /// The nth mark of a word that has this name, counting from 0.
    public static func wordMarkNamed(_ w: Int, _ mark: String, _ nth: Int = 0) -> Selector { Selector(4, w, markId(mark), nth) }
    /// The letters of a word, without its marks.
    public static func wordBody(_ w: Int) -> Selector { Selector(5, w) }
    /// Every mark of a word.
    public static func wordMarks(_ w: Int) -> Selector { Selector(6, w) }
    /// Every path of a word.
    public static func word(_ w: Int) -> Selector { Selector(7, w) }
    /// Every path of the words of an ayah, by surah and ayah number.
    public static func ayah(_ s: Int, _ a: Int) -> Selector { Selector(8, s, a) }
    /// Every path on a printed line, by its number from 1.
    public static func line(_ n: Int) -> Selector { Selector(9, n) }
    /// Every mark of one kind, by its name.
    public static func mark(_ name: String) -> Selector { Selector(10, markId(name)) }
    /// Every mark of one kind, by its id.
    public static func mark(_ id: Int) -> Selector { Selector(10, id) }
    /// Every mark of a category (`QvpCategory`).
    public static func category(_ c: Int) -> Selector { Selector(11, c) }
    /// Every mark of a family (`QvpFamily`).
    public static func family(_ f: Int) -> Selector { Selector(12, f) }
    /// Every path of a kind (`QvpKind`).
    public static func kind(_ k: Int) -> Selector { Selector(13, k) }
    /// Every path of the decorations of a kind (`QvpDecorationKind`).
    public static func decoration(_ k: Int) -> Selector { Selector(14, k) }
    /// Every path of one decoration, by its index on the page.
    public static func decorationIndex(_ i: Int) -> Selector { Selector(15, i) }
    /// A part (`QvpLetterPart`) of letter `letter` of word `w`. Needs a letter layer
    /// (`QvpPage.attachLetters`). With none it selects nothing, and the rule takes the layer
    /// when it comes. A part above 2 is a bad selector.
    public static func letter(_ w: Int, _ letter: Int, _ part: Int = QvpLetterPart.ALL) -> Selector { Selector(16, w, letter, part) }
    /// The nth mark of a letter in text order, counting from 0. Dots count. A body never does.
    public static func letterMark(_ w: Int, _ letter: Int, _ nth: Int) -> Selector { Selector(17, w, letter, nth) }
    /// Each member of a letter whose path has this mark, by its name, a body the page stores as
    /// a mark included.
    public static func letterMarkNamed(_ w: Int, _ letter: Int, _ mark: String) -> Selector { Selector(18, w, letter, markId(mark)) }
    /// Each member of a letter whose path has this mark, by its id.
    public static func letterMarkNamed(_ w: Int, _ letter: Int, _ id: Int) -> Selector { Selector(18, w, letter, id) }
    /// The paths that draw sign `index` of word `w`, as `QvpPage.wordSigns` counts them.
    public static func wordSign(_ w: Int, _ index: Int) -> Selector { Selector(20, w, index) }
    /// The ink of the characters of the `text` of word `w` from offset `first` to offset `last`, both
    /// included, a word-level mark included. `first` above `last` is a bad selector.
    public static func wordChars(_ w: Int, _ first: Int, _ last: Int) -> Selector { Selector(19, w, first, last) }
}

/// Letters by what they are (`QvpPage.findLetters`, `QvpPage.styleLetters`): the letters in
/// `scope` that are one character, carry one mark, or both.
public struct QvpLetterQuery {
    /// The words to look in.
    public var scope: Target
    /// The letter's character as a code point. 0 takes any letter.
    public var codePoint: UInt32
    /// A mark id that one of the letter's members must carry. 0 takes any letter.
    public var mark: Int
    /// What of each letter a style rule takes (`QvpLetterPart`). It does not filter `findLetters`.
    public var part: Int
    /// A query by code point and mark id, as the C struct holds them.
    public init(scope: Target = .page(), codePoint: UInt32 = 0, mark: Int = 0, part: Int = QvpLetterPart.ALL) {
        self.scope = scope; self.codePoint = codePoint; self.mark = mark; self.part = part
    }
    /// A query by character and mark name: `QvpLetterQuery("ن", mark: "shaddah")`. A nil
    /// character takes any letter, and a nil mark any mark.
    public init(_ text: Unicode.Scalar?, mark: String? = nil, scope: Target = .page(), part: Int = QvpLetterPart.ALL) {
        self.init(scope: scope, codePoint: text?.value ?? 0, mark: mark.map(markId) ?? 0, part: part)
    }
    /// A query by the letter's character as a string: one Unicode scalar, or "" for any letter.
    /// A string of more than one scalar is a programmer error, as a bad target string is.
    public init(text: String, mark: String? = nil, scope: Target = .page(), part: Int = QvpLetterPart.ALL) {
        let scalars = Array(text.unicodeScalars)
        precondition(scalars.count <= 1, "a letter query's text is one character, not \"\(text)\"")
        self.init(scalars.first, mark: mark, scope: scope, part: part)
    }
    /// The letter's character: `codePoint` as a string, "" for 0 and for a number that is no
    /// Unicode scalar.
    public var text: String { codePoint == 0 ? "" : (Unicode.Scalar(codePoint).map { String(Character($0)) } ?? "") }
    /// Run `body` with a C QvpLetterQuery whose scope's `words` pointer is valid for the call.
    func withC<R>(_ body: (UnsafePointer<QvpFFI.QvpLetterQuery>) -> R) -> R {
        scope.withC { (tp: UnsafePointer<QvpTarget>) -> R in
            var q = QvpFFI.QvpLetterQuery()
            q.scope = tp.pointee
            q.text = codePoint
            q.mark = UInt8(truncatingIfNeeded: mark)
            q.part = UInt8(truncatingIfNeeded: part)
            return withUnsafePointer(to: &q, body)
        }
    }
}

/// What resolves to a word list (mirrors T in web/qvp.js and Target in Kotlin).
/// Strings: "page", "2:255", "2:255:3", "2:255-257", "line:7", "surah:2".
public struct Target {
    let kind: Int; let a: Int; let b: Int; let c: Int; let words: [UInt32]
    init(_ kind: Int, _ a: Int = 0, _ b: Int = 0, _ c: Int = 0, _ words: [UInt32] = []) { self.kind = kind; self.a = a; self.b = b; self.c = c; self.words = words }
    /// Every word of the page.
    public static func page() -> Target { Target(0) }
    /// One word, by its index on the page.
    public static func word(_ i: Int) -> Target { Target(1, i) }
    /// A list of words, by their indices on the page.
    public static func words(_ ws: [Int]) -> Target { Target(2, 0, 0, 0, ws.map { UInt32(truncatingIfNeeded: $0) }) }
    /// The words of an ayah on this page, by surah and ayah number.
    public static func ayah(_ s: Int, _ a: Int) -> Target { Target(3, s, a) }
    /// The words of the ayahs `a` to `b` of a surah on this page.
    public static func ayahRange(_ s: Int, _ a: Int, _ b: Int) -> Target { Target(4, s, a, b) }
    /// The words of a printed line, by its number from 1.
    public static func line(_ n: Int) -> Target { Target(5, n) }
    /// The words of a surah on this page.
    public static func surah(_ s: Int) -> Target { Target(6, s) }
    /// The words from index `a` to index `b`, both included, in either order.
    public static func range(_ a: Int, _ b: Int) -> Target { Target(7, a, b) }
    /// Parse a string key; "s:a:w" word keys need the page to resolve (see QvpPage.target).
    /// The engine reads the string: a number is in ASCII digits and fits its field.
    /// A key in none of these forms, or with a number out of range, is a fatal error;
    /// `Target(parsing:page:)` returns nil for one.
    public static func parse(_ s: String, page: QvpPage? = nil) -> Target {
        guard let t = Target(parsing: s, page: page) else { preconditionFailure("bad target \(s)") }
        return t
    }
    /// Parse a string key as `parse` does, or nil when it names no target.
    public init?(parsing s: String, page: QvpPage? = nil) {
        guard let t = Target.parsed(s, page: page) else { return nil }
        self = t
    }
    private static func parsed(_ s: String, page: QvpPage?) -> Target? {
        var t = QvpFFI.QvpTarget()
        let found = withBytes(s) { p, n in qvp_target_parse(p, n, &t) }
        if found == 0 { return nil }
        if found == 2 {
            let i = page?.findWord(Int(t.a), Int(t.b), Int(t.c)) ?? -1
            return i >= 0 ? word(i) : words([])
        }
        return Target(Int(t.target), Int(t.a), Int(t.b), Int(t.c))
    }
    /// Run `body` with a C QvpTarget whose `words` pointer is valid for the call.
    func withC<R>(_ body: (UnsafePointer<QvpTarget>) -> R) -> R {
        words.withUnsafeBufferPointer { wp in
            var t = QvpTarget(target: UInt8(truncatingIfNeeded: kind), a: UInt32(truncatingIfNeeded: a), b: UInt32(truncatingIfNeeded: b), c: UInt32(truncatingIfNeeded: c), words: wp.baseAddress, n_words: UInt32(truncatingIfNeeded: wp.count))
            return withUnsafePointer(to: &t, body)
        }
    }
}

public struct QvpWord: Equatable {
    public let index: Int, surah: Int, ayah: Int, word: Int, line: Int, ayahIndex: Int, lineIndex: Int
    public let x0: Float, y0: Float, x1: Float, y1: Float
    public let text: String, firstPath: Int, nPaths: Int
    public var wordKey: String { "\(surah):\(ayah):\(word)" }
    public var ayahKey: String { "\(surah):\(ayah)" }
}
public struct QvpAyah: Equatable {
    public let index: Int, surah: Int, ayah: Int, fragment: Int, fragments: Int, flags: Int, rubuAlHizb: Int, firstWord: Int, nWords: Int, ayahMarkDecoration: Int
    public let x0: Float, y0: Float, x1: Float, y1: Float
}
public struct QvpLine: Equatable {
    public let index: Int, lineNumber: Int, isHeader: Bool, firstWord: Int, nWords: Int
    public let x0: Float, y0: Float, x1: Float, y1: Float, bandY0: Float, bandY1: Float, center: Float
}
public struct QvpDecoration: Equatable {
    public let index: Int, decoration: Int, surah: Int, ayah: Int, line: Int
    public let x0: Float, y0: Float, x1: Float, y1: Float
    public let text: String, firstPath: Int, nPaths: Int
}
/// The one hit shape for every hit test; the exact variants report distance 0. `isExact` is true only when the point is inside an outline. Indices are -1 when absent.
public struct QvpHit: Equatable { public let word: Int, path: Int, decoration: Int, line: Int, sign: Int, distance: Float, isExact: Bool }
/// One path of a letter (`QvpPage.letterMembers`): a page path, or a piece cut from an outline
/// that joins letters, at an index past the page's own paths. Draw it with the page's geometry
/// and colours, as any other path.
public struct QvpLetterMember: Equatable {
    /// The path index. `at` is its code-point offset in the word's `text`, -1 when none: a body and its dots carry
    /// the letter's. `mark` is the mark id of the path, 0 for body ink.
    public let path: Int, at: Int, mark: Int
    /// True for a body member of the letter, and for a piece cut from a joined outline.
    public let isBody: Bool, isCut: Bool
    /// The mark's name, from the engine. It is "" for body ink.
    public var markName: String { QvpEngine.markName(mark) }
}
/// One letter of a word (`QvpPage.letter`, `QvpPage.letters`).
public struct QvpLetter: Equatable {
    /// The word, the letter's index in it, and the letter's code-point offset in the word's `text` (-1 when none).
    public let word: Int, index: Int, at: Int
    /// The letter's character, as a code point.
    public let codePoint: UInt32
    /// How many members the letter has, and how many of them are not body (dots included).
    public let nMembers: Int, nMarks: Int
    /// The first other offset the body draws, such as a tatweel (-1 when none), and how many such
    /// offsets there are. `QvpPage.letterAtOffset` gives the letter of each one.
    public let moreAt: Int, nMoreAt: Int
    /// The letter's box in page units: the union of its members' boxes. A piece can reach past
    /// its word's box.
    public let x0: Float, y0: Float, x1: Float, y1: Float
    /// False when no member has an outline.
    public let hasInk: Bool
    /// The paths of the letter, in the engine's order: the bodies first, then the marks in text order.
    public let members: [QvpLetterMember]
    /// The letter's character, as a string.
    public var text: String { Unicode.Scalar(codePoint).map { String(Character($0)) } ?? "" }
    /// The members that are not body, in the engine's order: `marks[n]` is what
    /// `Selector.letterMark(word, index, n)` takes.
    public var marks: [QvpLetterMember] { members.filter { !$0.isBody } }
}
/// The letter under a point (`QvpPage.hitTestLetter`). Indices are -1 when absent. `letter` is -1
/// for a word-level mark. `line` is the word's printed line index. `distance` is in page units: 0
/// on ink and in a letter's counter, else the distance to the letter's box. `mark` is the mark id
/// of the path hit. `isBody` is true when the path is a body member of its letter.
public struct QvpLetterHit: Equatable {
    /// The word, the letter's index in it, the path hit, its offset, the word's line and the
    /// index among the word's signs that the path draws.
    public let word: Int, letter: Int, path: Int, at: Int, line: Int, sign: Int
    /// The distance to the letter's box, page units.
    public let distance: Float
    /// The mark id of the path hit. 0 for body ink and a near hit.
    public let mark: Int
    /// True when the point is on the ink of the path, and when the path is a body member.
    public let isExact: Bool, isBody: Bool
    /// The mark's name, from the engine. It is "" for body ink.
    public var markName: String { QvpEngine.markName(mark) }
}
public struct QvpHitOptions: Equatable {
    public var maxDistance: Float, gapBias: Float, preferExact: Bool
    public init(maxDistance: Float = 0, gapBias: Float = QvpDefaults.GAP_BIAS, preferExact: Bool = true) { self.maxDistance = maxDistance; self.gapBias = gapBias; self.preferExact = preferExact }
}
public struct QvpBox: Equatable { public let id: Int, line: Int, x0: Float, y0: Float, x1: Float, y1: Float, color: UInt32, radius: Float }
public struct QvpHitArea: Equatable { public let word: Int, line: Int, x0: Float, y0: Float, x1: Float, y1: Float, inkX0: Float, inkY0: Float, inkX1: Float, inkY1: Float }
public struct QvpLineBand: Equatable { public let line: Int, lineNumber: Int, y0: Float, y1: Float, mid: Float, inkY0: Float, inkY1: Float }
/// Spacing only opens up: `lineSpacing` < 1 is clamped by the engine. `gridLines` 0 = the page's own grid.
public struct QvpLayoutSpec: Equatable {
    public var viewportW: Float, viewportH: Float, padTop: Float, padBottom: Float, padLeft: Float, padRight: Float, lineSpacing: Float, fillHeight: Bool, gridLines: Int
    /// Printed side margins to cut, in page units (0 = keep the print's margins).
    public var cropLeft: Float, cropRight: Float
    /// The page inside the padding is never wider than its height there times
    /// `pageW / pageH · maxAspectSlack` (0 = no bound).
    public var maxAspectSlack: Float
    /// Break the words onto rows of the page's own width. `nil`, or a zoom of 1 or less, lays
    /// the page out as printed; the other knobs are then what the zoom control reflows it with.
    public var reflow: QvpReflowSpec?
    /// How big a banner — a surah name, a basmalah — may get as the reader zooms in, as a
    /// multiple of its PRINTED size. 0 leaves it uncapped: the drawing grows with the words
    /// around it until it fills the row, which for a surah name is about five times the print.
    /// 1 holds it at the printed size however far the reader zooms — what a host drawing its
    /// own frame around the name wants, since the frame has a shape to keep. Only a reflowed
    /// page grows a banner at all.
    public var bannerZoom: Float
    /// Draw source-native frames around surah names on the printed page. Reflow stays frameless.
    public var surahHeaderFrames: Bool
    /// Keep a dressed page's border and labels when the reader enlarges it. By default an enlarged
    /// page leaves them out and the text takes the whole width.
    public var keepSurround: Bool
    public init(viewportW: Float, viewportH: Float, padTop: Float = 0, padBottom: Float = 0, padLeft: Float = 0, padRight: Float = 0, lineSpacing: Float = 1, fillHeight: Bool = false, gridLines: Int = 0,
                cropLeft: Float = 0, cropRight: Float = 0, maxAspectSlack: Float = 0, reflow: QvpReflowSpec? = nil, bannerZoom: Float = 0, surahHeaderFrames: Bool = true, keepSurround: Bool = false) {
        self.viewportW = viewportW; self.viewportH = viewportH; self.padTop = padTop; self.padBottom = padBottom; self.padLeft = padLeft; self.padRight = padRight
        self.lineSpacing = lineSpacing; self.fillHeight = fillHeight; self.gridLines = gridLines
        self.cropLeft = cropLeft; self.cropRight = cropRight; self.maxAspectSlack = maxAspectSlack; self.reflow = reflow
        self.bannerZoom = bannerZoom; self.surahHeaderFrames = surahHeaderFrames; self.keepSurround = keepSurround
    }
    var c: QvpFFI.QvpLayoutSpec {
        // a zoom of 0 is the printed page, and 255 asks the engine for its own default
        let r = reflow
        return QvpFFI.QvpLayoutSpec(struct_size: UInt32(MemoryLayout<QvpFFI.QvpLayoutSpec>.stride), viewport_w: viewportW, viewport_h: viewportH, pad_top: padTop, pad_bottom: padBottom, pad_left: padLeft, pad_right: padRight, line_spacing: lineSpacing,
                             fill_height: fillHeight ? 1 : 0, grid_lines: UInt32(truncatingIfNeeded: gridLines), crop_left: cropLeft, crop_right: cropRight, max_aspect_slack: maxAspectSlack,
                             reflow_zoom: r?.zoom ?? 0,
                             reflow_fill: r.map { UInt8(truncatingIfNeeded: $0.fill.rawValue) } ?? 255,
                             reflow_breaks: r.map { UInt8(truncatingIfNeeded: $0.breaks.rawValue) } ?? 255,
                             reflow_gaps: r.map { UInt8(truncatingIfNeeded: $0.gaps.rawValue) } ?? 1,
                             reflow_word_gap: r?.wordGap ?? 1,
                             reflow_max_stretch: r?.maxStretch ?? 0,
                             reflow_relax: r?.relax ?? -1,
                             banner_zoom: bannerZoom,
                             surah_header_frames: surahHeaderFrames ? 1 : 0, _pad: (0, 0, 0), keep_surround: keepSurround ? 1 : 0, _pad2: (0, 0, 0))
    }
}
/// The grid a page is laid out inside: the mushaf's line count and the printed line spacing (page units).
public struct QvpGrid: Equatable { public let nLines: Int, lineSpacing: Float }
/// Page → viewport. On a printed page, viewX = offsetX + x*scale ; viewY = offsetY + (y + lineDy[line])*scale, except on an opening page in a
/// page frame, whose lines are bigger too: there `QvpPage.layoutPlacements()[line]` maps a line. A reflowed
/// page (`reflowed`) moves words, not lines, so `lineDy` places no path there: draw through `QvpPage.layoutDrawList` and
/// `QvpPage.layoutPlacements`, and ask `QvpPage.wordBoundsView` where a word is. Draw at fitX + fitScale*viewX,
/// fitY + fitScale*viewY, and put the host's pan and zoom on top. On a printed page `fitScale` shrinks the content to
/// fit both the viewport width and height (never above 1), and the content is centred. On a reflowed page `fitScale` is
/// 1 and the host scrolls: the content is centred across the viewport, and its top is at the top of the viewport. A
/// page border and the labels around it are part of the content (`QvpPage.dress`).
public final class QvpLayout {
    /// The page-to-viewport scale and offset, the content size in viewport points, and the line
    /// spacing in page units.
    public let scale: Float, offsetX: Float, offsetY: Float, contentW: Float, contentH: Float, lineSpacing: Float
    /// Per printed line, or per row when the page is reflowed: the shift down in page units, and the
    /// top and bottom of its slot.
    public let lineDy: [Float], slotTop: [Float], slotBottom: [Float]
    /// The view transform for the content: shrunk to fit and centred on a printed page, scale 1
    /// and scrolled on a reflowed one.
    public let fitScale: Float, fitX: Float, fitY: Float
    /// True when this layout broke the words onto rows of its own, and how many rows it made.
    /// A reflowed page places paths by group (`QvpPage.layoutGroups`), not by printed line.
    public let reflowed: Bool, rows: Int
    init(scale: Float, offsetX: Float, offsetY: Float, contentW: Float, contentH: Float, lineSpacing: Float, lineDy: [Float], slotTop: [Float], slotBottom: [Float], fitScale: Float = 1, fitX: Float = 0, fitY: Float = 0, reflowed: Bool = false, rows: Int = 0) {
        self.scale = scale; self.offsetX = offsetX; self.offsetY = offsetY; self.contentW = contentW; self.contentH = contentH; self.lineSpacing = lineSpacing; self.lineDy = lineDy; self.slotTop = slotTop; self.slotBottom = slotBottom
        self.fitScale = fitScale; self.fitX = fitX; self.fitY = fitY
        self.reflowed = reflowed; self.rows = rows
    }
}

/// Where one group of paths is placed on a reflowed page: a point `p` in page units is drawn at
/// `(kx·p.x + dx, ky·p.y + dy)`, still in page units, before the layout's own scale and offset.
/// A word is always placed with `kx == ky == 1`: it moves, it is never resized or reshaped.
public struct QvpPlacement: Equatable {
    public let dx: Float, dy: Float, kx: Float, ky: Float
    public static let identity = QvpPlacement(dx: 0, dy: 0, kx: 1, ky: 1)
}

/// One drawing of one path: the path, and which of `QvpPage.layoutPlacements()` it goes under.
public struct QvpDraw: Equatable { public let path: Int, placement: Int }

/// One more drawing of a decoration's paths, at another placement: the sajdah line uses it when
/// the words it marks end up on two rows.
public struct QvpRepeat: Equatable { public let firstPath: Int, nPaths: Int, placement: QvpPlacement }
public struct QvpHighlightStyle: Equatable {
    public var mode: HighlightMode, ink: UInt32, band: UInt32, height: BandHeight, padX: Float, padY: Float, radius: Float, seam: Float, transitionMs: Int, layer: Int
    public init(mode: HighlightMode = .band, ink: UInt32 = QvpDefaults.HIGHLIGHT_INK, band: UInt32 = QvpDefaults.HIGHLIGHT_BAND, height: BandHeight = .lineSpacing, padX: Float = QvpDefaults.HIGHLIGHT_PAD_X, padY: Float = QvpDefaults.HIGHLIGHT_PAD_Y, radius: Float = 0, seam: Float = QvpDefaults.HIGHLIGHT_SEAM, transitionMs: Int = 0, layer: Int = QvpLayer.HIGHLIGHT) {
        self.mode = mode; self.ink = ink; self.band = band; self.height = height; self.padX = padX; self.padY = padY; self.radius = radius; self.seam = seam; self.transitionMs = transitionMs; self.layer = layer
    }
    var c: QvpFFI.QvpHighlightStyle {
        QvpFFI.QvpHighlightStyle(struct_size: UInt32(MemoryLayout<QvpFFI.QvpHighlightStyle>.stride), mode: UInt8(truncatingIfNeeded: mode.rawValue), height: UInt8(truncatingIfNeeded: height.rawValue), ink: ink, band: band, pad_x: padX, pad_y: padY, radius: radius, seam: seam, transition_ms: UInt32(truncatingIfNeeded: transitionMs), layer: Int32(truncatingIfNeeded: layer))
    }
}
/// Colours that are nil (or alpha 0) leave that colour alone.
public struct QvpTheme: Equatable {
    public var ink: UInt32?, diacritics: UInt32?, dots: UInt32?, waqf: UInt32?, sifr: UInt32?, ayahMark: UInt32?, ayahNumber: UInt32?, surahHeader: UInt32?
    public var marks: [String: UInt32], transitionMs: Int
    public init(ink: UInt32? = nil, diacritics: UInt32? = nil, dots: UInt32? = nil, waqf: UInt32? = nil, sifr: UInt32? = nil, ayahMark: UInt32? = nil, ayahNumber: UInt32? = nil, surahHeader: UInt32? = nil, marks: [String: UInt32] = [:], transitionMs: Int = 0) {
        self.ink = ink; self.diacritics = diacritics; self.dots = dots; self.waqf = waqf; self.sifr = sifr; self.ayahMark = ayahMark; self.ayahNumber = ayahNumber; self.surahHeader = surahHeader; self.marks = marks; self.transitionMs = transitionMs
    }
}
public struct QvpSurah: Equatable { public let number: Int, ayahCount: Int, hasSurahHeader: Bool, hasBasmalah: Bool, place: String, surahHeaderDecoration: Int, arabic: String, latin: String, english: String }
public struct QvpDivision: Equatable { public let division: Division, number: Int, surah: Int, ayah: Int, line: Int, ayahIndex: Int }
public struct QvpAyahMark: Equatable { public let decoration: Int, surah: Int, ayah: Int, line: Int, cx: Float, cy: Float, r: Float, ornamentPath: Int, ayahNumberPath: Int }
/// `x0 … y1` is the box a surah frame fills, `titleX0 … titleY1` the title ink in it.
public struct QvpSurahHeader: Equatable { public let decoration: Int, surah: Int, line: Int, x0: Float, y0: Float, x1: Float, y1: Float, titleX0: Float, titleY0: Float, titleX1: Float, titleY1: Float }
public struct QvpRosette: Equatable { public let decoration: Int, surah: Int, ayah: Int, juz: Int, hizb: Int, nisf: Int, rubuAlHizb: Int, rubuAlHizbInHizb: Int }
public struct QvpSajdah: Equatable { public let decoration: Int, surah: Int, ayah: Int, signPath: Int }
public struct QvpMatch: Equatable { public let word: Int, index: Int, isLooseMatch: Bool, wordKey: String, text: String }
public struct QvpCropBounds: Equatable { public let x0: Float, y0: Float, x1: Float, y1: Float, nWords: Int, ayahMarkDecoration: Int }
public struct QvpAtlasSurah: Equatable { public let number: Int, page: Int, ayahCount: Int, place: String, arabic: String, latin: String, english: String }
public struct QvpAtlasRubuAlHizb: Equatable { public let rubuAlHizb: Int, surah: Int, ayah: Int, page: Int; public var ayahKey: String { "\(surah):\(ayah)" } }

// ── C interop helpers ──
extension QvpStr {
    var string: String {
        guard let p = ptr, len > 0 else { return "" }
        return String(decoding: UnsafeBufferPointer(start: p, count: Int(len)), as: UTF8.self)
    }
}
func index(_ v: UInt32) -> Int { v == QVP_NONE ? -1 : Int(v) }
func place(_ p: UInt8) -> String { QvpEngine.placeName(Int(p)) }
/// Call an `(out, cap) → total` C function, growing the buffer until everything fits.
func collect<T>(_ initial: Int = 256, _ f: (UnsafeMutablePointer<T>, UInt32) -> UInt32) -> [T] {
    var cap = initial
    while true {
        var total: UInt32 = 0
        let buf = [T](unsafeUninitializedCapacity: cap) { p, n in total = f(p.baseAddress!, UInt32(truncatingIfNeeded: cap)); n = Swift.min(Int(total), cap) }
        if Int(total) <= cap { return buf }
        cap = Int(total)
    }
}
func withBytes<R>(_ s: String, _ body: (UnsafePointer<UInt8>, UInt32) -> R) -> R {
    var b = Array(s.utf8); if b.isEmpty { b = [0] }
    let n = UInt32(truncatingIfNeeded: s.utf8.count)
    return b.withUnsafeBufferPointer { body($0.baseAddress!, n) }
}
