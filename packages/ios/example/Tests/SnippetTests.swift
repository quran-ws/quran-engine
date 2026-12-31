// Runs the samples the documents print (snippets/ios) on a bundled page, so a sample that
// compiles but stops the program fails here.
import QvpKit
import UIKit
import XCTest
@testable import Demo

final class SnippetTests: XCTestCase {
    private func page() throws -> QvpPage {
        let url = try XCTUnwrap(Bundle.main.url(forResource: "001", withExtension: "qvp", subdirectory: "pages"))
        return try QvpPage(bytes: Data(contentsOf: url))
    }

    @MainActor
    func testPageSamplesRun() throws {
        let page = try page()
        let view = QvpPageView()
        view.page = page
        for alone in [lineAlone(page, line: 1), wordAlone(page, word: 0)] {
            alone.frame = CGRect(x: 0, y: 0, width: 200, height: 80)
            _ = UIGraphicsImageRenderer(bounds: alone.bounds).image { alone.layer.render(in: $0.cgContext) }
        }
        copyAyah(page, first: 0, last: 1)
        XCTAssertFalse(page.selectionText(citation: true).isEmpty)
        XCTAssertFalse(searchPage(page).isEmpty)
        highlightAyah(page, in: view)
        hideSelector(page, in: view)
        colours(page, in: view)
        undressPage(page, in: view)
    }

    @MainActor
    func testPassageAndExportSamplesRun() throws {
        let url = try XCTUnwrap(Bundle.main.url(forResource: "042", withExtension: "qvp", subdirectory: "pages"))
        let page = try QvpPage(bytes: Data(contentsOf: url))
        let card = try passageCard(page)
        XCTAssertGreaterThan(card.size.height, 0)
        let exported = exportAyah(page, card: card)
        XCTAssertNotNil(exported.png)
        XCTAssertTrue(exported.svg?.hasPrefix("<svg") == true)
    }

    @MainActor
    func testPageSampleLoadsItsView() {
        let controller = PageViewController()
        controller.loadViewIfNeeded()
        XCTAssertTrue(controller.view is QvpPageView)
    }
}
