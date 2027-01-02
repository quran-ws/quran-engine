package ws.quran.qvp

/**
 * Raw JNI surface over the QVP C ABI (qvp.h). Use [QvpPage] / [QvpAtlas] instead.
 * Record layouts (see qvp_jni.c): targets are IntArray {target, a, b, c, words...};
 * selectors IntArray {selector, a, b, c}; boxes are 8 ints per box {id, line, x0, y0, x1, y1 (float bits), colour, radius (float bits)}.
 */
internal object QvpNative {
    init { System.loadLibrary("qvp_jni") }
    // page
    @JvmStatic external fun pageLoad(bytes: ByteArray): Long
    @JvmStatic external fun pageFree(h: Long)
    @JvmStatic external fun pageInfo(h: Long): FloatArray
    @JvmStatic external fun geomOps(h: Long): ByteArray
    @JvmStatic external fun geomPts(h: Long): FloatArray
    @JvmStatic external fun geomTable(h: Long): IntArray
    @JvmStatic external fun wordInfo(h: Long, i: Int): FloatArray?
    @JvmStatic external fun wordText(h: Long, i: Int): String?
    @JvmStatic external fun wordTextStandard(h: Long, i: Int): String?
    @JvmStatic external fun wordSigns(h: Long, i: Int): IntArray
    @JvmStatic external fun pathSign(h: Long, path: Int): IntArray?
    @JvmStatic external fun ayahInfo(h: Long, i: Int): FloatArray?
    @JvmStatic external fun lineInfo(h: Long, i: Int): FloatArray?
    @JvmStatic external fun decorationInfo(h: Long, i: Int): FloatArray?
    @JvmStatic external fun decorationText(h: Long, i: Int): String?
    @JvmStatic external fun findWord(h: Long, s: Int, a: Int, w: Int): Int
    @JvmStatic external fun targetWords(h: Long, target: IntArray): IntArray
    @JvmStatic external fun pageLineSpacing(h: Long): Float
    @JvmStatic external fun pageGrid(h: Long): FloatArray
    // metadata
    @JvmStatic external fun surahCount(h: Long): Int
    @JvmStatic external fun surahNums(h: Long, i: Int): FloatArray?
    @JvmStatic external fun surahNames(h: Long, i: Int): Array<String>?
    @JvmStatic external fun divisions(h: Long): IntArray
    @JvmStatic external fun surahHeaders(h: Long): FloatArray
    @JvmStatic external fun surahHeadersView(h: Long): FloatArray
    @JvmStatic external fun ayahMarks(h: Long): FloatArray
    @JvmStatic external fun ayahMarksView(h: Long): FloatArray
    @JvmStatic external fun rosettes(h: Long): IntArray
    @JvmStatic external fun sajdahs(h: Long): IntArray
    @JvmStatic external fun ayahKeys(h: Long): IntArray
    @JvmStatic external fun ayahWordCount(h: Long, s: Int, a: Int): IntArray
    @JvmStatic external fun reciteMap(h: Long, s: Int, a: Int, nSegments: Int): IntArray?
    @JvmStatic external fun wordLabel(h: Long, i: Int): String
    @JvmStatic external fun ayahLabel(h: Long, i: Int): String
    // text & search
    @JvmStatic external fun text(h: Long, target: IntArray, standard: Boolean, signs: Boolean, wordSep: String, lineSep: String): String
    @JvmStatic external fun search(h: Long, query: String, mode: Int, normalize: Boolean, looseMatch: Boolean, limit: Int): IntArray
    @JvmStatic external fun arabic(op: Int, s: String): String
    @JvmStatic external fun citation(h: Long, words: IntArray): String
    // letters: the optional letter layer. A letter answers 13 ints {word, index, at, text, nMembers,
    // nMarks, moreAt, nMoreAt, x0, y0, x1, y1 (float bits), hasInk}, a member 5 {path, at, mark,
    // isBody, isCut}, a letter hit 9 {word, letter, path, at, line, distance (float bits), mark,
    // isExact, isBody}. A query goes in as {text, mark, part, target, a, b, c, words...}. -1 is QVP_NONE.
    @JvmStatic external fun attachLetters(h: Long, bytes: ByteArray): Int
    @JvmStatic external fun hasLetters(h: Long): Boolean
    @JvmStatic external fun letterCount(h: Long, w: Int): Int
    @JvmStatic external fun letterInfo(h: Long, w: Int, letter: Int): IntArray?
    @JvmStatic external fun letterMembers(h: Long, w: Int, letter: Int): IntArray
    @JvmStatic external fun pathLetter(h: Long, path: Int): IntArray?
    @JvmStatic external fun letterAtOffset(h: Long, w: Int, at: Int): Int
    @JvmStatic external fun findLetters(h: Long, query: IntArray): IntArray
    // hit testing
    @JvmStatic external fun hitTestExact(h: Long, x: Float, y: Float): FloatArray?
    @JvmStatic external fun hitTestExactView(h: Long, x: Float, y: Float): FloatArray?
    @JvmStatic external fun hitTest(h: Long, x: Float, y: Float, maxDistance: Float, gapBias: Float, preferExact: Boolean): FloatArray?
    @JvmStatic external fun hitTestView(h: Long, x: Float, y: Float, maxDistance: Float, gapBias: Float, preferExact: Boolean): FloatArray?
    @JvmStatic external fun lineBands(h: Long): FloatArray
    @JvmStatic external fun hitAreas(h: Long, gapBias: Float): FloatArray
    @JvmStatic external fun hitAreasView(h: Long, gapBias: Float): FloatArray
    @JvmStatic external fun hitTestLetter(h: Long, x: Float, y: Float, maxDistance: Float, gapBias: Float, preferExact: Boolean): IntArray?
    @JvmStatic external fun hitTestLetterView(h: Long, x: Float, y: Float, maxDistance: Float, gapBias: Float, preferExact: Boolean): IntArray?
    // layout
    @JvmStatic external fun layout(h: Long, spec: FloatArray): FloatArray
    @JvmStatic external fun layoutLineSpacingToFill(h: Long, spec: FloatArray, max: Float): Float
    @JvmStatic external fun layoutPrintedHeight(h: Long, spec: FloatArray): Float
    // the reader's pan and zoom: view FloatArray {scale, offsetX, offsetY}
    @JvmStatic external fun viewZoomAbout(view: FloatArray, fx: Float, fy: Float, factor: Float, min: Float, max: Float): FloatArray
    @JvmStatic external fun viewPan(view: FloatArray, dx: Float, dy: Float): FloatArray
    @JvmStatic external fun viewClamp(view: FloatArray, contentW: Float, contentH: Float, viewportW: Float, viewportH: Float): FloatArray
    @JvmStatic external fun viewAnchor(h: Long, view: FloatArray, word: Int, nx: Float, ny: Float, toX: Float, toY: Float, viewportW: Float, viewportH: Float): FloatArray
    @JvmStatic external fun viewToLayout(h: Long, view: FloatArray, vx: Float, vy: Float): FloatArray
    // {top, height}
    @JvmStatic external fun layoutInkBand(h: Long, view: FloatArray, viewportW: Float, viewportH: Float, maxHeight: Float, maxPixels: Float): FloatArray
    @JvmStatic external fun viewSwipe(dx: Float, dy: Float, vx: Float, vy: Float): Int
    @JvmStatic external fun swipePages(dx: Float, dy: Float, vx: Float, vy: Float): Int
    // the reader's zoom control: zoom FloatArray {mode, step, zoom}; a gesture answers
    // {mode, step, zoom, scale, offsetX, offsetY, relaid}
    @JvmStatic external fun zoomMode(h: Long, spec: FloatArray, zoom: FloatArray, mode: Int): FloatArray
    @JvmStatic external fun zoomPinch(h: Long, spec: FloatArray, zoom: FloatArray, view: FloatArray, factor: Float, fx: Float, fy: Float): FloatArray
    @JvmStatic external fun zoomToStep(h: Long, spec: FloatArray, zoom: FloatArray, step: Int, view: FloatArray): FloatArray
    @JvmStatic external fun zoomSpec(h: Long, spec: FloatArray, zoom: FloatArray): FloatArray
    @JvmStatic external fun zoomCarried(h: Long, spec: FloatArray, zoom: FloatArray): FloatArray
    @JvmStatic external fun zoomAtStep(h: Long, spec: FloatArray, step: Int): Float
    @JvmStatic external fun zoomIsZoomed(zoom: FloatArray, view: FloatArray, fitScale: Float): Boolean
    @JvmStatic external fun sidewaysDrag(h: Long, zoom: FloatArray, view: FloatArray, fitScale: Float): Int
    @JvmStatic external fun zoomSteps(h: Long, spec: FloatArray): FloatArray
    @JvmStatic external fun zoomLevels(h: Long, spec: FloatArray, nominals: FloatArray?, band: Float): FloatArray
    @JvmStatic external fun zoomLevelCandidates(h: Long, spec: FloatArray, nominal: Float, band: Float, floor: Float): FloatArray
    @JvmStatic external fun reflowMaxZoom(h: Long, spec: FloatArray): Float
    // a reflowed page: where the ink went
    @JvmStatic external fun layoutDrawList(h: Long, bandTop: Float, bandBottom: Float): IntArray
    @JvmStatic external fun layoutDrawRevision(h: Long): Int
    @JvmStatic external fun layoutPlacements(h: Long): FloatArray
    @JvmStatic external fun layoutGroups(h: Long): FloatArray
    @JvmStatic external fun layoutPathGroups(h: Long): IntArray
    @JvmStatic external fun layoutOmittedPaths(h: Long): IntArray
    @JvmStatic external fun layoutRepeats(h: Long): FloatArray
    @JvmStatic external fun layoutRowWords(h: Long, row: Int): IntArray
    @JvmStatic external fun layoutWordRow(h: Long, word: Int): Int
    @JvmStatic external fun layoutCurrent(h: Long): FloatArray?
    @JvmStatic external fun layoutWastedFraction(h: Long, spec: FloatArray): Float
    @JvmStatic external fun wordBoundsView(h: Long, i: Int): FloatArray?
    // styles
    @JvmStatic external fun styleAdd(h: Long, layer: Int, sel: IntArray, rgba: Int, ms: Int): Int
    @JvmStatic external fun styleAddTarget(h: Long, layer: Int, target: IntArray, rgba: Int, ms: Int): Int
    @JvmStatic external fun styleAddLetters(h: Long, layer: Int, query: IntArray, rgba: Int, ms: Int): Int
    @JvmStatic external fun styleRemove(h: Long, handle: Int): Int
    @JvmStatic external fun styleRecolor(h: Long, handle: Int, rgba: Int, ms: Int): Int
    @JvmStatic external fun styleClear(h: Long)
    @JvmStatic external fun styleClearLayer(h: Long, layer: Int)
    @JvmStatic external fun styleDefaultColor(h: Long, rgba: Int)
    @JvmStatic external fun hide(h: Long, sel: IntArray): Int
    @JvmStatic external fun theme(h: Long, theme: IntArray): Int
    @JvmStatic external fun styleHandles(h: Long): IntArray
    // clock & display list
    @JvmStatic external fun tick(h: Long, nowMs: Double): Boolean
    @JvmStatic external fun colors(h: Long): IntArray
    @JvmStatic external fun styledPaths(h: Long): IntArray
    @JvmStatic external fun colorOf(h: Long, path: Int): Int
    // highlights
    @JvmStatic external fun highlight(h: Long, target: IntArray, styleInts: IntArray, styleFloats: FloatArray): Int
    @JvmStatic external fun moveHighlight(h: Long, handle: Int, target: IntArray): Boolean
    @JvmStatic external fun restyleHighlight(h: Long, handle: Int, styleInts: IntArray, styleFloats: FloatArray): Boolean
    @JvmStatic external fun removeHighlight(h: Long, handle: Int): Boolean
    @JvmStatic external fun clearHighlights(h: Long)
    @JvmStatic external fun highlightHandles(h: Long): IntArray
    @JvmStatic external fun highlightWords(h: Long, handle: Int): IntArray
    @JvmStatic external fun highlightBoxesView(h: Long): IntArray
    @JvmStatic external fun wordBands(h: Long, words: IntArray, height: Int, padX: Float, padY: Float): IntArray
    @JvmStatic external fun wordBandsView(h: Long, words: IntArray, height: Int, padX: Float, padY: Float): IntArray
    // selection
    @JvmStatic external fun select(h: Long, anchor: Int, focus: Int)
    @JvmStatic external fun selectionBand(h: Long, ints: IntArray?, floats: FloatArray?): Boolean
    @JvmStatic external fun lastError(): String
    @JvmStatic external fun pageLabel(h: Long, language: Int): String
    @JvmStatic external fun pageLabelWithAtlas(h: Long, atlas: Long, language: Int): String
    @JvmStatic external fun decorationPlacement(h: Long, i: Int): FloatArray?
    @JvmStatic external fun ornamentStyleCount(h: Long): Int
    @JvmStatic external fun ornamentStyle(h: Long, i: Int): IntArray?
    @JvmStatic external fun ornamentStyleStrings(h: Long, i: Int): Array<String>?
    @JvmStatic external fun tajweedInfoStrings(h: Long): Array<String>
    @JvmStatic external fun tajweedLegendCount(h: Long): Int
    @JvmStatic external fun tajweedClassId(h: Long, i: Int): String
    @JvmStatic external fun tajweedClassPriority(h: Long, i: Int): Int
    @JvmStatic external fun tajweedLegend(h: Long, i: Int): IntArray?
    @JvmStatic external fun tajweedTexts(h: Long, of: Int, index: Int): Array<String>
    @JvmStatic external fun selection(h: Long): IntArray
    @JvmStatic external fun selectionText(h: Long, standard: Boolean, signs: Boolean, citation: Boolean): String
    // memorisation
    @JvmStatic external fun mask(h: Long, target: IntArray, mode: Int)
    @JvmStatic external fun maskFrom(h: Long, wordIndex: Int, mode: Int)
    @JvmStatic external fun maskOptions(h: Long, blockColor: Int, padX: Float, padY: Float, radius: Float, reverse: Boolean)
    /** qvp_mask_transition */
    @JvmStatic external fun maskTransition(h: Long, ms: Int)
    @JvmStatic external fun unmaskNext(h: Long, n: Int): Int
    @JvmStatic external fun maskBack(h: Long, n: Int): Int
    @JvmStatic external fun unmaskWord(h: Long, wordIndex: Int): Boolean
    @JvmStatic external fun maskWord(h: Long, wordIndex: Int): Boolean
    @JvmStatic external fun unmaskAll(h: Long)
    @JvmStatic external fun maskAll(h: Long)
    @JvmStatic external fun removeMask(h: Long)
    @JvmStatic external fun maskHidden(h: Long): IntArray
    @JvmStatic external fun maskWords(h: Long): IntArray
    @JvmStatic external fun maskBoxesView(h: Long): IntArray
    @JvmStatic external fun revealStart(h: Long, lit: Int, byAyah: Boolean, grey: Int, ink: Int, ayahMarks: Boolean, ms: Int): Int
    @JvmStatic external fun revealGoto(h: Long, at: Long): Boolean
    @JvmStatic external fun revealPosition(h: Long): Long
    @JvmStatic external fun revealStepCount(h: Long): Int
    @JvmStatic external fun revealStepOf(h: Long, wordIndex: Int): Long
    @JvmStatic external fun revealStop(h: Long)
    // crop
    @JvmStatic external fun cropBounds(h: Long, target: IntArray, pad: Float, keepAyahMarks: Boolean): FloatArray?
    @JvmStatic external fun cropSvg(h: Long, target: IntArray, pad: Float, keepAyahMarks: Boolean, background: Int): String?
    // atlas
    @JvmStatic external fun atlasLoad(bytes: ByteArray): Long
    @JvmStatic external fun atlasFree(h: Long)
    @JvmStatic external fun atlasJson(h: Long): String
    @JvmStatic external fun atlasPageOf(h: Long, s: Int, a: Int): Int
    @JvmStatic external fun atlasPageRange(h: Long, page: Int): IntArray?
    @JvmStatic external fun atlasPageCount(h: Long): Int
    @JvmStatic external fun atlasSurahCount(h: Long): Int
    @JvmStatic external fun atlasSurah(h: Long, n: Int): Array<String>?
    @JvmStatic external fun atlasSurahAt(h: Long, i: Int): Array<String>?
    @JvmStatic external fun atlasDivision(h: Long, division: Int, n: Int): IntArray?
    @JvmStatic external fun atlasDivisionOf(h: Long, division: Int, s: Int, a: Int): Int
    @JvmStatic external fun atlasPagesOfJuz(h: Long, n: Int): IntArray?
    @JvmStatic external fun atlasSearchSurahs(h: Long, text: String): IntArray
    // passage: pages are page handles; spec FloatArray {width, scale, lineSpacing, padding, align, keepAyahMark,
    // maxRows, ellipsisWidth, maxStretch, omitAyahMarks}; a layout answers {width, height, scale, lineSpacing, nRows, nWords,
    // nAyahs, nDraws, isTruncated, ellipsisX0, ellipsisY0, ellipsisX1, ellipsisY1}, or null when the spec is out of range
    @JvmStatic external fun passageLoad(pages: LongArray, surah: Int, from: Int, to: Int): Long
    @JvmStatic external fun passageLoadBasmalah(pages: LongArray, surah: Int): Long
    @JvmStatic external fun passageLoadAyahMark(pages: LongArray, surah: Int, ayah: Int): Long
    @JvmStatic external fun passageFree(h: Long)
    @JvmStatic external fun passageAyahCount(h: Long): Int
    @JvmStatic external fun passageAyahText(h: Long, i: Int): String
    @JvmStatic external fun passageLineSpacing(h: Long): Float
    @JvmStatic external fun passageLayout(h: Long, spec: FloatArray): FloatArray?
    // the last layout: 5 per row {x0, y0, x1, y1, baseline};
    // 13 per word {surah, ayah, word, page, row, x0, y0, x1, y1, wordX0, wordY0, wordX1, wordY1};
    // 6 per ayah {surah, ayah, x0, y0, x1, y1}; 3 per draw {page, path, placement}; 4 per placement {dx, dy, kx, ky}
    @JvmStatic external fun passageRows(h: Long): FloatArray
    @JvmStatic external fun passageWords(h: Long): FloatArray
    @JvmStatic external fun passageAyahs(h: Long): FloatArray
    @JvmStatic external fun passageDrawList(h: Long): IntArray
    // the draw list as the pages style it now, 3 per draw {page, path, placement}
    @JvmStatic external fun passageStyledDrawList(h: Long, pages: LongArray): IntArray
    @JvmStatic external fun passagePlacements(h: Long): FloatArray
    // dress: an ornament set is its own handle. An ornament reads as numbers {kind, lineage, nParts, hasPlaques,
    // redistributable} and strings {style, riwayah, licenseId, licenseStatus, attribution}; a part as {colour, stroke}
    // and its name. A dress spec goes in as choices {ayahMark, surahHeader, pageFrame, marginFrame, lettering (-1 for none),
    // labels, lineArt, dark, atBinding}, sizes {gap, bandGap, ayahMarkScale, pageFrameScale, labelScale, gapY} and (ornament, part, rgba)
    // colours. The info answers 11 ints {ayahMark, surahHeader, pageFrame, marginFrame, lettering, nAyahMarks, nSurahHeaders,
    // nFrameRepeats, nLabels, nDraws, revision}, then viewBox[4] as float bits. A draw is 14 ints {outline, colour, flags, strokeWidth
    // (float bits), part, placement (-1 for the border and the labels), firstStop, nStops, transform[6] (float bits)}, a
    // stop 2 {offset (float bits), colour}, and a label 13 floats {label, side, isDrawn, number, x0, y0, x1, y1, inkX0,
    // inkY0, inkX1, inkY1, baseline}. An outline comes as its ops and its points, empty when no draw names it.
    @JvmStatic external fun ornamentsLoad(bytes: ByteArray): Long
    @JvmStatic external fun ornamentsAdd(h: Long, bytes: ByteArray): Int
    @JvmStatic external fun ornamentsFree(h: Long)
    @JvmStatic external fun ornamentCount(h: Long): Int
    @JvmStatic external fun ornamentInfo(h: Long, i: Int): IntArray?
    @JvmStatic external fun ornamentStrings(h: Long, i: Int): Array<String>?
    @JvmStatic external fun ornamentFind(h: Long, kind: Int, style: String): Int
    @JvmStatic external fun ornamentPart(h: Long, i: Int, part: Int): IntArray?
    @JvmStatic external fun ornamentPartName(h: Long, i: Int, part: Int): String?
    @JvmStatic external fun dress(h: Long, set: Long, choices: IntArray, sizes: FloatArray, colors: IntArray?): Boolean
    @JvmStatic external fun undress(h: Long)
    @JvmStatic external fun dressInfo(h: Long): IntArray?
    @JvmStatic external fun dressDraws(h: Long): IntArray
    @JvmStatic external fun dressStops(h: Long): IntArray
    @JvmStatic external fun dressOutlineOps(h: Long, number: Int): ByteArray
    @JvmStatic external fun dressOutlinePts(h: Long, number: Int): FloatArray
    @JvmStatic external fun dressLabels(h: Long): FloatArray
    // a passage in another mushaf's medallion: the page's spec, of which only the medallion counts; the draws and the
    // outlines as the page's, each placement an index into passagePlacements
    @JvmStatic external fun passageDress(h: Long, set: Long, choices: IntArray, sizes: FloatArray, colors: IntArray?): Boolean
    @JvmStatic external fun passageUndress(h: Long)
    @JvmStatic external fun passageDressDraws(h: Long): IntArray
    @JvmStatic external fun passageDressStops(h: Long): IntArray
    @JvmStatic external fun passageDressOutlineOps(h: Long, number: Int): ByteArray
    @JvmStatic external fun passageDressOutlinePts(h: Long, number: Int): FloatArray
    // tajweed: a scheme is its own handle. A class index of -1 is QVP_NONE (every class); a colour of 0 keeps
    // each class's own. tajweedClassAt answers -1 when no class colours the character.
    @JvmStatic external fun tajweedLoad(bytes: ByteArray): Long
    @JvmStatic external fun tajweedFree(h: Long)
    @JvmStatic external fun tajweedHeader(h: Long): String
    @JvmStatic external fun tajweedClassCount(h: Long): Int
    @JvmStatic external fun tajweedClassColor(h: Long, i: Int): Int
    @JvmStatic external fun tajweedClassAt(h: Long, tajweed: Long, w: Int, at: Int): Int
    @JvmStatic external fun styleAddTajweed(h: Long, layer: Int, tajweed: Long, classIndex: Int, rgba: Int, ms: Int): Int
    // names
    @JvmStatic external fun markName(m: Int): String
    @JvmStatic external fun familyName(f: Int): String
    @JvmStatic external fun kindName(k: Int): String
    @JvmStatic external fun categoryName(c: Int): String
    @JvmStatic external fun markFromName(name: String): Int
    @JvmStatic external fun markCategory(m: Int): Int
    @JvmStatic external fun nameCount(table: Int): Int
    @JvmStatic external fun name(table: Int, id: Int): String
    @JvmStatic external fun nameId(table: Int, name: String): Int
    @JvmStatic external fun colorParse(text: String): Long
    @JvmStatic external fun targetParse(text: String): IntArray?
    @JvmStatic external fun version(): String
    @JvmStatic external fun formatVersion(): Int
    @JvmStatic external fun engineName(): String
}
