import XCTest
@testable import QvpKit

/// conformance/parsing.tsv: the strings every wrapper reads alike, through the engine.
final class QvpParsingTests: XCTestCase {
    func testParsingFollowsTheSharedCases() throws {
        var dir = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        while !FileManager.default.fileExists(atPath: dir.appendingPathComponent("conformance/parsing.tsv").path) {
            try XCTSkipIf(dir.path == "/", "conformance/parsing.tsv is not above this file")
            dir.deleteLastPathComponent()
        }
        let text = try String(contentsOf: dir.appendingPathComponent("conformance/parsing.tsv"), encoding: .utf8)
        var n = 0
        for line in text.split(separator: "\n") where !line.hasPrefix("#") {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            n += 1
            if f[0] == "color" {
                guard f[2] != "-" else { XCTAssertNil(QvpColor.parsing(f[1]), f[1]); continue }
                let value = try XCTUnwrap(UInt32(f[2], radix: 16))
                XCTAssertEqual(QvpColor.parsing(f[1]), value, f[1])
                // a given alpha applies only to a colour that states none
                XCTAssertEqual(QvpColor.parsing(f[1], alpha: 0.5), f[3] == "1" ? value : QvpColor.withAlpha(value, 0.5), f[1])
                continue
            }
            let t = Target(parsing: f[1])
            guard f[2] != "-" else { XCTAssertNil(t, f[1]); continue }
            let got = try XCTUnwrap(t, f[1])
            if f[2].hasPrefix("word") {
                // a word key with no page to look it up in names no word
                XCTAssertEqual(got.kind, 2, f[1])
            } else {
                XCTAssertEqual("\(got.kind) \(got.a) \(got.b) \(got.c)", f[2], f[1])
            }
        }
        XCTAssertEqual(n, 34)
    }
}
