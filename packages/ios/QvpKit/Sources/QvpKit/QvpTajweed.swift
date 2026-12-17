// Tajweed: a printed mushaf's colour scheme on the letters of a page, over the C ABI in qvp.h.
// The engine reads the scheme and picks the letters. This file only marshals the calls.
// Mirrors `QvpTajweed`, `page.styleTajweed` and `page.tajweedClassAt` in web/qvp.js.
// See docs/API.md, "Tajweed (a printed mushaf's colours)".
//
// The binding calls qvp_tajweed_load, qvp_tajweed_free, qvp_tajweed_header,
// qvp_tajweed_class_count, qvp_tajweed_class_color, qvp_tajweed_class_at and
// qvp_style_add_tajweed.
import Foundation
import QvpFFI

/// One class of a scheme, as its header gives it.
public struct TajweedClass: Decodable, Equatable {
    /// The class's id in the scheme, such as "madd-lazim".
    public let id: String
    /// The label in each language the scheme has, by language code ("ar", "en").
    public let label: [String: String]
    /// The colour the mushaf prints, "#rrggbb".
    public let color: String
    public let priority: Int
}

/// One entry of the printed legend: one colour, and the classes it stands for.
public struct TajweedLegendEntry: Decodable, Equatable {
    /// The label in each language the scheme has, by language code ("ar", "en").
    public let label: [String: String]
    /// The colour, "#rrggbb".
    public let color: String
    /// The indexes of the classes this entry covers, into `QvpTajweed.classes`.
    public let classes: [Int]
}

/// The parts of the header JSON a host shows. `QvpTajweed.headerJson` has all of it.
public struct TajweedHeader: Decodable, Equatable {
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
    /// The decoded header, or nil when the JSON lacks a field this struct needs.
    public let header: TajweedHeader?
    /// How many classes the scheme has.
    public let classCount: Int

    /// Load a scheme. The engine copies the bytes. Throws `QvpError.badTajweed` for a file that
    /// is not QTD1, or a damaged one.
    public init(bytes: Data) throws {
        h = bytes.withUnsafeBytes { qvp_tajweed_load($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        guard let h else { throw QvpError.badTajweed }
        var s = QvpStr(); qvp_tajweed_header(h, &s)
        headerJson = s.string
        header = try? JSONDecoder().decode(TajweedHeader.self, from: Data(headerJson.utf8))
        classCount = Int(qvp_tajweed_class_count(h))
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

    /// The scheme's id, such as "dar-al-maarifa". Empty when the header did not decode.
    public var scheme: String { header?.scheme ?? "" }
    /// The classes, in class order. Empty when the header did not decode.
    public var classes: [TajweedClass] { header?.classes ?? [] }
    /// The printed legend. Empty when the header did not decode.
    public var legend: [TajweedLegendEntry] { header?.legend ?? [] }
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
    /// The class of `tajweed` that colours qpc character `at` of word `word`, or nil. With
    /// `letterAt` on a view: the class of the letter under a finger.
    public func tajweedClassAt(_ tajweed: QvpTajweed, word: Int, at: Int) -> Int? {
        guard word >= 0, at >= 0 else { return nil }
        let c = qvp_tajweed_class_at(p, tajweed.p, UInt32(truncatingIfNeeded: word), UInt32(truncatingIfNeeded: at))
        return c == QVP_NONE ? nil : Int(c)
    }
}
