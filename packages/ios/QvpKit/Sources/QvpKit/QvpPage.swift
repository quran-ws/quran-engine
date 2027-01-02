// One loaded page and the cross-page atlas, over the C ABI in qvp.h.
// Geometry is copied out of the engine once; everything that decides (hit-testing, layout,
// styles, highlights, masks, search) stays inside the engine. Mirrors web/qvp.js and the
// Kotlin QvpPage — see docs/API.md.
import Foundation
import CoreGraphics
import QvpFFI

public enum QvpError: Error {
    case badPage, badAtlas, badPassage, badOrnaments, badTajweed, missingPage
    /// Why the last load on this thread failed, in English; empty when it did not. Read it in the
    /// `catch` of that load.
    public static var lastReason: String { var s = QvpStr(); qvp_last_error(&s); return s.string }
}

/// The language of a text the engine writes for a reader.
public enum QvpLanguage: UInt8 { case english = 0, arabic = 1 }

public final class QvpPage {
    private var h: OpaquePointer?

    public let width: Float, height: Float, pageNo: Int
    /// The counts of the page's lines, ayahs, words and decorations.
    public let nLines: Int, nAyahs: Int, nWords: Int, nDecorations: Int
    /// The paths of the page. After `attachLetters`, this count includes the pieces of the
    /// letter layer, which come after the page's own paths.
    public private(set) var nPaths: Int
    /// path ops: 0 MoveTo 1 LineTo 2 QuadTo 3 CubicTo 4 Close
    public private(set) var ops: [UInt8]
    /// x,y pairs consumed in order by the ops
    public private(set) var pts: [Float]
    /// stride 8 per path: opStart, opCount, ptStart, ptCount, flags, word, line, extra
    public private(set) var table: [UInt32]
    public let words: [QvpWord], ayahs: [QvpAyah], lines: [QvpLine], decorations: [QvpDecoration]
    public let lineSpacing: Float
    public private(set) var currentLayout: QvpLayout?
    public private(set) var defaultInk: UInt32 = QvpDefaults.INK
    private var paths: [CGPath]?
    /// True after an attach that the engine took. A view reads the draw revision only then:
    /// with no layer the revision stays 0, so a page with no layer makes no extra call.
    private(set) var lettersAttached = false
    /// The ornament display list and the dress revision it was read at.
    var dressDraws: (revision: Int, draws: [OrnamentDraw])?
    /// The paths of the set the page wears. The page holds them itself: closing the set takes
    /// no dress off.
    var wornPaths: OrnamentPaths?
    /// Tells this page from every other one in the key of a cached image. A memory address
    /// does not: a new page can take the address of one that is gone.
    let serial = QvpPage.nextSerial()
    private static let serialLock = NSLock()
    private static var lastSerial = 0
    private static func nextSerial() -> Int {
        serialLock.lock(); defer { serialLock.unlock() }
        lastSerial += 1
        return lastSerial
    }

    /// Load a `NNN.qvp` page; bytes are copied by the engine.
    public init(bytes: Data) throws {
        h = bytes.withUnsafeBytes { qvp_page_load($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        guard let h else { throw QvpError.badPage }
        var info = QvpPageInfo(); qvp_page_info(h, &info)
        width = info.width; height = info.height; pageNo = Int(info.page)
        nLines = Int(info.n_lines); nAyahs = Int(info.n_ayahs); nWords = Int(info.n_words); nPaths = Int(info.n_paths); nDecorations = Int(info.n_decorations)
        var g = QvpGeometry(); qvp_geometry(h, &g)
        ops = Array(UnsafeBufferPointer(start: g.ops, count: Int(g.ops_len)))
        pts = Array(UnsafeBufferPointer(start: g.pts, count: Int(g.pts_len)))
        table = Array(UnsafeBufferPointer(start: g.table, count: Int(g.n_paths) * 8))
        words = (0..<Int(info.n_words)).map { k in
            var w = QvpWordInfo(); _ = qvp_word_info(h, UInt32(truncatingIfNeeded: k), &w)
            return QvpWord(index: k, surah: Int(w.surah), ayah: Int(w.ayah), word: Int(w.word), line: Int(w.line_number), ayahIndex: Int(w.ayah_index), lineIndex: Int(w.line_index),
                           x0: w.x0, y0: w.y0, x1: w.x1, y1: w.y1, text: w.text.string, firstPath: Int(w.first_path), nPaths: Int(w.n_paths))
        }
        ayahs = (0..<Int(info.n_ayahs)).map { k in
            var a = QvpAyahInfo(); _ = qvp_ayah_info(h, UInt32(truncatingIfNeeded: k), &a)
            return QvpAyah(index: k, surah: Int(a.surah), ayah: Int(a.ayah), fragment: Int(a.fragment), fragments: Int(a.fragments), flags: Int(a.flags), rubuAlHizb: Int(a.rubu_al_hizb), firstWord: Int(a.first_word), nWords: Int(a.n_words),
                           ayahMarkDecoration: index(a.ayah_mark_decoration), x0: a.x0, y0: a.y0, x1: a.x1, y1: a.y1)
        }
        lines = (0..<Int(info.n_lines)).map { k in
            var l = QvpLineInfo(); _ = qvp_line_info(h, UInt32(truncatingIfNeeded: k), &l)
            return QvpLine(index: k, lineNumber: Int(l.line_number), isHeader: l.is_header != 0, firstWord: Int(l.first_word), nWords: Int(l.n_words),
                           x0: l.x0, y0: l.y0, x1: l.x1, y1: l.y1, bandY0: l.band_y0, bandY1: l.band_y1, center: l.center)
        }
        decorations = (0..<Int(info.n_decorations)).map { k in
            var d = QvpDecorationInfo(); _ = qvp_decoration_info(h, UInt32(truncatingIfNeeded: k), &d)
            return QvpDecoration(index: k, decoration: Int(d.decoration), surah: Int(d.surah), ayah: Int(d.ayah), line: Int(d.line), x0: d.x0, y0: d.y0, x1: d.x1, y1: d.y1,
                                 text: d.text.string, firstPath: Int(d.first_path), nPaths: Int(d.n_paths))
        }
        lineSpacing = qvp_page_line_spacing(h)
    }
    deinit { close() }
    /// Free the native page. A second call does nothing.
    public func close() { if let p = h { qvp_page_free(p); h = nil } }
    /// False once `close()` has run. A renderer racing a host's page teardown
    /// must check this before calling into the engine: every engine call on
    /// a closed page stops the program with the fatal error `QvpPage is closed`.
    public var isOpen: Bool { h != nil }
    /// The engine handle. Internal: the wrapper marshals through it, no app ever sees it.
    /// A closed page has none. A call on it is a programming error, as an index out of range
    /// is, so this stops the program with a message that names the page, in every build.
    var p: OpaquePointer { guard let h else { fatalError("QvpPage is closed") }; return h }

    // ── geometry ──
    public func pathOpStart(_ i: Int) -> Int { Int(table[i * 8]) }
    public func pathOpCount(_ i: Int) -> Int { Int(table[i * 8 + 1]) }
    public func pathPtStart(_ i: Int) -> Int { Int(table[i * 8 + 2]) }
    public func pathPtCount(_ i: Int) -> Int { Int(table[i * 8 + 3]) }
    public func pathFlags(_ i: Int) -> UInt32 { table[i * 8 + 4] }
    public func pathKind(_ i: Int) -> Int { Int(pathFlags(i) & 0xff) }
    public func pathMark(_ i: Int) -> Int { Int((pathFlags(i) >> 8) & 0xff) }
    public func pathFamily(_ i: Int) -> Int { Int((pathFlags(i) >> 16) & 0xff) }
    public func pathEvenOdd(_ i: Int) -> Bool { (pathFlags(i) >> 24) & 1 == 1 }
    /// Whether path `i` is a letter piece cut from the same outline as the path before it.
    public func pathContinues(_ i: Int) -> Bool { (pathFlags(i) >> 24) & 4 == 4 }
    public func pathWord(_ i: Int) -> Int { index(table[i * 8 + 5]) }
    public func pathLine(_ i: Int) -> Int { Int(table[i * 8 + 6]) }
    public func pathCategory(_ i: Int) -> Int { Int(table[i * 8 + 7] & 0xff) }
    public func pathNthInWord(_ i: Int) -> Int { Int((table[i * 8 + 7] >> 8) & 0xff) }
    public func pathNthMark(_ i: Int) -> Int { let n = Int((table[i * 8 + 7] >> 16) & 0xff); return n == 0xff ? -1 : n }
    /// One CGPath per engine path, in page units, built once. Fill with `pathEvenOdd(i)` as the rule.
    public func buildPaths() -> [CGPath] {
        if let paths { return paths }
        var out: [CGPath] = []; out.reserveCapacity(nPaths)
        for i in 0..<nPaths {
            let m = CGMutablePath()
            var o = pathOpStart(i); let oe = o + pathOpCount(i); var k = pathPtStart(i)
            while o < oe {
                switch ops[o] {
                case 0: m.move(to: CGPoint(x: CGFloat(pts[k]), y: CGFloat(pts[k + 1]))); k += 2
                case 1: m.addLine(to: CGPoint(x: CGFloat(pts[k]), y: CGFloat(pts[k + 1]))); k += 2
                case 2: m.addQuadCurve(to: CGPoint(x: CGFloat(pts[k + 2]), y: CGFloat(pts[k + 3])), control: CGPoint(x: CGFloat(pts[k]), y: CGFloat(pts[k + 1]))); k += 4
                case 3: m.addCurve(to: CGPoint(x: CGFloat(pts[k + 4]), y: CGFloat(pts[k + 5])), control1: CGPoint(x: CGFloat(pts[k]), y: CGFloat(pts[k + 1])), control2: CGPoint(x: CGFloat(pts[k + 2]), y: CGFloat(pts[k + 3]))); k += 6
                case 4: m.closeSubpath()
                default: break
                }
                o += 1
            }
            out.append(m)
        }
        paths = out; return out
    }

    // ── words / text ──
    public func wordKey(_ i: Int) -> String { words[i].wordKey }
    /// The word alone as quran-text writes it, in the encoding of the KFGQPC font: it draws right
    /// only with that font. The offsets of letters and tajweed count in it. "" for no such word.
    public func wordText(_ i: Int) -> String { let k = Int(UInt32(truncatingIfNeeded: i)); return words.indices.contains(k) ? words[k].text : "" }
    /// The word in standard Unicode, without signs: for labels and copying. "" for no such word.
    public func wordTextStandard(_ i: Int) -> String { var s = QvpStr(); return qvp_word_text_standard(p, UInt32(truncatingIfNeeded: i), &s) != 0 ? s.string : "" }
    /// The signs written beside a word, in printed order.
    public func wordSigns(_ i: Int) -> [QvpSign] {
        let v: [QvpFFI.QvpSign] = collect(8) { o, c in qvp_word_signs(p, UInt32(truncatingIfNeeded: i), o, c) }
        return v.compactMap { g in
            guard let kind = QvpSignKind(rawValue: Int(g.kind)), let side = QvpSignSide(rawValue: Int(g.side)), let c = Unicode.Scalar(g.sign) else { return nil }
            return QvpSign(kind: kind, side: side, sign: String(Character(c)))
        }
    }
    /// The sign path `i` draws, or nil.
    public func pathSign(_ i: Int) -> QvpPathSign? {
        var w: UInt32 = 0, n: UInt32 = 0
        return qvp_path_sign(p, UInt32(truncatingIfNeeded: i), &w, &n) != 0 ? QvpPathSign(word: Int(w), index: Int(n)) : nil
    }
    /// The index of the word `surah:ayah:word` on this page, or -1.
    public func findWord(_ surah: Int, _ ayah: Int, _ word: Int) -> Int { Int(qvp_find_word(p, UInt32(clamping: surah), UInt32(clamping: ayah), UInt32(clamping: word))) }
    public func target(_ s: String) -> Target { Target.parse(s, page: self) }
    public func targetWords(_ t: Target) -> [Int] { t.withC { tp in collect(512) { o, c in qvp_target_words(p, tp, o, c) } }.map { Int($0) } }
    public func targetWords(_ s: String) -> [Int] { targetWords(target(s)) }
    public func targetWords(_ ws: [Int]) -> [Int] { targetWords(Target.words(ws)) }
    /// The text of a target. `standard` takes the words in standard Unicode, false their `text`,
    /// which needs the KFGQPC font. `signs` adds the signs: with `standard`, the waqf and sajdah
    /// signs; without it, every sign.
    public func text(_ t: Target, standard: Bool = true, signs: Bool = true, wordSep: String = " ", lineSep: String = "\n") -> String {
        withBytes(wordSep) { wp, wn in withBytes(lineSep) { lp, ln in t.withC { tp in var s = QvpStr(); qvp_text(p, tp, standard ? 1 : 0, signs ? 1 : 0, wp, wn, lp, ln, &s); return s.string } } }
    }
    /// `text(_:standard:signs:wordSep:lineSep:)` of a target string such as `2:255`; the page by default.
    public func text(_ s: String = "page", standard: Bool = true, signs: Bool = true, wordSep: String = " ", lineSep: String = "\n") -> String {
        text(target(s), standard: standard, signs: signs, wordSep: wordSep, lineSep: lineSep)
    }
    /// The words of the page that match `query`, at most `limit` of them (0 = all).
    public func search(_ query: String, mode: SearchMode = .includes, normalize: Bool = true, looseMatch: Bool = true, limit: Int = 0) -> [QvpMatch] {
        let v: [QvpFFI.QvpMatch] = withBytes(query) { qp, qn in collect(256) { o, c in qvp_search(p, qp, qn, UInt8(truncatingIfNeeded: mode.rawValue), normalize ? 1 : 0, looseMatch ? 1 : 0, UInt32(truncatingIfNeeded: limit), o, c) } }
        return v.map { m in let w = Int(m.word); return QvpMatch(word: w, index: Int(m.index), isLooseMatch: m.is_loose_match != 0, wordKey: wordKey(w), text: words[w].text) }
    }
    /// A citation such as `2:255-257, 3:1` for a word list.
    public func citation(_ ws: [Int]) -> String { ws.map { UInt32(truncatingIfNeeded: $0) }.withUnsafeBufferPointer { b in var s = QvpStr(); qvp_citation(p, b.baseAddress, UInt32(truncatingIfNeeded: b.count), &s); return s.string } }

    // ── letters ──
    /// Attach the page's letter layer (`NNN.qvl`). The engine copies the bytes. The pieces of the
    /// layer join the path table after the page's own paths, so `nPaths`, `ops`, `pts`, `table`
    /// and `colors()` grow, and `buildPaths()` builds the paths again on its next call. A view
    /// that shows the page draws the layer after `setNeedsDisplay()` or `invalidate()`, as after
    /// a style. Returns false, and changes nothing, for a bad file, the layer of another page, a
    /// file over 1 MiB, or a page whose words share paths. A second attach replaces the first,
    /// and the style rules stay.
    @discardableResult public func attachLetters(_ bytes: Data) -> Bool {
        let r = bytes.withUnsafeBytes { qvp_attach_letters(p, $0.bindMemory(to: UInt8.self).baseAddress, UInt32(truncatingIfNeeded: $0.count)) }
        guard r == 0 else { return false }
        readGeometry()
        lettersAttached = true
        return true
    }
    /// Read the path count and the geometry again: an attach makes the old engine pointers
    /// invalid. The words, ayahs, lines and decorations do not change.
    private func readGeometry() {
        var info = QvpPageInfo(); qvp_page_info(p, &info)
        nPaths = Int(info.n_paths)
        var g = QvpGeometry(); qvp_geometry(p, &g)
        ops = Array(UnsafeBufferPointer(start: g.ops, count: Int(g.ops_len)))
        pts = Array(UnsafeBufferPointer(start: g.pts, count: Int(g.pts_len)))
        table = Array(UnsafeBufferPointer(start: g.table, count: Int(g.n_paths) * 8))
        paths = nil
    }
    /// True when a letter layer is attached.
    public var hasLetters: Bool { qvp_has_letters(p) != 0 }
    /// How many letters word `w` has. 0 with no layer.
    public func letterCount(_ w: Int) -> Int { Int(qvp_letter_count(p, UInt32(truncatingIfNeeded: w))) }
    /// Letter `i` of word `w`, with its members, or nil when there is no such letter.
    public func letter(_ w: Int, _ i: Int) -> QvpLetter? {
        var v = QvpFFI.QvpLetterInfo()
        guard qvp_letter_info(p, UInt32(truncatingIfNeeded: w), UInt32(truncatingIfNeeded: i), &v) != 0 else { return nil }
        return QvpLetter(word: Int(v.word), index: Int(v.index), at: index(v.at), codePoint: v.text, nMembers: Int(v.n_members), nMarks: Int(v.n_marks),
                         moreAt: index(v.more_at), nMoreAt: Int(v.n_more_at), x0: v.x0, y0: v.y0, x1: v.x1, y1: v.y1, hasInk: v.has_ink != 0,
                         members: letterMembers(w, i))
    }
    /// Every letter of word `w`, in the word's order. Empty with no layer.
    public func letters(_ w: Int) -> [QvpLetter] { (0..<letterCount(w)).compactMap { letter(w, $0) } }
    /// The paths of letter `i` of word `w`: the bodies first, then the marks in text order, so
    /// the nth mark here is the one `Selector.letterMark(w, i, n)` takes.
    public func letterMembers(_ w: Int, _ i: Int) -> [QvpLetterMember] {
        collect(8) { o, c in qvp_letter_members(p, UInt32(truncatingIfNeeded: w), UInt32(truncatingIfNeeded: i), o, c) }.map { (m: QvpFFI.QvpLetterMember) in
            QvpLetterMember(path: Int(m.path), at: index(m.at), mark: Int(m.mark), isBody: m.is_body != 0, isCut: m.is_cut != 0)
        }
    }
    /// The letter and the offset that path `i` draws, in the path's word. `letter` is -1 for a
    /// word-level mark, and `at` is -1 when the path has no offset. Nil for a cut path, a path
    /// with no letter role, a path past the table, or a page with no layer.
    public func pathLetter(_ i: Int) -> (letter: Int, at: Int, sign: Int)? {
        var l: UInt32 = 0, a: UInt32 = 0, g: UInt32 = 0
        guard qvp_path_letter(p, UInt32(truncatingIfNeeded: i), &l, &a, &g) != 0 else { return nil }
        return (index(l), index(a), index(g))
    }
    /// The letter of word `w` that draws the character at offset `at` of its `text`, or holds a mark at it.
    /// Nil when no letter has it.
    public func letterAtOffset(_ w: Int, _ at: Int) -> Int? {
        var l: UInt32 = 0
        return qvp_letter_at_offset(p, UInt32(truncatingIfNeeded: w), UInt32(truncatingIfNeeded: at), &l) != 0 ? Int(l) : nil
    }
    /// The letters a query finds, in word order and then letter order. The query's part does not
    /// filter. Empty for a bad query and with no layer.
    public func findLetters(_ q: QvpLetterQuery) -> [(word: Int, letter: Int)] {
        let f: [UInt32] = q.withC { qp in collect(256) { o, c in qvp_find_letters(p, qp, o, c / 2) * 2 } }
        return stride(from: 0, to: f.count - 1, by: 2).map { (Int(f[$0]), Int(f[$0 + 1])) }
    }

    // ── metadata ──
    /// Every surah, in order.
    public func surahs() -> [QvpSurah] {
        (0..<Int(qvp_surah_count(p))).map { i in
            var s = QvpFFI.QvpSurah(); _ = qvp_surah_at(p, UInt32(truncatingIfNeeded: i), &s)
            return QvpSurah(number: Int(s.number), ayahCount: Int(s.ayah_count), hasSurahHeader: s.has_surah_header != 0, hasBasmalah: s.has_basmalah != 0, place: place(s.place), surahHeaderDecoration: index(s.surah_header_decoration), arabic: s.arabic.string, latin: s.latin.string, english: s.english.string)
        }
    }
    private func header(_ h: QvpFFI.QvpSurahHeader) -> QvpSurahHeader {
        QvpSurahHeader(decoration: index(h.decoration), surah: Int(h.surah), line: Int(h.line), x0: h.x0, y0: h.y0, x1: h.x1, y1: h.y1, titleX0: h.title_x0, titleY0: h.title_y0, titleX1: h.title_x1, titleY1: h.title_y1)
    }
    /// Each heading's two boxes in page units. Both leave a native frame out, so they hold
    /// whether the layout draws one or not.
    public func surahHeaders() -> [QvpSurahHeader] { collect(32) { o, c in qvp_surah_headers(p, o, c) }.map(header) }
    /// The same boxes in viewport px through the current layout — where a reflowed page put them.
    public func surahHeadersView() -> [QvpSurahHeader] { collect(32) { o, c in qvp_surah_headers_view(p, o, c) }.map(header) }
    public func divisions() -> [QvpDivision] { collect(64) { o, c in qvp_divisions(p, o, c) }.map { (d: QvpFFI.QvpDivision) in QvpDivision(division: Division(rawValue: Int(d.division)) ?? .juz, number: Int(d.number), surah: Int(d.surah), ayah: Int(d.ayah), line: Int(d.line), ayahIndex: Int(d.ayah_index)) } }
    public func ayahMarks() -> [QvpAyahMark] { collect(128) { o, c in qvp_ayah_marks(p, o, c) }.map { (m: QvpFFI.QvpAyahMark) in QvpAyahMark(decoration: index(m.decoration), surah: Int(m.surah), ayah: Int(m.ayah), line: Int(m.line), cx: m.cx, cy: m.cy, r: m.r, ornamentPath: index(m.ornament_path), ayahNumberPath: index(m.ayah_number_path)) } }
    public func ayahMarkOf(_ surah: Int, _ ayah: Int) -> QvpAyahMark? { ayahMarks().first { $0.surah == surah && $0.ayah == ayah } }
    /// The same marks in viewport px through the current layout — where a reflowed page put them.
    public func ayahMarksView() -> [QvpAyahMark] { collect(128) { o, c in qvp_ayah_marks_view(p, o, c) }.map { (m: QvpFFI.QvpAyahMark) in QvpAyahMark(decoration: index(m.decoration), surah: Int(m.surah), ayah: Int(m.ayah), line: Int(m.line), cx: m.cx, cy: m.cy, r: m.r, ornamentPath: index(m.ornament_path), ayahNumberPath: index(m.ayah_number_path)) } }
    public func rosettes() -> [QvpRosette] { collect(32) { o, c in qvp_rosettes(p, o, c) }.map { (r: QvpFFI.QvpRosette) in QvpRosette(decoration: index(r.decoration), surah: Int(r.surah), ayah: Int(r.ayah), juz: Int(r.juz), hizb: Int(r.hizb), nisf: Int(r.nisf), rubuAlHizb: Int(r.rubu_al_hizb), rubuAlHizbInHizb: Int(r.rubu_al_hizb_in_hizb)) } }
    public func sajdahs() -> [QvpSajdah] { collect(16) { o, c in qvp_sajdahs(p, o, c) }.map { (s: QvpFFI.QvpSajdah) in QvpSajdah(decoration: index(s.decoration), surah: Int(s.surah), ayah: Int(s.ayah), signPath: index(s.sign_path)) } }
    public func ayahKeys() -> [(Int, Int)] { collect(256) { o, c in qvp_ayah_keys(p, o, c) }.map { (k: UInt32) in (Int(k >> 16), Int(k & 0xffff)) } }
    /// (count on this page, whole ayah is here)
    public func ayahWordCount(_ surah: Int, _ ayah: Int) -> (count: Int, isComplete: Bool) { var c: UInt8 = 0; let n = qvp_ayah_word_count(p, UInt32(clamping: surah), UInt32(clamping: ayah), &c); return (Int(n), c != 0) }
    /// Words for n recitation segments, or nil when the counts disagree (follow the ayah whole).
    public func reciteMap(_ surah: Int, _ ayah: Int, nSegments: Int) -> [Int]? {
        // The engine says how many it wrote; the buffer grows below when that is more. The C ABI
        // reads nSegments as unsigned, so a negative or huge count is the engine's to answer.
        var buf = [UInt32](repeating: 0, count: 64)
        let n = buf.withUnsafeMutableBufferPointer { qvp_recite_map(p, UInt32(clamping: surah), UInt32(clamping: ayah), UInt32(truncatingIfNeeded: nSegments), $0.baseAddress, UInt32(truncatingIfNeeded: $0.count)) }
        if n < 0 { return nil }
        if Int(n) > buf.count { buf = [UInt32](repeating: 0, count: Int(n)); _ = buf.withUnsafeMutableBufferPointer { qvp_recite_map(p, UInt32(clamping: surah), UInt32(clamping: ayah), UInt32(truncatingIfNeeded: nSegments), $0.baseAddress, UInt32(truncatingIfNeeded: $0.count)) } }
        return buf.prefix(Int(n)).map { Int($0) }
    }
    /// An accessibility label for word `i`.
    public func wordLabel(_ i: Int) -> String { var s = QvpStr(); qvp_word_label(p, UInt32(truncatingIfNeeded: i), &s); return s.string }
    /// An accessibility label for the ayah fragment at index `i` on this page.
    public func ayahLabel(_ i: Int) -> String { var s = QvpStr(); qvp_ayah_label(p, UInt32(truncatingIfNeeded: i), &s); return s.string }

    // ── hit testing ──
    private func hit(_ ok: Int32, _ v: QvpFFI.QvpHit) -> QvpHit? { ok != 0 ? QvpHit(word: index(v.word), path: index(v.path), decoration: index(v.decoration), line: index(v.line), sign: index(v.sign), distance: v.distance, isExact: v.is_exact != 0) : nil }
    /// Exact hit, page units: the outline under the point, else the box of a word or a decoration.
    public func hitTestExact(_ x: Float, _ y: Float) -> QvpHit? { var v = QvpFFI.QvpHit(); return hit(qvp_hit_test_exact(p, x, y, &v), v) }
    /// Exact hit, viewport px through the current layout.
    public func hitTestExactView(_ viewX: Float, _ viewY: Float) -> QvpHit? { var v = QvpFFI.QvpHit(); return hit(qvp_hit_test_exact_view(p, viewX, viewY, &v), v) }
    /// Gap-aware: every point on a printed line resolves to the word the reader meant.
    public func hitTest(_ x: Float, _ y: Float, _ o: QvpHitOptions = QvpHitOptions()) -> QvpHit? {
        var opt = QvpFFI.QvpHitOptions(struct_size: UInt32(MemoryLayout<QvpFFI.QvpHitOptions>.stride), max_distance: o.maxDistance, gap_bias: o.gapBias, prefer_exact: o.preferExact ? 1 : 0, _pad: (0, 0, 0)); var v = QvpFFI.QvpHit()
        return hit(qvp_hit_test(p, x, y, &opt, &v), v)
    }
    public func hitTestView(_ viewX: Float, _ viewY: Float, _ o: QvpHitOptions = QvpHitOptions()) -> QvpHit? {
        var opt = QvpFFI.QvpHitOptions(struct_size: UInt32(MemoryLayout<QvpFFI.QvpHitOptions>.stride), max_distance: o.maxDistance, gap_bias: o.gapBias, prefer_exact: o.preferExact ? 1 : 0, _pad: (0, 0, 0)); var v = QvpFFI.QvpHit()
        return hit(qvp_hit_test_view(p, viewX, viewY, &opt, &v), v)
    }
    private func letterHit(_ ok: Int32, _ v: QvpFFI.QvpLetterHit) -> QvpLetterHit? {
        ok != 0 ? QvpLetterHit(word: index(v.word), letter: index(v.letter), path: index(v.path), at: index(v.at), line: index(v.line), sign: index(v.sign), distance: v.distance,
                               mark: Int(v.mark), isExact: v.is_exact != 0, isBody: v.is_body != 0) : nil
    }
    /// The letter or the mark under a point, page units. On ink, the hit is exact and in the
    /// ink's word. Off ink, it is the nearest letter of the word `hitTest` finds with the same
    /// options, so check `isExact` or `distance`. Nil with no layer.
    public func hitTestLetter(_ x: Float, _ y: Float, _ o: QvpHitOptions = QvpHitOptions()) -> QvpLetterHit? {
        var opt = QvpFFI.QvpHitOptions(struct_size: UInt32(MemoryLayout<QvpFFI.QvpHitOptions>.stride), max_distance: o.maxDistance, gap_bias: o.gapBias, prefer_exact: o.preferExact ? 1 : 0, _pad: (0, 0, 0)); var v = QvpFFI.QvpLetterHit()
        return letterHit(qvp_hit_test_letter(p, x, y, &opt, &v), v)
    }
    /// The same, viewport px through the current layout, printed or reflowed.
    public func hitTestLetterView(_ viewX: Float, _ viewY: Float, _ o: QvpHitOptions = QvpHitOptions()) -> QvpLetterHit? {
        var opt = QvpFFI.QvpHitOptions(struct_size: UInt32(MemoryLayout<QvpFFI.QvpHitOptions>.stride), max_distance: o.maxDistance, gap_bias: o.gapBias, prefer_exact: o.preferExact ? 1 : 0, _pad: (0, 0, 0)); var v = QvpFFI.QvpLetterHit()
        return letterHit(qvp_hit_test_letter_view(p, viewX, viewY, &opt, &v), v)
    }
    public func lineBands() -> [QvpLineBand] { collect(64) { o, c in qvp_line_bands(p, o, c) }.map { (b: QvpFFI.QvpLineBand) in QvpLineBand(line: Int(b.line), lineNumber: Int(b.line_number), y0: b.y0, y1: b.y1, mid: b.mid, inkY0: b.ink_y0, inkY1: b.ink_y1) } }
    public func hitAreas(gapBias: Float = QvpDefaults.GAP_BIAS) -> [QvpHitArea] { collect(512) { o, c in qvp_hit_areas(p, gapBias, o, c) }.map { (b: QvpFFI.QvpHitArea) in QvpHitArea(word: Int(b.word), line: Int(b.line), x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1, inkX0: b.ink_x0, inkY0: b.ink_y0, inkX1: b.ink_x1, inkY1: b.ink_y1) } }
    /// The same partition in viewport px through the current layout. Not `hitAreas` transformed:
    /// a reflowed row's words have other neighbours than a printed line's, so it is computed again.
    public func hitAreasView(gapBias: Float = QvpDefaults.GAP_BIAS) -> [QvpHitArea] { collect(512) { o, c in qvp_hit_areas_view(p, gapBias, o, c) }.map { (b: QvpFFI.QvpHitArea) in QvpHitArea(word: Int(b.word), line: Int(b.line), x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1, inkX0: b.ink_x0, inkY0: b.ink_y0, inkX1: b.ink_x1, inkY1: b.ink_y1) } }

    // ── layout ──
    @discardableResult
    public func layout(_ spec: QvpLayoutSpec) -> QvpLayout {
        var s = spec.c
        var l = QvpFFI.QvpLayout(); qvp_layout(p, &s, &l)
        let n = Int(l.n_lines); let f = Array(UnsafeBufferPointer(start: l.lines, count: n * 3))
        let out = QvpLayout(scale: l.scale, offsetX: l.offset_x, offsetY: l.offset_y, contentW: l.content_w, contentH: l.content_h, lineSpacing: l.line_spacing,
                            lineDy: (0..<n).map { f[$0 * 3] }, slotTop: (0..<n).map { f[$0 * 3 + 1] }, slotBottom: (0..<n).map { f[$0 * 3 + 2] },
                            fitScale: l.fit_scale, fitX: l.fit_x, fitY: l.fit_y,
                            reflowed: l.reflowed != 0, rows: Int(l.n_rows))
        currentLayout = out; return out
    }

    /// Read back the layout the page already has, without computing one: what to call after the
    /// engine laid the page out itself, as the zoom control does.
    @discardableResult
    public func readLayout() -> QvpLayout? {
        var l = QvpFFI.QvpLayout()
        guard qvp_layout_current(p, &l) != 0 else { return nil }
        let n = Int(l.n_lines); let f = Array(UnsafeBufferPointer(start: l.lines, count: n * 3))
        let out = QvpLayout(scale: l.scale, offsetX: l.offset_x, offsetY: l.offset_y, contentW: l.content_w, contentH: l.content_h, lineSpacing: l.line_spacing,
                            lineDy: (0..<n).map { f[$0 * 3] }, slotTop: (0..<n).map { f[$0 * 3 + 1] }, slotBottom: (0..<n).map { f[$0 * 3 + 2] },
                            fitScale: l.fit_scale, fitX: l.fit_x, fitY: l.fit_y,
                            reflowed: l.reflowed != 0, rows: Int(l.n_rows))
        currentLayout = out; return out
    }

    // ── a reflowed page: where the ink went ──
    /// Where each group of paths is placed. Without reflow there is one group per printed line,
    /// holding that line's shift; with reflow the groups are the page's words and decorations.
    public func layoutGroups() -> [QvpPlacement] {
        let f: [Float] = collect(1024) { o, c in qvp_layout_groups(p, o, c / 4) * 4 }
        return stride(from: 0, to: f.count, by: 4).map { QvpPlacement(dx: f[$0], dy: f[$0 + 1], kx: f[$0 + 2], ky: f[$0 + 3]) }
    }
    /// The group of every path. Empty without reflow, where a path's group is its printed line.
    public func layoutPathGroups() -> [Int] { collect(4096) { (o: UnsafeMutablePointer<UInt32>, c) in qvp_layout_path_groups(p, o, c) }.map(Int.init) }
    /// Paths this layout does not draw: sheet furniture and a native surah frame in reflow.
    public func layoutOmittedPaths() -> [Int] { collect(64) { (o: UnsafeMutablePointer<UInt32>, c) in qvp_layout_omitted_paths(p, o, c) }.map(Int.init) }
    /// Everything the current layout draws, in drawing order: each path once under the
    /// placement it belongs to, and again for every row a decoration is repeated over. A path
    /// this layout leaves out never appears, so one loop draws any page, printed or reflowed.
    /// `band` holds it to a band of the laid-out page, in viewport px, as `QvpLayout.slotTop`
    /// and every `…View` answer are: what keeps a page taller than the screen smooth under a
    /// finger. `nil` draws the whole page.
    public func layoutDrawList(band: (top: Float, bottom: Float)? = nil) -> [QvpDraw] {
        let (t, b) = band ?? (0, 0)
        let f: [UInt32] = collect(4096) { o, c in qvp_layout_draw_list(p, t, b, o, c / 2) * 2 }
        return stride(from: 0, to: f.count, by: 2).map { QvpDraw(path: Int(f[$0]), placement: Int(f[$0 + 1])) }
    }
    /// Counts up when the draw list can change while the layout and the band stay the same: a
    /// letter layer is attached, or a cut path starts or stops drawing its pieces. It stays 0 on a
    /// page with no layer. Key a kept draw list on it. Per frame: `tick`, then `colors()` or
    /// `styledPaths()`, then this, then `layoutDrawList` when the revision, the layout or the
    /// band changed.
    public func layoutDrawRevision() -> Int { Int(qvp_layout_draw_revision(p)) }
    /// The draw revision a view keys its draw list on: 0 with no layer attached, which is what
    /// the engine answers then, so a page with no layer makes no extra call per frame.
    var viewDrawRevision: Int { lettersAttached ? layoutDrawRevision() : 0 }
    /// What a draw list's `placement` indexes: every group, then every repeat.
    public func layoutPlacements() -> [QvpPlacement] {
        let f: [Float] = collect(1024) { o, c in qvp_layout_placements(p, o, c / 4) * 4 }
        return stride(from: 0, to: f.count, by: 4).map { QvpPlacement(dx: f[$0], dy: f[$0 + 1], kx: f[$0 + 2], ky: f[$0 + 3]) }
    }
    /// Paths drawn again elsewhere: a sajdah line over the two rows its words landed on.
    public func layoutRepeats() -> [QvpRepeat] {
        let f: [Float] = collect(64) { o, c in qvp_layout_repeats(p, o, c / 6) * 6 }
        return stride(from: 0, to: f.count, by: 6).map {
            QvpRepeat(firstPath: Int(f[$0]), nPaths: Int(f[$0 + 1]), placement: QvpPlacement(dx: f[$0 + 2], dy: f[$0 + 3], kx: f[$0 + 4], ky: f[$0 + 5]))
        }
    }
    /// The words of a reflowed row, in reading order.
    public func rowWords(_ row: Int) -> [Int] { collect(64) { (o: UnsafeMutablePointer<UInt32>, c) in qvp_layout_row_words(p, UInt32(truncatingIfNeeded: row), o, c) }.map(Int.init) }
    /// The largest reflow zoom at which every word of this page still fits a row.
    public func reflowMaxZoom(_ spec: QvpLayoutSpec) -> Float { var s = spec.c; return qvp_reflow_max_zoom(p, &s) }
    /// The zoom steps this page ships with, lowest first. Zoom 1, the printed page, is the step
    /// before them, so a control has one more position than this has entries.
    public func zoomSteps(_ spec: QvpLayoutSpec) -> [Float] {
        var s = spec.c
        var out = [Float](repeating: 0, count: 8)
        let n = out.withUnsafeMutableBufferPointer { qvp_zoom_steps(p, &s, $0.baseAddress!, 8) }
        return Array(out.prefix(Int(n)))
    }
    /// The `lineSpacing` multiplier that makes this page fill the padded viewport of `spec`; `max` 0 = unlimited.
    public func layoutLineSpacingToFill(_ spec: QvpLayoutSpec, max: Float = 0) -> Float { var s = spec.c; return qvp_layout_line_spacing_to_fill(p, &s, max) }
    /// The share of the padded viewport of `spec` left empty when the page is fitted to width.
    public func layoutWastedFraction(_ spec: QvpLayoutSpec) -> Float { var s = spec.c; return qvp_layout_wasted_fraction(p, &s) }
    /// The page's height laid out for `spec` at the printed pitch, in viewport px: `contentH` before
    /// fill-height adds any leading, padding included. What a host asks before it sizes the canvas.
    /// On a page dressed in a border or with labels it is the height that holds them too.
    public func layoutPrintedHeight(_ spec: QvpLayoutSpec) -> Float { var s = spec.c; return qvp_layout_printed_height(p, &s) }
    /// The grid this page is laid out inside: the mushaf's line count and the printed line spacing.
    public var grid: QvpGrid { var g = QvpFFI.QvpGrid(); qvp_page_grid(p, &g); return QvpGrid(nLines: Int(g.n_lines), lineSpacing: g.line_spacing) }
    /// A word's box in viewport px through the current layout (x0, y0, x1, y1).
    public func wordBoundsView(_ i: Int) -> (x0: Float, y0: Float, x1: Float, y1: Float)? {
        var b: (Float, Float, Float, Float) = (0, 0, 0, 0)
        let ok = withUnsafeMutablePointer(to: &b) { $0.withMemoryRebound(to: Float.self, capacity: 4) { qvp_word_bounds_view(p, UInt32(truncatingIfNeeded: i), $0) } }
        return ok != 0 ? (b.0, b.1, b.2, b.3) : nil
    }

    // ── styles (handles undo exactly) ──
    /// Colour the paths `sel` selects on `layer`. The handle undoes it.
    /// A change of paint runs at the longer of the old and the new transition time, so a rule with none fades in
    /// over one that has one; `docs/reference/styles.md` shows how to change at once. Call `tick` before a read
    /// such as `cropSvg`.
    @discardableResult public func style(_ sel: Selector, _ rgba: UInt32, transitionMs: Int = 0, layer: Int = QvpLayer.BASE) -> Int { var s = sel.c; return Int(qvp_style_add(p, Int32(truncatingIfNeeded: layer), &s, rgba, UInt32(truncatingIfNeeded: transitionMs))) }
    /// Colour the words a target resolves to on `layer`. The handle undoes it.
    @discardableResult public func styleTarget(_ t: Target, _ rgba: UInt32, transitionMs: Int = 0, layer: Int = QvpLayer.BASE) -> Int { t.withC { Int(qvp_style_add_target(p, Int32(truncatingIfNeeded: layer), $0, rgba, UInt32(truncatingIfNeeded: transitionMs))) } }
    /// Colour the words a target resolves to on `layer`. The handle undoes it.
    @discardableResult public func styleTarget(_ s: String, _ rgba: UInt32, transitionMs: Int = 0, layer: Int = QvpLayer.BASE) -> Int { styleTarget(target(s), rgba, transitionMs: transitionMs, layer: layer) }
    /// Colour the letters a query finds, and the query's part of each, on `layer`. One handle
    /// undoes it. With no layer the rule selects nothing until a layer is attached. Returns 0
    /// for a bad query: a part above 2, or a text that is not a Unicode scalar value.
    @discardableResult public func styleLetters(_ q: QvpLetterQuery, _ rgba: UInt32, transitionMs: Int = 0, layer: Int = QvpLayer.BASE) -> Int {
        q.withC { Int(qvp_style_add_letters(p, Int32(truncatingIfNeeded: layer), $0, rgba, UInt32(truncatingIfNeeded: transitionMs))) }
    }
    /// Undo a style rule by its handle.
    @discardableResult public func removeStyle(_ handle: Int) -> Int { Int(qvp_style_remove(p, UInt32(truncatingIfNeeded: handle))) }
    /// Give a style rule another colour, fading over `transitionMs`.
    @discardableResult public func recolorStyle(_ handle: Int, _ rgba: UInt32, transitionMs: Int = 0) -> Int { Int(qvp_style_recolor(p, UInt32(truncatingIfNeeded: handle), rgba, UInt32(truncatingIfNeeded: transitionMs))) }
    @discardableResult public func hide(_ sel: Selector) -> Int { var s = sel.c; return Int(qvp_style_hide(p, &s)) }
    public func clearStyles() { qvp_style_clear(p) }
    /// Remove every style rule on `layer`.
    public func clearLayer(_ layer: Int) { qvp_style_clear_layer(p, Int32(truncatingIfNeeded: layer)) }
    public func setDefaultColor(_ rgba: UInt32) { defaultInk = rgba; qvp_style_default_color(p, rgba) }
    @discardableResult public func theme(_ t: QvpTheme) -> Int {
        let pairs: [UInt32] = t.marks.flatMap { [UInt32(truncatingIfNeeded: markId($0.key)), $0.value] }
        return pairs.withUnsafeBufferPointer { mp in
            var c = QvpFFI.QvpTheme(struct_size: UInt32(MemoryLayout<QvpFFI.QvpTheme>.stride), ink: t.ink ?? 0, diacritics: t.diacritics ?? 0, dots: t.dots ?? 0, waqf: t.waqf ?? 0, sifr: t.sifr ?? 0, ayah_mark: t.ayahMark ?? 0, ayah_number: t.ayahNumber ?? 0, surah_header: t.surahHeader ?? 0, transition_ms: UInt32(truncatingIfNeeded: t.transitionMs), marks: pairs.isEmpty ? nil : mp.baseAddress, n_marks: UInt32(truncatingIfNeeded: pairs.count / 2), _pad: 0)
            return Int(qvp_theme(p, &c))
        }
    }
    public func styleHandles() -> [Int] { collect(256) { o, c in qvp_style_handles(p, o, c) }.map { (h: UInt32) in Int(h) } }

    // ── clock & display list ──
    /// Advance animations; true while something is still moving (keep drawing frames).
    public func tick(_ nowMs: Double) -> Bool { qvp_tick(p, nowMs) != 0 }
    /// A colour per path (current, mid-transition).
    public func colors() -> [UInt32] { Array(UnsafeBufferPointer(start: qvp_colors(p), count: nPaths)) }
    /// (path, colour) pairs for paths ≠ default ink.
    public func styledPaths() -> [(path: Int, color: UInt32)] {
        let v: [UInt32] = collect(512) { o, c in qvp_styled_paths(p, o, c / 2) * 2 }
        return stride(from: 0, to: v.count - 1, by: 2).map { (Int(v[$0]), v[$0 + 1]) }
    }
    /// One path's current colour, 0xRRGGBBAA.
    public func colorOf(_ path: Int) -> UInt32 { qvp_color_of(p, UInt32(truncatingIfNeeded: path)) }

    // ── highlights ──
    @discardableResult public func highlight(_ t: Target, _ style: QvpHighlightStyle = QvpHighlightStyle()) -> Int { var s = style.c; return t.withC { Int(qvp_highlight_add(p, $0, &s)) } }
    @discardableResult public func highlight(_ s: String, _ style: QvpHighlightStyle = QvpHighlightStyle()) -> Int { highlight(target(s), style) }
    /// Move a highlight to another target; the band slides.
    @discardableResult public func moveHighlight(_ handle: Int, _ t: Target) -> Bool { t.withC { qvp_highlight_move(p, UInt32(truncatingIfNeeded: handle), $0) != 0 } }
    /// Move a highlight to another target; the band slides.
    @discardableResult public func moveHighlight(_ handle: Int, _ s: String) -> Bool { moveHighlight(handle, target(s)) }
    /// Give a highlight another style.
    @discardableResult public func restyleHighlight(_ handle: Int, _ style: QvpHighlightStyle) -> Bool { var s = style.c; return qvp_highlight_restyle(p, UInt32(truncatingIfNeeded: handle), &s) != 0 }
    /// Remove a highlight by its handle; it fades out.
    @discardableResult public func removeHighlight(_ handle: Int) -> Bool { qvp_highlight_remove(p, UInt32(truncatingIfNeeded: handle)) != 0 }
    public func clearHighlights() { qvp_highlight_clear(p) }
    public func highlightHandles() -> [Int] { collect(64) { o, c in qvp_highlight_handles(p, o, c) }.map { (h: UInt32) in Int(h) } }
    /// The words a highlight covers.
    public func highlightWords(_ handle: Int) -> [Int] { collect(512) { o, c in qvp_highlight_words(p, UInt32(truncatingIfNeeded: handle), o, c) }.map { (w: UInt32) in Int(w) } }
    private func boxes(_ v: [QvpFFI.QvpBox]) -> [QvpBox] { v.map { QvpBox(id: Int($0.id), line: Int($0.line), x0: $0.x0, y0: $0.y0, x1: $0.x1, y1: $0.y1, color: $0.color, radius: $0.radius) } }
    /// Animated band boxes in viewport px; draw each id as one nonzero path behind the ink.
    public func highlightBoxesView() -> [QvpBox] { boxes(collect(128) { o, c in qvp_highlight_boxes_view(p, o, c) }) }
    public func wordBands(_ ws: [Int], height: BandHeight = .lineSpacing, padX: Float = QvpDefaults.HIGHLIGHT_PAD_X, padY: Float = QvpDefaults.HIGHLIGHT_PAD_Y) -> [QvpBox] {
        ws.map { UInt32(truncatingIfNeeded: $0) }.withUnsafeBufferPointer { wb in boxes(collect(64) { o, c in qvp_word_bands(p, wb.baseAddress, UInt32(truncatingIfNeeded: wb.count), UInt8(truncatingIfNeeded: height.rawValue), padX, padY, o, c) }) }
    }
    /// The same bands in viewport px through the current layout: one box per row the words
    /// occupy, where a reflowed page has moved them. A host drawing its own ayah marks or
    /// underlines reads these and never places ink from the printed page.
    public func wordBandsView(_ ws: [Int], height: BandHeight = .lineSpacing, padX: Float = QvpDefaults.HIGHLIGHT_PAD_X, padY: Float = QvpDefaults.HIGHLIGHT_PAD_Y) -> [QvpBox] {
        ws.map { UInt32(truncatingIfNeeded: $0) }.withUnsafeBufferPointer { wb in boxes(collect(64) { o, c in qvp_word_bands_view(p, wb.baseAddress, UInt32(truncatingIfNeeded: wb.count), UInt8(truncatingIfNeeded: height.rawValue), padX, padY, o, c) }) }
    }

    // ── selection ──
    /// Select the words from `anchor` to `focus`, whole words. A negative index clears that end.
    public func select(_ anchor: Int, _ focus: Int? = nil) { qvp_select(p, anchor < 0 ? QVP_NONE : UInt32(truncatingIfNeeded: anchor), (focus ?? anchor) < 0 ? QVP_NONE : UInt32(truncatingIfNeeded: focus ?? anchor)) }
    public func clearSelection() { qvp_select(p, QVP_NONE, QVP_NONE) }
    /// The band that follows the selection from now on, or nil for none. The engine draws it,
    /// moves it and takes it away as the selection changes.
    public func selectionBand(_ style: QvpHighlightStyle?) {
        guard let style else { _ = qvp_selection_band(p, nil); return }
        var s = style.c
        _ = qvp_selection_band(p, &s)
    }
    /// What a page view says of itself to a screen reader.
    ///
    /// With an `atlas` that is open, the label goes on with the surahs of the running head by
    /// their names and the juz: "Mushaf page 42, Surah Baqarah, Juz 3".
    public func pageLabel(_ language: QvpLanguage = .english, atlas: QvpAtlas? = nil) -> String {
        var s = QvpStr()
        _ = qvp_page_label_with_atlas(p, atlas?.handleIfOpen, language.rawValue, &s)
        return s.string
    }
    /// Where the current layout put decoration `index`, like one placement of the layout: on a
    /// printed page its line's shift, on a reflowed one the place its own group landed. Nil with
    /// no layout, no such decoration, or one a
    /// reflow leaves out.
    public func decorationPlacement(_ index: Int) -> QvpPlacement? {
        guard index >= 0 else { return nil }
        var v: [Float] = [0, 0, 0, 0]
        let ok = v.withUnsafeMutableBufferPointer { qvp_decoration_placement(p, UInt32(truncatingIfNeeded: index), $0.baseAddress) }
        return ok != 0 ? QvpPlacement(dx: v[0], dy: v[1], kx: v[2], ky: v[3]) : nil
    }
    public func selection() -> [Int] { collect(512) { o, c in qvp_selection(p, o, c) }.map { (w: UInt32) in Int(w) } }
    /// The text of the selection, as `text` takes it, with its citation when asked.
    public func selectionText(standard: Bool = true, signs: Bool = true, citation: Bool = false) -> String {
        var s = QvpStr(); qvp_selection_text(p, standard ? 1 : 0, signs ? 1 : 0, citation ? 1 : 0, &s); return s.string
    }

    // ── memorisation ──
    /// Mask the words a target resolves to.
    public func mask(_ t: Target, _ mode: MaskMode = .hide) { t.withC { qvp_mask(p, $0, UInt8(truncatingIfNeeded: mode.rawValue)) } }
    /// Mask the words a target resolves to.
    public func mask(_ s: String, _ mode: MaskMode = .hide) { mask(target(s), mode) }
    /// Mask every word from `wordIndex` to the end of the page.
    public func maskFrom(_ wordIndex: Int, _ mode: MaskMode = .hide) { qvp_mask_from(p, UInt32(truncatingIfNeeded: wordIndex), UInt8(truncatingIfNeeded: mode.rawValue)) }
    public func maskOptions(blockColor: UInt32 = QvpDefaults.MASK_BLOCK, padX: Float = QvpDefaults.MASK_PAD, padY: Float = QvpDefaults.MASK_PAD, radius: Float = QvpDefaults.MASK_RADIUS, reverse: Bool = false) { qvp_mask_options(p, blockColor, padX, padY, radius, reverse ? 1 : 0) }
    /// Fade `.hide` words in and out over `ms` on the engine clock (0 = instant). Reset by `removeMask()`.
    public func maskTransition(_ ms: Int) { qvp_mask_transition(p, UInt32(truncatingIfNeeded: max(ms, 0))) }
    /// Unhide the next `n` hidden words, in mask order; returns how many it unhid.
    @discardableResult public func unmaskNext(_ n: Int = 1) -> Int { Int(qvp_unmask_next(p, UInt32(truncatingIfNeeded: n))) }
    /// Hide again the last `n` shown words of the mask, walking back from its end; returns how many it hid.
    @discardableResult public func maskBack(_ n: Int = 1) -> Int { Int(qvp_mask_back(p, UInt32(truncatingIfNeeded: n))) }
    /// Unhide one word.
    @discardableResult public func unmaskWord(_ wordIndex: Int) -> Bool { qvp_unmask_word(p, UInt32(truncatingIfNeeded: wordIndex)) != 0 }
    /// Hide one word again.
    @discardableResult public func maskWord(_ wordIndex: Int) -> Bool { qvp_mask_word(p, UInt32(truncatingIfNeeded: wordIndex)) != 0 }
    public func unmaskAll() { qvp_unmask_all(p) }
    public func maskAll() { qvp_mask_all(p) }
    public func removeMask() { qvp_mask_remove(p) }
    public func maskHidden() -> [Int] { collect(512) { o, c in qvp_mask_hidden(p, o, c) }.map { (w: UInt32) in Int(w) } }
    public func maskWords() -> [Int] { collect(512) { o, c in qvp_mask_words(p, o, c) }.map { (w: UInt32) in Int(w) } }
    /// Block/blur boxes in viewport px, drawn over the ink.
    public func maskBoxesView() -> [QvpBox] { boxes(collect(128) { o, c in qvp_mask_boxes_view(p, o, c) }) }
    /// Greyed page with a lit window; returns steps.
    @discardableResult public func revealStart(lit: Int = QvpDefaults.REVEAL_LIT, byAyah: Bool = false, grey: UInt32 = QvpDefaults.REVEAL_GREY, ink: UInt32 = QvpDefaults.INK, ayahMarks: Bool = true, transitionMs: Int = 0) -> Int {
        Int(qvp_reveal_start(p, UInt32(truncatingIfNeeded: lit), byAyah ? 1 : 0, grey, ink, ayahMarks ? 1 : 0, UInt32(truncatingIfNeeded: transitionMs)))
    }
    @discardableResult public func revealGoto(_ at: Int) -> Bool { qvp_reveal_goto(p, Int64(at)) != 0 }
    /// Current step, -1 when nothing is lit yet, nil when no reveal is running.
    public func revealPosition() -> Int? { let v = qvp_reveal_position(p); return v == -2 ? nil : Int(v) }
    public func revealStepCount() -> Int { Int(qvp_reveal_step_count(p)) }
    /// The step that lights word `wordIndex`.
    public func revealStepOf(_ wordIndex: Int) -> Int { Int(qvp_reveal_step_of(p, UInt32(truncatingIfNeeded: wordIndex))) }
    public func revealStop() { qvp_reveal_stop(p) }

    // ── crop ──
    public func cropBounds(_ t: Target, pad: Float = QvpDefaults.CROP_PAD, keepAyahMarks: Bool = true) -> QvpCropBounds? {
        var b = QvpFFI.QvpCropBounds()
        guard t.withC({ qvp_crop_bounds(p, $0, pad, keepAyahMarks ? 1 : 0, &b) }) != 0 else { return nil }
        return QvpCropBounds(x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1, nWords: Int(b.n_words), ayahMarkDecoration: index(b.ayah_mark_decoration))
    }
    public func cropBounds(_ s: String, pad: Float = QvpDefaults.CROP_PAD, keepAyahMarks: Bool = true) -> QvpCropBounds? { cropBounds(target(s), pad: pad, keepAyahMarks: keepAyahMarks) }
    /// Standalone SVG with the current colours; background alpha 0 = transparent.
    public func cropSvg(_ t: Target, pad: Float = QvpDefaults.CROP_PAD, keepAyahMarks: Bool = true, background: UInt32 = 0) -> String? {
        var s = QvpStr()
        return t.withC({ qvp_crop_svg(p, $0, pad, keepAyahMarks ? 1 : 0, background, &s) }) != 0 ? s.string : nil
    }
    public func cropSvg(_ key: String, pad: Float = QvpDefaults.CROP_PAD, keepAyahMarks: Bool = true, background: UInt32 = 0) -> String? { cropSvg(target(key), pad: pad, keepAyahMarks: keepAyahMarks, background: background) }
}

/// Cross-page lookup from atlas.qva.
public final class QvpAtlas {
    private var h: OpaquePointer?
    public init(bytes: Data) throws {
        h = bytes.withUnsafeBytes { qvp_atlas_load($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        if h == nil { throw QvpError.badAtlas }
    }
    deinit { close() }
    /// Free the native atlas. A second call does nothing.
    public func close() { if let a = h { qvp_atlas_free(a); h = nil } }
    /// The engine handle. Internal: the wrapper marshals through it, no app ever sees it.
    /// A call on a closed atlas stops the program with the fatal error `QvpAtlas is closed`.
    var p: OpaquePointer { guard let h else { fatalError("QvpAtlas is closed") }; return h }
    /// The handle, or nil once closed: a label goes on without its names then.
    var handleIfOpen: OpaquePointer? { h }
    private func surah(_ ok: Int32, _ s: QvpFFI.QvpAtlasSurah) -> QvpAtlasSurah? {
        ok != 0 ? QvpAtlasSurah(number: Int(s.number), page: Int(s.first_page), ayahCount: Int(s.ayah_count), place: place(s.place), arabic: s.arabic.string, latin: s.latin.string, english: s.english.string) : nil
    }
    /// The page that prints `surah:ayah`, or nil.
    public func pageOf(_ surah: Int, _ ayah: Int) -> Int? { let v = qvp_atlas_page_of(p, UInt32(clamping: surah), UInt32(clamping: ayah)); return v < 0 ? nil : Int(v) }
    /// ((first surah, first ayah), (last surah, last ayah)) printed on the page.
    public func pageRange(_ page: Int) -> (first: (Int, Int), last: (Int, Int))? {
        var r: (UInt16, UInt16, UInt16, UInt16) = (0, 0, 0, 0)
        let ok = withUnsafeMutablePointer(to: &r) { $0.withMemoryRebound(to: UInt16.self, capacity: 4) { qvp_atlas_page_range(p, UInt32(clamping: page), $0) } }
        return ok != 0 ? ((Int(r.0), Int(r.1)), (Int(r.2), Int(r.3))) : nil
    }
    public func pageCount() -> Int { Int(qvp_atlas_page_count(p)) }
    /// Surah `n` and the page it starts on, or nil.
    public func surah(_ n: Int) -> QvpAtlasSurah? { var s = QvpFFI.QvpAtlasSurah(); return surah(qvp_atlas_surah(p, UInt32(clamping: n), &s), s) }
    /// Every surah, in order.
    public func surahs() -> [QvpAtlasSurah] { (0..<Int(qvp_atlas_surah_count(p))).compactMap { var s = QvpFFI.QvpAtlasSurah(); return surah(qvp_atlas_surah_at(p, UInt32(truncatingIfNeeded: $0), &s), s) } }
    public func pageOfSurah(_ n: Int) -> Int? { surah(n)?.page }
    public func division(_ division: Division, _ n: Int) -> QvpAtlasRubuAlHizb? {
        var r = QvpFFI.QvpAtlasRubuAlHizb()
        return qvp_atlas_division(p, UInt8(truncatingIfNeeded: division.rawValue), UInt32(clamping: n), &r) != 0 ? QvpAtlasRubuAlHizb(rubuAlHizb: Int(r.rubu_al_hizb), surah: Int(r.surah), ayah: Int(r.ayah), page: Int(r.page)) : nil
    }
    public func juz(_ n: Int) -> QvpAtlasRubuAlHizb? { division(.juz, n) }
    public func hizb(_ n: Int) -> QvpAtlasRubuAlHizb? { division(.hizb, n) }
    public func rubuAlHizb(_ n: Int) -> QvpAtlasRubuAlHizb? { division(.rubuAlHizb, n) }
    /// The number of the division that contains `surah:ayah`, or nil.
    public func divisionOf(_ division: Division, _ surah: Int, _ ayah: Int) -> Int? { let v = qvp_atlas_division_of(p, UInt8(truncatingIfNeeded: division.rawValue), UInt32(clamping: surah), UInt32(clamping: ayah)); return v < 0 ? nil : Int(v) }
    public func juzOf(_ surah: Int, _ ayah: Int) -> Int? { divisionOf(.juz, surah, ayah) }
    public func pagesOfJuz(_ n: Int) -> (Int, Int)? {
        var r: (UInt16, UInt16) = (0, 0)
        let ok = withUnsafeMutablePointer(to: &r) { $0.withMemoryRebound(to: UInt16.self, capacity: 2) { qvp_atlas_pages_of_juz(p, UInt32(clamping: n), $0) } }
        return ok != 0 ? (Int(r.0), Int(r.1)) : nil
    }
    /// 'cow' | 'البقرة' | '2' → matching surahs.
    public func searchSurahs(_ text: String) -> [QvpAtlasSurah] {
        let ns: [UInt16] = withBytes(text) { tp, tn in collect(128) { o, c in qvp_atlas_search_surahs(p, tp, tn, o, c) } }
        return ns.compactMap { surah(Int($0)) }
    }
    public func json() -> String { var s = QvpStr(); qvp_atlas_json(p, &s); return s.string }
}
