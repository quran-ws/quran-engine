// Tajweed: a printed mushaf's colour scheme on the letters of a page, over the C ABI in qvp.h.
// The engine reads the scheme and picks the letters. This file only marshals the calls.
// Mirrors `QvpTajweed`, `page.styleTajweed` and `page.tajweedClassAt` in web/qvp.js.
// See docs/API.md, "Tajweed (a printed mushaf's colours)".
//
// The binding calls qvp_tajweed_load, qvp_tajweed_free, qvp_tajweed_header,
// qvp_tajweed_class_count, qvp_tajweed_class_color, qvp_tajweed_info, qvp_tajweed_class,
// qvp_tajweed_legend, qvp_tajweed_legend_classes, qvp_tajweed_text, qvp_tajweed_class_at and
// qvp_style_add_tajweed.
import Foundation
import QvpFFI

/// One class of a scheme: a rule the printed mushaf colours.
public struct TajweedClass: Equatable {
    /// The class's place in `QvpTajweed.classes`: the `classIndex` of `styleTajweed`.
    public let index: Int
    /// The class's id in the scheme, such as "madd-lazim".
    public let id: String
    /// The label in each language the scheme has, by language code ("ar", "en").
    public let label: [String: String]
    /// The colour the mushaf prints, 0xRRGGBBAA.
    public let color: UInt32
    public let priority: Int
}

/// One entry of the printed legend: one colour, and the classes it stands for.
public struct TajweedLegendEntry: Equatable {
    /// The label in each language the scheme has, by language code ("ar", "en").
    public let label: [String: String]
    /// The colour, 0xRRGGBBAA.
    public let color: UInt32
    /// The indexes of the classes this entry covers, into `QvpTajweed.classes`.
    public let classes: [Int]
}

/// What a scheme says of itself, as the engine reads it. `QvpTajweed.headerJson` has the file's
/// whole header.
public struct TajweedHeader: Equatable {
    /// The scheme's id, such as "dar-al-maarifa".
    public let scheme: String
    /// The mushaf's name in each language the scheme has.
    public let name: [String: String]
    /// Its short name, for a button or a list: "ar" and "en". Nil in a file older than schemes 0.3.
    public let shortName: [String: String]?
    public let riwayah: String
    public let classes: [TajweedClass]
    public let legend: [TajweedLegendEntry]
}

/// A tajweed colour scheme (`draws/<scheme>.qtd` of @quran.ws/tajweed-schemes). Optional: load
/// one only to colour tajweed, and only the scheme the app offers. One scheme serves every page.
/// The colours take single letters, so a page needs its letter layer (`QvpPage.attachLetters`).
public final class QvpTajweed {
    private var h: OpaquePointer?
    /// The header JSON as the file holds it.
    public let headerJson: String
    /// The header as the engine reads it.
    public let header: TajweedHeader
    /// How many classes the scheme has.
    public let classCount: Int

    /// Load a scheme. The engine copies the bytes. Throws `QvpError.badTajweed` for a file that
    /// is not QTD1, or a damaged one; `QvpError.lastReason` says why.
    public init(bytes: Data) throws {
        h = bytes.withUnsafeBytes { qvp_tajweed_load($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        guard let h else { throw QvpError.badTajweed }
        var s = QvpStr(); qvp_tajweed_header(h, &s)
        headerJson = s.string
        header = Self.read(h)
        classCount = Int(qvp_tajweed_class_count(h))
    }
    private static func read(_ h: OpaquePointer) -> TajweedHeader {
        func texts(_ of: Int, _ index: Int) -> [String: String] {
            var language = QvpStr(), text = QvpStr(), out: [String: String] = [:]
            let (of, i) = (UInt8(of), UInt32(index))
            for k in 0..<qvp_tajweed_text(h, of, i, 0, &language, &text) {
                _ = qvp_tajweed_text(h, of, i, k, &language, &text)
                out[language.string] = text.string
            }
            return out
        }
        var info = QvpTajweedInfo(); _ = qvp_tajweed_info(h, &info)
        let classes = (0..<Int(info.n_classes)).map { i -> TajweedClass in
            var c = QvpTajweedClass(); _ = qvp_tajweed_class(h, UInt32(i), &c)
            return TajweedClass(index: i, id: c.id.string, label: texts(Int(QVP_TAJWEED_CLASS), i), color: c.color, priority: Int(c.priority))
        }
        let legend = (0..<Int(info.n_legend)).map { i -> TajweedLegendEntry in
            var e = QvpTajweedLegend(); _ = qvp_tajweed_legend(h, UInt32(i), &e)
            var members = [UInt32](repeating: 0, count: Int(e.n_classes))
            members.withUnsafeMutableBufferPointer { _ = qvp_tajweed_legend_classes(h, UInt32(i), $0.baseAddress, UInt32($0.count)) }
            return TajweedLegendEntry(label: texts(Int(QVP_TAJWEED_LEGEND), i), color: e.color, classes: members.map { Int($0) })
        }
        let short = texts(Int(QVP_TAJWEED_SHORT_NAME), 0)
        return TajweedHeader(scheme: info.scheme.string, name: texts(Int(QVP_TAJWEED_NAME), 0), shortName: short.isEmpty ? nil : short,
                             riwayah: info.riwayah.string, classes: classes, legend: legend)
    }
    /// Load a scheme from a file.
    public convenience init(path: String) throws { try self.init(bytes: try Data(contentsOf: URL(fileURLWithPath: path))) }
    deinit { close() }
    /// Free the native scheme. A second call does nothing. A page keeps the colours it has.
    public func close() { if let s = h { qvp_tajweed_free(s); h = nil } }
    /// False once the scheme is closed.
    public var isOpen: Bool { h != nil }
    /// The engine handle. Internal: the wrapper marshals through it, no app ever sees it.
    /// A call on a closed scheme stops the program with the fatal error `QvpTajweed is closed`.
    var p: OpaquePointer { guard let h else { fatalError("QvpTajweed is closed") }; return h }

    /// The scheme's id, such as "dar-al-maarifa".
    public var scheme: String { header.scheme }
    /// The classes, in class order.
    public var classes: [TajweedClass] { header.classes }
    /// The printed legend.
    public var legend: [TajweedLegendEntry] { header.legend }
    /// The colour of class `index`, 0xRRGGBBAA. 0 when the scheme has no such class.
    public func classColor(_ index: Int) -> UInt32 {
        index < 0 ? 0 : qvp_tajweed_class_color(p, UInt32(truncatingIfNeeded: index))
    }
}

extension QvpPage {
    /// Colour the page as `tajweed` does, under one handle. `classIndex` is one class of the
    /// scheme, or nil for every class. `rgba` replaces the scheme's colours (a dark theme's
    /// colour, for example), or nil keeps each class's own. Returns 0 for a class the scheme
    /// does not have. `removeStyle(handle)` takes the colours back. With no letter layer the
    /// rules select nothing until one is attached.
    @discardableResult
    public func styleTajweed(_ tajweed: QvpTajweed, classIndex: Int? = nil, rgba: UInt32? = nil,
                             transitionMs: Int = 0, layer: Int = QvpLayer.THEME) -> Int {
        if let i = classIndex, i < 0 { return 0 }
        let c = classIndex.map { UInt32(truncatingIfNeeded: $0) } ?? QVP_NONE
        return Int(qvp_style_add_tajweed(p, Int32(truncatingIfNeeded: layer), tajweed.p, c, rgba ?? 0,
                                         UInt32(truncatingIfNeeded: transitionMs)))
    }
    /// The class of `tajweed` that colours character `at` of the `text` of word `word`, or nil. With
    /// `letterAt` on a view: the class of the letter under a finger.
    public func tajweedClassAt(_ tajweed: QvpTajweed, word: Int, at: Int) -> Int? {
        guard word >= 0, at >= 0 else { return nil }
        let c = qvp_tajweed_class_at(p, tajweed.p, UInt32(truncatingIfNeeded: word), UInt32(truncatingIfNeeded: at))
        return c == QVP_NONE ? nil : Int(c)
    }
}
