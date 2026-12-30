// Mushaf Vector Reader — iOS demo model. Every visual state is engine state; the view only paints.
// A port of packages/android/demo MainActivity.kt over QvpKit.
import SwiftUI
import UIKit
import QvpKit

struct ThemeSpec { let ink: UInt32; let paper: UInt32; let bg: UInt32 }

@MainActor
final class DemoModel: ObservableObject {
    /// The whole mushaf: Demo/pages holds all 604 pages (see Demo/sync-pages.sh).
    static let pages = 1...604
    static let themes: [String: ThemeSpec] = [
        "light": ThemeSpec(ink: 0x231f20ff, paper: 0xffffffff, bg: 0xf6f1e7ff),
        "sepia": ThemeSpec(ink: 0x3b2a14ff, paper: 0xf3e7cfff, bg: 0xe9dcc3ff),
        "dark": ThemeSpec(ink: 0xe8e4dcff, paper: 0x1e2126ff, bg: 0x15171bff),
    ]

    let view = QvpPageView()
    private(set) var page: QvpPage?
    private(set) var atlas: QvpAtlas?
    /// The ornament set beside the pages (ornaments.qvo), when the sync script found one.
    private(set) var ornaments: QvpOrnaments?
    /// The one tajweed scheme the app ships (dar-al-maarifa.qtd), when the sync script found it.
    private(set) var tajweedScheme: QvpTajweed?

    @Published var pageNo = 1
    @Published var pageField = "1"
    @Published var gotoField = ""
    @Published var searchField = "" { didSet { if searchField != oldValue { runSearch() } } }
    @Published var results: [QvpMatch] = []
    @Published var searchedEmpty = false
    @Published var title = ""
    @Published var subtitle = ""
    @Published var hlModeIdx = 0 { didSet { if hlModeIdx != oldValue, selWordIdx >= 0 { let i = selWordIdx; selWordIdx = -1; selectWord(i) } } }
    @Published var hlMs: Double = 250
    @Published var playing = false { didSet { if playing != oldValue { playing ? startPlay() : stopPlay() } } }
    @Published var markColours = false { didSet { if markColours != oldValue { toggleTajweed(markColours) } } }
    @Published var hideMarks = false { didSet { if hideMarks != oldValue { toggleHideMarks(hideMarks) } } }
    @Published var goldAyahMarks = false { didSet { if goldAyahMarks != oldValue { toggleAyahMarks(goldAyahMarks) } } }
    @Published var theme = "light" { didSet { if theme != oldValue { applyTheme() } } }
    @Published var maskModeIdx = 0
    @Published var revealOn = false { didSet { if revealOn != oldValue { toggleReveal(revealOn) } } }
    @Published var revealPos: Double = 0 { didSet { if revealOn, let p = page { p.revealGoto(Int(revealPos)); revealVal = "\(Int(revealPos) + 1)/\(p.revealStepCount())"; view.setNeedsDisplay() } } }
    @Published var revealMax: Double = 1
    @Published var revealVal = ""
    @Published var lineSpacing: Double = 100 { didSet { if lineSpacing != oldValue { fillHeight = false; view.lineSpacing = Float(lineSpacing / 100); view.relayout(); view.resetView(); hud() } } }
    @Published var padTop: Double = 12 { didSet { if padTop != oldValue { view.padTop = CGFloat(padTop); view.relayout(); view.resetView(); hud() } } }
    @Published var padBottom: Double = 12 { didSet { if padBottom != oldValue { view.padBottom = CGFloat(padBottom); view.relayout(); view.resetView(); hud() } } }
    @Published var fillHeight = true { didSet { if fillHeight != oldValue { if fillHeight { controlsShown = false }; view.fillHeight = fillHeight; view.relayout(); view.resetView(); hud() } } }
    /// What a pinch does to the page: 0 steps and reflows, 1 reflows freely, 2 magnifies the
    /// print. The engine owns the behaviour; this only picks which.
    @Published var zoomModeIdx = 0 { didSet { if zoomModeIdx != oldValue { view.zoomMode = [.stepped, .continuous, .magnify][zoomModeIdx]; hud() } } }
    /// The size the reader is at, as a step of the page's own control: 0 is the printed page.
    @Published var zoomStep = 0 { didSet { if zoomStep != oldValue { view.zoomToStep(zoomStep); hud() } } }
    /// The zoom steps this page offers, so a control knows how many positions it has.
    var zoomSteps: [Float] { view.zoomSteps }
    /// While `fillHeight` is on the bars are hidden; this brings them back until the reader hides them again.
    @Published var controlsShown = false
    @Published var meta = ""
    @Published var hudText = ""
    @Published var toast: String?
    /// Page-flip animation: a snapshot of the page that slides away while the new page is already drawn beneath.
    @Published var flipImage: UIImage?
    @Published var flipOffset: CGFloat = 0

    // ── dress: another mushaf's ornaments, and labels around the page (docs/EXAMPLE-APP.md,
    // feature 13). The engine places everything; the panel only says which, and the readout is
    // the engine's. -1 is "as printed": no border, and the lettering that goes with the border. ──
    @Published var dressAyahMark = -1 { didSet { if dressAyahMark != oldValue { dressColors = []; dressMarkScale = 0; applyDress() } } }
    @Published var dressSurahHeader = -1 { didSet { if dressSurahHeader != oldValue { dressColors = []; applyDress() } } }
    @Published var dressPageFrame = -1 { didSet { if dressPageFrame != oldValue { dressColors = []; applyDress() } } }
    /// -1 is the plain medallion behind the words of a margin mark.
    @Published var dressMarginFrame = -1 { didSet { if dressMarginFrame != oldValue { dressColors = []; applyDress() } } }
    @Published var dressLabels: Set<DressLabel> = [] { didSet { if dressLabels != oldValue { applyDress() } } }
    @Published var dressLettering = -1 { didSet { if dressLettering != oldValue { applyDress() } } }
    @Published var dressGap = Double(QvpDefaults.BORDER_GAP) { didSet { if dressGap != oldValue { applyDress() } } }
    @Published var dressBandGap: Double = 0 { didSet { if dressBandGap != oldValue { applyDress() } } }
    /// 0 is the design's own size.
    @Published var dressMarkScale: Double = 0 { didSet { if dressMarkScale != oldValue { applyDress() } } }
    /// 0 leaves the border's size to the engine.
    @Published var dressFrameScale: Double = 0 { didSet { if dressFrameScale != oldValue { applyDress() } } }
    @Published var dressLabelScale: Double = 1 { didSet { if dressLabelScale != oldValue { applyDress() } } }
    @Published var dressLineArt: Set<OrnamentKind> = [] { didSet { if dressLineArt != oldValue { dressColors = []; applyDress() } } }
    @Published var dressColors: [OrnamentColor] = [] { didSet { if dressColors != oldValue { applyDress() } } }
    @Published var dressReadout = ""
    /// True while one pick sets several of the knobs above: the dress is applied once, after.
    private var dressBatching = false

    // ── letters: the letter layer NNN.qvl beside the page (docs/EXAMPLE-APP.md, feature 12) ──
    static let letterColors: [UInt32] = [0xc62828ff, 0x1a73e8ff, 0x0a7d32ff, 0xef6c00ff]
    static let noLetterLayer = "no letter layer for this page"
    /// What a tap on the page takes: 0 a word, 1 a letter, 2 a mark.
    @Published var letterTarget = 0
    @Published var letterColorIdx = 0
    @Published var letterEveryMatch = false
    /// True when the engine took the page's letter layer. Without one the letter controls are disabled.
    @Published var lettersOn = false
    /// The last letter hit, as text.
    @Published var letterInfo = DemoModel.noLetterLayer
    /// The handles of the letter rules, so "clear letters" removes only these.
    private var letterRules: [Int] = []
    private var letterTapper: LetterTapper?
    /// A tap goes to the letter hit test, not to the word hit test.
    private var letterTapsOn: Bool { lettersOn && letterTarget != 0 }

    // ── tajweed: a printed mushaf's colours on the letters. The engine picks the letters and
    // their colours; the example only says which legend entries are on. ──
    /// On by default when the scheme is bundled. The colours need the page's letter layer.
    @Published var tajweedOn = false { didSet { if tajweedOn != oldValue { applyTajweed() } } }
    /// One switch per entry of the scheme's legend.
    @Published var tajweedLegendOn: [Bool] = [] { didSet { if tajweedLegendOn != oldValue { applyTajweed() } } }
    /// The handles of the tajweed rules on this page.
    private var tajweedHandles: [Int] = []

    private var loadMs = 0.0, pageBytes = 0
    private var selWordIdx = -1, selAyah: (Int, Int)?
    private var hlSel = 0, hlAyah = 0, hlSearch = 0, hlPlay = 0
    private var tajweed = 0, hideMarksH = 0, ayahMarksH = 0
    private var playIdx = 0
    private var playTimer: Timer?, hudTimer: Timer?, toastTimer: Timer?
    private var hlMode: HighlightMode { [.both, .band, .ink][hlModeIdx] }
    var themeSpec: ThemeSpec { Self.themes[theme]! }
    var bgColor: Color { Color(uiColor: UIColor(rgba: themeSpec.bg)) }

    init() {
        if let u = Bundle.main.url(forResource: "atlas", withExtension: "qva", subdirectory: "pages"), let d = try? Data(contentsOf: u) { atlas = try? QvpAtlas(bytes: d) }
        if let u = Bundle.main.url(forResource: "ornaments", withExtension: "qvo", subdirectory: "pages") { ornaments = try? QvpOrnaments(path: u.path) }
        // the scheme is optional: with none the Tajweed control is disabled
        if let u = Bundle.main.url(forResource: "dar-al-maarifa", withExtension: "qtd", subdirectory: "pages") { tajweedScheme = try? QvpTajweed(path: u.path) }
        if let t = tajweedScheme { tajweedLegendOn = Array(repeating: true, count: t.legend.count); tajweedOn = true }
        view.padTop = 12; view.padBottom = 12; view.padSide = 8; view.fillHeight = true
        view.onSwipe = { [weak self] dir in self?.flip(dir) }   // mushaf order: finger right → next page
        view.isAccessibilityElement = true; view.accessibilityIdentifier = "qvpPage"; view.accessibilityLabel = "mushaf page"
        view.selectionEnabled = false                       // a reader: tap highlights, no text selection
        view.onWordTap = { [weak self] w, _ in if self?.letterTapsOn == false { self?.selectWord(w.index) } }
        view.onDecorationTap = { [weak self] d, _ in if d.ayah != 0, self?.letterTapsOn == false { self?.selectAyah(d.surah, d.ayah) } }
        view.onEmptyTap = { [weak self] in if self?.letterTapsOn == false { self?.selectWord(-1) } }
        view.onLongPressAt = { [weak self] pt, _ in self?.showTajweedClass(at: pt) }
        let tapper = LetterTapper { [weak self] pt in self?.tapLetter(pt) }
        tapper.attach(to: view)
        letterTapper = tapper
        applyTheme()
        loadPage(Self.pages.lowerBound)
        hudTimer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in Task { @MainActor in self?.hud() } }
        applyLaunchArguments()
    }
    /// Scripted states for screenshots / QA, e.g. `-qvpPage 582 -qvpSearch الله -qvpWord 5 -qvpTheme dark -qvpMarks 1`.
    /// `-qvpFill 0` turns fill-screen off; `-qvpControls 1` starts with the bars visible in fill-screen mode.
    /// `-qvpPinch 0|1|2` picks steps / free / magnify; `-qvpZoom 2` opens at that zoom step;
    /// `-qvpScroll 900` scrolls that many points down a reflowed page; `-qvpTurns 6` turns
    /// that many pages forward, to check what a page turn keeps. `-qvpLetters 1|2` makes a tap
    /// take a letter or a mark, when the page has a letter layer. `-qvpTajweed 0` starts with the
    /// tajweed colours off. `-qvpDress duri-kfgqpc-1443 -qvpLabels surah_name,juz,page_number` opens
    /// in a border with those labels, `-qvpLineArt 1` as line art.
    private func applyLaunchArguments() {
        let d = UserDefaults.standard
        if let t = d.string(forKey: "qvpTheme"), Self.themes[t] != nil { theme = t }
        if let n = d.string(forKey: "qvpPage").flatMap(Int.init) { loadPage(n) }
        if let g = d.string(forKey: "qvpGoto") { gotoField = g; goto() }
        if let s = d.string(forKey: "qvpSearch") { searchField = s }
        if let a = d.string(forKey: "qvpAyah") { let g = a.split(separator: ":").compactMap { Int($0) }; if g.count == 2 { selectAyah(g[0], g[1]) } }
        if let w = d.string(forKey: "qvpWord").flatMap(Int.init) { selectWord(w) }
        if d.bool(forKey: "qvpMarks") { markColours = true }
        if d.object(forKey: "qvpTajweed") != nil { tajweedOn = d.bool(forKey: "qvpTajweed") && tajweedScheme != nil }
        if d.bool(forKey: "qvpGold") { goldAyahMarks = true }
        if d.bool(forKey: "qvpMask") { maskModeIdx = 1; maskAyah() }
        if d.object(forKey: "qvpFill") != nil { fillHeight = d.bool(forKey: "qvpFill") }
        if let m = d.string(forKey: "qvpPinch").flatMap(Int.init) { zoomModeIdx = min(max(m, 0), 2) }
        if let z = d.string(forKey: "qvpZoom").flatMap(Int.init) { zoomStep = z }
        if let t = d.string(forKey: "qvpTurns").flatMap(Int.init), t > 0 {
            for i in 1...t {
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.35 * Double(i)) { [weak self] in self?.stepPage(1) }
            }
        }
        if let y = d.string(forKey: "qvpScroll").flatMap(Double.init) {
            DispatchQueue.main.async { [weak self] in self?.view.scroll(by: -CGFloat(y)) }
        }
        if d.bool(forKey: "qvpControls") { controlsShown = true }
        if let s = d.string(forKey: "qvpDress") { dressStyle = s }
        if let l = d.string(forKey: "qvpLabels") { dressLabels = Set(l.split(separator: ",").compactMap { n in DressLabel.allCases.first { $0.name == n } }) }
        if let t = d.string(forKey: "qvpLetters").flatMap(Int.init), lettersOn { letterTarget = min(max(t, 0), 2) }
        if d.bool(forKey: "qvpLineArt") { dressLineArt = Set(OrnamentKind.allCases) }
    }

    // ── navigation ──
    /// Slide the current page out (+1 = to the right, the next page in a right-to-left book) and load the neighbour.
    func flip(_ dir: Int) {
        guard Self.pages.contains(pageNo + dir) else { showToast(dir > 0 ? "Last page of the mushaf" : "First page of the mushaf"); return }
        let r = UIGraphicsImageRenderer(bounds: view.bounds)
        flipImage = r.image { _ in view.drawHierarchy(in: view.bounds, afterScreenUpdates: false) }
        flipOffset = 0
        loadPage(pageNo + dir)
        withAnimation(.easeInOut(duration: 0.28)) { flipOffset = CGFloat(dir) * view.bounds.width }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { [weak self] in self?.flipImage = nil; self?.flipOffset = 0 }
    }
    func stepPage(_ dir: Int) { if Self.pages.contains(pageNo + dir) { loadPage(pageNo + dir) } }
    func gotoPageField() { if let n = Int(pageField.trimmingCharacters(in: .whitespaces)) { loadPage(n) } }
    func goto() {
        guard let a = atlas else { return }
        let s = gotoField.trimmingCharacters(in: .whitespaces)
        if let m = s.range(of: "^(\\d+):(\\d+)", options: .regularExpression) {
            let g = s[m].split(separator: ":").compactMap { Int($0) }
            if g.count == 2, let pg = a.pageOf(g[0], g[1]) { loadPage(pg); selectAyah(g[0], g[1]) }
            return
        }
        if let m = s.range(of: "^juz\\s*(\\d+)", options: [.regularExpression, .caseInsensitive]) {
            if let n = Int(s[m].filter { $0.isNumber }), let j = a.juz(n) { loadPage(j.page) }
            return
        }
        if let su = a.searchSurahs(s).first { loadPage(su.page) }
    }
    func loadPage(_ n: Int) {
        let target = Swift.min(Swift.max(n, Self.pages.lowerBound), Self.pages.upperBound)
        guard let next = ready.removeValue(forKey: target) ?? open(target) else { showToast("no page \(target) in the app bundle — run Demo/sync-pages.sh"); return }
        let p = next.page
        loadMs = next.loadMs; pageBytes = next.byteCount
        stopPlay(); playing = false; page?.close(); page = p; pageNo = target
        pageField = "\(target)"
        selWordIdx = -1; selAyah = nil; hlSel = 0; hlAyah = 0; hlSearch = 0; hlPlay = 0
        tajweed = 0; hideMarksH = 0; ayahMarksH = 0; markColours = false; hideMarks = false; goldAyahMarks = false; revealOn = false
        letterRules = []; lettersOn = next.hasLetters; letterInfo = next.hasLetters ? "" : Self.noLetterLayer
        if !next.hasLetters { letterTarget = 0 }
        tajweedHandles = next.tajweedHandles
        view.page = p
        showDress()
        announce(); showMeta(); showTitle(); runSearch(); hud()
        prepareNeighbours()
    }
    /// A page of the bundle with everything the reader has chosen for every page.
    private struct ReadyPage { let page: QvpPage, loadMs: Double, byteCount: Int, hasLetters: Bool, tajweedHandles: [Int] }
    private func open(_ n: Int) -> ReadyPage? {
        let name = String(format: "%03d", n)
        let file = { (name: String, type: String) in Bundle.main.url(forResource: name, withExtension: type, subdirectory: "pages").flatMap { try? Data(contentsOf: $0) } }
        guard let bytes = file(name, "qvp") else { return nil }
        let t0 = CACurrentMediaTime()
        guard let p = try? QvpPage(bytes: bytes) else { return nil }
        _ = p.buildPaths()
        let ms = (CACurrentMediaTime() - t0) * 1000
        if let words = file("\(name).words", "json") { _ = p.attachWords(words) }
        // the letter layer is optional: with none, or one the engine refuses, the letter controls are disabled
        let hasLetters = file(name, "qvl").map { p.attachLetters($0) } ?? false
        p.setDefaultColor(themeSpec.ink)
        let handles = addTajweed(p, transitionMs: 0)
        dress(p)
        return ReadyPage(page: p, loadMs: ms, byteCount: bytes.count, hasLetters: hasLetters, tajweedHandles: handles)
    }

    /// The pages on either side, opened and drawn at the size the reader is reading once a turn
    /// has settled, so the next turn shows a page that is already drawn. Kept off the turn
    /// itself: it is work, and the point is that the reader never waits for it.
    private var ready: [Int: ReadyPage] = [:]
    private var preparing: DispatchWorkItem?
    private func prepareNeighbours() {
        preparing?.cancel()
        let work = DispatchWorkItem { [weak self] in
            guard let self else { return }
            let beside = [self.pageNo + 1, self.pageNo - 1].filter(Self.pages.contains)
            for (k, v) in self.ready where !beside.contains(k) { v.page.close(); self.ready[k] = nil }
            for m in beside {
                if self.ready[m] == nil { self.ready[m] = self.open(m) }
                if let p = self.ready[m]?.page { self.view.prepare(p) }
            }
        }
        preparing = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4, execute: work)
    }
    /// The reader changed what every page looks like: open the pages on either side again.
    private func dropNeighbours() {
        for v in ready.values { v.page.close() }
        ready = [:]
        prepareNeighbours()
    }
    private func showTitle() {
        guard let p = page else { return }
        let first = p.words.first
        let su = first.flatMap { w in atlas?.surah(w.surah) }
        title = su.map { $0.latin.isEmpty ? $0.arabic : $0.latin } ?? p.surahs().first.map { $0.latin } ?? "Page \(pageNo)"
        let j = first.flatMap { atlas?.juzOf($0.surah, $0.ayah) }
        subtitle = "Page \(pageNo)" + (j.map { " · Juz \($0)" } ?? "")
    }
    private func showMeta() {
        guard let p = page else { return }
        let su = p.surahs().map { "\($0.number)\($0.latin.isEmpty ? "" : " " + $0.latin)\($0.hasSurahHeader ? " (banner)" : "")" }.joined(separator: ", ")
        let dv = p.divisions().map { "\($0.division) \($0.number) at \($0.surah):\($0.ayah)" }.joined(separator: ", ")
        var s = "surahs: \(su)"
        if !dv.isEmpty { s += "\nstarts here: \(dv)" }
        if let a = atlas, let w = p.words.first, let j = a.juzOf(w.surah, w.ayah) { s += "\njuz \(j) · pages \(a.pagesOfJuz(j).map { "\($0.0)–\($0.1)" } ?? "?")" }
        s += "\nayahs: " + p.ayahKeys().map { "\($0.0):\($0.1)" }.joined(separator: " ")
        meta = s
    }

    // ── tap highlights ──
    func selectWord(_ i: Int) {
        guard let p = page else { return }
        selAyah = nil; if hlAyah != 0 { p.removeHighlight(hlAyah); hlAyah = 0 }
        if i < 0 || i == selWordIdx { selWordIdx = -1; if hlSel != 0 { p.removeHighlight(hlSel); hlSel = 0 } }
        else {
            selWordIdx = i
            let st = QvpHighlightStyle(mode: hlMode, ink: 0x1a73e8ff, band: QvpColor.withAlpha(0x1a73e8ff, 0.18), radius: 1.5, transitionMs: Int(hlMs), layer: QvpLayer.SELECTION)
            if hlSel != 0 { p.moveHighlight(hlSel, Target.word(i)) } else { hlSel = p.highlight(Target.word(i), st) }
        }
        announce(); view.setNeedsDisplay()
    }
    func selectAyah(_ s: Int, _ a: Int) {
        guard let p = page else { return }
        guard !p.targetWords(Target.ayah(s, a)).isEmpty else { showToast("Ayah \(s):\(a) is not on this page"); return }
        if hlSel != 0 { p.removeHighlight(hlSel); hlSel = 0 }; selWordIdx = -1
        selAyah = (s, a)
        let st = QvpHighlightStyle(mode: hlMode, ink: 0x0a7d32ff, band: QvpColor.withAlpha(0x0a7d32ff, 0.14), radius: 1.5, transitionMs: Int(hlMs), layer: QvpLayer.SELECTION)
        if hlAyah != 0 { p.moveHighlight(hlAyah, Target.ayah(s, a)) } else { hlAyah = p.highlight(Target.ayah(s, a), st) }
        announce(); view.setNeedsDisplay()
    }
    /// VoiceOver value for the page: the highlighted word or ayah.
    private func announce() {
        guard let p = page else { return }
        if selWordIdx >= 0 { view.accessibilityValue = "word \(p.wordKey(selWordIdx)) · \(p.wordLabel(selWordIdx))" }
        else if let (s, a) = selAyah { view.accessibilityValue = "ayah \(s):\(a)" }
        else { view.accessibilityValue = nil }
    }

    // ── search ──
    private func runSearch() {
        guard let p = page else { return }
        results = []; searchedEmpty = false
        if hlSearch != 0 { p.removeHighlight(hlSearch); hlSearch = 0 }
        let q = searchField.trimmingCharacters(in: .whitespaces)
        if q.isEmpty { view.setNeedsDisplay(); return }
        let m = p.search(q)
        if !m.isEmpty { hlSearch = p.highlight(Target.words(m.map { $0.word }), QvpHighlightStyle(mode: .both, ink: 0xc62828ff, band: QvpColor.withAlpha(0xc62828ff, 0.12), height: .ink, padY: 1, radius: 1, transitionMs: Int(hlMs))) }
        results = Array(m.prefix(8)); searchedEmpty = m.isEmpty
        view.setNeedsDisplay()
    }

    // ── styling ──
    private func toggleTajweed(_ on: Bool) {
        guard let p = page else { return }
        if tajweed != 0 { p.removeStyle(tajweed); tajweed = 0 }
        if on { tajweed = p.theme(QvpTheme(diacritics: 0x1a73e8ff, dots: 0xc62828ff, waqf: 0x0a7d32ff, sifr: 0xef6c00ff, transitionMs: 200)) }
        view.setNeedsDisplay()
    }
    private func toggleHideMarks(_ on: Bool) {
        guard let p = page else { return }
        if hideMarksH != 0 { p.removeStyle(hideMarksH); hideMarksH = 0 }
        if on { hideMarksH = p.hide(Selector.kind(QvpKind.MARK)) }
        view.setNeedsDisplay()
    }
    private func toggleAyahMarks(_ on: Bool) {
        guard let p = page else { return }
        if ayahMarksH != 0 { p.removeStyle(ayahMarksH); ayahMarksH = 0 }
        if on { ayahMarksH = p.style(Selector.decoration(QvpDecorationKind.AYAH_MARK), 0xb8860bff, transitionMs: 300, layer: QvpLayer.THEME + 1) }
        view.setNeedsDisplay()
    }
    private func applyTheme() {
        view.paperColor = UIColor(rgba: themeSpec.paper)
        page?.setDefaultColor(themeSpec.ink); view.setNeedsDisplay()
        // a dress has colours for a dark page and for a light one
        if page?.dressInfo() != nil { applyDress() } else { dropNeighbours() }
    }
    func clearAll() {
        guard let p = page else { return }
        p.clearStyles(); p.clearHighlights(); p.removeMask(); p.revealStop()
        hlSel = 0; hlAyah = 0; hlSearch = 0; hlPlay = 0; tajweed = 0; hideMarksH = 0; ayahMarksH = 0; selWordIdx = -1; selAyah = nil; letterRules = []
        tajweedHandles = []; tajweedOn = false
        markColours = false; hideMarks = false; goldAyahMarks = false; revealOn = false; playing = false
        searchField = ""; stopPlay(); announce(); view.setNeedsDisplay()
    }

    // ── letters ──
    /// A tap in letter or mark mode. The engine finds the letter under the point, and the
    /// example adds one rule for it in the chosen colour.
    func tapLetter(_ pt: CGPoint) {
        guard letterTapsOn, let p = page, p.isOpen else { return }
        guard let h = view.letterAt(pt) else { letterInfo = "no letter under the tap"; return }
        guard h.word >= 0, h.letter >= 0, let l = p.letter(h.word, h.letter) else {
            // a word-level mark, such as a waqf sign: it has no letter, so it takes no colour
            letterInfo = h.word >= 0 ? "\(p.wordKey(h.word)) · a mark of the word (\(h.markName)) · no letter" : "no letter under the tap"
            return
        }
        let onMark = h.isExact && !h.isBody && h.mark != 0
        var info = "\(l.text) " + String(format: "U+%04X", l.codePoint) + " · \(p.wordKey(h.word)) · letter \(l.index) · at \(l.at) · marks \(l.nMarks)"
        if onMark { info += " · \(h.markName)" }
        letterInfo = info + (h.isExact ? " · exact" : " · near")
        if tajweedOn, let t = tajweedScheme, let c = p.tajweedClassAt(t, word: h.word, at: h.at) { letterInfo += " · " + tajweedLabel(t, c) }

        let rgba = Self.letterColors[letterColorIdx]
        var rule = 0
        if letterTarget == 1 {
            rule = letterEveryMatch
                ? p.styleLetters(QvpLetterQuery(scope: .page(), codePoint: l.codePoint, part: QvpLetterPart.BODY_AND_DOTS), rgba, transitionMs: 200, layer: QvpLayer.TOP)
                : p.style(QvpKit.Selector.letter(h.word, h.letter, QvpLetterPart.BODY_AND_DOTS), rgba, transitionMs: 200, layer: QvpLayer.TOP)
        } else if onMark {
            rule = letterEveryMatch
                ? p.styleLetters(QvpLetterQuery(scope: .page(), mark: h.mark, part: QvpLetterPart.MARKS), rgba, transitionMs: 200, layer: QvpLayer.TOP)
                : p.style(QvpKit.Selector.letterMarkNamed(h.word, h.letter, h.mark), rgba, transitionMs: 200, layer: QvpLayer.TOP)
        } else if !letterEveryMatch {
            // a tap on a body: all the marks of that letter
            rule = p.style(QvpKit.Selector.letter(h.word, h.letter, QvpLetterPart.MARKS), rgba, transitionMs: 200, layer: QvpLayer.TOP)
        }
        if rule != 0 { letterRules.append(rule) }
        view.setNeedsDisplay()
    }
    /// Remove the letter rules of the page, and no other rule.
    func clearLetters() {
        guard let p = page else { return }
        for h in letterRules { p.removeStyle(h) }
        letterRules = []
        view.setNeedsDisplay()
    }

    // ── tajweed ──
    /// The legend entries of the scheme, in the printed order. Empty with no scheme.
    var tajweedLegend: [TajweedLegendEntry] { tajweedScheme?.legend ?? [] }
    /// A label in Arabic, with the English after it when the scheme has one.
    static func bilingual(_ label: [String: String]) -> String {
        let ar = label["ar"] ?? "", en = label["en"] ?? ""
        return ar.isEmpty ? en : en.isEmpty ? ar : "\(ar) — \(en)"
    }
    private func tajweedLabel(_ t: QvpTajweed, _ c: Int) -> String {
        c < t.classes.count ? Self.bilingual(t.classes[c].label) : "class \(c)"
    }
    /// Take the page's tajweed rules off and add the ones the switches ask for.
    private func applyTajweed() {
        guard let p = page, p.isOpen else { return }
        for h in tajweedHandles { p.removeStyle(h) }
        tajweedHandles = addTajweed(p, transitionMs: 200)
        view.setNeedsDisplay()
        dropNeighbours()
    }
    /// The tajweed rules the switches ask for: one handle for every class when the whole legend
    /// is on, else one handle per class of each entry on.
    private func addTajweed(_ p: QvpPage, transitionMs ms: Int) -> [Int] {
        guard tajweedOn, let t = tajweedScheme else { return [] }
        let handles = tajweedLegendOn.allSatisfy { $0 } ? [p.styleTajweed(t, transitionMs: ms)]
            : zip(t.legend, tajweedLegendOn).filter(\.1).flatMap { $0.0.classes.map { p.styleTajweed(t, classIndex: $0, transitionMs: ms) } }
        return handles.filter { $0 != 0 }
    }
    /// A long press on the page: the tajweed class of the letter under the finger.
    func showTajweedClass(at pt: CGPoint) {
        guard tajweedOn, let t = tajweedScheme, let p = page, p.isOpen else { return }
        guard lettersOn else { showToast(Self.noLetterLayer); return }
        guard let h = view.letterAt(pt), h.word >= 0, h.at >= 0 else { showToast("No letter under the finger"); return }
        if let c = p.tajweedClassAt(t, word: h.word, at: h.at) { showToast("\(p.wordKey(h.word)) · " + tajweedLabel(t, c)) }
        else { showToast("\(p.wordKey(h.word)) · no tajweed class") }
    }

    // ── dress ──
    /// The mushafs that have a page border: the presets.
    var dressPresets: [OrnamentStyle] { ornaments?.styles().filter { $0.pageFrame != nil } ?? [] }
    /// The ornament chosen for each kind, in the order medallion, band, border, margin frame. The
    /// margin frame counts when the page shows the marks it goes around.
    var dressChosen: [Ornament] {
        [dressAyahMark, dressSurahHeader, dressPageFrame, dressLabels.contains(.marginMark) ? dressMarginFrame : -1]
            .compactMap { i in i >= 0 ? ornaments?.list[i] : nil }
    }
    /// The style the four kinds agree on, "" when undressed, or "mixed". Setting a style takes
    /// its medallion, band, border and margin frame together, the ones it has.
    var dressStyle: String {
        get {
            let chosen = [dressAyahMark, dressSurahHeader, dressPageFrame, dressMarginFrame]
            if chosen.allSatisfy({ $0 < 0 }) { return "" }
            return dressPresets.first { [$0.ayahMark, $0.surahHeader, $0.pageFrame, $0.marginFrame].map { $0?.index ?? -1 } == chosen }?.style ?? "mixed"
        }
        set {
            guard newValue != "mixed", let set = ornaments else { return }
            let s = set.styles().first { $0.style == newValue }
            batchDress {
                dressAyahMark = s?.ayahMark?.index ?? -1
                dressSurahHeader = s?.surahHeader?.index ?? -1
                dressPageFrame = s?.pageFrame?.index ?? -1
                dressMarginFrame = s?.marginFrame?.index ?? -1
                dressColors = []; dressMarkScale = 0
            }
            objectWillChange.send()
        }
    }
    /// The medallion's own size: what the size control shows until the reader moves it.
    var dressMarkScaleShown: Double {
        if dressMarkScale > 0 { return dressMarkScale }
        let o = dressAyahMark >= 0 ? ornaments?.list[dressAyahMark] : nil
        return o?.lineage == .scan ? Double(QvpDefaults.AYAH_MARK_SCALE_SCAN) : 1
    }
    /// The parts of a chosen ornament that get a colour well: one ink for line art, which is
    /// the page's until the reader picks another, else every part that is not a window.
    func dressParts(_ o: Ornament) -> [OrnamentPart] {
        dressLineArt.contains(o.kind) ? o.parts.filter { $0.name == "line" } : o.parts.filter { $0.color & 0xff != 0 }
    }
    func dressColor(_ o: Ornament, _ part: OrnamentPart) -> UInt32 {
        dressColors.first { $0.ornament == o.index && $0.part == part.index }?.color ?? (dressLineArt.contains(o.kind) ? themeSpec.ink : part.color)
    }
    func setDressColor(_ o: Ornament, _ part: OrnamentPart, _ rgba: UInt32) {
        dressColors = dressColors.filter { !($0.ornament == o.index && $0.part == part.index) } + [OrnamentColor(o, part: part.index, color: rgba)]
    }
    func undress() { batchDress { dressAyahMark = -1; dressSurahHeader = -1; dressPageFrame = -1; dressMarginFrame = -1; dressLabels = []; dressColors = [] } }
    /// Set several dress knobs and dress the page once, not once per knob.
    private func batchDress(_ body: () -> Void) {
        dressBatching = true
        body()
        dressBatching = false
        applyDress()
    }
    private func applyDress() {
        guard !dressBatching, let p = page else { return }
        dress(p)
        // the engine laid the page out again, with its border and its labels inside the padding
        view.resetView(); view.setNeedsDisplay()
        showDress()
        dropNeighbours()
    }
    /// Put what the panel asks for on a page, or take it off.
    private func dress(_ p: QvpPage) {
        guard let set = ornaments, !dressChosen.isEmpty || !dressLabels.isEmpty else { p.undress(); return }
        let pick = { (i: Int) -> OrnamentChoice in i >= 0 ? .index(i) : .absent }
        p.dress(set, DressSpec(ayahMark: pick(dressAyahMark), surahHeader: pick(dressSurahHeader), pageFrame: pick(dressPageFrame),
                               marginFrame: pick(dressMarginFrame), lettering: dressLettering >= 0 ? .index(dressLettering) : nil, labels: dressLabels,
                               gap: Float(dressGap), bandGap: Float(dressBandGap), ayahMarkScale: Float(dressMarkScale),
                               pageFrameScale: Float(dressFrameScale), labelScale: Float(dressLabelScale),
                               lineArt: dressLineArt, dark: theme == "dark", colors: dressColors))
    }
    private func showDress() {
        guard let set = ornaments else { dressReadout = "No ornament set: put ornaments.qvo beside the pages (sync-pages.sh copies it)."; return }
        guard !dressChosen.isEmpty || !dressLabels.isEmpty else { dressReadout = "As printed."; return }
        guard let info = page?.dressInfo() else { dressReadout = "The engine refused that dress."; return }
        let border = info.pageFrame == nil ? "no border" : "\(info.frameRepeats) border repeats"
        let used = dressChosen + (info.lettering.map { [set.list[$0]] } ?? [])
        dressReadout = "\(info.ayahMarks) medallions · \(info.surahHeaders) bands · \(border) · \(info.labels) labels"
            + used.map { "\n\($0.style) \($0.kind.name): \($0.licence.id.isEmpty ? "licence unstated" : $0.licence.id), \($0.licence.status), redistributable: \($0.licence.redistributable)" }.joined()
    }

    // ── memorisation ──
    func maskAyah() {
        guard let p = page else { return }
        let t: Target = selAyah.map { Target.ayah($0.0, $0.1) } ?? (selWordIdx >= 0 ? Target.ayah(p.words[selWordIdx].surah, p.words[selWordIdx].ayah) : Target.page())
        p.maskOptions(blockColor: themeSpec.bg)
        p.mask(t, maskModeIdx == 1 ? .block : .hide); view.setNeedsDisplay()
    }
    func unmaskNext() { page?.unmaskNext(1); view.setNeedsDisplay() }
    func maskBack() { page?.maskBack(1); view.setNeedsDisplay() }
    func removeMask() { page?.removeMask(); view.setNeedsDisplay() }
    private func toggleReveal(_ on: Bool) {
        guard let p = page else { return }
        if on {
            let steps = p.revealStart(lit: 2, grey: theme == "dark" ? 0x4a4f57ff : 0xc9c4b8ff, ink: themeSpec.ink, transitionMs: 150)
            revealMax = Double(steps - 1); revealPos = 0; p.revealGoto(-1); revealVal = "0/\(steps)"
        } else { p.revealStop(); revealVal = "" }
        view.setNeedsDisplay()
    }

    // ── layout ──
    func leadingToFill() {
        guard let p = page else { return }
        fillHeight = false
        let spacing = p.layoutLineSpacingToFill(QvpLayoutSpec(viewportW: Float(view.bounds.width), viewportH: Float(view.bounds.height), padTop: Float(view.padTop), padBottom: Float(view.padBottom), padLeft: Float(view.padSide), padRight: Float(view.padSide)))
        lineSpacing = Double(spacing * 100); view.lineSpacing = spacing
        view.relayout(); view.resetView(); hud()
    }

    // ── follow words ──
    private func startPlay() {
        guard let p = page else { return }
        playIdx = selWordIdx >= 0 ? selWordIdx : 0
        let st = QvpHighlightStyle(mode: hlMode, ink: 0xd81b60ff, band: QvpColor.withAlpha(0xd81b60ff, 0.14), radius: 1.5, transitionMs: Int(hlMs))
        hlPlay = p.highlight(Target.word(playIdx), st)
        playTimer?.invalidate()
        playTimer = Timer.scheduledTimer(withTimeInterval: 0.32, repeats: true) { [weak self] _ in
            Task { @MainActor in
                guard let self, self.playing, let pg = self.page else { return }
                self.playIdx += 1
                if self.playIdx >= pg.nWords { self.stepPage(+1); return }
                pg.moveHighlight(self.hlPlay, Target.word(self.playIdx)); self.view.setNeedsDisplay()
            }
        }
        view.setNeedsDisplay()
    }
    private func stopPlay() {
        playTimer?.invalidate(); playTimer = nil
        if let p = page, hlPlay != 0 { p.removeHighlight(hlPlay); hlPlay = 0 }
        view.setNeedsDisplay()
    }

    // ── HUD ──
    func hud() {
        guard let p = page else { return }
        let l = p.currentLayout
        let layout = view.fillHeight ? "fill height" : String(format: "spacing ×%.2f", view.lineSpacing)
        hudText = "engine v\(QvpEngine.version()) · Swift over qvp.h\(atlas != nil ? " · atlas" : "")\n"
            + String(format: "page %03d      %d KB, load %.2f ms\n", pageNo, pageBytes / 1024, loadMs)
            + "content       \(p.nWords) words · \(p.nPaths) paths · \(p.nLines) lines\n"
            + String(format: "base layer    %d paths in %.2f ms (cached)\n", view.lastBasePaths, view.lastBaseMs)
            + String(format: "overlay       %d styled + %d bands in %.2f ms\n", view.lastOverlayPaths, view.lastBands, view.lastOverlayMs)
            + String(format: "hit-test      %.1f µs · %d handles · %d highlights\n", view.lastHitUs, p.styleHandles().count, p.highlightHandles().count)
            + String(format: "layout        %@ · lineSpacing %.1f u", layout, l?.lineSpacing ?? 0)
    }
    func showToast(_ s: String) {
        toast = s
        toastTimer?.invalidate()
        toastTimer = Timer.scheduledTimer(withTimeInterval: 2.5, repeats: false) { [weak self] _ in Task { @MainActor in self?.toast = nil } }
    }
}

/// Gives the model the point of a tap on the page. QvpPageView reports the word of a tap,
/// and the letter hit test needs the point.
@MainActor
final class LetterTapper: NSObject, UIGestureRecognizerDelegate {
    private let onTap: (CGPoint) -> Void
    init(_ onTap: @escaping (CGPoint) -> Void) { self.onTap = onTap }
    func attach(to v: UIView) {
        let tap = UITapGestureRecognizer(target: self, action: #selector(tapped(_:)))
        // wait for a double tap to fail, as the view's own tap does
        for g in v.gestureRecognizers ?? [] {
            if let t = g as? UITapGestureRecognizer, t.numberOfTapsRequired == 2 { tap.require(toFail: t) }
        }
        tap.delegate = self
        v.addGestureRecognizer(tap)
    }
    @objc private func tapped(_ g: UITapGestureRecognizer) {
        if let v = g.view { onTap(g.location(in: v)) }
    }
    /// The view's own tap runs too. The model decides which of the two acts.
    func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith otherGestureRecognizer: UIGestureRecognizer) -> Bool { true }
}

extension UIColor {
    convenience init(rgba: UInt32) {
        let c = QvpColor.components(rgba)
        self.init(red: c.r, green: c.g, blue: c.b, alpha: c.a)
    }
}
