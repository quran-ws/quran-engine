import XCTest
@testable import QvpKit

final class SurroundFadeTests: XCTestCase {
    private final class Page {}
    private let page = Page()
    private func step(_ fade: inout SurroundFade, _ ms: Double, _ shown: Bool, _ reflowed: Bool, _ unit: CGFloat, still: Bool = false, of other: Page? = nil) -> SurroundFade.Frame? {
        fade.frame(page: ObjectIdentifier(other ?? page), size: CGSize(width: 100, height: 200), shown: shown, reflowed: reflowed, unit: unit, nowMs: ms, still: still)
    }

    func testTheSurroundFadesOutAsTheTextGrows() {
        var fade = SurroundFade()
        XCTAssertNil(step(&fade, 0, true, false, 1), "a first frame")
        let start = step(&fade, 10, false, true, 2)!
        XCTAssertTrue(start.began); XCTAssertFalse(start.comes)
        XCTAssertEqual(start.alpha, 1, accuracy: 1e-6)
        XCTAssertEqual(start.grown, 0.5, accuracy: 1e-6, "the text starts at its old size")
        XCTAssertEqual(start.ink, CGFloat(QvpDefaults.SURROUND_FADE_INK), accuracy: 1e-6)
        XCTAssertEqual(start.surroundScale, 1, accuracy: 1e-6, "the surround starts where it was")
        let half = step(&fade, 120, false, true, 2)!
        XCTAssertTrue(half.alpha > 0 && half.alpha < 1 && half.grown > 0.5 && half.grown < 1)
        XCTAssertNil(step(&fade, 10 + Double(QvpDefaults.SURROUND_FADE_MS), false, true, 2), "it ends")
    }

    func testATurnBackStartsFromWhereTheFadeIs() {
        var fade = SurroundFade()
        _ = step(&fade, 0, true, false, 1)
        _ = step(&fade, 10, false, true, 2)
        let before = step(&fade, 60, false, true, 2)!
        let turned = step(&fade, 60, true, false, 1)!
        XCTAssertTrue(turned.began && turned.comes)
        XCTAssertEqual(turned.alpha, before.alpha, accuracy: 1e-6)
        XCTAssertEqual(turned.grown, before.grown * 2, accuracy: 1e-5, "the text keeps the size it has on the screen")
    }

    func testNothingFadesForReducedMotionANewPageOrAKeptSurround() {
        var fade = SurroundFade()
        _ = step(&fade, 0, true, false, 1)
        XCTAssertNil(step(&fade, 1, false, true, 2, still: true))
        _ = step(&fade, 2, true, false, 1)
        XCTAssertNil(step(&fade, 3, false, true, 2, of: Page()))
        _ = step(&fade, 4, true, false, 1)
        XCTAssertNil(step(&fade, 5, true, true, 2), "kept")
    }
}
