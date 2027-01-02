# iOS and macOS

A Swift package over the engine's C ABI (`crates/qvp-ffi/include/qvp.h`), plus a SwiftUI demo.
The engine computes everything (layout, hit-testing, style resolution, highlights, masks,
search, text); the package only marshals the C structs and draws with CoreGraphics. Class and
method names mirror the Kotlin wrapper (`packages/android/qvp`) and `web/qvp.js`, so
[API reference](../reference/README.md) applies one to one. The package ships **no page data**.

```
packages/ios/
├── QvpKit/                         Swift package
│   ├── Package.swift               binaryTarget QvpEngine.xcframework + target QvpKit + tests
│   ├── QvpEngine.xcframework/      built by scripts/build-engine-ios.sh (gitignored)
│   ├── Sources/QvpKit/
│   │   ├── Types.swift             constants, Selector, Target, QvpColor, records, QvpHighlightStyle, QvpTheme, QvpLayoutSpec
│   │   ├── QvpEngine.swift         names, Arabic tools
│   │   ├── QvpPage.swift           QvpPage (geometry copied at load and again after a letter-layer attach, CGPath per path built once) and QvpAtlas
│   │   ├── QvpDress.swift          QvpOrnaments (ornaments.qvo), and the page's dress, undress, draw list and labels
│   │   ├── QvpPageView.swift       UIView renderer: ornament layer → bands → cached base ink → styled ink → mask boxes; gestures; CADisplayLink
│   │   └── QvpPageCanvas.swift     the same frame as SwiftUI Canvas (iOS 17+): QvpCanvasController + QvpPageCanvas
│   └── Tests/QvpKitTests/          XCTest: the same assertions as the Flutter/Dart test (page 042, atlas), and the letter replay
└── example/                        SwiftUI app (`xcodegen generate` → Demo.xcodeproj, not committed)
    ├── Sources/                    DemoModel (engine state, a port of the Android MainActivity) + ContentView (the reader UI)
    ├── UITests/                    XCUITest: tap, swipe page flip, pinch, search sheet on the real view
    ├── sync-pages.sh               fills pages/ with all 604 pages + atlas.qva (+ ornaments.qvo when present), from the data release or dist/pages (pre-build step)
    └── pages/                      the demo's assets (gitignored)
```

## Show a page

Add the product `QvpKit` to the app target.

<!-- snippet: ios/PageViewController.swift#page -->
```swift
import QvpKit
import UIKit

final class PageViewController: UIViewController {
    // where one mushaf's files are
    private let base = URL(string: "https://cdn.quran.ws/qvp/v1.2.0/hafs-kfgqpc-1441")!
    private let pageView = QvpPageView()

    override func loadView() { view = pageView }

    override func viewDidLoad() {
        super.viewDidLoad()
        Task {
            do {
                let (data, _) = try await URLSession.shared.data(from: base.appendingPathComponent("042.qvp"))
                pageView.page = try QvpPage(bytes: data)
            } catch {
                // show the reason: an empty screen tells the reader nothing
                let label = UILabel()
                label.numberOfLines = 0
                label.text = "\(error) \(QvpError.lastReason)"
                view = label
            }
        }
    }
}
```
<!-- /snippet -->

## Draw one line, word or letter alone

<!-- snippet: ios/PageViewController.swift#alone -->
```swift
/// Draws the given paths of a page with nothing else, `box` filling the view's width.
final class AloneView: UIView {
    private let page: QvpPage, paths: [Int], box: CGRect

    init(page: QvpPage, paths: [Int], box: CGRect) {
        (self.page, self.paths, self.box) = (page, paths, box)
        super.init(frame: .zero)
        isOpaque = false
    }
    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override func draw(_ rect: CGRect) {
        guard let ctx = UIGraphicsGetCurrentContext(), box.width > 0 else { return }
        let scale = bounds.width / box.width
        ctx.scaleBy(x: scale, y: scale)
        ctx.translateBy(x: -box.minX, y: -box.minY)
        ctx.setFillColor(UIColor.label.cgColor)
        let all = page.buildPaths()
        for i in paths {
            ctx.addPath(all[i])
            ctx.fillPath(using: page.pathEvenOdd(i) ? .evenOdd : .winding)
        }
    }
}

private extension QvpPage {
    func pathsOfWord(_ w: Int) -> [Int] { Array(words[w].firstPath ..< words[w].firstPath + words[w].nPaths) }
    func boxOfWord(_ w: Int) -> CGRect {
        let b = words[w]
        return CGRect(x: CGFloat(b.x0), y: CGFloat(b.y0), width: CGFloat(b.x1 - b.x0), height: CGFloat(b.y1 - b.y0))
    }
}

func lineAlone(_ page: QvpPage, line: Int) -> UIView {
    let words = page.targetWords(Target.line(line))
    let box = words.reduce(CGRect.null) { $0.union(page.boxOfWord($1)) }
    return AloneView(page: page, paths: words.flatMap { page.pathsOfWord($0) }, box: box)
}

func wordAlone(_ page: QvpPage, word: Int) -> UIView {
    AloneView(page: page, paths: page.pathsOfWord(word), box: page.boxOfWord(word))
}

/// Needs the letter layer: `page.attachLetters(bytes)`.
func letterAlone(_ page: QvpPage, word: Int, letter: Int) -> UIView? {
    guard let l = page.letter(word, letter) else { return nil }
    let box = CGRect(x: CGFloat(l.x0), y: CGFloat(l.y0), width: CGFloat(l.x1 - l.x0), height: CGFloat(l.y1 - l.y0))
    return AloneView(page: page, paths: page.letterMembers(word, letter).map { $0.path }, box: box)
}
```
<!-- /snippet -->

## Build the engine once

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios aarch64-apple-darwin x86_64-apple-darwin  # added on demand by the script
scripts/build-engine-ios.sh
```

`cargo build -p qvp-ffi --profile dist --target …` for device (arm64), simulator (arm64 + x86_64,
lipo'd into one slice) and macOS (arm64 + x86_64, one slice, so `swift test` runs on the Mac and a universal app links), then
`xcodebuild -create-xcframework` with `qvp.h` and a `module.modulemap` (clang module `QvpFFI`)
→ `packages/ios/QvpKit/QvpEngine.xcframework`. Rerun after any engine change.

Page data is a separate download — the whole mushaf, not built here:
`example/sync-pages.sh` fetches the pages of a data release, checks their sha256 and unpacks
them into `dist/pages` (`NNN.qvp`, `atlas.qva`). The
script names the default release. Set `QVP_DATA_TAG` to pin another one, or `QVP_PAGES=<dir>`
to use converter output (`cargo run -p qvp-convert --release -- batch pages dist/pages`) instead.

## Depend on it

In Xcode, choose File → Add Package Dependencies and enter:

```
https://github.com/quran-ws/quran-engine.git
```

Or add the package in `Package.swift`:

```swift
.package(url: "https://github.com/quran-ws/quran-engine.git", from: "1.1.0")
```

Then add the `QvpKit` product to the app target. SwiftPM downloads the published release's
XCFramework and verifies its checksum. The package still ships no page data.

Contributors can use the local package at `packages/ios/QvpKit`; build its local binary first
with `scripts/build-engine-ios.sh`.

## API (mirrors the Kotlin wrapper — see docs/API.md)

```swift
import QvpKit

QvpEngine.version(); QvpEngine.markName(7); QvpEngine.kindName(QvpKind.MARK); QvpEngine.markFromName("shaddah")
QvpEngine.strip(s); QvpEngine.fold(s); QvpEngine.normalize(s); QvpEngine.looseKey(s)          // Arabic text tools
page.layoutLineSpacingToFill(spec); page.layoutWastedFraction(spec); page.grid; page.lineSpacing

let page = try QvpPage(bytes: data)                     // geometry copied once: page.ops / page.pts / page.table (stride 8)
page.words / ayahs / lines / decorations;  page.wordTextStandard(i);  page.wordSigns(i);  page.findWord(2, 255, 3);  page.buildPaths()  // [CGPath]
page.targetWords("2:255")                                   // "page" | "2:255" | "2:255:3" | "2:255-257" | "line:7" | "surah:2" | Target.word(i) | [w0, w1]
page.surahs(); page.divisions(); page.ayahMarks(); page.rosettes(); page.sajdahs(); page.ayahKeys()
page.ayahWordCount(2, 255); page.reciteMap(2, 255, nSegments: 4); page.wordLabel(i); page.ayahLabel(ayahIndex)
page.text("2:255"); page.search("الله", mode: .includes); page.citation(words)
page.hitTestExact(x, y); page.hitTest(x, y, QvpHitOptions(maxDistance: 6))                        // page units, exact / gap-aware
page.hitTestExactView(viewX, viewY); page.hitTestView(viewX, viewY)                                            // viewport px through the layout
page.lineBands(); page.hitAreas()
let l = page.layout(QvpLayoutSpec(viewportW: 690, viewportH: 1100, padTop: 50, padBottom: 50, fillHeight: true))  // l.scale, l.lineDy[line]
page.wordBoundsView(i)
let h = page.style(Selector.wordMark(w, 1), 0xef6c00ff, transitionMs: 200, layer: QvpLayer.TOP)   // Selector.path/word/ayah/line/mark/category/family/kind/decoration…
page.styleTarget("2:255", rgba); page.recolorStyle(h, rgba); page.removeStyle(h); page.hide(Selector.kind(QvpKind.MARK))
page.theme(QvpTheme(diacritics: 0x1a73e8ff, marks: ["shaddah": 0x0a7d32ff])); page.setDefaultColor(0x231f20ff); page.clearStyles(); page.clearLayer(QvpLayer.THEME)
page.tick(nowMs)                                        // true while animating — keep drawing frames
page.colors(); page.styledPaths(); page.colorOf(i)             // display list (per-path colours)
let hl = page.highlight("2:255", QvpHighlightStyle(mode: .both, transitionMs: 200)); page.moveHighlight(hl, Target.word(3)); page.removeHighlight(hl)
page.highlightBoxesView(); page.wordBands(words)             // viewport px; draw each id as one nonzero path behind the ink
page.select(anchor, focus); page.selection(); page.selectionText(citation: true); page.clearSelection()
page.mask("2:255", .hide); page.unmaskNext(); page.maskBack(); page.removeMask(); page.maskHidden(); page.maskBoxesView()
page.maskTransition(200)                  // hide / unmask fade on the engine clock (ms; removeMask() resets it)
page.revealStart(lit: 2); page.revealGoto(3); page.revealPosition(); page.revealStepCount(); page.revealStop()
page.cropBounds("2:255"); page.cropSvg("2:255:1", background: 0xfffdf7ff)
page.close()                                             // frees the native page (also on deinit)

let passage = try QvpPassage(pages: [page], surah: 2, from: 255)   // complete ayahs; the pages can close after this
let l = passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing, maxRows: 2, keepAyahMark: true, ellipsisWidth: 12))
passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing, align: .justified))  // rows reach both edges; maxStretch caps the gaps
let basmalah = try QvpPassage(basmalahOf: 2, pages: [page])   // a surah's basmalah, one row, no words; throws for surahs 1 and 9
l?.draws; l?.placements; l?.words; l?.ellipsis           // draw page `page`'s path `path` at scale·(kx·x+dx), scale·(ky·y+dy)
try l?.draw(in: ctx, pages: [page.pageNo: page])        // or let the layout fill itself into a CGContext, in its fill colour
// the letters the page colours (tajweed), in their colours: the last layout's draws as the page styles them
try l?.draw(in: ctx, pages: [page.pageNo: page], draws: passage.styledDrawList(pages: [page]), pageColors: true)
let bare = passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing, omitAyahMarks: true))  // no medallions, no room for them
let mark = try QvpPassage(ayahMarkOf: 255, surah: 2, pages: [page])   // 2:255's medallion alone; lay it out at bare!.scale
passage.dress(set, spec)   // the page's DressSpec: its medallion on every ring; lay out again, and draw paints layout.ornaments behind the ink

let atlas = try QvpAtlas(bytes: atlasData)
atlas.pageOf(2, 255); atlas.pageRange(42); atlas.surah(36); atlas.surahs(); atlas.pageOfSurah(36)
atlas.juz(30); atlas.hizb(1); atlas.rubuAlHizb(1); atlas.juzOf(2, 255); atlas.pagesOfJuz(30); atlas.searchSurahs("cow")

QvpColor.parse("#d6a326", alpha: 0.3)  // 0xd6a3264d
QvpColor.withAlpha(rgba, 0.18); QvpColor.cgColor(rgba); QvpColor.rgba(cgColor)
```

Colours are `0xRRGGBBAA` everywhere (alpha 0 = hidden / leave alone). Page units are the
printed viewBox (345 × 550, y down); anything `…View` is viewport px through the current layout.

### Letters

A page can take an optional letter layer, `NNN.qvl` (["Letters"](../reference/letters.md)). The layer names
the letters of each word, the paths that draw each letter, and the pieces cut from an outline
that joins letters.

```swift
page.attachLetters(qvlData)                // true, or false for a bad file; nothing changes then
page.hasLetters; page.nPaths               // nPaths now counts the pieces after the page's own paths
page.letters(w)                            // [QvpLetter]: index, text, codePoint, at, moreAt, x0…y1, hasInk, members, marks
page.letter(w, 1)?.marks[0].markName       // the first mark of the second letter, in text order
page.style(.letter(w, 1), 0xd02020ff)      // also .letterMark(w, l, n), .letterMarkNamed(w, l, "shaddah"), .wordChars(w, 2, 4)
page.style(.letter(w, 1, QvpLetterPart.MARKS), rgba)
page.styleLetters(QvpLetterQuery("ن", mark: "shaddah", scope: page.target("2:255")), 0x0a7d32ff)
page.findLetters(QvpLetterQuery(text: "ن"))   // [(word, letter)]; QvpLetterQuery(codePoint:) takes the number
page.pathLetter(path); page.pathSign(path); page.letterAtOffset(w, at)
page.hitTestLetter(x, y); page.hitTestLetterView(viewX, viewY)   // QvpLetterHit: word, letter, path, at, mark, markName, isExact, isBody
view.letterAt(point); controller.letterAt(point)                  // the same from a point of the view, through pan and zoom
```

After an attach, the page reads its geometry again and builds its paths again on the next
`buildPaths()`. The arrays that you got from the page before a successful attach are stale:
`ops`, `pts`, `table`, `colors()`, the paths from `buildPaths()` and every array that you
sized from `nPaths`. Read them again.

A letter's `text` is its character and `codePoint` the same as a number. A query's `text` is
one character, or "" for any letter. A string of more than one character fails a
precondition. A letter's `marks` are its members that are not body, in the engine's order. A
member and a hit give the mark as its id (`mark`) and its name (`markName`). Call `setNeedsDisplay()` on a `QvpPageView`, or `invalidate()` on a
`QvpCanvasController`, as after a style. A joined outline draws as its pieces only while one
piece has another colour. Both views key their kept draw list and ink on
`layoutDrawRevision()`, which counts up when that changes. A host that draws the page itself
calls, per frame: `tick`, then `colors()` or `styledPaths()`, then `layoutDrawRevision()`, then
`layoutDrawList` when the revision, the layout or the band changed. With no layer the revision
stays 0, and a page draws as before.

### QvpPageView (UIKit)

```swift
let view = QvpPageView()
view.padTop = 12; view.padBottom = 12; view.padSide = 8; view.lineSpacing = 1; view.fillHeight = false
// lineSpacing < 1 is clamped by the engine: spacing only ever opens up
view.paperColor = UIColor(...); view.selectionBand = 0x2d6fd640; view.hitOptions = QvpHitOptions(maxDistance: 6)
view.onWordTap = { word, hit in }; view.onDecorationTap = { decoration, hit in }; view.onEmptyTap = { }; view.onSelectionChanged = { words in }
view.reflowBreaks = .fitted               // how a reflowed page breaks its rows; .printed keeps the print's lines
view.onZoomChanged = { zoom in }          // a pinch committed, or zoomToStep moved the control
view.onSwipe = { dir in }                 // horizontal swipe while not zoomed (+1 finger right, −1 left): flip pages; view.isZoomed
view.onDoubleTap = { hit in }              // nil (default) resets the view; a host that repurposes it calls resetView() itself
view.onLongPress = { hit in }              // only while selectionEnabled is false; longPressDuration (0.35)
view.onLongPressAt = { point, hit in view.letterAt(point) }   // the same press with its point: the letter under the finger
view.zoomSpringsBack = true               // zoom lasts only while pinching: on release the page eases back to its fitted size
view.page = page                          // lays out, fits and centres; setNeedsDisplay() after engine calls
view.relayout(); view.resetView(); view.clearSelection(); view.lineTransform(line)
view.lastBaseMs / lastOverlayMs / lastHitUs / lastBasePaths / lastOverlayPaths / lastBands / animating   // HUD stats
```

Draw order per frame: `highlightBoxesView()` (one nonzero path per highlight id, behind the ink) →
cached base ink (a bitmap of every non-styled path at the current per-line transform, rebuilt only
when the styled set, layout or pan/zoom changes) → `styledPaths()` paths → `maskBoxesView()`. Per-line
transform: `viewX = ox + x·scale`, `viewY = oy + (y + lineDy[line])·scale`, with pinch/pan on top. Each
frame calls `page.tick(now)`; a `CADisplayLink` keeps running while it returns true. Tap → gap-aware
`hitTestView` (max distance 6) → `onWordTap` / `onDecorationTap` / `onEmptyTap`; long-press + drag →
whole-word selection through `page.select` with a band highlight in `QvpLayer.SELECTION`
(`selectionEnabled = false` turns it off); a horizontal pan while the page is at its fitted size is reported
through `onSwipe` instead of panning, so the host can flip pages; double-tap resets the view (or runs
`onDoubleTap` when set). Wrap it for SwiftUI with a `UIViewRepresentable` (see `example/Sources/ContentView.swift`).

### Dress

A page can wear another mushaf's ornaments: an ayah medallion, a surah band and a page
border from an ornament set (`ornaments.qvo`). It can also show labels around its text: the
surah's name and number, the juz, the page number and the margin marks. Each label is on or
off by itself, with a border and without one.

The border and the labels are part of the page. Its layout holds them inside the padding, and
the engine fits them to any screen: it repeats the pattern of a border a whole number of times
and never stretches it. `QvpPageView` and `QvpPageCanvas` paint them behind the ink and cache
the layer per dress revision. A dress lays the page out again, so call `resetView()` after it.

Take the ornament files from a data release that the engine reads: see
[which engine reads which set](ornaments.md#which-engine-reads-which-set). Add the
[files of what the page wears](ornaments.md#dress-a-page), or load the whole `ornaments.qvo` when
the reader can pick any style without a wait. With a set in
another format, `QvpOrnaments` throws `QvpError.badOrnaments`.

```swift
func file(_ name: String) throws -> Data { try Data(contentsOf: URL(fileURLWithPath: ornamentsDir + "/\(name).qvo")) }
let set = try QvpOrnaments(bytes: file("qalun-kfgqpc-1441/page-frames"))
for kind in ["surah-headers", "ayah-markers", "labels"] { try set.add(bytes: file("qalun-kfgqpc-1441/\(kind)")) }
try set.add(bytes: file("font-003-regular/ayah-markers"))
let info = page.dress(set, DressSpec(style: "qalun-kfgqpc-1441", labels: [.surahName, .juz, .pageNumber]))
view.resetView()
// info?.ayahMarks, info?.frameRepeats, info?.labels; set.list[i].licence says what each design may be published under

// line art and no border, on a dark page
page.dress(set, DressSpec(style: "qalun-kfgqpc-1441", pageFrame: .absent, lineArt: [.ayahMark, .surahHeader], dark: true))
for label in page.dressLabels() where !label.isDrawn {
    // write it in a font of your own: label.label, label.number, and its place from (x0, y0) to (x1, y1)
}
page.undress()
```

A kind left nil takes the `style`'s ornament. `.absent` leaves the kind as printed. `gap` is
the air between the text and the border, and 0 for `pageFrameScale` leaves the border's size
to the engine. `marginFrame` is the ornament around the words of a margin mark, and shows with
the `.marginMark` label. A lettering holds the drawn names, digits and marks of one mushaf.
With `lettering` nil, the labels take the one that belongs to the border. [API reference](../reference/README.md) "Dress", has the rules in full.

A host that draws the layer itself reads `page.dressDrawList()`: each `OrnamentDraw` has a
`CGPath`, its transform, a colour or a gradient, and the index of the placement it goes under.
`draw.paint(in: context)` paints one draw into a `CGContext` in page units.

### QvpPageCanvas (SwiftUI, iOS 17+ / macOS 14+)

The same frame drawn with SwiftUI `Canvas` — for SwiftUI-first apps that would otherwise bridge
`QvpPageView` through a representable. Identical draw order and base-ink bitmap cache; frames run
through `TimelineView(.animation)` only while `page.tick(now)` reports a transition in flight. A page
taller than Core Animation's 8,192-px layer limit is drawn as a stack of canvases, each cut on a
whole pixel and caching its own band of ink; a reveal, which only takes paths out of the styled
set, adds them to the cached band instead of drawing it again.

```swift
@State private var controller = QvpCanvasController()

QvpPageCanvas(controller: controller)

controller.page = page                    // relayouts, fits and centres
controller.padTop = 12; controller.fillHeight = true; controller.paperColor = 0xfffdf7ff
controller.reflowFill = .justified        // a zoomed-in page's rows: .centered (default), .justified or .ragged
controller.reflowMaxStretch = 4           // how far a justified row's gaps may open (2 by default, negative = no cap)
controller.onWordTap = { word, hit in }; controller.onDecorationTap = { decoration, hit in }; controller.onEmptyTap = { }
controller.onDoubleTap = { hit in }        // nil (default) resets the view
controller.onLongPress = { hit in }        // only while selectionEnabled is false — a UIKit recognizer on iOS, never takes a pager's swipe
controller.onLongPressAt = { point, hit in controller.letterAt(point) }   // the same press with its point; either one installs it
controller.zoomSpringsBack = true         // zoom lasts only while pinching, as on the UIKit view
controller.invalidate()                   // after engine calls the controller cannot see (highlight, style, mask, …)
controller.resetView(); controller.relayout(); controller.clearSelection(); controller.lineTransform(line); controller.isZoomed
controller.cropLeft = box.x0; controller.cropRight = page.width - box.x1   // box = page.cropBounds("page"): the ink spans the viewport

// A pager over many pages: one PERMANENT controller per page; only page data loads, LRU-evicts
// (never the current page ±1) and reattaches to the same controller — a view never holds a closed page.
let cache = QvpPageCache(data: { n in /* the page's .qvp bytes */ }, configure: { page, controller in /* ink, crop, layout */ })
QvpPageCanvas(controller: cache.controller(for: n))
cache.setCurrentPage(n)                   // preload neighbours; cache.reconfigure() after a theme change
// A load that fails is never silent: show the reason in the page's place, with a button.
if let why = cache.failures[n] { /* .noData, or .badPage with the engine's sentence */ cache.retry(n) }
```

SwiftUI has no `setNeedsDisplay()`, so the mutable surface lives on `QvpCanvasController`
(`@Observable`): the knobs, callbacks, transform state and HUD stats carry the exact names the
UIKit view has, and `invalidate()` is the redraw call. `lineSpacing` only opens up — the
printed line spacing is the floor, values below 1 clamp to 1. Gesture differences from UIKit, both
deliberate: when the page is not zoomed and `onSwipe` is nil the drag gesture is detached
entirely, so an enclosing pager (`TabView`, `ScrollView`) keeps its own swipe; and drag-selection
begins on the first finger movement after the long press rather than at the press itself
(`LongPressGesture` reports no location).

## Demo

```sh
scripts/build-engine-ios.sh                                                   # engine
# data: example/sync-pages.sh downloads the release bundle on the first build
cd packages/ios/example
xcodebuild -scheme Demo -destination 'platform=iOS Simulator,name=iPhone 17' build   # sync-pages.sh runs as a pre-build step
xcrun simctl install booted build/…/Demo.app && xcrun simctl launch booted ws.quran.qvp.demo
```

Or run `xcodegen generate` in `example/` and open the `Demo.xcodeproj` it writes (it is not committed).
The app bundles the complete mushaf — all 604 pages (`.qvp`) and `atlas.qva`, about
91 MB — put there by `sync-pages.sh` and never committed.

A simple Quran reader built from stock iOS components (`NavigationStack`, toolbars, `Form`, `List`,
`.searchable`, `Menu`, sheets), with the engine doing every visual decision:

- **Reader** — the page fills the screen height (`fillHeight`, the engine adds equal leading between the printed lines),
  swipe right/left to flip pages in mushaf order (a snapshot of the old page slides away while the new
  one is already drawn), pinch to zoom then pan, double-tap to reset. The title shows surah · page · juz.
- **Tap** a word or an ayah mark to highlight it (engine highlight in the selection layer; the page's
  accessibility value announces it). Tap empty paper to clear.
- **Go to** (list icon) — ayah key (`2:255`), juz buttons, searchable surah list from the atlas.
- **Search** (magnifier) — engine search with normalisation; hits are highlighted on the page, pick one to jump.
- **Reading** (AA) — theme (light / sepia / dark), coloured marks, hide tashkil, gold ayah marks; fill height,
  line spacing, padding, leading-to-fill; highlight style and fade; page metadata; engine stats; reset.
- **Memorise** (bottom bar) — mask the current ayah (hide or cover), reveal next / hide back / show all,
  greyed page with a slider; **Follow words** walks the page word by word with one animated highlight.

All 604 pages (`.qvp`) and `atlas.qva` are bundled by `sync-pages.sh` — never
committed; page navigation covers the whole mushaf. Launch arguments script a state for
screenshots and QA: `-qvpPage 582 -qvpGoto 2:255 -qvpSearch الله -qvpAyah 78:1 -qvpWord 12 -qvpTheme dark
-qvpMarks 1 -qvpGold 1 -qvpMask 1 -qvpFill 1 -qvpSheet settings|search|goto`.

## Share with an iOS developer

`scripts/package-ios-demo.sh` → `dist/qvp-ios-demo.zip`: `packages/ios` with the built XCFramework and the
demo's pages, plus [API reference](../reference/README.md) and `qvp.h`. Open `example/Demo.xcodeproj`, set a signing team, run — no Rust,
no data pipeline.

## Tests

```sh
cd packages/ios/QvpKit && swift test                                                          # macOS slice
xcodebuild test -scheme QvpKit -destination 'platform=iOS Simulator,name=iPhone 17'           # same on the simulator
cd ../example && xcodebuild test -scheme Demo -destination 'platform=iOS Simulator,name=iPhone 17' -only-testing:DemoUITests   # 5 gesture/UI tests
```

`QvpKitTests` mirrors `packages/flutter/qvp_flutter/test/qvp_flutter_test.dart`: page 042 has 147
words / 1061 paths / 15 lines, `search("الله")` → 7, `targetWords("2:255")` → 50 words, layout
690×1100 fill-height → scale 2, highlight tick / 6 band boxes, mask / reveal, selection, crop,
atlas `pageOf(2, 255)` = 42 and `pagesOfJuz(30)` = 582…604. It reads `dist/pages` from the repo
(or `$QVP_REPO`). `QvpLettersTests` replays `conformance/scenarios/letters.json` on the
synthetic pages and letter layers beside it, so it needs no page data.
