// SwiftUI renderer for a `QvpPage` — the same frame as QvpPageView (UIKit), drawn with
// `Canvas`: paper → a dress's ornament layer (a CGImage cached per dress revision, view
// transform and band, shared with QvpPageView) → highlight bands → cached base ink (a CGImage of every non-styled path at the
// current per-line transform, rebuilt only when the styled set / layout / transform changes)
// → styled ink from `styledPaths()` → mask boxes. A `TimelineView(.animation)` runs frames only
// while `page.tick(now)` reports a transition in flight.
//
// SwiftUI has no `setNeedsDisplay()`, so the mutable surface lives on `QvpCanvasController`
// (`@Observable`): set the page and the layout knobs there, call `invalidate()` after engine
// calls the controller cannot see (`highlight`, `style`, `mask`, …), and pass the controller
// to `QvpPageCanvas`. Gestures mirror QvpPageView and every one is a callback: tap →
// gap-aware hit-test → `onWordTap` / `onDecorationTap` / `onEmptyTap`; double-tap → `onDoubleTap`
// (nil resets the view); long-press + drag → whole-word selection; pinch / pan on top of the
// engine layout, with a horizontal swipe at the fitted size reported through `onSwipe`.
// When the page is not zoomed and `onSwipe` is nil the drag gesture is detached entirely,
// so an enclosing pager (`TabView`, `ScrollView`) keeps its own swipe.
//
// After `page.dress(...)` or `page.undress()`, call `resetView()`: the engine lays the page out
// again for the dress, and `resetView()` takes that layout up. A border and labels are part of
// the laid-out page, so nothing else changes: a host that scrolls the page itself
// (`hostScrolls`) gives the canvas the size of `hostPageSize`, and plans its box with
// `printedHeight(forWidth:)`.
#if canImport(SwiftUI)
import SwiftUI
import CoreGraphics
#if canImport(UIKit)
import UIKit
#endif

/// Engine state + view state for one `QvpPageCanvas`. Create one per displayed page slot,
/// assign `page`, and call `invalidate()` after engine calls that change what is drawn.
@available(iOS 17.0, macOS 14.0, *)
@MainActor @Observable
public final class QvpCanvasController {
    public var page: QvpPage? {
        didSet { cache.clear(); ornaments.clear(); bandColor = nil; told = []; relayout(); resetView(); applyPendingCarry() }
    }
    // layout knobs (viewport size comes from the canvas)
    public var padTop: CGFloat = 0 { didSet { relayout() } }
    public var padBottom: CGFloat = 0 { didSet { relayout() } }
    public var padSide: CGFloat = 0 { didSet { relayout() } }
    /// Crop the printed page's own horizontal margins (page units, ≥ 0): the
    /// INK spans the padded viewport instead of the full viewBox — for hosts
    /// replacing ink-cropped raster pages. Feed from `page.cropBounds("page")`:
    /// left = box.x0, right = page.width − box.x1.
    public var cropLeft: Float = 0 { didSet { guard oldValue != cropLeft else { return }; relayout() } }
    /// The right side of the same crop: page units, ≥ 0.
    public var cropRight: Float = 0 { didSet { guard oldValue != cropRight else { return }; relayout() } }
    /// Line spacing only opens up; the engine clamps values below 1 to the printed lineSpacing.
    public var lineSpacing: Float = 1 { didSet { relayout() } }
    /// Spread the lines until the page fills the height of its box. Never under the printed
    /// line spacing.
    public var fillHeight = false { didSet { guard oldValue != fillHeight else { return }; relayout() } }
    /// How big a banner — a surah name, a basmalah — may get as the reader zooms in, as a
    /// multiple of its PRINTED size; 0 (the default) lets it grow with the words around it
    /// until it fills the row. A host that draws its own frame around the printed name caps
    /// it, or the name outgrows the frame. Only a reflowed page grows a banner at all.
    public var bannerZoom: Float = 0 { didSet { guard oldValue != bannerZoom else { return }; relayout() } }
    /// Draw source-native frames around surah names on the printed page.
    public var surahHeaderFrames = true { didSet { guard oldValue != surahHeaderFrames else { return }; relayout() } }
    /// Keep a dressed page's border and labels when the reader enlarges it. By default an enlarged
    /// page leaves them out, fading as the text grows, and the text takes the whole width.
    public var keepSurround = false { didSet { guard oldValue != keepSurround else { return }; relayout() } }
    /// How the rows of a reflowed page fill the width: centred (the default), justified or
    /// ragged. The printed page keeps the print's own lines, so it only matters once the
    /// reader zooms in.
    public var reflowFill: QvpFill = .centered { didSet { guard oldValue != reflowFill else { return }; relayout() } }
    /// How far a justified row's gaps may open, as a multiple of the page's usual air between
    /// two words. A row that would need more opens that far and is centred; a negative value
    /// lifts the cap. A row of few words has few gaps, so a reader who zooms far in needs more
    /// room.
    public var reflowMaxStretch: Float = QvpDefaults.REFLOW_MAX_STRETCH {
        didSet { guard oldValue != reflowMaxStretch else { return }; relayout() }
    }
    /// Paper behind the page content, 0xRRGGBBAA (nil = transparent).
    public var paperColor: UInt32?
    /// 0xRRGGBBAA band colour of the drag selection.
    public var selectionBand: UInt32 = QvpDefaults.SELECTION_BAND
    /// The language of the label a screen reader reads for the page.
    public var labelLanguage: QvpLanguage = .english
    /// The atlas that names the surahs in that label; with it the label says the surahs and the
    /// juz as well as the page.
    public var labelAtlas: QvpAtlas?
    public var onWordTap: ((QvpWord, QvpHit) -> Void)?
    public var onDecorationTap: ((QvpDecoration, QvpHit) -> Void)?
    public var onEmptyTap: (() -> Void)?
    public var onSelectionChanged: (([Int]) -> Void)?
    /// The reader's zoom changed (mode, step or size), by a gesture or a call. Not for a zoom
    /// carried to another page.
    public var onZoomChanged: ((QvpZoom) -> Void)?
    /// Horizontal swipe while the page is not zoomed in: +1 = finger moved right, -1 = left. The host flips pages.
    public var onSwipe: ((Int) -> Void)?
    /// Double-tap, with the gap-aware hit under it (nil off the page). nil (the default)
    /// resets the view; a host that repurposes the gesture can still call `resetView()`
    /// itself — `isZoomed` says when.
    public var onDoubleTap: ((QvpHit?) -> Void)?
    /// Long-press, with the gap-aware hit under the finger. Fires once, while the finger
    /// is still down, and only while `selectionEnabled` is false — selection owns the
    /// long-press otherwise. On iOS it is UIKit's recognizer, which fails on movement,
    /// so it never takes a swipe from an enclosing pager.
    public var onLongPress: ((QvpHit?) -> Void)?
    /// The same long-press, with where the finger is in the canvas's points as well. Pass the
    /// point to `letterAt(_:)` for the letter or the mark under the finger, such as a letter a
    /// tajweed rule colours, or place a popover at it. It fires with `onLongPress`, after it,
    /// when both are set. Either one installs the recognizer.
    public var onLongPressAt: ((CGPoint, QvpHit?) -> Void)?
    public var longPressDuration: Double = 0.35
    public var zoomEnabled = true {
        // A canvas that may not zoom must not take up a zoom handed to it before it had a
        // size: a host turns this off for a box the reading size does not belong in, and the
        // carry would otherwise land on the next `setBounds` and reflow it anyway.
        didSet { if !zoomEnabled { pendingCarry = nil } }
    }
    /// Zoom lasts only while the fingers are down: on release the page eases back to its fitted
    /// size — a peek, not a reading zoom — so a pinch never leaves the page holding a pager's swipe.
    public var zoomSpringsBack = false
    /// How far the magnifying glass may go — the ceiling the pinch is clamped to under
    /// `.magnify`, `QvpViewPolicy.maxZoom` unless the host lowers it. A host that draws its own
    /// furniture beside the ink and scales it with the glass says here what that furniture can
    /// survive; the engine's own ink costs the same at any size.
    public var maxZoom: CGFloat = QvpViewPolicy.maxZoom
    /// What a pinch does to the page. `.stepped` is what a reader gets: the pinch lands on one
    /// of the page's own zoom steps and the page breaks its rows again at that size. `.magnify`
    /// is the old behaviour, scaling the printed page. The engine owns the policy; this only
    /// says which one.
    public var zoomMode: QvpZoomMode = .stepped {
        didSet {
            guard oldValue != zoomMode else { return }
            // Cleared before the page is even looked at: the policy the host has just set
            // outranks a carry still waiting for a canvas, and a step carried from another
            // page means nothing under the glass.
            pendingCarry = nil
            guard let p = page, p.isOpen else { return }
            zoom = p.zoomMode(baseSpec, zoom, zoomMode); relayout(); resetView()
            onZoomChanged?(zoom)
        }
    }
    /// Where the reader's zoom control stands, as the engine last answered.
    public private(set) var zoom = QvpZoom()
    /// The zoom steps this page ships with: what `.stepped` lands on, lowest first. Empty until
    /// the canvas has a size, like `QvpPageView`'s: `zoomToStep` refuses without one, so a host
    /// that draws a size control off this would otherwise show it live and act on nothing.
    public var zoomSteps: [Float] { page.map { $0.isOpen && bounds.width > 0 ? $0.zoomSteps(baseSpec) : [] } ?? [] }
    /// Move the control straight to a step. 0 is the printed page.
    public func zoomToStep(_ step: Int) {
        // An explicit step outranks a carry still waiting for the canvas.
        pendingCarry = nil
        guard let p = page, p.isOpen, bounds.width > 0 else { return }
        apply(p.zoomToStep(layoutSpec, zoom, step, currentView))
    }
    /// Take up another page's zoom control on this one: what the reader was reading at,
    /// carried onto the page they turned to (`QvpPage.zoomCarried` — a step as a step, since
    /// every page's steps are its own; a free zoom as a size this page can reach). The page
    /// opens at its top. Nothing happens when this page already stands there, so a host may
    /// call it on every page turn.
    public func carryZoom(_ other: QvpZoom) {
        // Remembered, not dropped: a neighbouring page is handed the zoom before its canvas
        // has reported a size, and the reader must not see it open printed and then jump.
        // `setBounds` and a page attach take it up the moment they can.
        pendingCarry = other
        applyPendingCarry()
    }
    /// The zoom handed to this page that it could not yet take up.
    @ObservationIgnored private var pendingCarry: QvpZoom?
    private func applyPendingCarry() {
        guard let other = pendingCarry, let p = page, p.isOpen, bounds.width > 0 else { return }
        pendingCarry = nil
        let carried = p.zoomCarried(baseSpec, other)
        guard carried != zoom else { return }
        zoom = carried; placements.removeAll(); cache.clear()
        relayout(); resetView()
    }
    /// The host scrolls the page itself: it puts the canvas inside its own scroll view, sized
    /// to the laid-out page (`hostPageSize`): a reflowed page, or a printed one too
    /// tall for the box. The canvas then attaches no drag of its own — the scroll view takes
    /// every vertical drag, with the momentum, bounce and indicator a reader expects — never
    /// shrinks the page to fit the box (`fitScale` is the host's to ignore) nor centres it as if
    /// it had (`fitX` goes with `fitScale`), keeps it at its top,
    /// and caches the ink for its whole bounds, which ARE the page, rather than a band around a
    /// screen that no longer moves. A pinch still reaches the engine's zoom control.
    ///
    /// The layout is then measured in `hostViewportHeight`, not in the canvas: see there. A
    /// host may switch this at any time; the page is laid out again for the box it now has.
    public var hostScrolls = false {
        // Only on a real change: a host that re-states its policy on every page turn or mode
        // check would otherwise re-read the box height from bounds that, once the page has
        // reflowed, ARE the page — and a pinch would then paint the whole of it every frame.
        didSet {
            guard oldValue != hostScrolls else { return }
            derivedBoxHeight = hostScrolls && bounds.height > 0 ? bounds.height : 0
            // The box the layout is measured in just changed hands (`baseSpec`), and a page
            // fitted to the canvas before the policy arrived must un-shrink.
            relayout(); resetView()
        }
    }
    /// The height of the host's own scroll viewport in view points — the box the page is
    /// looked at through. Under `hostScrolls` this is what the layout is measured in (what
    /// `fillHeight` fills, what a pinch's repaint band is cut to, what decides that a page is
    /// taller than the screen): the canvas is sized to the whole laid-out page, so the
    /// controller's own bounds are the PAGE and say nothing about the screen. Only that host
    /// knows the box, and it says so here.
    ///
    /// 0 (the default) falls back to the smallest bounds this controller has ever been given
    /// for the band, and to the canvas for the layout. That is right only while the host's
    /// first layout is the printed page in a box the page fits: a canvas whose very first
    /// bounds are already a reflowed page — a zoom carried in before it was ever shown
    /// printed — never learns the screen height, and the band silently degrades to the whole
    /// page. A host that knows its box says so and the guess is not used.
    public var hostViewportHeight: CGFloat = 0 {
        // A new box is a new fill target: the page is laid out again, and a changed `contentH`
        // reaches the host through `layoutRevision`, which is how it resizes the canvas.
        didSet {
            guard oldValue != hostViewportHeight, hostScrolls else { return }
            relayout()
        }
    }
    public var selectionEnabled = true
    public var hitOptions = QvpHitOptions(maxDistance: QvpDefaults.TAP_DISTANCE)

    public private(set) var viewScale: CGFloat = 1
    public private(set) var viewOx: CGFloat = 0
    public private(set) var viewOy: CGFloat = 0
    /// How far the glass is over the fitted page: `viewScale` over the fitted scale — 1 at
    /// rest, in every mode but `.magnify`, and again once a peek has sprung back. A host
    /// overlay that draws its own furniture beside the ink (a frame around a surah name)
    /// divides this out of the view transform, draws the furniture ONCE at the fitted size,
    /// and lets the glass scale that one raster — instead of drawing it again at every size
    /// a pinch passes through.
    public var peekScale: CGFloat { fitScale > 0 ? viewScale / fitScale : 1 }
    /// The size a host that scrolls the page (`hostScrolls`) gives the canvas, in view points: the
    /// laid-out page, with its border and its labels when it is dressed. Decide from it whether
    /// the page scrolls. Under `fillHeight` a page that fits its box has a height of exactly
    /// `hostViewportHeight`. nil before the canvas has a page and a width.
    public var hostPageSize: CGSize? {
        // read so an observer asks again after a relayout or a redraw (`resetView` after a dress)
        _ = layoutRevision; _ = revision
        guard let p = page, p.isOpen, bounds.width > 0, let l = p.currentLayout else { return nil }
        return CGSize(width: CGFloat(l.contentW), height: CGFloat(l.contentH))
    }
    /// Bumped by every relayout. A host's overlay reads this beside the view transform: a page
    /// laid out into a box it fits exactly leaves `viewScale`/`viewOx`/`viewOy` at their
    /// defaults, so the transform alone never tells the overlay that the geometry it draws
    /// from now exists.
    public private(set) var layoutRevision = 0
    /// True while an engine transition is fading — the canvas keeps drawing frames.
    public private(set) var animating = false
    // stats for a HUD
    @ObservationIgnored public private(set) var lastBaseMs = 0.0
    @ObservationIgnored public private(set) var lastOverlayMs = 0.0
    @ObservationIgnored public private(set) var lastHitUs = 0.0
    @ObservationIgnored public private(set) var lastBasePaths = 0
    @ObservationIgnored public private(set) var lastOverlayPaths = 0
    @ObservationIgnored public private(set) var lastBands = 0

    /// Redraw epoch: bumped by `invalidate()`; the canvas body reads it.
    private(set) var revision = 0
    /// Cached base-ink layer. A plain class so draw-time rebuilds don't re-enter observation.
    @ObservationIgnored private let cache = BaseCache()
    /// The fade of the surround of an enlarged page.
    @ObservationIgnored let surround = QvpSurroundStage()
    /// The dress's ornament layer, one image per slot like `cache`.
    @ObservationIgnored let ornaments = QvpOrnamentRaster()
    @ObservationIgnored private var bounds = CGSize.zero
    /// Creation order of the newest canvas that reported a size (see `setBounds`).
    @ObservationIgnored private var newestCanvas = 0
    @ObservationIgnored private var fitScale: CGFloat = 1
    /// The band colour the page in hand was given, or nil before the first selection on it.
    @ObservationIgnored private var bandColor: UInt32?
    @ObservationIgnored private var selAnchor = -1
    @ObservationIgnored var selecting = false
    /// True while the reader's fingers are on the page. A host that shares ONE zoom across
    /// several pages publishes it when this goes false, never while it is true: `zoom` moves
    /// at the gesture's own frame rate, and following every move has every other page it
    /// holds lay itself out again inside the gesture.
    public private(set) var isPinching = false
    @ObservationIgnored var pinchZoom = QvpZoom()
    @ObservationIgnored var pinchView = QvpView()
    /// Where the fingers went down, in view points — the band a pinch paints is built around
    /// it, and held there for the whole gesture (a band that followed the fingers would repaint
    /// every frame, since it is part of the cache key).
    @ObservationIgnored private var pinchFocalY: CGFloat = 0
    /// Under `hostScrolls` the bounds are the page; the smallest bounds ever reported are a
    /// GUESS at the host's box — see `hostViewportHeight`, which replaces it when set.
    @ObservationIgnored private var derivedBoxHeight: CGFloat = 0
    /// The box a pinch's repaint band is measured in: what the host said, or the guess.
    private var hostBoxHeight: CGFloat { hostViewportHeight > 0 ? hostViewportHeight : derivedBoxHeight }
    @ObservationIgnored var lastDrag = CGSize.zero
    @ObservationIgnored private var springTask: Task<Void, Never>?
    /// True once the reader has zoomed in, by either road: the view magnified past the fitted
    /// size, or the page reflowed to a size above the printed one. Panning then moves the page
    /// rather than the book. The engine decides, so every platform draws the line in the same place.
    public var isZoomed: Bool { zoom.isZoomed(currentView, fitScale: Float(fitScale)) }

    /// The cached ink, one image per canvas the page is drawn as (`QvpPageCanvas.slices`), each
    /// REPLACED when its own key moves on. Kept by key alone, every frame of a peek, of its
    /// spring-back and of a pan is a key of its own, and the last few stayed behind the one on
    /// screen until the next layout — a page-sized bitmap apiece. A pinch paints its band into
    /// slot 0, and every canvas of the page blits that one image. Cleared whenever the layout
    /// changes.
    ///
    /// Each entry remembers the STYLED paths it was drawn without — they are drawn over it, or not
    /// at all when their colour is transparent (a hidden word). So a reveal, which only takes paths
    /// out of that set, adds those paths to the cached image instead of drawing the page again: a
    /// memorization review reveals a word at a time, and each reveal used to re-rasterize every slice,
    /// including a slice the word is not even on.
    final class BaseCache {
        struct Entry { let key: String; let styled: Set<Int>; let image: CGImage }
        private var slots: [Int: Entry] = [:]
        func entry(slot: Int) -> Entry? { slots[slot] }
        func store(_ image: CGImage, key: String, styled: Set<Int>, slot: Int) {
            slots[slot] = Entry(key: key, styled: styled, image: image)
        }
        func clear() { slots.removeAll() }
    }

    /// What one frame reads from the engine, whichever canvas asks for it. A page drawn as several
    /// canvases (`QvpPageCanvas.slices`) renders each in the same frame, and every one of them
    /// ticked the engine clock and read the styled paths, the highlight boxes and the mask boxes
    /// again. The token is the frame: the timeline's date, the revision and the layout, so a pan,
    /// which moves none of these, reads the answers already in hand.
    struct FrameInputs {
        let moving: Bool
        let styled: [(path: Int, color: UInt32)]
        let styledSet: Set<Int>
        let colors: [Int: UInt32]
        let bands: [QvpBox]
        let masks: [QvpBox]
        /// `QvpPage.layoutDrawRevision`, read after the styled paths as the engine asks. 0 with
        /// no letter layer.
        let drawRevision: Int
    }
    private struct FrameToken: Equatable { let page: ObjectIdentifier; let revision: Int; let layout: Int; let date: Date }
    @ObservationIgnored private var frameMemo: (token: FrameToken, inputs: FrameInputs)?
    private func frameInputs(_ p: QvpPage, frame: Date?) -> FrameInputs {
        let token = frame.map { FrameToken(page: ObjectIdentifier(p), revision: revision, layout: layoutRevision, date: $0) }
        if let token, let memo = frameMemo, memo.token == token { return memo.inputs }
        let moving = p.tick(now() * 1000)
        let styled = p.styledPaths()
        let inputs = FrameInputs(moving: moving, styled: styled, styledSet: Set(styled.map { $0.path }),
                                 colors: Dictionary(styled, uniquingKeysWith: { a, _ in a }),
                                 bands: p.highlightBoxesView(), masks: p.maskBoxesView(),
                                 drawRevision: p.viewDrawRevision)
        if let token { frameMemo = (token, inputs) }
        return inputs
    }

    public init() {}

    /// Redraw after engine calls the controller cannot see (`highlight`, `style`, `mask`, `theme`, …).
    /// It also asks the engine clock whether frames must run, so a transition the call just began
    /// animates from this same update — not one draw and a main-actor hop later, by which time a
    /// short fade had already spent its first frames.
    public func invalidate() {
        revision &+= 1
        _ = syncAnimating()
    }
    /// `animating` = the engine reports a transition in flight now. True when it changed.
    private func syncAnimating() -> Bool {
        let ticking = page.map { $0.isOpen && $0.tick(now() * 1000) } ?? false
        let moving = ticking || surround.fade.running(now() * 1000)
        guard moving != animating else { return false }
        animating = moving
        return true
    }

    /// The layout the current size and knobs ask for, before the zoom control has its say.
    var baseSpec: QvpLayoutSpec {
        // Under `hostScrolls` the canvas is the laid-out page, so its height is this layout's
        // OUTPUT. The box the layout is measured in — what `fillHeight` fills, what the printed
        // pitch is opened up to, what decides whether the page is taller than the screen — is
        // the one the host looks through. Read the canvas back as the viewport and a host that
        // pads the page grows it by that padding on every pass, and a page that fits is spread
        // to fill a box that is already the page.
        let viewportH = hostScrolls && hostViewportHeight > 0 ? hostViewportHeight : bounds.height
        return QvpLayoutSpec(viewportW: Float(bounds.width), viewportH: Float(viewportH),
                             padTop: Float(padTop), padBottom: Float(padBottom),
                             padLeft: Float(padSide), padRight: Float(padSide),
                             lineSpacing: lineSpacing, fillHeight: fillHeight,
                             cropLeft: cropLeft, cropRight: cropRight,
                             // zoom 0 is the printed page; the fill waits there for the pinch
                             // that reflows it, which the engine lays out inside the call
                             reflow: QvpReflowSpec(zoom: 0, fill: reflowFill, maxStretch: reflowMaxStretch),
                             bannerZoom: bannerZoom, surahHeaderFrames: surahHeaderFrames, keepSurround: keepSurround)
    }
    /// The spec in force: the knobs above with the reader's zoom control folded in.
    public var layoutSpec: QvpLayoutSpec {
        guard let p = page, p.isOpen else { return baseSpec }
        return p.zoomSpec(baseSpec, zoom)
    }
    /// The pitch a PRINTED row is laid out at in this box, in page units: the print's own
    /// pitch opened up by `fillHeight` and `lineSpacing`. A host that sizes its own furniture
    /// to a printed row — a frame drawn over a printed surah name — reads this rather than
    /// `currentLayout.lineSpacing`, which answers the SPREAD pitch on a printed page and the
    /// printed one once the page has reflowed onto rows of its own. Sizing off that directly
    /// drew the frame a fill-height's worth too small on every reflowed page.
    ///
    /// 0 before the canvas has a size or a page.
    public var printedPitch: Float {
        guard let p = page, p.isOpen, bounds.width > 0 else { return 0 }
        // `baseSpec` is already measured in the box the reader looks through, never this
        // canvas's own bounds — on a reflowed page those are the page's, and asking what pitch
        // would fill THAT with fifteen printed lines answers several times the truth.
        let opened = fillHeight ? p.layoutLineSpacingToFill(baseSpec) : max(lineSpacing, 1)
        return p.lineSpacing * opened
    }
    /// The page's height at the printed pitch when laid out for `width` with this controller's
    /// knobs (crop, padding, the grid a short page sits on), in points — what `contentH` will be
    /// before fill-height adds any leading. A host sizing the page's box asks this BEFORE it
    /// sizes the canvas: the layout answers the same number, but only for the bounds it already
    /// has. nil before a page is attached.
    ///
    /// It holds the border and the labels of a dressed page, as `hostPageSize` does. With no
    /// padding and no border the height is in proportion to the width, so a host that shrinks a
    /// page to fit its box can divide by it. A border takes a larger share of a narrow page: ask
    /// again for each width.
    public func printedHeight(forWidth width: CGFloat) -> CGFloat? {
        guard let p = page, p.isOpen, width > 0 else { return nil }
        let base = baseSpec
        let spec = QvpLayoutSpec(viewportW: Float(width), viewportH: base.viewportH,
                                 padTop: base.padTop, padBottom: base.padBottom,
                                 padLeft: base.padLeft, padRight: base.padRight,
                                 lineSpacing: base.lineSpacing, fillHeight: base.fillHeight,
                                 cropLeft: base.cropLeft, cropRight: base.cropRight, bannerZoom: base.bannerZoom,
                                 surahHeaderFrames: base.surahHeaderFrames, keepSurround: base.keepSurround)
        return CGFloat(p.layoutPrintedHeight(spec))
    }
    /// Recompute the engine layout for the current size / knobs.
    ///
    /// Under `hostScrolls` the view at rest is the page at its own size, centred across the
    /// canvas (`fittedView`), and a new layout can move it. So the view follows the layout here,
    /// and a host that sets a knob needs no `resetView()`. A pinch in progress, or a magnified
    /// peek the reader is holding, keeps its own view.
    public func relayout() {
        guard let p = page, p.isOpen, bounds.width > 0, bounds.height > 0 else { return }
        layoutSeen = p.layout(layoutSpec)
        placements.removeAll()
        layoutRevision &+= 1
        if hostScrolls, !isPinching, springTask == nil, !(zoomMode == .magnify && viewScale > fitScale) {
            let f = fittedView()
            viewScale = f.scale; fitScale = f.scale; viewOx = f.offsetX; viewOy = f.offsetY
        }
        cache.clear(); invalidate()
    }
    /// Go back to the fitted view (`fittedView()`).
    ///
    /// A dress or an undress lays the page out again inside the engine, without this controller.
    /// The layout it made is taken up here as `relayout()` takes up its own: the draw lists and
    /// the ink go, and `layoutRevision` moves, so a host's overlay redraws from the new rows.
    public func resetView() {
        springTask?.cancel(); springTask = nil
        if let l = page?.currentLayout, l !== layoutSeen {
            layoutSeen = l; placements.removeAll(); cache.clear(); layoutRevision &+= 1
        }
        let f = fittedView()
        viewScale = f.scale; fitScale = f.scale; viewOx = f.offsetX; viewOy = f.offsetY
        invalidate()
    }
    /// The engine layout `layoutRevision` last counted: the one `relayout()`, a gesture or
    /// `resetView()` took up.
    @ObservationIgnored private var layoutSeen: QvpLayout?
    /// The transform `resetView()` applies. A printed page takes the layout's fit, shrunk to fit
    /// the view and centred. A reflowed page, and a printed one the host scrolls, takes scale 1,
    /// centred across, its top at the top.
    private func fittedView() -> QvpZoomSpring.ViewTransform {
        let l = page?.currentLayout
        // A reflowed page is taller than the screen on purpose: fitting its height would undo
        // the size the reader asked for. It opens at its top and the reader scrolls. So does
        // any page a host scrolls itself: a printed page too tall for the box is what that
        // host's scroll view is FOR, and the engine still answers `fitScale` for a host that
        // would rather shrink it — this renderer just no longer applies it. Nor, then, the
        // centring that goes with it: a printed layout's `fitX` centres the page SHRUNK by
        // `fitScale`, so at scale 1 it pushes the page off to one side by half the width
        // the shrink would have freed. Centred at scale 1 instead — the reflow's own rule.
        if let l, l.reflowed { return (1, CGFloat(l.fitX), CGFloat(l.fitY)) }
        if hostScrolls, let l, let p = page {
            // the engine's clamp centres the page across, in a canvas as tall as the page
            let v = p.heldView(QvpView(), in: CGSize(width: bounds.width, height: CGFloat(l.contentH)))
            return (CGFloat(v.scale), CGFloat(v.offsetX), CGFloat(v.offsetY))
        }
        return (CGFloat(l?.fitScale ?? 1), CGFloat(l?.fitX ?? 0), CGFloat(l?.fitY ?? 0))
    }
    /// Clear the selection band and the engine selection.
    public func clearSelection() {
        guard let p = page, p.isOpen else { return }
        p.clearSelection()
        tellSelection([]); invalidate()
    }
    /// Page units of `line` → view points (engine layout + pan/zoom). A reflowed page has rows
    /// of words, not the printed lines: nil on one.
    public func lineTransform(_ line: Int) -> CGAffineTransform? {
        if page?.currentLayout?.reflowed == true { return nil }
        return printedTransform(line)
    }
    private func printedTransform(_ line: Int) -> CGAffineTransform {
        // a printed page has a placement a line: an opening page in a frame has bigger lines
        let places = page?.layoutPlacements() ?? []
        return transform(places.indices.contains(line) ? places[line] : .identity)
    }
    /// Page units of a decoration's own box → view points, wherever the current layout put
    /// it: on the printed page that is its line's transform; on a reflowed page a decoration
    /// is a group of its own (a surah name keeps a row to itself), and this is that group's
    /// placement. A host drawing its own frame over a printed surah name reads this and
    /// never guesses where a row landed.
    public func decorationTransform(_ index: Int) -> CGAffineTransform {
        guard let p = page, p.isOpen, p.decorations.indices.contains(index) else { return .identity }
        guard let q = p.decorationPlacement(index) else { return printedTransform(p.decorations[index].line) }
        return transform(q)
    }
    /// Page units → view points under one placement (engine layout + pan/zoom).
    func transform(_ q: QvpPlacement, offsetY: CGFloat? = nil) -> CGAffineTransform {
        let l = page?.currentLayout
        let ls = CGFloat(l?.scale ?? 1)
        let s = viewScale * ls
        return CGAffineTransform(a: s * CGFloat(q.kx), b: 0, c: 0, d: s * CGFloat(q.ky),
                                 tx: viewOx + viewScale * (CGFloat(l?.offsetX ?? 0) + CGFloat(q.dx) * ls),
                                 ty: (offsetY ?? viewOy) + viewScale * (CGFloat(l?.offsetY ?? 0) + CGFloat(q.dy) * ls))
    }
    /// Where the cached band of ink starts and how tall it is, in view points down the page.
    ///
    /// A canvas whose host scrolls the page is the page, so its band is the page itself. While a
    /// pinch runs it is two boxes around the fingers instead (see below).
    ///
    /// Otherwise the engine picks it, as it does for `QvpPageView`: two screens around the
    /// reader, with a top that moves in half-screen steps, so a drag inside one step is a blit
    /// and nothing is drawn again. A page that fits in two screens is drawn whole. The ornament
    /// layer is drawn into a bitmap of the same band. The limits are the bitmap's: 16384 rows,
    /// and two screens of pixels, which is the most this canvas has ever kept for a band.
    func band(displayScale: CGFloat) -> (top: CGFloat, height: CGFloat) {
        if hostScrolls {
            // While a pinch runs, the engine reflows live at every step the fingers cross, and
            // painting the whole page each time is what made a pinch stutter: paint two boxes
            // around the fingers, and the whole page once the pinch ends. Otherwise the bounds
            // are the page and nothing moves under the canvas, so the band is the page itself.
            if isPinching, hostBoxHeight > 0 {
                // The band is cut in the SCALED page, which is what `layoutBand` divides back
                // to layout points: the fingers' canvas y less the pan under it. A stepped
                // reflow keeps the page at its top, so that is the same number; a magnify peek
                // moves `viewOy` and `viewScale`, and a band cut in canvas points drifted off
                // the fingers as the page grew under them — a blank box exactly where they were.
                //
                // It is held to what the canvas shows, canvas rows 0 to its height, which in the
                // same space run from `-viewOy`.
                let focal = pinchFocalY - viewOy
                let (shownTop, shownHeight) = (-viewOy, max(bounds.height, 1))
                let height = min(hostBoxHeight * 2, shownHeight)
                let top = min(max(focal - hostBoxHeight, shownTop), shownTop + shownHeight - height)
                return (top, max(height, 1))
            }
            return (-viewOy, max(bounds.height, 1))
        }
        guard let p = page, p.isOpen, p.currentLayout != nil else { return (0, max(bounds.height * 2, 1)) }
        return p.inkBandPoints(currentView, viewScale: viewScale, viewportW: bounds.width, viewportH: bounds.height,
                               displayScale: displayScale, maxPixels: bounds.width * bounds.height * 2)
    }
    /// What the layout in hand draws and where: the engine's own answer, read once per layout.
    /// A printed page and a reflowed one come back in the same shape, so nothing here has to
    /// know which it is looking at.
    struct DrawList { let draws: [QvpDraw], places: [QvpPlacement], band: ClosedRange<Float>, revision: Int }
    /// One draw list per band asked for — a page drawn as a stack of canvases asks for each
    /// slice's in turn, and a single slot rebuilt on every alternation. Cleared with the layout.
    /// Written from the renderer, so kept out of observation like `cache`.
    @ObservationIgnored var placements: [ClosedRange<Float>: DrawList] = [:]
    /// The engine layout the lists in `placements` were read from.
    @ObservationIgnored private var placementsLayout: QvpLayout?
    /// A band of the canvas, in layout points — the pan and zoom divided out: what the engine is
    /// asked to draw. `draw` hands it the band it is painting — its slice, or `band(displayScale:)`
    /// (two screens around the reader, the page, or the pinch's two boxes) — never a band of its
    /// own choosing, which for a slice is the wrong one.
    func layoutBand(top: CGFloat, height: CGFloat) -> (top: Float, bottom: Float) {
        let s = viewScale == 0 ? 1 : viewScale
        return (Float(top / s), Float((top + height) / s))
    }
    /// `revision` is the frame's draw revision (`FrameInputs.drawRevision`). Nil reads it now.
    /// With a letter layer the drawn set can change while the band stays: a cut path draws its
    /// pieces. So a kept list is used only at the same revision.
    func drawListNow(band b: (top: Float, bottom: Float), revision: Int? = nil) -> DrawList? {
        let range = b.top...b.bottom
        // a list read from a layout the engine has since replaced (a dress lays the page out
        // again) holds the old placements
        if placementsLayout !== page?.currentLayout { placements.removeAll(); placementsLayout = page?.currentLayout }
        guard let p = page, p.isOpen, p.currentLayout != nil else { return nil }
        let rev = revision ?? p.viewDrawRevision
        if let q = placements[range], q.revision == rev { return q }
        let q = DrawList(draws: p.layoutDrawList(band: b), places: p.layoutPlacements(), band: range, revision: rev)
        if placements.count >= 4 { placements.removeAll() }
        placements[range] = q; return q
    }
    /// The transform one entry of the draw list is drawn under.
    func transform(_ q: DrawList, _ placement: Int, offsetY: CGFloat? = nil) -> CGAffineTransform {
        transform(placement < q.places.count ? q.places[placement] : .identity, offsetY: offsetY)
    }

    // ── input (called by QvpPageCanvas) ──
    /// Takes a size only from the newest canvas of this controller. A host can show an outgoing
    /// canvas and an incoming canvas for a moment, for example when a rotation moves the page from
    /// a static layout to a scrolling layout. The outgoing canvas can report its transitional size
    /// after the incoming canvas reported the real size, and the page then kept the wrong layout.
    func setBounds(_ size: CGSize, fromCanvas order: Int) {
        guard order >= newestCanvas else { return }
        newestCanvas = order
        guard size != bounds else { return }
        if hostScrolls, size.height > 0 { derivedBoxHeight = derivedBoxHeight > 0 ? min(derivedBoxHeight, size.height) : size.height }
        bounds = size; relayout(); resetView()
        applyPendingCarry()
    }
    func hitAt(_ pt: CGPoint, _ o: QvpHitOptions? = nil) -> QvpHit? {
        guard let p = page, p.isOpen else { return nil }
        let t0 = now()
        let at = p.viewToLayout(currentView, Float(pt.x), Float(pt.y))
        let h = p.hitTestView(at.x, at.y, o ?? hitOptions)
        lastHitUs = (now() - t0) * 1e6
        return h
    }
    /// The letter or the mark under a point of the canvas, through the reader's pan and zoom and
    /// the layout: `QvpPage.hitTestLetterView`. Nil with no letter layer. `o` defaults to
    /// `hitOptions`.
    public func letterAt(_ pt: CGPoint, _ o: QvpHitOptions? = nil) -> QvpLetterHit? {
        guard let p = page, p.isOpen else { return nil }
        let at = p.viewToLayout(currentView, Float(pt.x), Float(pt.y))
        return p.hitTestLetterView(at.x, at.y, o ?? hitOptions)
    }
    func tap(_ pt: CGPoint) {
        guard let p = page, p.isOpen else { return }
        let hit = hitAt(pt)
        if let h = hit, h.word >= 0 { onWordTap?(p.words[h.word], h) }
        else if let h = hit, h.decoration >= 0 { onDecorationTap?(p.decorations[h.decoration], h) }
        else { onEmptyTap?() }
    }
    func doubleTap(_ pt: CGPoint) { if let cb = onDoubleTap { cb(hitAt(pt)) } else { resetView() } }
    func longPress(_ pt: CGPoint) {
        let hit = hitAt(pt)
        onLongPress?(hit)
        onLongPressAt?(pt, hit)
    }
    /// The reader's pan and zoom as the engine has it.
    var currentView: QvpView { QvpView(scale: Float(viewScale), offsetX: Float(viewOx), offsetY: Float(viewOy)) }
    /// Take what a gesture produced: the page is already laid out at the new size, and the view
    /// already holds the word the fingers were on.
    private func apply(_ c: QvpZoomChange) {
        let changed = c.zoom.step != zoom.step || c.zoom.zoom != zoom.zoom || c.zoom.mode != zoom.mode
        zoom = c.zoom
        if changed { onZoomChanged?(zoom) }
        viewScale = CGFloat(c.view.scale); viewOx = CGFloat(c.view.offsetX); viewOy = CGFloat(c.view.offsetY)
        // The engine laid the page out inside the call rather than through `relayout()`, so the
        // revision is bumped here too — it is the count of LAYOUTS, and a host overlay keying on
        // it must not be told a pinch left the geometry where it was.
        if c.relaid { placements.removeAll(); cache.clear(); layoutRevision &+= 1; layoutSeen = page?.currentLayout }
        invalidate()
    }
    /// One frame of a pinch. `magnification` is the whole gesture against where the fingers
    /// went down, and `focus` the point they went down at. The engine measures the gesture from
    /// its start: the control and the focal point the pinch began on, and the factor of the
    /// whole gesture. SwiftUI's `MagnifyGesture` reports no later focal point, so the fingers'
    /// drift, which the other page views pan the page by, is zero here.
    func pinch(_ magnification: CGFloat, at focus: CGPoint) {
        guard zoomEnabled, !selecting else { return }
        if !isPinching {
            springTask?.cancel(); springTask = nil; isPinching = true
            pinchZoom = zoom; pinchView = currentView; pinchFocalY = focus.y
        }
        guard let p = page, p.isOpen, zoomMode != .magnify else {
            // The printed page under a magnifying glass: the rows never move. The engine zooms
            // the view the pinch began on about the point it began at, with the settled page as
            // the floor and the host's ceiling above, and holds the result against the viewport.
            var v = pinchView.zoomAbout(focalX: Float(focus.x), focalY: Float(focus.y), factor: Float(magnification), min: Float(fitScale), max: Float(maxZoom))
            if let p = page { v = p.heldView(v, in: bounds) }
            viewScale = CGFloat(v.scale); viewOx = CGFloat(v.offsetX); viewOy = CGFloat(v.offsetY)
            return
        }
        // `pinchZoom` stays where the gesture began: the engine measures the fingers against
        // that, so a slow pinch walks the steps one at a time instead of running away. The view
        // is the one the last frame returned: a step committed earlier in this gesture moved the
        // page, and the engine finds the word under the fingers on the layout it has now.
        let c = p.zoomPinch(layoutSpec, pinchZoom, pinchView, factor: Float(magnification), focalX: Float(focus.x), focalY: Float(focus.y))
        pinchView = c.view
        // held against the viewport, as every pinch frame is
        apply(QvpZoomChange(zoom: c.zoom, view: p.heldView(c.view, in: bounds), relaid: c.relaid))
    }
    func pinchEnded() {
        isPinching = false
        // A reflowed page is a size the reader chose, not a peek: it stays until they change it.
        if zoomSpringsBack && zoomMode == .magnify { springBack() }
        // A page the host scrolls rests at the engine's fit, and a pinch lands there as a step
        // button does. Its last frame may have been held against a canvas the host had not yet
        // resized for the new layout, so the view is fitted once more now. A magnified peek is
        // the reader's own and stays.
        if hostScrolls, zoomMode != .magnify {
            let f = fittedView()
            viewScale = f.scale; fitScale = f.scale; viewOx = f.offsetX; viewOy = f.offsetY
        }
        // The pinch painted a band around the fingers; the page is painted whole once, now.
        if hostScrolls { invalidate() }
    }
    /// Ease from the released transform to the fitted one, one step per display frame or so.
    private func springBack() {
        let to = fittedView()
        let spring = QvpZoomSpring(from: (viewScale, viewOx, viewOy), to: to, start: now())
        fitScale = to.scale
        springTask?.cancel()
        springTask = Task { @MainActor [weak self] in
            while let self, !Task.isCancelled {
                let (v, done) = spring.value(at: self.now())
                self.viewScale = v.scale; self.viewOx = v.offsetX; self.viewOy = v.offsetY
                self.invalidate()
                if done { self.springTask = nil; return }
                try? await Task.sleep(nanoseconds: 8_000_000)
            }
        }
    }
    /// A reflowed page is the screen's own width: nothing to pan sideways, so it scrolls up and
    /// down only, and a sideways drag turns the page.
    private var isReflowed: Bool { page?.currentLayout?.reflowed ?? false }
    func pan(_ translation: CGSize) {
        guard zoomEnabled, !hostScrolls, !selecting, isZoomed || isReflowed, springTask == nil else { return }
        // a reflowed page is the screen's own width, so it is dragged up and down only
        let dx = isReflowed ? 0 : translation.width - lastDrag.width
        var v = currentView.pan(dx: Float(dx), dy: Float(translation.height - lastDrag.height))
        lastDrag = translation
        // The engine holds the page against the viewport, so no drag opens a blank strip beside it.
        if let p = page { v = p.heldView(v, in: bounds) }
        viewOx = CGFloat(v.offsetX); viewOy = CGFloat(v.offsetY)
        invalidate()
    }
    /// A sideways drag turns the page whether or not the reader has zoomed in: a reflowed page
    /// has nothing to pan sideways, so the gesture is free to mean this.
    func panEnded(_ t: CGSize, velocity v: CGSize) {
        lastDrag = .zero
        guard !isZoomed || isReflowed, !selecting, onSwipe != nil else { return }
        if let dir = QvpViewPolicy.swipeDirection(translation: t, velocity: v) { onSwipe?(dir) }
    }
    func selectTo(_ pt: CGPoint) {
        guard selectionEnabled, let p = page else { return }
        if !selecting {
            guard let h = hitAt(pt), h.word >= 0 else { return }
            selecting = true; selAnchor = h.word
            bandOn(p); p.select(h.word, h.word); paintSelection()
        } else if let h = hitAt(pt, QvpHitOptions()), h.word >= 0 {
            p.select(selAnchor, h.word); paintSelection()
        }
    }
    func selectEnded() { selecting = false }
    /// The words `onSelectionChanged` was last told of.
    @ObservationIgnored private var told: [Int] = []
    private func tellSelection(_ words: [Int]) {
        guard words != told else { return }
        told = words
        onSelectionChanged?(words)
    }
    /// Give the page the view's band, which the engine then keeps on the selection.
    private func bandOn(_ p: QvpPage) {
        guard bandColor != selectionBand else { return }
        p.selectionBand(QvpHighlightStyle(mode: .band, band: selectionBand, padX: QvpDefaults.SELECTION_PAD_X, layer: QvpLayer.SELECTION))
        bandColor = selectionBand
    }
    private func paintSelection() {
        guard let p = page, p.isOpen else { return }
        tellSelection(p.selection()); invalidate()
    }

    // ── frame (called from the Canvas renderer) ──
    /// One frame. `slice` is this canvas's part of the page when the page is drawn as a stack
    /// of canvases (`QvpPageCanvas.slices`): the ink band is then that slice, cached in the
    /// slice's own slot, and the context arrives translated so the slice's top is y = 0. A pinch
    /// keeps painting its two boxes around the fingers whichever canvas asks — that band is what
    /// keeps a pinch from repainting the whole page at every step the fingers cross.
    func draw(in ctx: GraphicsContext, size: CGSize, displayScale: CGFloat,
              slice: (index: Int, top: CGFloat, height: CGFloat)? = nil, frame: Date? = nil) {
        guard let p = page, p.isOpen else { return }
        if p.currentLayout == nil { relayout() }
        guard let l = p.currentLayout else { return }
        let inputs = frameInputs(p, frame: frame)
        // the surround of an enlarged page leaves or comes back, the text growing about the middle
        // of the view
        let fade = surround.frame(p, layout: l, size: bounds, viewScale: viewScale, at: transform(.identity), nowMs: now() * 1000)
        let moving = inputs.moving || fade != nil
        let paths = p.buildPaths()
        let styled = inputs.styled
        let styledSet = inputs.styledSet
        let ink = p.defaultInk
        // Up, like the band's height: truncated, a width a hair under a whole pixel lost that
        // pixel, and the bitmap came out one column short of the canvas it is drawn across.
        let W = Int((size.width * displayScale).rounded(.up))
        // The styled set is not in the key: the cache entry keeps it, so a reveal can add to the
        // image rather than start it again (`BaseCache`).
        var hasher = Hasher(); hasher.combine(l.lineDy)
        // The cached ink is a band of the page, not the screen, so a drag inside it is one blit
        // and nothing is drawn again. A slice's band is the slice, in page points: the canvas
        // shows page row `y - viewOy` at canvas row `y`.
        let sliced = isPinching ? nil : slice
        let slot = sliced?.index ?? 0
        let (top, bandH) = sliced.map { ($0.top - viewOy, $0.height) } ?? band(displayScale: displayScale)
        let band = layoutBand(top: top, height: bandH)
        let bandPx = Int((bandH * displayScale).rounded(.up))
        let key = "\(viewScale)|\(viewOx)|\(top)|\(ink)|\(l.lineSpacing)|\(l.scale)|\(hasher.finalize())|\(W)x\(bandPx)|\(zoom.zoom)|\(l.rows)|\(inputs.drawRevision)"

        if let paper = paperColor {
            ctx.fill(Path(p.paperRect(l, scale: viewScale, ox: viewOx, oy: viewOy)),
                     with: .color(color(paper)))
        }
        // during a fade the surround goes behind, and everything of the text over it, as one layer
        let center = CGPoint(x: bounds.width / 2, y: bounds.height / 2)
        var text = ctx
        if let fade {
            ctx.withCGContext { surround.paintSurround(fade, in: $0, center: center) }
            text.opacity = fade.ink
            text.concatenate(qvpScale(fade.grown, about: center))
        }
        text.drawLayer { layer in
        let ctx = layer
        // the ornament layer, behind everything but the paper, under the ink's own transform
        if fade != nil {
            ctx.withCGContext { p.paintOrnaments(in: $0, withSurround: false) { self.transform($0) } }
        } else if W > 0, bandPx > 0,
           let layer = ornaments.image(p, slot: slot, key: "\(viewScale)|\(viewOx)|\(top)", width: W, height: bandPx, scale: displayScale,
                                       transform: { self.transform($0, offsetY: -top) }) {
            ctx.draw(Image(decorative: layer, scale: displayScale),
                     in: CGRect(x: 0, y: viewOy + top,
                                width: CGFloat(layer.width) / displayScale, height: CGFloat(layer.height) / displayScale))
        }
        let bands = inputs.bands
        drawBoxes(ctx, bands)

        var img: CGImage?
        if W > 0, bandPx > 0, let q = drawListNow(band: band, revision: inputs.drawRevision) {
            let t0 = now()
            if let entry = cache.entry(slot: slot), entry.key == key,
               entry.image.width == W, entry.image.height == bandPx, styledSet.isSubset(of: entry.styled) {
                if entry.styled == styledSet {
                    img = entry.image
                } else {
                    // Only a reveal: the paths that left the styled set join the ink in hand. Same
                    // colour over the same transparent ground, so the order they land in does not
                    // change the pixels beyond a rounding step.
                    let revealed = entry.styled.subtracting(styledSet)
                    let joining = q.draws.filter { revealed.contains($0.path) }
                    img = joining.isEmpty ? entry.image
                        : rasterizeBase(W: W, bandPx: bandPx, displayScale: displayScale, over: entry.image,
                                        draws: joining, q: q, paths: paths, page: p, ink: ink, top: top)
                    if let img { cache.store(img, key: key, styled: styledSet, slot: slot) }
                    lastBaseMs = (now() - t0) * 1000; lastBasePaths = joining.count
                }
            }
            if img == nil {
                img = rasterizeBase(W: W, bandPx: bandPx, displayScale: displayScale, over: nil,
                                    draws: q.draws.filter { !styledSet.contains($0.path) },
                                    q: q, paths: paths, page: p, ink: ink, top: top)
                if let img { cache.store(img, key: key, styled: styledSet, slot: slot) }
                lastBaseMs = (now() - t0) * 1000
                lastBasePaths = q.draws.count - q.draws.filter { styledSet.contains($0.path) }.count
            }
        }
        if let img {
            // At the bitmap's own size, never stretched to the band: the bitmap is whole pixels,
            // rounded up, and one drawn a fraction of a pixel away from its size is resampled —
            // every row down the band a blend of two, the softness this canvas exists to avoid.
            ctx.draw(Image(decorative: img, scale: displayScale),
                     in: CGRect(x: 0, y: viewOy + top,
                                width: CGFloat(img.width) / displayScale, height: CGFloat(img.height) / displayScale))
        }
        let t1 = now()
        if let q = drawListNow(band: band, revision: inputs.drawRevision) {
            let colors = inputs.colors
            var cur = -1
            let filler = QvpInkFiller { path, col, evenOdd in
                var c = ctx
                c.concatenate(self.transform(q, cur))
                c.fill(Path(path), with: .color(self.color(col ?? 0)), style: FillStyle(eoFill: evenOdd))
            }
            for d in q.draws {
                guard let col = colors[d.path], col & 0xff != 0 else { continue }
                if d.placement != cur { filler.flush(); cur = d.placement }
                filler.add(p, d.path, paths[d.path], col)
            }
            filler.flush()
        }
        drawBoxes(ctx, inputs.masks)
        lastOverlayMs = (now() - t1) * 1000; lastOverlayPaths = styled.count; lastBands = bands.count
        }
        if moving != animating {
            // Ask the engine again at the hop rather than trusting this frame: a transition begun
            // in between must not be paused by a stale "finished".
            Task { @MainActor [weak self] in if let self, self.syncAnimating() { self.revision &+= 1 } }
        }
    }
    /// A band of the page's default ink as a bitmap: `draws` filled in the ink colour, on a clear
    /// ground or over `base`, a bitmap of the same band this adds to. `base` is copied in pixel
    /// for pixel — no resampling, no blending — so what was drawn stays exactly as it was.
    private func rasterizeBase(W: Int, bandPx: Int, displayScale: CGFloat, over base: CGImage?,
                               draws: [QvpDraw], q: DrawList, paths: [CGPath], page p: QvpPage,
                               ink: UInt32, top: CGFloat) -> CGImage? {
        let cs = CGColorSpaceCreateDeviceRGB()
        guard let bc = CGContext(data: nil, width: W, height: bandPx, bitsPerComponent: 8, bytesPerRow: 0, space: cs,
                                 bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)
        else { return nil }
        if let base {
            bc.interpolationQuality = .none; bc.setBlendMode(.copy)
            bc.draw(base, in: CGRect(x: 0, y: 0, width: W, height: bandPx))
            bc.setBlendMode(.normal)
        }
        // flip to y-down page space so `makeImage()` comes out upright
        bc.translateBy(x: 0, y: CGFloat(bandPx)); bc.scaleBy(x: displayScale, y: -displayScale)
        bc.setFillColor(QvpColor.cgColor(ink))
        bc.setAllowsAntialiasing(true); bc.setShouldAntialias(true)
        var cur = -1
        let filler = QvpInkFiller { path, _, evenOdd in bc.addPath(path); bc.fillPath(using: evenOdd ? .evenOdd : .winding) }
        for d in draws {
            // one state per placement, not per path: the list runs in that order
            // the band is drawn under its own vertical offset: its top row is `top`
            if d.placement != cur { filler.flush(); if cur >= 0 { bc.restoreGState() }; bc.saveGState(); bc.concatenate(transform(q, d.placement, offsetY: -top)); cur = d.placement }
            filler.add(p, d.path, paths[d.path], nil)
        }
        filler.flush()
        if cur >= 0 { bc.restoreGState() }
        return bc.makeImage()
    }
    private func drawBoxes(_ ctx: GraphicsContext, _ boxes: [QvpBox]) {
        if boxes.isEmpty { return }
        var c = ctx
        c.concatenate(CGAffineTransform(a: viewScale, b: 0, c: 0, d: viewScale, tx: viewOx, ty: viewOy))
        var path = Path(), curColor: UInt32 = 0, curId = Int.min
        func flush() { if !path.isEmpty { c.fill(path, with: .color(color(curColor))) }; path = Path() }
        for b in boxes {
            if b.id != curId || b.color != curColor { flush(); curId = b.id; curColor = b.color }
            let r = CGRect(x: CGFloat(b.x0), y: CGFloat(b.y0), width: CGFloat(b.x1 - b.x0), height: CGFloat(b.y1 - b.y0))
            if b.radius > 0 { path.addRoundedRect(in: r, cornerSize: CGSize(width: CGFloat(b.radius), height: CGFloat(b.radius))) }
            else { path.addRect(r) }
        }
        flush()
    }
    private func color(_ rgba: UInt32) -> Color {
        let c = QvpColor.components(rgba)
        return Color(red: c.r, green: c.g, blue: c.b, opacity: c.a)
    }
    private func now() -> Double { Double(DispatchTime.now().uptimeNanoseconds) / 1e9 }
}

/// SwiftUI canvas over a `QvpCanvasController`. Give it a size (it fills what it is given),
/// set `controller.page`, and wire the controller's callbacks.
@available(iOS 17.0, macOS 14.0, *)
public struct QvpPageCanvas: View {
    @Bindable private var controller: QvpCanvasController
    @Environment(\.displayScale) private var displayScale
    /// The order in which SwiftUI created this canvas. The controller ignores sizes from a canvas
    /// that a newer canvas replaced.
    @State private var order = QvpCanvasOrder.next()

    public init(controller: QvpCanvasController) { self.controller = controller }

    /// The tallest a canvas may be, in device pixels. Core Animation rasterizes a layer past this
    /// to fit and stretches it back on screen, so everything on it goes soft — a surah name reads
    /// as bold. A page reflowed to its top step on a phone is ~8,500 px tall. Measured on an
    /// iPhone 17 Pro: a page at 8,228 px blurred, one at 8,181 px did not.
    static let maxLayerPixels: CGFloat = 8192
    /// The page cut into canvases no taller than `maxLayerPixels` — near equal, so none sits at
    /// the limit. One slice, the page itself, for any page that fits.
    ///
    /// Every cut is on a whole device pixel. SwiftUI lays each canvas on the pixel grid, while a
    /// canvas draws its slice from the exact `top`: a cut between two pixels drew the canvas
    /// below up to half a pixel off the one above — a step in every stroke crossing the seam.
    /// Each cut is rounded UP: a slice stays within a pixel of its share, and a whole number of
    /// pixels under one more than a share that is itself at most the limit never crosses it.
    static func slices(height: CGFloat, displayScale: CGFloat) -> [(top: CGFloat, height: CGFloat)] {
        let scale = max(displayScale, 1)
        let maxPoints = maxLayerPixels / scale
        guard height > maxPoints else { return [(top: 0, height: height)] }
        let n = Int((height / maxPoints).rounded(.up))
        let cuts = (0...n).map { i -> CGFloat in
            i == 0 ? 0 : i == n ? height : (height * CGFloat(i) / CGFloat(n) * scale).rounded(.up) / scale
        }
        return (0..<n).map { (top: cuts[$0], height: cuts[$0 + 1] - cuts[$0]) }
    }

    public var body: some View {
        // read the observable state the renderer depends on, so the canvas redraws on it
        let _ = controller.revision
        let _ = controller.viewScale; let _ = controller.viewOx; let _ = controller.viewOy
        GeometryReader { geo in
            // A page taller than a layer may be is drawn as a stack of canvases, each drawing
            // the same frame translated to its own slice; one canvas, the page, otherwise.
            let slices = Self.slices(height: geo.size.height, displayScale: displayScale)
            TimelineView(.animation(minimumInterval: nil, paused: !controller.animating)) { timeline in
                VStack(spacing: 0) {
                    ForEach(slices.indices, id: \.self) { i in
                        let slice = slices[i]
                        Canvas(opaque: false, rendersAsynchronously: false) { ctx, size in
                            // The renderer reads the frame's date so every timeline tick is a different
                            // canvas to SwiftUI. A renderer that captured only the controller looked
                            // unchanged tick to tick, and on device a running transition drew no frames.
                            _ = timeline.date
                            var c = ctx
                            c.translateBy(x: 0, y: -slice.top)
                            // Each canvas paints only its own rows. The frame fills paper,
                            // highlights and masks for the whole page, and a Canvas is clipped to
                            // its frame on screen but not in an `ImageRenderer` snapshot, where the
                            // canvas below would paint its paper over the ink of the one above.
                            if slices.count > 1 {
                                c.clip(to: Path(CGRect(x: 0, y: slice.top, width: size.width, height: slice.height)))
                            }
                            controller.draw(in: c, size: CGSize(width: size.width, height: geo.size.height),
                                            displayScale: displayScale,
                                            slice: slices.count > 1 ? (index: i, top: slice.top, height: slice.height) : nil,
                                            frame: timeline.date)
                        }
                        .frame(height: slice.height)
                    }
                }
            }
            // `invalidate()` is this view's setNeedsDisplay(). Engine calls the controller cannot
            // see (mask, reveal, style) leave SwiftUI nothing to diff, and on iOS a bumped revision
            // alone did not repaint a canvas whose timeline was paused. A new identity per revision
            // always repaints; `.identity` keeps the swap from fading inside an animated transaction.
            .id(controller.revision)
            .transition(.identity)
        }
        // The size comes from the GeometryReader. Its identity does not change. The view inside
        // gets a new identity at each redraw, so a size change in the same update did not reach
        // its onAppear or its onChange, and the page kept the layout of its old size.
        .onGeometryChange(for: CGSize.self) { $0.size } action: { controller.setBounds($0, fromCanvas: order) }
        .contentShape(Rectangle())
        .accessibilityElement()
        .accessibilityLabel(Text(controller.page.flatMap { $0.isOpen ? $0.pageLabel(controller.labelLanguage, atlas: controller.labelAtlas) : nil } ?? ""))
        .accessibilityAddTraits(.isImage)
        .gesture(SpatialTapGesture(count: 2).onEnded { v in controller.doubleTap(v.location) }
            .exclusively(before: SpatialTapGesture().onEnded { v in controller.tap(v.location) }))
        .gesture(MagnifyGesture()
            .onChanged { v in controller.pinch(v.magnification, at: v.startLocation) }
            .onEnded { _ in controller.pinchEnded() },
                 including: controller.zoomEnabled ? .all : .subviews)
        // detached at the fitted size when `onSwipe` is nil, so an enclosing pager keeps its swipe
        .highPriorityGesture(DragGesture(minimumDistance: 12)
            .onChanged { v in controller.pan(v.translation) }
            .onEnded { v in controller.panEnded(v.translation, velocity: v.velocity) },
                             including: !controller.hostScrolls && (controller.isZoomed || controller.onSwipe != nil) ? .all : .subviews)
        .gesture(LongPressGesture(minimumDuration: 0.35)
            .sequenced(before: DragGesture(minimumDistance: 0))
            .onChanged { v in if case .second(true, let drag) = v, let d = drag { controller.selectTo(d.location) } }
            .onEnded { _ in controller.selectEnded() },
                 including: controller.selectionEnabled ? .all : .subviews)
        .modifier(QvpLongPressAttachment(controller: controller))
    }
}

/// Gives each canvas a number that increases in the order SwiftUI creates them.
@MainActor
enum QvpCanvasOrder {
    private static var last = 0
    static func next() -> Int {
        last += 1
        return last
    }
}

/// Attaches the long-press recognizer only when a host asked for the callback and
/// selection does not own the gesture.
@available(iOS 17.0, macOS 14.0, *)
private struct QvpLongPressAttachment: ViewModifier {
    let controller: QvpCanvasController

    func body(content: Content) -> some View {
        #if canImport(UIKit)
        if #available(iOS 18.0, *), controller.onLongPress != nil || controller.onLongPressAt != nil, !controller.selectionEnabled {
            content.gesture(QvpLongPressRecognizer(duration: controller.longPressDuration) { controller.longPress($0) })
        } else {
            content
        }
        #else
        content
        #endif
    }
}

#if canImport(UIKit)
/// UIKit's long-press: it knows where the finger is at recognition (SwiftUI's
/// `LongPressGesture` does not) and fails on movement, so a pager's pan is never taken.
@available(iOS 18.0, *)
private struct QvpLongPressRecognizer: UIGestureRecognizerRepresentable {
    let duration: Double
    let action: (CGPoint) -> Void

    func makeUIGestureRecognizer(context: Context) -> UILongPressGestureRecognizer {
        let recognizer = UILongPressGestureRecognizer()
        recognizer.minimumPressDuration = duration
        return recognizer
    }

    func updateUIGestureRecognizer(_ recognizer: UILongPressGestureRecognizer, context: Context) {
        recognizer.minimumPressDuration = duration
    }

    func handleUIGestureRecognizerAction(_ recognizer: UILongPressGestureRecognizer, context: Context) {
        guard recognizer.state == .began else { return }
        action(context.converter.localLocation)
    }
}
#endif
#endif
