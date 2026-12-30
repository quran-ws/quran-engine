// Tajweed over the Swift wrapper: a scheme loaded and read, a page coloured by it and given
// back its ink, and the class of a coloured letter.
// Data: <repo>/dist/tajweed/dar-al-maarifa.qtd (scripts/sync-tajweed.sh) and
// <repo>/dist/pages/002.qvp with its letter layer 002.qvl. The tests skip when either is absent.
import XCTest
@testable import QvpKit

final class QvpTajweedTests: XCTestCase {
    static let schemeURL = QvpKitTests.repo.appendingPathComponent("dist/tajweed/dar-al-maarifa.qtd")

    private func scheme() throws -> QvpTajweed {
        guard let bytes = try? Data(contentsOf: Self.schemeURL) else { throw XCTSkip("no scheme at \(Self.schemeURL.path); run scripts/sync-tajweed.sh") }
        return try QvpTajweed(bytes: bytes)
    }
    private func pageWithLetters(_ n: String = "002") throws -> QvpPage {
        let qvp = QvpKitTests.pages.appendingPathComponent("\(n).qvp"), qvl = QvpKitTests.pages.appendingPathComponent("\(n).qvl")
        guard let pb = try? Data(contentsOf: qvp), let lb = try? Data(contentsOf: qvl) else { throw XCTSkip("no page data at \(qvp.path) and \(qvl.path); run scripts/sync-test-data.sh") }
        let page = try QvpPage(bytes: pb)
        XCTAssertTrue(page.attachLetters(lb))
        return page
    }

    func testBadBytes() {
        XCTAssertThrowsError(try QvpTajweed(bytes: Data([1, 2, 3, 4, 5, 6, 7, 8]))) { XCTAssertEqual($0 as? QvpError, .badTajweed) }
        XCTAssertThrowsError(try QvpTajweed(bytes: Data()))
    }

    func testHeader() throws {
        let t = try scheme()
        defer { t.close() }
        XCTAssertEqual(t.scheme, "dar-al-maarifa")
        XCTAssertTrue(t.headerJson.contains("\"scheme\":\"dar-al-maarifa\""))
        XCTAssertGreaterThan(t.classCount, 0)
        XCTAssertEqual(t.classes.count, t.classCount)
        XCTAssertFalse(t.legend.isEmpty)
        XCTAssertFalse(t.header.name["ar"]?.isEmpty ?? true)
        for e in t.legend { for c in e.classes { XCTAssertTrue((0..<t.classCount).contains(c), "legend class \(c)") } }
        // the engine's colour is the header's "#rrggbb" with full alpha
        let file = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(t.headerJson.utf8)) as? [String: Any])
        let written = try XCTUnwrap(file["classes"] as? [[String: Any]])
        XCTAssertEqual(written.count, t.classCount)
        for (i, c) in t.classes.enumerated() {
            let hex = UInt32(try XCTUnwrap(written[i]["color"] as? String).dropFirst(), radix: 16)!
            XCTAssertEqual(t.classColor(i), hex << 8 | 0xff, c.id)
            XCTAssertEqual(c.color, t.classColor(i), c.id)
            XCTAssertEqual(c.id, written[i]["id"] as? String)
            XCTAssertEqual(c.index, i)
        }
        XCTAssertEqual(t.classColor(t.classCount), 0)
        XCTAssertEqual(t.classColor(-1), 0)
        t.close(); t.close()
        XCTAssertFalse(t.isOpen)
    }

    func testStyleAndClassAt() throws {
        let t = try scheme()
        defer { t.close() }
        let page = try pageWithLetters()
        defer { page.close() }
        let before = page.colors()

        // every class: some letters leave the ink, and the handle gives it back
        let all = page.styleTajweed(t)
        XCTAssertNotEqual(all, 0)
        let after = page.colors()
        let changed = (0..<page.nPaths).filter { before[$0] != after[$0] }
        XCTAssertFalse(changed.isEmpty, "tajweed coloured no path")
        let schemeColours = Set((0..<t.classCount).map { t.classColor($0) })
        for i in changed { XCTAssertTrue(schemeColours.contains(after[i]), "path \(i) took \(String(after[i], radix: 16))") }

        // a coloured letter reads back a class whose colour it wears
        var found: (word: Int, at: Int, cls: Int)?
        outer: for w in 0..<page.nWords {
            for l in page.letters(w) where l.at >= 0 {
                if let c = page.tajweedClassAt(t, word: w, at: l.at) { found = (w, l.at, c); break outer }
            }
        }
        let hit = try XCTUnwrap(found, "no letter on the page has a class")
        XCTAssertTrue((0..<t.classCount).contains(hit.cls))
        XCTAssertNil(page.tajweedClassAt(t, word: page.nWords + 5, at: 0))
        XCTAssertNil(page.tajweedClassAt(t, word: -1, at: 0))

        page.removeStyle(all)
        XCTAssertEqual(page.colors(), before)

        // one class, and one class in another colour
        let one = page.styleTajweed(t, classIndex: hit.cls)
        XCTAssertNotEqual(one, 0)
        XCTAssertTrue(page.colors().contains(t.classColor(hit.cls)))
        page.removeStyle(one)
        let blue = page.styleTajweed(t, classIndex: hit.cls, rgba: 0x0000ffff)
        XCTAssertNotEqual(blue, 0)
        XCTAssertTrue(page.colors().contains(0x0000ffff))
        page.removeStyle(blue)
        XCTAssertEqual(page.colors(), before)

        // a class the scheme lacks
        XCTAssertEqual(page.styleTajweed(t, classIndex: t.classCount), 0)
        XCTAssertEqual(page.styleTajweed(t, classIndex: -1), 0)
        XCTAssertEqual(page.colors(), before)
    }
}
