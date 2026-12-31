import XCTest
@testable import QvpKit

final class QvpPageCacheTests: XCTestCase {
    @MainActor private func waitUntil(_ condition: @MainActor () -> Bool) async throws {
        for _ in 0..<200 {
            if condition() { return }
            try await Task.sleep(nanoseconds: 10_000_000)
        }
        XCTFail("Page cache did not reach the expected state")
    }

    @MainActor func testLoadsBeforeCurrentPageAndEvictsAtCapacity() async throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let bytes = try Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp"))
        let cache = QvpPageCache(capacity: 4, data: { _ in bytes })
        for number in 1...5 {
            _ = cache.controller(for: number)
            try await waitUntil { cache.page(for: number) != nil }
        }
        XCTAssertNil(cache.page(for: 1))
        XCTAssertEqual((1...5).filter { cache.page(for: $0) != nil }.count, 4)
    }

    @MainActor func testPermanentControllerReattachesAndProtectsNeighbors() async throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let bytes = try Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp"))
        var configured = 0
        let cache = QvpPageCache(capacity: 4, data: { _ in bytes }, configure: { _, _ in configured += 1 })
        cache.setCurrentPage(42)
        let controller = cache.controller(for: 42)
        try await waitUntil { (41...43).allSatisfy { cache.page(for: $0) != nil } }
        let original = try XCTUnwrap(controller.page)
        for number in 100...104 {
            _ = cache.controller(for: number)
            try await waitUntil { cache.page(for: number) != nil }
        }
        XCTAssertTrue((41...43).allSatisfy { cache.page(for: $0)?.isOpen == true })
        cache.setCurrentPage(100)
        try await waitUntil { controller.page == nil }
        XCTAssertFalse(original.isOpen)
        cache.setCurrentPage(42)
        try await waitUntil { controller.page != nil }
        XCTAssertTrue(cache.controller(for: 42) === controller)
        XCTAssertFalse(controller.page === original)
        XCTAssertTrue(controller.page?.isOpen == true)
        XCTAssertGreaterThan(configured, 4)
    }

    /// A file that fails once leaves its page with the reason and nothing for ever: `retry`
    /// reads it again, and the failure goes with the load.
    @MainActor func testAFailedLoadSaysWhyAndCanBeRetried() async throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let bytes = try Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp"))
        var served: Data? = nil
        let cache = QvpPageCache(capacity: 4, data: { _ in served })
        let controller = cache.controller(for: 42)
        try await waitUntil { cache.failures[42] != nil }
        XCTAssertEqual(cache.failures[42], .noData(page: 42))
        served = Data([1, 2, 3])
        cache.retry(42)
        try await waitUntil { cache.failures[42] != .noData(page: 42) }
        guard case .badPage(42, let reason) = cache.failures[42] else { return XCTFail("\(String(describing: cache.failures[42]))") }
        XCTAssertFalse(reason.isEmpty)
        served = bytes
        cache.retry(42)
        try await waitUntil { cache.page(for: 42) != nil }
        XCTAssertTrue(cache.failures.isEmpty)
        XCTAssertNotNil(controller.page)
    }

    /// The ornament set can arrive after the pages: `reconfigure` then dresses pages that are
    /// already on screen, and each is shown at the size its dress gives it.
    @MainActor func testReconfigureFitsAPageThatIsDressedAfterItWasShown() async throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let bytes = try Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp"))
        var set: QvpOrnaments?
        let cache = QvpPageCache(capacity: 4, data: { _ in bytes }, configure: { page, _ in
            if let set { _ = page.dress(set, DressSpec(pageFrame: 2, labels: Set(DressLabel.allCases))) }
        })
        let controller = cache.controller(for: 42)
        controller.setBounds(CGSize(width: 390, height: 844), fromCanvas: 1)
        try await waitUntil { cache.page(for: 42) != nil }
        let printed = (controller.viewScale, controller.viewOy)
        set = try QvpOrnaments(bytes: QvpDressTests.ornamentBytes)
        cache.reconfigure()
        XCTAssertNotNil(cache.page(for: 42)?.dressInfo())
        let shown = (controller.viewScale, controller.viewOx, controller.viewOy)
        controller.resetView()
        XCTAssertTrue((controller.viewScale, controller.viewOy) != printed, "the border and the labels change the fit")
        XCTAssertEqual(shown.0, controller.viewScale, "the dressed page is shown at its own fit")
        XCTAssertEqual(shown.1, controller.viewOx)
        XCTAssertEqual(shown.2, controller.viewOy)

        // a new theme moves nothing, so the reader's zoom stays
        controller.pinch(2, at: CGPoint(x: 195, y: 422))
        controller.pinchEnded()
        let zoomed = controller.viewScale
        cache.reconfigure()
        XCTAssertEqual(controller.viewScale, zoomed)
    }

    /// The small files of a mushaf join a set that pages already wear: page 42 in its border,
    /// page 1 in the decorated frame, and page 42 again.
    @MainActor func testASetTakesADecoratedFrameWhileAPageWearsIt() throws {
        let pages = QvpKitTests.pages
        let files = ["ornaments.qvo", "opening/opening-hafs-kfgqpc-1441.qvo", "001.qvp"].map { pages.appendingPathComponent($0) }
        try XCTSkipUnless(files.allSatisfy { FileManager.default.fileExists(atPath: $0.path) }, "needs ornaments.qvo, the opening frame and page 1")
        let set = try QvpOrnaments(bytes: Data(contentsOf: files[0]))
        let many = try QvpPage(bytes: Data(contentsOf: pages.appendingPathComponent("042.qvp")))
        let first = try QvpPage(bytes: Data(contentsOf: files[2]))
        for page in [many, first] { page.layout(QvpLayoutSpec(viewportW: 393, viewportH: 700)) }
        func shown(_ page: QvpPage) throws -> Int {
            XCTAssertNotNil(page.dress(set, DressSpec(style: "hafs-kfgqpc-1441")))
            return page.dressDrawList().count
        }
        let bordered = try shown(many)
        let ordinary = try shown(first)
        let count = set.count
        try set.add(bytes: Data(contentsOf: files[1]))
        XCTAssertEqual(set.count, count + 1)
        XCTAssertEqual(many.dressDrawList().count, bordered, "a dressed page keeps its look")
        XCTAssertNotEqual(try shown(first), ordinary)
        XCTAssertTrue(first.dressDrawList().contains { $0.kind == .openingFrame })
        XCTAssertEqual(try shown(many), bordered)
        try set.add(bytes: Data(contentsOf: files[1]))
        XCTAssertEqual(set.count, count + 1)
        XCTAssertThrowsError(try set.add(bytes: Data(count: 8)))
        XCTAssertEqual(set.count, count + 1)
    }

    @MainActor func testFailedLoadCanRetry() async throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let bytes = try Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp"))
        var attempts = 0
        let cache = QvpPageCache(data: { _ in
            attempts += 1
            return attempts == 1 ? nil : bytes
        })
        let controller = cache.controller(for: 42)
        try await waitUntil { attempts == 1 }
        XCTAssertNil(controller.page)
        _ = cache.controller(for: 42)
        try await waitUntil { controller.page != nil }
        XCTAssertEqual(attempts, 2)
    }

    @MainActor func testRetainedControllerKeepsPageOpenAfterCacheRelease() async throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let bytes = try Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp"))
        var cache: QvpPageCache? = QvpPageCache(data: { _ in bytes })
        let controller = try XCTUnwrap(cache).controller(for: 42)
        try await waitUntil { controller.page != nil }
        weak var releasedCache = cache
        cache = nil
        XCTAssertNil(releasedCache)
        XCTAssertTrue(controller.page?.isOpen == true)
        controller.setBounds(CGSize(width: 345, height: 550), fromCanvas: 1)
        XCTAssertNotNil(controller.page?.currentLayout)
    }

    @MainActor func testControllerOperationsIgnoreClosedPage() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let page = try QvpPage(bytes: Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp")))
        let controller = QvpCanvasController()
        controller.page = page
        controller.setBounds(CGSize(width: 345, height: 550), fromCanvas: 1)
        XCTAssertTrue(page.isOpen)
        page.close()
        page.close()
        XCTAssertFalse(page.isOpen)
        controller.relayout()
        controller.clearSelection()
        controller.selectTo(.zero)
        XCTAssertNil(controller.hitAt(.zero))
    }

    @MainActor func testPreloadRespectsPageRange() async throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { return }
        let bytes = try Data(contentsOf: QvpKitTests.pages.appendingPathComponent("042.qvp"))
        var requests: [Int] = []
        let cache = QvpPageCache(pageRange: 1...2, data: { number in
            requests.append(number)
            return bytes
        })
        cache.setCurrentPage(1)
        try await waitUntil { cache.page(for: 1) != nil && cache.page(for: 2) != nil }
        cache.setCurrentPage(2)
        XCTAssertEqual(requests.sorted(), [1, 2])
    }
}
