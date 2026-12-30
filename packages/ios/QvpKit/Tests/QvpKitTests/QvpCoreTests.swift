import XCTest
@testable import QvpKit

/// conformance/core.tsv: what the engine answers for the things 1.0 moved into the core. The
/// fixtures are the hex files beside it, so these tests need no page data.
final class QvpCoreTests: XCTestCase {
    static let conformance = QvpKitTests.repo.appendingPathComponent("conformance")

    private func rows(_ kind: String) throws -> [[String]] {
        let text = try String(contentsOf: Self.conformance.appendingPathComponent("core.tsv"), encoding: .utf8)
        let rows = text.split(separator: "\n").filter { !$0.hasPrefix("#") }.map { $0.split(separator: "\t").map(String.init) }
        return rows.filter { $0[0] == kind }.map { Array($0.dropFirst()) }
    }
    private func bytes(_ hex: String) -> Data {
        let chars = Array(hex.filter { !$0.isWhitespace })
        return Data(stride(from: 0, to: chars.count, by: 2).map { UInt8(String(chars[$0...$0 + 1]), radix: 16)! })
    }
    private func fixture(_ name: String) throws -> Data {
        bytes(try String(contentsOf: Self.conformance.appendingPathComponent(name), encoding: .utf8))
    }
    private func page() throws -> QvpPage { try QvpPage(bytes: try fixture("qvp1-letters.hex")) }

    func testPageLabels() throws {
        let p = try page()
        defer { p.close() }
        for r in try rows("label") { XCTAssertEqual(p.pageLabel(r[0] == "ar" ? .arabic : .english), r[1]) }
    }

    func testTheBandFollowsTheSelection() throws {
        let p = try page()
        defer { p.close() }
        p.selectionBand(QvpHighlightStyle(mode: .band))
        var now = 0.0
        for r in try rows("select") {
            if let a = Int(r[0]), let f = Int(r[1]) { p.select(a, f) } else { p.clearSelection() }
            now += 10_000
            _ = p.tick(now)
            let under = p.highlightHandles().flatMap { p.highlightWords($0) }.map(String.init)
            XCTAssertEqual(under.isEmpty ? "-" : under.joined(separator: ","), r[2], "select \(r[0]) \(r[1])")
        }
    }

    func testOrnamentStyles() throws {
        let set = try QvpOrnaments(bytes: try fixture("qvo2-dress.hex"))
        defer { set.close() }
        let got = set.styles().map { s -> [String] in
            [s.style, s.riwayah, "\(s.lineage)"] + [s.ayahMark, s.surahHeader, s.pageFrame, s.marginFrame].map { $0.map { "\($0.index)" } ?? "-" }
        }
        XCTAssertEqual(got, try rows("style"))
    }

    func testTajweedScheme() throws {
        let t = try QvpTajweed(bytes: try fixture("qtd1.hex"))
        defer { t.close() }
        func hex(_ c: UInt32) -> String { String(format: "%08x", c) }
        let h = t.header
        XCTAssertEqual(try rows("scheme")[0], [h.scheme, h.riwayah, h.name["ar"] ?? "-", h.name["en"] ?? "-", h.shortName?["en"] ?? "-"])
        XCTAssertEqual(t.classes.map { ["\($0.index)", $0.id, hex($0.color), "\($0.priority)", $0.label["ar"] ?? "-", $0.label["en"] ?? "-"] }, try rows("class"))
        XCTAssertEqual(t.legend.map { [hex($0.color), $0.classes.map(String.init).joined(separator: ","), $0.label["ar"] ?? "-", $0.label["en"] ?? "-"] }, try rows("legend"))
    }

    func testAFailedLoadSaysWhy() throws {
        for r in try rows("error") {
            let b = bytes(r[1])
            XCTAssertThrowsError(try {
                switch r[0] {
                case "page": _ = try QvpPage(bytes: b)
                case "atlas": _ = try QvpAtlas(bytes: b)
                case "ornaments": _ = try QvpOrnaments(bytes: b)
                default: _ = try QvpTajweed(bytes: b)
                }
            }(), r[0])
            XCTAssertEqual(QvpError.lastReason, r[2], r[0])
        }
    }
}
