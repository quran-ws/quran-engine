// Dress over the Swift wrapper: conformance/scenarios/dress.json replayed on its page and on its
// passages, and what the two page views do with a page that has a border and labels. The
// ornaments are the plain shapes of conformance/qvo2-dress.hex, which every wrapper loads.
// Data: <repo>/dist/pages/{042,604}.qvp.
import XCTest
import SwiftUI
@testable import QvpKit

final class QvpDressTests: XCTestCase {
    /// The ornament set of the scenarios: a medallion, a band and two borders in the style
    /// "test", the second border with plaques, a lettering and a margin frame.
    static let ornamentBytes: Data = {
        let url = QvpKitTests.repo.appendingPathComponent("conformance/qvo2-dress.hex")
        let hex = Array(((try? String(contentsOf: url, encoding: .utf8)) ?? "").filter(\.isHexDigit))
        return Data(stride(from: 0, to: hex.count - 1, by: 2).map { UInt8(String(hex[$0...$0 + 1]), radix: 16)! })
    }()
    static let scenarios: [String: Any] = {
        let url = QvpKitTests.repo.appendingPathComponent("conformance/scenarios/dress.json")
        return (try? JSONSerialization.jsonObject(with: Data(contentsOf: url))) as? [String: Any] ?? [:]
    }()

    func testOrnamentSet() throws {
        XCTAssertThrowsError(try QvpOrnaments(bytes: Data([1, 2, 3])))
        // ornamentsLoad, ornamentCount, ornamentInfo, ornamentPart, ornamentFind, ornamentsFree
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        defer { set.close() }
        XCTAssertEqual(set.count, 6)
        XCTAssertEqual(set.list.map(\.kind), [.ayahMark, .surahHeader, .pageFrame, .pageFrame, .lettering, .marginFrame])
        XCTAssertEqual(set.list.map(\.lineage), [.scan, .scan, .scan, .scan, .vector, .scan])
        XCTAssertEqual(set.list.map(\.hasPlaques), [false, false, false, true, false, false])
        let mark = set.list[0]
        XCTAssertEqual(mark.style, "test")
        XCTAssertEqual(mark.riwayah, "Hafs 'an 'Asim")
        XCTAssertEqual(mark.licence, OrnamentLicence(id: "CC0-1.0", status: "confirmed", redistributable: true, attribution: "plain shapes for tests"))
        XCTAssertEqual(mark.parts.map(\.name), ["slot", "c1", "c2", "s1", "line"])
        XCTAssertEqual(mark.parts[1], OrnamentPart(index: 1, color: 0x00649bff, stroke: false, name: "c1"))
        XCTAssertEqual(mark.parts[4], OrnamentPart(index: 4, color: 0x303641ff, stroke: true, name: "line"))
        XCTAssertEqual(set.find(.pageFrame, "test")?.index, 2)
        XCTAssertNil(set.find(.ayahMark, "nope"))
        XCTAssertEqual(set.ofKind(.lettering).map(\.index), [4])
        // a style has up to one ornament of each kind; a lettering is no style
        let styles = set.styles()
        XCTAssertEqual(styles.map(\.style), ["test", "test-plaques"])
        XCTAssertEqual([styles[0].ayahMark?.index, styles[0].surahHeader?.index, styles[0].pageFrame?.index, styles[0].marginFrame?.index], [0, 1, 2, 5])
        XCTAssertEqual([styles[1].ayahMark?.index, styles[1].surahHeader?.index, styles[1].pageFrame?.index, styles[1].marginFrame?.index], [nil, nil, 3, nil])
        set.close(); set.close()
        XCTAssertFalse(set.isOpen)
        // a find on the closed set is a fatal error: QvpLifetimeTests runs it in a child process
    }

    // ── the scenarios ──

    static func near(_ got: CGFloat, _ want: Any?, _ what: String) {
        guard let w = (want as? NSNumber)?.doubleValue else { return XCTFail("\(what): the scenario has no number") }
        XCTAssertLessThanOrEqual(abs(Double(got) - w), (scenarios["tolerance"] as! Double) * max(1, abs(w)), "\(what): got \(got), engine says \(w)")
    }
    /// The dress of one scenario as this wrapper takes it.
    static func dress(_ d: [String: Any]) -> DressSpec {
        let index: (String) -> OrnamentChoice? = { k in (d[k] as? NSNumber).map { .index($0.intValue) } }
        let f: (String) -> Float = { Float((d[$0] as! NSNumber).doubleValue) }
        return DressSpec(ayahMark: index("ayahMark"), surahHeader: index("surahHeader"), pageFrame: index("pageFrame"),
                         marginFrame: index("marginFrame"), lettering: index("lettering"),
                         labels: Set((d["labels"] as! [String]).map { n in DressLabel.allCases.first { $0.name == n }! }),
                         gap: f("gap"), bandGap: f("bandGap"), ayahMarkScale: f("ayahMarkScale"), pageFrameScale: f("pageFrameScale"), labelScale: f("labelScale"),
                         atBinding: d["atBinding"] as! Bool,
                         lineArt: Set((d["lineArt"] as! [String]).map { n in OrnamentKind.allCases.first { $0.name == n }! }),
                         dark: d["dark"] as! Bool,
                         colors: (d["colors"] as! [[NSNumber]]).map { OrnamentColor(ornament: $0[0].intValue, part: $0[1].intValue, color: $0[2].uint32Value) })
    }
    /// A row is placement, colour, flags, stroke width, part, the 6 numbers of the matrix, the
    /// box of the outline's points, then the offset and the colour of each stop.
    static func same(_ got: [OrnamentDraw], _ rows: [[NSNumber]], _ tag: String) {
        XCTAssertEqual(got.count, rows.count, "\(tag): draws")
        for (i, (o, row)) in zip(got, rows).enumerated() {
            let what = "\(tag) draw \(i)", flags = row[2].intValue
            XCTAssertEqual(o.placement, row[0].uint32Value == .max ? nil : row[0].intValue, "\(what) placement")
            XCTAssertEqual(o.color, row[1].uint32Value, "\(what) colour")
            XCTAssertEqual(o.kind.rawValue, flags & 0xff, "\(what) kind")
            XCTAssertEqual([o.evenOdd, o.stroke, o.mitre], [flags & 0x100 != 0, flags & 0x200 != 0, flags & 0x400 != 0], "\(what) flags")
            near(CGFloat(o.strokeWidth), row[3], "\(what) stroke width")
            XCTAssertEqual(o.part, row[4].intValue, "\(what) part")
            let t = o.transform, box = o.path.boundingBox
            for (k, v) in [t.a, t.b, t.c, t.d, t.tx, t.ty, box.minX, box.minY, box.maxX, box.maxY].enumerated() { near(v, row[5 + k], "\(what) number \(k)") }
            let stops = Array(row[15...])
            guard !stops.isEmpty else { XCTAssertNil(o.gradient, "\(what) is flat"); continue }
            XCTAssertEqual(o.gradient?.radial, flags & 0x1000 != 0, "\(what) gradient")
            XCTAssertEqual(o.gradient?.stops.map(\.color), stride(from: 1, to: stops.count, by: 2).map { stops[$0].uint32Value }, "\(what) stops")
            for (k, s) in (o.gradient?.stops ?? []).enumerated() { near(CGFloat(s.offset), stops[2 * k], "\(what) stop \(k)") }
        }
    }

    /// Every wrapper replays the pages of conformance/scenarios/dress.json: the layout with the
    /// border and the labels in it, the readout, every label with its place, and everything there
    /// is to paint.
    func testDressScenariosMatchTheEngine() throws {
        let set = try QvpOrnaments(bytes: Self.ornamentBytes); defer { set.close() }
        let page = try QvpKitTests.loadPage(); defer { page.close() }
        let near = Self.near, ink = page.defaultInk
        let cases = Self.scenarios["cases"] as! [[String: Any]]
        XCTAssertEqual(cases.count, 10)
        for c in cases {
            let tag = c["name"] as! String, s = c["spec"] as! [String: Any]
            let f: (String) -> Float = { Float((s[$0] as? NSNumber)?.doubleValue ?? 0) }
            let zoom = (s["reflow"] as? [String: Any])?["zoom"] as? NSNumber
            let spec = QvpLayoutSpec(viewportW: f("viewportW"), viewportH: f("viewportH"), padTop: f("padTop"), padBottom: f("padBottom"), padLeft: f("padLeft"), padRight: f("padRight"),
                                     fillHeight: s["fillHeight"] as? Bool ?? false, cropLeft: f("cropLeft"), cropRight: f("cropRight"), maxAspectSlack: f("maxAspectSlack"),
                                     reflow: zoom.map { QvpReflowSpec(zoom: $0.floatValue) }, keepSurround: s["keepSurround"] as? Bool ?? false)
            page.undress()
            page.layout(spec)
            let info = try XCTUnwrap(page.dress(set, Self.dress(c["dress"] as! [String: Any])), "\(tag): the engine refused the dress")
            // a new ink comes after the dress, as a theme's does: the labels and the line art follow it
            let own = (c["ink"] as! NSNumber).uint32Value
            page.setDefaultColor(own == 0 ? ink : own)

            let l = try XCTUnwrap(page.currentLayout), want = c["layout"] as! [String: Any]
            for (k, v) in [("scale", l.scale), ("offsetX", l.offsetX), ("offsetY", l.offsetY), ("contentW", l.contentW), ("contentH", l.contentH),
                           ("fitScale", l.fitScale), ("fitX", l.fitX), ("fitY", l.fitY)] { near(CGFloat(v), want[k], "\(tag) \(k)") }
            near(CGFloat(page.layoutPrintedHeight(spec)), c["printedHeight"], "\(tag) layoutPrintedHeight")

            let read = try XCTUnwrap(page.dressInfo()), w = c["info"] as! [String: Any]
            let n: (String) -> Int? = { (w[$0] as? NSNumber)?.intValue }
            XCTAssertEqual([read.ayahMark, read.surahHeader, read.pageFrame, read.marginFrame, read.lettering],
                           [n("ayahMark"), n("surahHeader"), n("pageFrame"), n("marginFrame"), n("lettering")], tag)
            XCTAssertEqual([read.ayahMarks, read.surahHeaders, read.frameRepeats, read.labels, read.draws],
                           [n("ayahMarks"), n("surahHeaders"), n("frameRepeats"), n("labels"), n("draws")], tag)
            XCTAssertEqual(read.viewBox, info.viewBox, "\(tag): a new ink moves nothing")
            for (i, v) in (w["viewBox"] as! [Any]).enumerated() { near(CGFloat(read.viewBox[i]), v, "\(tag) viewBox[\(i)]") }

            let labels = page.dressLabels(), wantLabels = c["labels"] as! [[String: Any]]
            XCTAssertEqual(labels.count, wantLabels.count, "\(tag) labels")
            for (i, (got, w)) in zip(labels, wantLabels).enumerated() {
                let what = "\(tag) label \(i)", number = (w["number"] as! NSNumber).intValue
                XCTAssertEqual(got.label.name, w["label"] as? String, what)
                XCTAssertEqual(got.number, number, what)
                XCTAssertEqual(got.marginMark, got.label == .marginMark ? MarginMark(rawValue: number) : nil, what)
                XCTAssertEqual(got.side.name, w["side"] as? String, what)
                XCTAssertEqual(got.isDrawn, w["isDrawn"] as? Bool, what)
                for (k, v) in [got.x0, got.y0, got.x1, got.y1].enumerated() { near(CGFloat(v), (w["place"] as! [Any])[k], "\(what) place[\(k)]") }
                for (k, v) in [got.inkX0, got.inkY0, got.inkX1, got.inkY1].enumerated() { near(CGFloat(v), (w["ink"] as! [Any])[k], "\(what) ink[\(k)]") }
                near(CGFloat(got.baseline), w["baseline"], "\(what) baseline")
            }
            Self.same(page.dressDrawList(), c["draws"] as! [[NSNumber]], tag)
        }
        page.undress()
        XCTAssertNil(page.dressInfo()); XCTAssertTrue(page.dressDrawList().isEmpty); XCTAssertTrue(page.dressLabels().isEmpty)
    }

    /// Every wrapper replays the passages of conformance/scenarios/dress.json: ayahs of page 042
    /// in the synthetic medallion, on one row, on wrapped rows, cut with the medallion kept, with
    /// no medallions, and a medallion alone. The layout makes room for each design, each outline
    /// is listed under the placement of its word, and `draw` paints the designs behind the ink.
    func testDressedPassagesMatchTheEngine() throws {
        let set = try QvpOrnaments(bytes: Self.ornamentBytes); defer { set.close() }
        let page = try QvpKitTests.loadPage(); defer { page.close() }
        let near = Self.near
        let passages = Self.scenarios["passages"] as! [[String: Any]]
        XCTAssertEqual(passages.count, 5)
        for c in passages {
            let int: (String) -> Int = { (c[$0] as! NSNumber).intValue }
            let (surah, from, to) = (int("surah"), int("from"), int("to"))
            let alone = c["ayahMark"] as! Bool
            let tag = "dressed passage \(surah):\(from)-\(to)\(alone ? " medallion" : "")"
            let s = c["spec"] as! [String: Any]
            let f: (String) -> Float = { Float((s[$0] as! NSNumber).doubleValue) }
            let align: [String: QvpPassageAlign] = ["right": .right, "center": .center, "justified": .justified]
            let spec = QvpPassageSpec(width: f("width"), scale: f("scale"), align: align[s["align"] as! String]!,
                                      maxRows: (s["maxRows"] as! NSNumber).intValue, keepAyahMark: s["keepAyahMark"] as! Bool,
                                      ellipsisWidth: f("ellipsisWidth"), omitAyahMarks: s["omitAyahMarks"] as! Bool)
            let passage = alone ? try QvpPassage(ayahMarkOf: from, surah: surah, pages: [page])
                : try QvpPassage(pages: [page], surah: surah, from: from, to: to)
            defer { passage.close() }
            passage.layout(spec)
            XCTAssertTrue(passage.dress(set, Self.dress(c["dress"] as! [String: Any])), "\(tag): the engine refused the dress")
            XCTAssertNil(passage.currentLayout, "\(tag): the dress drops the layout")
            let l = try XCTUnwrap(passage.layout(spec), tag)
            let want = c["layout"] as! [String: Any]
            near(CGFloat(l.width), want["width"], "\(tag) width")
            near(CGFloat(l.height), want["height"], "\(tag) height")
            near(CGFloat(l.scale), want["scale"], "\(tag) scale")
            XCTAssertEqual([l.draws.count, l.words.count, l.placements.count], ["draws", "words", "placements"].map { (want[$0] as! NSNumber).intValue }, tag)
            Self.same(l.ornaments, c["ornaments"] as! [[NSNumber]], tag)
            XCTAssertTrue(l.ornaments.allSatisfy { $0.kind == .ayahMark && $0.placement! < l.placements.count }, "\(tag): medallions, each under a word")
            // draw paints the designs behind the ink, in their own colour: a pixel inside the
            // first filled design, where no ink is, shows it. Line art is only an outline
            if let first = l.ornaments.first(where: { !$0.stroke && $0.gradient == nil }), !alone {
                let bitmap = try Bitmap(width: Int(ceil(l.width)), height: Int(ceil(l.height)))
                try l.draw(in: bitmap.context, pages: [page.pageNo: page])
                let q = l.placements[first.placement!], k = CGFloat(l.scale), box = first.path.boundingBox
                // a point just inside the design's left edge
                let at = CGPoint(x: box.minX + box.width * 0.08, y: box.midY).applying(first.transform)
                let got = bitmap.pixel(k * (CGFloat(q.kx) * at.x + CGFloat(q.dx)), k * (CGFloat(q.ky) * at.y + CGFloat(q.dy)))
                XCTAssertLessThanOrEqual(got.distance(to: first.color), 2, "\(tag): the design is behind the ink, in its colour")
            }
            passage.undress()
            XCTAssertTrue(try XCTUnwrap(passage.layout(spec)).ornaments.isEmpty, "\(tag) undressed")
        }
    }

    // ── the page ──

    /// A bitmap with its rows from the top, as the views have theirs.
    struct Bitmap {
        let context: CGContext
        init(width: Int, height: Int) throws {
            context = try XCTUnwrap(CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
                                              space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
            context.translateBy(x: 0, y: CGFloat(height)); context.scaleBy(x: 1, y: -1)
        }
        /// The colour of a point, 0xRRGGBBAA.
        func pixel(_ x: CGFloat, _ y: CGFloat) -> UInt32 {
            let p = context.data!.assumingMemoryBound(to: UInt8.self) + (Int(y) * context.width + Int(x)) * 4
            return (UInt32(p[0]) << 24) | (UInt32(p[1]) << 16) | (UInt32(p[2]) << 8) | UInt32(p[3])
        }
    }

    /// A draw's gradient runs from (0, 0) to (1, 0), or out to the unit circle, in the units of
    /// its path, and goes on past both ends. A pen line has mitred joins only when it says so.
    func testADrawPaintsItsGradientAndItsPen() throws {
        func draw(_ path: CGPath, _ t: CGAffineTransform, radial: Bool? = nil, stroke: Float = 0, mitre: Bool = false) -> OrnamentDraw {
            OrnamentDraw(path: path, transform: t, color: 0x112233ff,
                         gradient: radial.map { OrnamentGradient(radial: $0, stops: [OrnamentStop(offset: 0, color: 0xff0000ff), OrnamentStop(offset: 1, color: 0x0000ffff)]) },
                         kind: .pageFrame, evenOdd: false, stroke: stroke > 0, strokeWidth: stroke, mitre: mitre, part: 0, placement: nil)
        }
        func painted(_ d: OrnamentDraw) throws -> Bitmap {
            let b = try Bitmap(width: 120, height: 120)
            d.paint(in: b.context)
            return b
        }
        // across the page: the path is 3 units wide and the gradient takes the middle one
        let bar = CGPath(rect: CGRect(x: -1, y: 0, width: 3, height: 1), transform: nil)
        let linear = try painted(draw(bar, CGAffineTransform(a: 40, b: 0, c: 0, d: 40, tx: 40, ty: 40), radial: false))
        XCTAssertLessThanOrEqual(linear.pixel(5, 60).distance(to: 0xff0000ff), 1, "before the start")
        XCTAssertLessThanOrEqual(linear.pixel(60, 60).distance(to: 0x800080ff), 6, "half way")
        XCTAssertLessThanOrEqual(linear.pixel(115, 60).distance(to: 0x0000ffff), 1, "past the end")
        XCTAssertEqual(linear.pixel(60, 20), 0, "nothing outside the path")
        // turned a quarter, it runs down the page
        let down = try painted(draw(bar, CGAffineTransform(a: 0, b: 40, c: -40, d: 0, tx: 80, ty: 40), radial: false))
        XCTAssertLessThanOrEqual(down.pixel(60, 5).distance(to: 0xff0000ff), 1)
        XCTAssertLessThanOrEqual(down.pixel(60, 115).distance(to: 0x0000ffff), 1)
        let disc = try painted(draw(CGPath(rect: CGRect(x: -2, y: -2, width: 4, height: 4), transform: nil), CGAffineTransform(a: 30, b: 0, c: 0, d: 30, tx: 60, ty: 60), radial: true))
        XCTAssertLessThanOrEqual(disc.pixel(60, 60).distance(to: 0xff0000ff), 10, "the centre")
        XCTAssertLessThanOrEqual(disc.pixel(75, 60).distance(to: 0x800080ff), 10, "half way out")
        XCTAssertLessThanOrEqual(disc.pixel(5, 5).distance(to: 0x0000ffff), 1, "past the circle")
        // a corner: the mitre fills its tip, a round join does not
        let corner = CGMutablePath()
        corner.addLines(between: [CGPoint(x: 2, y: 10), CGPoint(x: 2, y: 2), CGPoint(x: 10, y: 2)])
        let t = CGAffineTransform(scaleX: 10, y: 10)
        XCTAssertEqual(try painted(draw(corner, t, stroke: 2, mitre: true)).pixel(11, 11), 0x112233ff)
        XCTAssertEqual(try painted(draw(corner, t, stroke: 2)).pixel(11, 11), 0)
        // a pen line can carry a gradient too
        let line = CGMutablePath()
        line.move(to: CGPoint(x: -1, y: 0)); line.addLine(to: CGPoint(x: 2, y: 0))
        let shaded = try painted(draw(line, CGAffineTransform(a: 40, b: 0, c: 0, d: 40, tx: 40, ty: 60), radial: false, stroke: 0.5))
        XCTAssertLessThanOrEqual(shaded.pixel(5, 60).distance(to: 0xff0000ff), 1)
        XCTAssertLessThanOrEqual(shaded.pixel(115, 60).distance(to: 0x0000ffff), 1)
        XCTAssertEqual(shaded.pixel(60, 90), 0)
    }

    func testDressPage604() throws {
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        XCTAssertNil(page.dressInfo(), "undressed")
        XCTAssertEqual(page.dressRevision(), 0)
        XCTAssertTrue(page.dressDrawList().isEmpty)
        let ring = try XCTUnwrap((0..<page.nPaths).first { page.pathKind($0) == QvpKind.AYAH_MARK_ORNAMENT && page.colorOf($0) & 0xff != 0 })
        let spec = QvpLayoutSpec(viewportW: 690, viewportH: 1100, padTop: 20, padBottom: 20)
        let bare = page.layout(spec)

        // a refused spec: nothing to dress, or an ornament of another kind
        XCTAssertNil(page.dress(set, DressSpec()))
        XCTAssertNil(page.dress(set, DressSpec(ayahMark: 2)))
        XCTAssertNil(page.dress(set, DressSpec(style: "nope")))
        // a name the set lacks refuses the whole dress, the labels with it
        XCTAssertNil(page.dress(set, DressSpec(style: "nope", labels: [.pageNumber])))
        XCTAssertNil(page.dress(set, DressSpec(ayahMark: .style("nope"), labels: [.pageNumber])))
        XCTAssertNil(page.dress(set, DressSpec(ayahMark: .index(-1), labels: [.pageNumber])))
        XCTAssertNil(page.dressInfo())

        // a style fills four kinds, a label is an option of its own, and the page makes room
        let info = try XCTUnwrap(page.dress(set, DressSpec(style: "test", labels: [.pageNumber])))
        XCTAssertEqual([info.ayahMark, info.surahHeader, info.pageFrame, info.marginFrame, info.lettering], [0, 1, 2, 5, 4])
        XCTAssertGreaterThan(info.ayahMarks, 0)
        XCTAssertEqual(info.surahHeaders, 3)
        XCTAssertGreaterThan(info.frameRepeats, 8)
        XCTAssertEqual(info.labels, 1)
        XCTAssertEqual(page.colorOf(ring) & 0xff, 0, "the print's own ring is hidden")
        XCTAssertEqual(page.dressInfo(), info)
        let laid = try XCTUnwrap(page.currentLayout)
        XCTAssertLessThan(laid.scale, bare.scale, "the text gives way to the border")
        XCTAssertEqual(laid.contentW, bare.contentW, accuracy: 0.01)
        // everything the page shows is inside its content
        let box = info.viewBox, top = laid.offsetY + box[1] * laid.scale, left = laid.offsetX + box[0] * laid.scale
        XCTAssertEqual(top, 20, accuracy: 0.01)
        XCTAssertGreaterThanOrEqual(left, -0.01)
        XCTAssertLessThanOrEqual(left + box[2] * laid.scale, laid.contentW + 0.01)
        XCTAssertEqual(top + box[3] * laid.scale, laid.contentH - 20, accuracy: 0.05)
        let label = try XCTUnwrap(page.dressLabels().first)
        XCTAssertEqual(label.label, .pageNumber); XCTAssertEqual(label.number, 604); XCTAssertTrue(label.isDrawn)

        // the same layout keeps the list, and another one builds it again
        let draws = page.dressDrawList()
        XCTAssertEqual(draws.count, info.draws)
        page.layout(spec)
        XCTAssertEqual(page.dressRevision(), info.revision, "nothing moved")
        page.layout(QvpLayoutSpec(viewportW: 500, viewportH: 1100))
        XCTAssertNotEqual(page.dressRevision(), info.revision)

        // a kind set on its own overrides the style; line art keeps the pen lines and the solid
        // shapes, in the ink of the page
        let mixed = try XCTUnwrap(page.dress(set, DressSpec(style: "test", pageFrame: .absent, lineArt: Set(OrnamentKind.allCases))))
        XCTAssertNil(mixed.pageFrame); XCTAssertEqual(mixed.marginFrame, 5); XCTAssertNil(mixed.lettering)
        XCTAssertFalse(page.dressDrawList().isEmpty)
        XCTAssertTrue(page.dressDrawList().allSatisfy { $0.color == page.defaultInk && $0.placement != nil && $0.gradient == nil })

        // the set can go: the page keeps its dress, and draws it at a size it never had
        XCTAssertNotNil(page.dress(set, DressSpec(style: "test")))
        set.close()
        page.layout(QvpLayoutSpec(viewportW: 1200, viewportH: 1000))
        XCTAssertFalse(page.dressDrawList().isEmpty)
        XCTAssertTrue(page.dressDrawList().allSatisfy { !$0.path.isEmpty })
        page.undress()
        XCTAssertNil(page.dressInfo())
        XCTAssertEqual(page.dressRevision(), 0)
        XCTAssertNotEqual(page.colorOf(ring) & 0xff, 0, "undress brings the printed ring back")
        XCTAssertEqual(try XCTUnwrap(page.currentLayout).contentW, 1200, accuracy: 0.01)
    }

    /// The pages that wear a set share its paths, and a set keeps no more than its limit.
    func testPagesShareThePathsOfTheirSet() throws {
        let set = try QvpOrnaments(bytes: Self.ornamentBytes); defer { set.close() }
        let a = try QvpKitTests.loadPage(), b = try QvpKitTests.loadPage(); defer { a.close(); b.close() }
        let dress = DressSpec(style: "test", labels: Set(DressLabel.allCases))
        for p in [a, b] { p.layout(QvpLayoutSpec(viewportW: 390, viewportH: 844)); XCTAssertNotNil(p.dress(set, dress)) }
        XCTAssertFalse(a.dressDrawList().isEmpty)
        for (x, y) in zip(a.dressDrawList(), b.dressDrawList()) { XCTAssertTrue(x.path === y.path) }

        // outlines of more than half the limit: the set keeps one of them at a time
        let paths = OrnamentPaths(), n = OrnamentPaths.limit / 2 + 1
        let ops = UnsafeMutablePointer<UInt8>.allocate(capacity: n), pts = UnsafeMutablePointer<Float>.allocate(capacity: 2 * n)
        defer { ops.deallocate(); pts.deallocate() }
        ops.initialize(repeating: 1, count: n); ops[0] = 0
        pts.initialize(repeating: 1, count: 2 * n)
        var asked = 0
        func path(_ number: UInt32) -> CGPath? {
            paths.path(number) { _, out in
                asked += 1
                out.pointee.ops = UnsafePointer(ops); out.pointee.ops_len = UInt32(n)
                out.pointee.pts = UnsafePointer(pts); out.pointee.pts_len = UInt32(2 * n)
                return 1
            }
        }
        XCTAssertNil(paths.path(9) { _, _ in 0 }, "the engine has no such outline")
        let first = path(1)
        XCTAssertTrue(path(1) === first); XCTAssertEqual(asked, 1)
        _ = path(2)
        XCTAssertFalse(path(1) === first, "over the limit every path is dropped and built again")
        XCTAssertEqual(asked, 3)
    }

    /// The release's own set, when the data folder has one.
    func testReleaseOrnamentSet() throws {
        let url = QvpKitTests.pages.appendingPathComponent("ornaments.qvo")
        guard FileManager.default.fileExists(atPath: url.path) else { throw XCTSkip("no ornaments.qvo beside the pages") }
        let set = try QvpOrnaments(path: url.path)
        XCTAssertGreaterThan(set.count, 0)
        XCTAssertEqual(set.list.count, set.count)
        for o in set.list { XCTAssertEqual(set.find(o.kind, o.style)?.kind, o.kind) }
    }

    // ── the renderers ──

    static func page604() throws -> QvpPage {
        let url = QvpKitTests.pages.appendingPathComponent("604.qvp")
        guard let bytes = try? Data(contentsOf: url) else { throw XCTSkip("no page data at \(url.path); run scripts/sync-test-data.sh") }
        return try QvpPage(bytes: bytes)
    }
    static let box = CGSize(width: 390, height: 700)
    /// The border's ground filled red, so a probe can tell it from the ink.
    static func redBorder(_ set: QvpOrnaments, labels: Set<DressLabel> = []) -> DressSpec {
        DressSpec(style: "test", labels: labels, colors: [OrnamentColor(set.list[2], part: 1, color: 0xff0000ff)])
    }
    /// Where the page's box is on the screen: what the border and the labels take is inside it.
    static func shown(_ page: QvpPage, _ v: QvpView) throws -> CGRect {
        let l = try XCTUnwrap(page.currentLayout), b = try XCTUnwrap(page.dressInfo()).viewBox
        return CGRect(x: CGFloat(v.offsetX + v.scale * (l.offsetX + b[0] * l.scale)), y: CGFloat(v.offsetY + v.scale * (l.offsetY + b[1] * l.scale)),
                      width: CGFloat(v.scale * b[2] * l.scale), height: CGFloat(v.scale * b[3] * l.scale))
    }

    /// A frame of `c` drawn through the canvas's own drawing path, as RGBA bytes.
    @available(macOS 14.0, iOS 17.0, *)
    @MainActor static func render(_ c: QvpCanvasController, _ size: CGSize = box) throws -> (pixels: [UInt8], width: Int, height: Int) {
        let view = Canvas { ctx, size in c.draw(in: ctx, size: size, displayScale: 1) }
            .frame(width: size.width, height: size.height)
        let r = ImageRenderer(content: view)
        r.scale = 1
        let img = try XCTUnwrap(r.cgImage)
        let w = img.width, h = img.height
        var px = [UInt8](repeating: 0, count: w * h * 4)
        let ctx = try XCTUnwrap(CGContext(data: &px, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                                          space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
        ctx.draw(img, in: CGRect(x: 0, y: 0, width: w, height: h))
        return (px, w, h)
    }
    static func redPixels(_ f: (pixels: [UInt8], width: Int, height: Int)) -> Int {
        stride(from: 0, to: f.pixels.count, by: 4).filter { f.pixels[$0] > 200 && f.pixels[$0 + 1] < 60 && f.pixels[$0 + 2] < 60 && f.pixels[$0 + 3] > 200 }.count
    }
    static func worst(_ a: (pixels: [UInt8], width: Int, height: Int), _ b: (pixels: [UInt8], width: Int, height: Int)) -> Int {
        zip(a.pixels, b.pixels).map { abs(Int($0) - Int($1)) }.max() ?? 0
    }

    /// QvpPageCanvas paints the ornament layer behind the ink, once per dress revision and view.
    @MainActor func testCanvasDrawsTheDress() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { throw XCTSkip("QvpPageCanvas needs macOS 14 / iOS 17") }
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        let c = QvpCanvasController()
        c.page = page
        c.setBounds(Self.box, fromCanvas: 1)
        let bare = try Self.render(c)
        XCTAssertNil(c.ornaments.last, "an undressed page has no ornament layer")
        XCTAssertEqual(Self.redPixels(bare), 0)

        XCTAssertNotNil(page.dress(set, Self.redBorder(set, labels: [.pageNumber])))
        c.resetView()
        let l = try XCTUnwrap(page.currentLayout)
        // the fit is the engine's: the layout's own, read again after the dress
        XCTAssertEqual(c.viewScale, CGFloat(l.fitScale), accuracy: 0.0001)
        XCTAssertEqual(c.viewOx, CGFloat(l.fitX), accuracy: 0.5)
        XCTAssertEqual(c.viewOy, CGFloat(l.fitY), accuracy: 0.5)
        // and it holds the border and the label
        XCTAssertTrue(CGRect(origin: .zero, size: Self.box).insetBy(dx: -0.5, dy: -0.5).contains(try Self.shown(page, c.currentView)))

        let dressed = try Self.render(c)
        let layer = try XCTUnwrap(c.ornaments.last, "the canvas rasterised the ornament layer")
        XCTAssertEqual(layer.width, Int(Self.box.width))
        XCTAssertGreaterThan(Self.redPixels(dressed), 0, "the red border is on the canvas")
        // a second frame takes the same raster, and so does one after a layout that moves nothing
        _ = try Self.render(c)
        c.relayout()
        _ = try Self.render(c)
        XCTAssertTrue(c.ornaments.last === layer, "one raster per dress revision and view")
        // the label is in the page's ink: a new ink draws the layer again
        page.setDefaultColor(0x3b2a14ff); c.invalidate()
        _ = try Self.render(c)
        XCTAssertFalse(c.ornaments.last === layer, "the page number took the new ink")

        page.undress(); c.resetView()
        XCTAssertEqual(Self.redPixels(try Self.render(c)), 0, "undress takes the layer off")
        XCTAssertNil(c.ornaments.last)
    }

    /// A reflowed page scrolls to the border's top and bottom, and never past them.
    @MainActor func testCanvasScrollKeepsTheBorder() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { throw XCTSkip("QvpPageCanvas needs macOS 14 / iOS 17") }
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        let c = QvpCanvasController()
        // by default an enlarged page has no border to scroll to
        c.keepSurround = true
        c.page = page
        c.setBounds(Self.box, fromCanvas: 1)
        c.zoomToStep(c.zoomSteps.count)
        XCTAssertNotNil(page.dress(set, Self.redBorder(set)))
        c.resetView()
        // the dress lays the reflowed page out again, with rows narrow enough for the border
        XCTAssertTrue(try XCTUnwrap(page.currentLayout).reflowed)
        var at = try Self.shown(page, c.currentView)
        XCTAssertGreaterThanOrEqual(at.minX, -0.5); XCTAssertLessThanOrEqual(at.maxX, Self.box.width + 0.5)
        XCTAssertGreaterThan(at.height, Self.box.height, "the page scrolls")
        XCTAssertEqual(at.minY, 0, accuracy: 0.5, "it opens at the border's top")
        // towards the top, past the end
        c.pan(CGSize(width: 0, height: 5000)); c.panEnded(.zero, velocity: .zero)
        at = try Self.shown(page, c.currentView)
        XCTAssertEqual(at.minY, 0, accuracy: 0.5, "the border's top stays on the screen")
        // towards the bottom, past the end
        c.pan(CGSize(width: 0, height: -100_000)); c.panEnded(.zero, velocity: .zero)
        at = try Self.shown(page, c.currentView)
        XCTAssertEqual(at.maxY, Self.box.height, accuracy: 0.5, "and so does its bottom")
    }

    /// A host that scrolls the page itself: the canvas draws it at its own size, and a canvas
    /// with the size of `hostPageSize` holds the whole border, on a printed page in a box it does
    /// not fit and on one that fills its box.
    @MainActor func testCanvasHostScrollsKeepsTheBorderOnTheCanvas() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { throw XCTSkip("QvpPageCanvas needs macOS 14 / iOS 17") }
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        for (box, fits) in [(Self.box, true), (CGSize(width: 844, height: 390), false)] {
            let c = QvpCanvasController()
            c.hostScrolls = true
            c.fillHeight = true
            c.hostViewportHeight = box.height
            c.page = page
            c.setBounds(box, fromCanvas: 1)
            XCTAssertNotNil(page.dress(set, Self.redBorder(set, labels: [.pageNumber])))
            c.resetView()
            // the plan, before the canvas has the page's size, and then the size
            let planned = try XCTUnwrap(c.printedHeight(forWidth: box.width)), size = try XCTUnwrap(c.hostPageSize)
            XCTAssertEqual(size.width, box.width, accuracy: 0.01)
            if fits {
                XCTAssertLessThanOrEqual(planned, box.height)
                XCTAssertEqual(size.height, box.height, accuracy: 0.01, "the page fills its box, border included")
            } else {
                XCTAssertGreaterThan(planned, box.height)
                XCTAssertEqual(size.height, planned, accuracy: 0.5, "the page scrolls")
            }
            c.setBounds(size, fromCanvas: 1)
            XCTAssertEqual(c.viewScale, 1); XCTAssertEqual(c.viewOx, 0, accuracy: 0.01); XCTAssertEqual(c.viewOy, 0, accuracy: 0.01)
            XCTAssertEqual(try XCTUnwrap(c.hostPageSize).height, size.height, accuracy: 0.01, "the box, not the canvas, sizes the page")
            let at = try Self.shown(page, c.currentView)
            XCTAssertTrue(CGRect(origin: .zero, size: size).insetBy(dx: -0.5, dy: -0.5).contains(at), "\(at) on \(size)")
            page.undress()
        }
    }

    /// A pinch on a bordered page in a canvas the host scrolls lands where a step button does:
    /// the new layout's rest view, with the border's top at the canvas's top. The host gives the
    /// canvas the new page's size between two frames of the gesture, as a SwiftUI host does.
    @MainActor func testHostScrolledPinchOnABorderedPageLandsAtRest() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { throw XCTSkip("QvpPageCanvas needs macOS 14 / iOS 17") }
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        let c = QvpCanvasController()
        c.hostScrolls = true
        c.keepSurround = true
        c.fillHeight = true
        c.hostViewportHeight = Self.box.height
        c.page = page
        c.setBounds(Self.box, fromCanvas: 1)
        XCTAssertNotNil(page.dress(set, Self.redBorder(set)))
        c.resetView()
        let focus = CGPoint(x: Self.box.width / 2, y: Self.box.height / 2)
        func pinch(_ factor: CGFloat) throws {
            c.pinch(factor, at: focus)
            c.setBounds(try XCTUnwrap(c.hostPageSize), fromCanvas: 1)
            c.pinch(factor, at: focus)
            c.pinchEnded()
            XCTAssertEqual(c.viewScale, 1, accuracy: 0.0001, "pinch \(factor): scale")
            let at = try Self.shown(page, c.currentView)
            XCTAssertEqual(at.minY, 0, accuracy: 0.05, "pinch \(factor): the border's top is the canvas's top")
            XCTAssertGreaterThanOrEqual(at.minX, -0.05, "pinch \(factor)")
        }
        try pinch(1.6)
        XCTAssertEqual(page.currentLayout?.reflowed, true)
        try pinch(0.4)
        XCTAssertEqual(page.currentLayout?.reflowed, false)
        XCTAssertEqual(try XCTUnwrap(c.hostPageSize).height, Self.box.height, accuracy: 0.01, "the printed page fills its box again")
    }

    /// While a pinch runs on a bordered page in a canvas the host scrolls, everything the canvas
    /// shows stays painted, from the border's top to its bottom. Pinching smaller on the printed
    /// page leaves the view at its rest, so the frame is the one at rest.
    @MainActor func testHostScrolledPinchPaintsTheWholeBorderedPage() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { throw XCTSkip("QvpPageCanvas needs macOS 14 / iOS 17") }
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        let c = QvpCanvasController()
        c.hostScrolls = true
        c.fillHeight = true
        c.hostViewportHeight = Self.box.height
        c.paperColor = 0xffffffff
        c.page = page
        c.setBounds(Self.box, fromCanvas: 1)
        XCTAssertNotNil(page.dress(set, Self.redBorder(set)))
        c.resetView()
        let atRest = try Self.render(c)
        c.pinch(0.8, at: CGPoint(x: Self.box.width / 2, y: Self.box.height / 2))
        XCTAssertTrue(c.isPinching)
        // the band reaches the canvas's top and bottom, in the band's own space (canvas y less the pan)
        let b = c.band(displayScale: 1)
        XCTAssertLessThanOrEqual(b.top, -c.viewOy + 0.5, "the border's top is in the band")
        XCTAssertGreaterThanOrEqual(b.top + b.height, Self.box.height - c.viewOy - 0.5, "so is the border's bottom")
        let pinching = try Self.render(c)
        XCTAssertEqual(Self.redPixels(pinching), Self.redPixels(atRest), "every part of the border is painted")
        XCTAssertLessThanOrEqual(Self.worst(pinching, atRest), 2, "the frame under the fingers is the frame at rest")
        c.pinchEnded()
    }

    /// A dress lays a printed page out again inside the engine. `resetView()` alone, as the
    /// header asks, draws what a `relayout()` draws: the controller takes up the engine's layout.
    @MainActor func testResetViewAfterADressTakesUpTheNewLayout() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { throw XCTSkip("QvpPageCanvas needs macOS 14 / iOS 17") }
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        let c = QvpCanvasController()
        c.fillHeight = true
        c.paperColor = 0xffffffff
        c.page = page
        c.setBounds(Self.box, fromCanvas: 1)
        _ = try Self.render(c)
        let before = c.layoutRevision
        XCTAssertNotNil(page.dress(set, Self.redBorder(set)))
        c.resetView()
        XCTAssertGreaterThan(c.layoutRevision, before, "a host overlay hears of the new rows")
        let shown = try Self.render(c)
        c.relayout(); c.resetView()
        let relaid = try Self.render(c)
        // Ink drawn under the old placements is a line or more away, a difference of up to 255
        // in many pixels. Two rasterizations of the same frame may round an antialiased edge one
        // level apart, as macOS 27 does, so that much is let through.
        XCTAssertEqual(shown.pixels.count, relaid.pixels.count)
        XCTAssertLessThanOrEqual(Self.worst(shown, relaid), 2, "the ink sits where a relayout puts it")
    }

    /// A host states its style again on every theme change. A value the controller already holds
    /// lays nothing out, and the page still takes the new ink.
    @MainActor func testTheSameLayoutKnobsLayNothingOut() throws {
        guard #available(macOS 14.0, iOS 17.0, *) else { throw XCTSkip("QvpPageCanvas needs macOS 14 / iOS 17") }
        let page = try Self.page604(); defer { page.close() }
        let c = QvpCanvasController()
        c.fillHeight = true; c.cropLeft = 12; c.cropRight = 9
        c.page = page
        c.setBounds(Self.box, fromCanvas: 1)
        let bare = try Self.render(c), before = c.layoutRevision
        page.setDefaultColor(0xff0000ff)
        c.fillHeight = true; c.cropLeft = 12; c.cropRight = 9
        c.invalidate()
        XCTAssertEqual(c.layoutRevision, before)
        XCTAssertEqual(Self.redPixels(bare), 0)
        XCTAssertGreaterThan(Self.redPixels(try Self.render(c)), 0, "the new ink is on the canvas")
        // a new value of each one does lay the page out
        c.cropLeft = 0; XCTAssertEqual(c.layoutRevision, before + 1)
        c.cropRight = 0; XCTAssertEqual(c.layoutRevision, before + 2)
        c.fillHeight = false; XCTAssertEqual(c.layoutRevision, before + 3)
    }

    /// `paint(in:)` on each draw of the list gives the pixels of the page views' own layer, and
    /// leaves the context as it was.
    func testAHostPaintsTheDrawsAsThePageViewsDo() throws {
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        XCTAssertNotNil(page.dress(set, Self.redBorder(set)))
        // the border stands around the page, so the picture is of the dressed page's own box
        let box = try XCTUnwrap(page.dressInfo()).viewBox.map { CGFloat($0) }
        let W = Int(box[2].rounded(.up)), H = Int(box[3].rounded(.up))
        func pixels(_ body: (CGContext) -> Void) throws -> (pixels: [UInt8], width: Int, height: Int) {
            let c = try XCTUnwrap(CGContext(data: nil, width: W, height: H, bitsPerComponent: 8, bytesPerRow: W * 4,
                                            space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
            c.translateBy(x: 0, y: CGFloat(H)); c.scaleBy(x: 1, y: -1); c.translateBy(x: -box[0], y: -box[1])
            let ctm = c.ctm
            body(c)
            XCTAssertEqual(c.ctm, ctm, "the context stays as it was")
            let bytes = try XCTUnwrap(c.data).assumingMemoryBound(to: UInt8.self)
            return (Array(UnsafeBufferPointer(start: bytes, count: W * H * 4)), W, H)
        }
        let host = try pixels { c in for d in page.dressDrawList() { d.paint(in: c) } }
        let own = try pixels { c in page.paintOrnaments(in: c) { _ in .identity } }
        XCTAssertGreaterThan(Self.redPixels(host), 0)
        XCTAssertEqual(host.pixels, own.pixels)
    }

    #if canImport(UIKit)
    /// The same scroll through QvpPageView's `scroll(by:)`.
    @MainActor func testPageViewScrollKeepsTheBorder() throws {
        let page = try Self.page604(); defer { page.close() }
        let set = try QvpOrnaments(bytes: Self.ornamentBytes)
        let v = QvpPageView(frame: CGRect(origin: .zero, size: Self.box))
        v.page = page
        // an enlarged page leaves its border out unless the reader keeps it
        v.keepSurround = true
        v.zoomToStep(v.zoomSteps.count)
        XCTAssertNotNil(page.dress(set, Self.redBorder(set)))
        v.resetView()
        // the dress lays the reflowed page out again, with rows narrow enough for the border
        XCTAssertTrue(try XCTUnwrap(page.currentLayout).reflowed)
        var at = try Self.shown(page, v.currentView)
        XCTAssertGreaterThan(at.height, Self.box.height, "the page scrolls")
        XCTAssertEqual(at.minY, 0, accuracy: 0.5, "it opens at the border's top")
        v.scroll(by: 5000)
        at = try Self.shown(page, v.currentView)
        XCTAssertEqual(at.minY, 0, accuracy: 0.5, "the border's top stays on the screen")
        v.scroll(by: -100_000)
        at = try Self.shown(page, v.currentView)
        XCTAssertEqual(at.maxY, Self.box.height, accuracy: 0.5, "and so does its bottom")
    }

    /// A dressed page drawn ahead is drawn with its border, under its own layout: the turn shows
    /// the image drawn ahead, and it is the one the view draws for the page in hand.
    @MainActor func testPageViewPreparesADressedPage() throws {
        let set = try QvpOrnaments(bytes: Self.ornamentBytes); defer { set.close() }
        // an odd page and an even one: their text columns are not in the same place
        let page = try QvpKitTests.loadPage(), next = try QvpPage(bytes: Data(contentsOf: QvpKitTests.pages.appendingPathComponent("043.qvp")))
        defer { page.close(); next.close() }
        func view() -> QvpPageView {
            let v = QvpPageView(frame: CGRect(origin: .zero, size: Self.box))
            v.fillHeight = true; v.paperColor = .white
            return v
        }
        let v = view()
        v.page = page
        for p in [page, next] { p.layout(v.layoutSpec); XCTAssertNotNil(p.dress(set, Self.redBorder(set, labels: Set(DressLabel.allCases)))) }
        v.resetView()
        XCTAssertNotEqual(try XCTUnwrap(page.currentLayout).offsetX, try XCTUnwrap(next.currentLayout).offsetX)
        v.prepare(next)
        let drawn = v.lastBaseMs
        v.page = next
        XCTAssertEqual(v.lastBaseMs, drawn, "the turn draws nothing")
        let ahead = try XCTUnwrap(v.base)
        let other = view()
        other.page = next
        let whole = try XCTUnwrap(other.base)
        XCTAssertFalse(ahead === whole)
        let a = try Self.pixels(ahead), b = try Self.pixels(whole)
        XCTAssertGreaterThan(Self.redPixels(a), 0, "the border was drawn ahead")
        XCTAssertLessThanOrEqual(Self.worst(a, b), 2)
    }
    static func pixels(_ img: CGImage) throws -> (pixels: [UInt8], width: Int, height: Int) {
        let w = img.width, h = img.height
        var px = [UInt8](repeating: 0, count: w * h * 4)
        let ctx = try XCTUnwrap(CGContext(data: &px, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                                          space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
        ctx.draw(img, in: CGRect(x: 0, y: 0, width: w, height: h))
        return (px, w, h)
    }
    #endif
}

extension UInt32 {
    /// How far two 0xRRGGBBAA colours are apart: the largest difference of a channel.
    func distance(to other: UInt32) -> Int {
        [24, 16, 8, 0].map { abs(Int((self >> $0) & 255) - Int((other >> $0) & 255)) }.max()!
    }
}
