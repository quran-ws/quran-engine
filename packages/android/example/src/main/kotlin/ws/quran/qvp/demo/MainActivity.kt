package ws.quran.qvp.demo

import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.view.Gravity
import android.view.MenuItem
import android.view.View
import android.view.ViewGroup
import android.view.animation.DecelerateInterpolator
import android.widget.*
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.coordinatorlayout.widget.CoordinatorLayout
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.core.view.updatePadding
import androidx.core.widget.NestedScrollView
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import com.google.android.material.appbar.AppBarLayout
import com.google.android.material.appbar.MaterialToolbar
import com.google.android.material.bottomsheet.BottomSheetBehavior
import com.google.android.material.bottomsheet.BottomSheetDragHandleView
import com.google.android.material.button.MaterialButton
import com.google.android.material.button.MaterialButtonToggleGroup
import com.google.android.material.chip.Chip
import com.google.android.material.chip.ChipGroup
import com.google.android.material.color.MaterialColors
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import com.google.android.material.divider.MaterialDivider
import com.google.android.material.snackbar.Snackbar
import com.google.android.material.slider.Slider
import com.google.android.material.textfield.MaterialAutoCompleteTextView
import com.google.android.material.textfield.TextInputEditText
import com.google.android.material.textfield.TextInputLayout
import org.json.JSONObject
import ws.quran.qvp.*
import ws.quran.qvp.Target

/** The paper and the dress the reader chose. Android builds the activity again when the paper turns
 * dark or light, so they live outside it. */
class ReaderChoices : ViewModel() {
    var theme = "light"
    /** The ornament of each kind, as its index in the set. No entry is the print's own, no border, or
     * the plain medallion of a margin mark. */
    val ornaments = HashMap<QvpOrnamentKind, Int>()
    val labels = HashSet<QvpDressLabel>()
    val lineArt = HashSet<QvpOrnamentKind>()
    val colors = ArrayList<QvpPartColor>()
    var gap = QvpDefaults.BORDER_GAP; var bandGap = 0f
    /** 0 leaves the size to the engine: the medallion's design, and the screen the border is on. */
    var ayahMarkScale = 0f; var pageFrameScale = 0f
    var labelScale = 1f
}

/** Mushaf Vector Reader — Android demo. Every visual state is engine state; the view only paints. */
class MainActivity : AppCompatActivity() {
    private val pages = (1..21).toList() + (440..445).toList() + listOf(582, 604)
    private var pageNo = 1
    private var page: QvpPage? = null
    private var atlas: QvpAtlas? = null
    /** The ornaments of other mushafs and fonts, when the data folder has ornaments.qvo. */
    private var ornaments: QvpOrnaments? = null
    /** The one tajweed scheme the example ships, when the data folder has dar-al-maarifa.qtd. */
    private var tajweedScheme: QvpTajweed? = null
    private var loadMs = 0.0; private var pageBytes = 0

    private lateinit var view: QvpPageView
    private lateinit var pageField: EditText
    private lateinit var gotoField: EditText
    private lateinit var searchField: EditText
    private lateinit var results: LinearLayout
    private lateinit var selWord: TextView
    private lateinit var selInfo: TextView
    private lateinit var chips: ChipGroup
    private lateinit var hud: TextView
    private lateinit var meta: TextView
    private lateinit var root: CoordinatorLayout
    private lateinit var revealSeek: Slider
    private lateinit var revealVal: TextView
    private lateinit var zoomLabel: TextView
    private lateinit var sheetBehavior: BottomSheetBehavior<LinearLayout>
    private lateinit var toolbar: MaterialToolbar
    private lateinit var appBar: AppBarLayout
    private var chromeOn = true
    private var appBarHeight = 0
    private var topInset = 0f; private var bottomInset = 0f; private var sideInset = 0f

    private var selWordIdx = -1; private var selAyah: Pair<Int, Int>? = null
    private var hlSel = 0; private var hlAyah = 0; private var hlSearch = 0; private var hlPlay = 0
    private val pathHandles = HashMap<Int, Int>()
    private var markColorsH = 0; private var hideMarksH = 0; private var ayahMarksH = 0
    private var playing = false; private var playIdx = 0
    private var hlMode = HighlightMode.BOTH; private var hlMs = 250; private var revealOn = false
    private val handler = Handler(Looper.getMainLooper())

    // the paper and the dress, and the controls that show the dress
    private val choices by lazy { ViewModelProvider(this)[ReaderChoices::class.java] }
    private val theme get() = choices.theme
    /** Every mushaf with a page border: the presets of the dress panel. */
    private var dressPresets = emptyList<QvpOrnamentStyle>()
    private lateinit var dressStyleBox: MaterialAutoCompleteTextView
    private val dressKindBoxes = HashMap<QvpOrnamentKind, MaterialAutoCompleteTextView>()
    private lateinit var dressParts: ChipGroup
    private lateinit var dressInfo: TextView
    private lateinit var dressMarkSlider: Slider
    private lateinit var dressMarkValue: TextView

    // tajweed: the scheme's legend, which entries are on, and the handle of each class it coloured
    private class LegendEntry(val label: String, val rgba: Int, val classes: IntArray)
    private var tajweedLegend = emptyList<LegendEntry>()
    private var tajweedClassLabels = emptyList<String>()
    private var tajweedOn = false
    private var legendOn = BooleanArray(0)
    private val tajweedHandles = ArrayList<Int>()
    private val tajweedControls = ArrayList<View>()
    private lateinit var tajweedInfo: TextView
    private var tajweedToggle: MaterialButton? = null

    // letters: what a tap colours, in which colour, and the handle of each rule it added
    private var letterTarget = LetterTarget.WORD
    private var letterColor = LETTER_COLORS[0]
    private var letterEvery = false
    private val letterHandles = ArrayList<Int>()
    private val letterControls = ArrayList<View>()
    private lateinit var letterInfo: TextView
    /** Where the last finger went down, in view px: the letter hit test reads this point. */
    private var tapX = 0f; private var tapY = 0f
    private val themes = mapOf("light" to Triple(0x231f20ff.toInt(), 0xFFFFFFFF.toInt(), 0xFFF6F1E7.toInt()), "sepia" to Triple(0x3b2a14ff.toInt(), 0xFFF3E7CF.toInt(), 0xFFE9DCC3.toInt()), "dark" to Triple(0xe8e4dcff.toInt(), 0xFF1E2126.toInt(), 0xFF15171B.toInt()))
    private val d get() = resources.displayMetrics.density
    private enum class LetterTarget { WORD, LETTER, MARK }
    private companion object {
        // where scripts/sync-example-data.sh android puts the files: the folders of the CDN
        const val DATA = "qvp/v1.2.0/hafs-kfgqpc-1441"
        const val SCHEMES = "tajweed/v0.6.0/hafs-kfgqpc-1441"
        const val KEY_PAGE = "page"; const val KEY_SHEET = "sheet"
        /** The kinds a mushaf dresses a page with. The lettering of the labels is a choice of its own. */
        val DRESS_KINDS = listOf(QvpOrnamentKind.AYAH_MARK, QvpOrnamentKind.SURAH_HEADER, QvpOrnamentKind.PAGE_FRAME, QvpOrnamentKind.MARGIN_FRAME)
        /** The letter colours of docs/EXAMPLE-APP.md, feature 12, as RGBA. */
        val LETTER_COLORS = intArrayOf(0xc62828ff.toInt(), 0x1a73e8ff, 0x0a7d32ff, 0xef6c00ff.toInt())
    }
    private fun dp(v: Int) = (v * d).toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Edge to edge is the Material 3 default: the page runs behind the system bars and the
        // chrome insets itself out of their way.
        WindowCompat.setDecorFitsSystemWindows(window, false)
        atlas = runCatching { QvpAtlas(assets.open("$DATA/atlas.qva").readBytes()) }.getOrNull()
        // the demo works without the ornament set: the dress panel then says where to put it
        ornaments = runCatching { QvpOrnaments(assets.open("$DATA/ornaments.qvo").use { it.readBytes() }) }.getOrNull()
        dressPresets = ornaments?.styles().orEmpty().filter { it.pageFrame != null }
        if (savedInstanceState == null) readIntent()
        // and without the tajweed scheme: an app ships only the scheme it offers, or none
        tajweedScheme = runCatching { QvpTajweed(assets.open("$SCHEMES/dar-al-maarifa.qtd").use { it.readBytes() }) }.getOrNull()
            ?.let { t -> if (runCatching { readTajweedHeader(t) }.isSuccess) t else { t.close(); null } }

        val scaffold = CoordinatorLayout(this)

        // top app bar
        appBar = AppBarLayout(this)
        // The top app bar carries the title and the page turns, which is where Material 3 puts a
        // screen's own actions. The page number is the title, so it needs no label of its own.
        toolbar = MaterialToolbar(this).apply {
            title = "Mushaf"
            menu.add(0, 1, 0, "Previous page").apply {
                setIcon(R.drawable.ic_page_prev); setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS)
                setOnMenuItemClickListener { stepPage(-1); true }
            }
            menu.add(0, 2, 1, "Next page").apply {
                setIcon(R.drawable.ic_page_next); setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS)
                setOnMenuItemClickListener { stepPage(+1); true }
            }
            menu.add(0, 3, 2, "Controls").apply {
                setIcon(R.drawable.ic_settings); setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS)
                setOnMenuItemClickListener { sheetBehavior.state = BottomSheetBehavior.STATE_EXPANDED; true }
            }
            menu.add(0, 4, 3, "Full screen").apply {
                setIcon(R.drawable.ic_fullscreen); setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS)
                setOnMenuItemClickListener { setChrome(false); true }
            }
        }
        // A row built in code scrolls away by default: a scroll in the sheet would then move the bar
        // over the clock.
        appBar.addView(toolbar, AppBarLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            .apply { scrollFlags = AppBarLayout.LayoutParams.SCROLL_FLAG_NO_SCROLL })

        appBar.fitsSystemWindows = false
        appBar.layoutParams = CoordinatorLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)

        // the page: everything under the app bar, with the sheet floating over it
        view = QvpPageView(this).apply {
            padTop = dp(12).toFloat(); padBottom = dp(12).toFloat(); padSide = dp(8).toFloat()
            onWordTap = { w, _ -> if (letterMode()) letterTap() else { selectWord(w.index); tajweedTap() } }
            onDecorationTap = { dec, _ -> if (letterMode()) letterTap() else if (dec.ayah != 0) selectAyah(dec.surah, dec.ayah) }
            onEmptyTap = { if (!chromeOn) setChrome(true) else if (letterMode()) letterTap() else selectWord(-1) }
            // only note where the finger went. The view still handles every gesture.
            setOnTouchListener { _, e -> if (e.actionMasked == android.view.MotionEvent.ACTION_DOWN) { tapX = e.x; tapY = e.y }; false }
            onSelectionChanged = { showSelection() }
            // a sideways flick on a page with no sideways travel turns it: the engine says when
            onSwipe = { pages -> stepPage(pages) }
            contentDescription = "Musḥaf page"
        }
        scaffold.addView(view, CoordinatorLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        scaffold.addView(appBar)

        // The controls are a Material bottom sheet. It rests collapsed on its drag handle, so the
        // page has the whole screen until the reader pulls the sheet up.
        val sheet = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(MaterialColors.getColor(this, com.google.android.material.R.attr.colorSurfaceContainerLow))
        }
        val dragHandle = BottomSheetDragHandleView(this)
        sheet.addView(dragHandle)
        val panel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), 0, dp(16), dp(24)) }
        panel.gap = dp(12)
        sheet.addView(NestedScrollView(this).apply { addView(panel) },
                      LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        scaffold.addView(sheet, CoordinatorLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT).apply {
            behavior = BottomSheetBehavior<LinearLayout>()
        })
        sheetBehavior = BottomSheetBehavior.from(sheet).apply {
            isHideable = true; skipCollapsed = true
            // open to a little under two thirds of the screen, so the page stays in view behind it
            maxHeight = (resources.displayMetrics.heightPixels * 0.62f).toInt()
            // the sheet is opened from the app bar, so it always starts shut rather than where
            // it happened to be when the process went away
            saveFlags = BottomSheetBehavior.SAVE_NONE
            state = BottomSheetBehavior.STATE_HIDDEN
        }
        dragHandle.setOnClickListener { sheetBehavior.state = BottomSheetBehavior.STATE_HIDDEN }
        dragHandle.contentDescription = "Hide the controls"

        panel.addSpaced(section("Go to"))
        val gotoBox = textBox("Ayah, surah or juz", "2:255 \u00b7 Yasin \u00b7 juz 30", done = { goto(it) })
        gotoField = gotoBox.editText
        panel.addSpaced(gotoBox.layout)
        val pageBox = textBox("Page", null, numeric = true, done = { s -> s.toIntOrNull()?.let { loadPage(it) } })
        pageField = pageBox.editText
        panel.addSpaced(pageBox.layout)

        // the reader's zoom control
        panel.addSpaced(divider()); panel.addSpaced(section("Size"))
        panel.addSpaced(menuBox("Pinch", listOf("steps", "free zoom", "magnify")) { pos -> view.zoomMode = QvpZoomMode.entries[pos]; showZoom() })
        val steps = MaterialButtonToggleGroup(this).apply { isSingleSelection = true; isSelectionRequired = true }
        listOf("printed", "1", "2", "3").forEachIndexed { n, t ->
            steps.addView(segButton(t) { view.zoomToStep(n); showZoom() })
        }
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(steps) })
        zoomLabel = body("")
        panel.addSpaced(zoomLabel)
        panel.addSpaced(hint("The page keeps the screen's width and the ink grows: fewer words fit a row, the rest move down, and the page scrolls. A sideways flick turns the page."))

        // search
        panel.addSpaced(divider()); panel.addSpaced(section("Search this page"))
        val searchBox = textBox("Search", "\u0627\u0644\u0644\u0647 \u00b7 \u0627\u0644\u0631\u062d\u0645\u0627\u0646", rtl = true, live = { runSearch() })
        searchField = searchBox.editText
        panel.addSpaced(searchBox.layout)
        results = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        panel.addSpaced(results)

        // selection
        panel.addSpaced(divider()); panel.addSpaced(section("Selection"))
        selWord = TextView(this).apply { textSize = 20f; textDirection = View.TEXT_DIRECTION_RTL; gravity = Gravity.END; text = "\u2014" }
        selInfo = body("")
        chips = ChipGroup(this).apply { isSingleLine = true }
        panel.addSpaced(selWord); panel.addSpaced(selInfo)
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(chips) })
        panel.addSpaced(row(
            textButton("Copy + citation") { copySelection() },
            textButton("Crop \u2192 SVG") { cropSelection() }))
        panel.addSpaced(hint("Tap a word \u00b7 long-press and drag to select \u00b7 tap an ayah mark \u00b7 chips recolour one path (e.g. 2nd diacritic)"))

        // highlights
        panel.addSpaced(divider()); panel.addSpaced(section("Highlights (engine-animated)"))
        panel.addSpaced(menuBox("Highlight", listOf("band + ink", "band", "ink")) { pos ->
            hlMode = listOf(HighlightMode.BOTH, HighlightMode.BAND, HighlightMode.INK)[pos]
            if (selWordIdx >= 0) { val i = selWordIdx; selWordIdx = -1; selectWord(i) }
        })
        val playBtn = toggleButton("Follow words") { if (it) startPlay() else stopPlay() }
        panel.addSpaced(row(playBtn))
        panel.addSpaced(slider("fade ms", 0, 800, 250) { hlMs = it })

        // styling
        panel.addSpaced(divider()); panel.addSpaced(section("Styling (each toggle is one engine handle)"))
        val bTaj = toggleButton("Mark colours") { on -> page?.let { p -> if (markColorsH != 0) { p.removeStyle(markColorsH); markColorsH = 0 }; if (on) markColorsH = p.theme(QvpTheme(diacritics = 0x1a73e8ff.toInt(), dots = 0xc62828ff.toInt(), waqf = 0x0a7d32ff.toInt(), sifr = 0xef6c00ff.toInt(), transitionMs = 200)); view.invalidate() } }
        val bHide = toggleButton("Hide marks") { on -> page?.let { p -> if (hideMarksH != 0) { p.removeStyle(hideMarksH); hideMarksH = 0 }; if (on) hideMarksH = p.hide(Selector.kind(QvpKind.MARK)); view.invalidate() } }
        val bMk = toggleButton("Gold ayah marks") { on -> page?.let { p -> if (ayahMarksH != 0) { p.removeStyle(ayahMarksH); ayahMarksH = 0 }; if (on) ayahMarksH = p.style(Selector.decoration(QvpDecorationKind.AYAH_MARK), 0xb8860bff.toInt(), 300, QvpLayer.THEME + 1); view.invalidate() } }
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row(bTaj, bHide, bMk)) })
        val papers = listOf("Light", "Sepia", "Dark")
        panel.addSpaced(menuBox("Paper", papers, papers.indexOfFirst { it.lowercase() == theme }) { pos -> setPaper(papers[pos].lowercase()) })
        panel.addSpaced(row(textButton("Clear all") {
            clearAll(); listOf(bTaj, bHide, bMk, playBtn).forEach { it.isChecked = false }
            tajweedToggle?.isChecked = false
        }))

        // tajweed
        panel.addSpaced(divider()); panel.addSpaced(section("Tajweed (a printed mushaf's colours)"))
        buildTajweedPanel(panel)

        // dress
        panel.addSpaced(divider()); panel.addSpaced(section("Dress (another mushaf's ornaments)"))
        buildDressPanel(panel)

        // memorisation
        panel.addSpaced(divider()); panel.addSpaced(section("Memorisation"))
        var maskBlock = false
        panel.addSpaced(menuBox("Mask style", listOf("hide", "block")) { pos -> maskBlock = pos == 1 })
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row(
            textButton("Mask ayah") { page?.let { p -> val t = selAyah?.let { Target.ayah(it.first, it.second) } ?: (if (selWordIdx >= 0) p.words[selWordIdx].let { Target.ayah(it.surah, it.ayah) } else Target.page()); p.maskOptions(blockColor = QvpColor.rgba(themes[theme]!!.third)); p.mask(t, if (maskBlock) MaskMode.BLOCK else MaskMode.HIDE); view.invalidate() } },
            textButton("Reveal") { page?.unmaskNext(1); view.invalidate() },
            textButton("Hide back") { page?.maskBack(1); view.invalidate() },
            textButton("Unmask") { page?.removeMask(); view.invalidate() })) })
        val rrow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        rrow.addView(toggleButton("Greyed page") { on -> page?.let { p -> revealOn = on; if (on) { val n = p.revealStart(lit = 2, grey = if (theme == "dark") 0x4a4f57ff.toInt() else 0xc9c4b8ff.toInt(), ink = themes[theme]!!.first, transitionMs = 150); revealSeek.valueTo = (n - 1).toFloat().coerceAtLeast(1f); revealSeek.value = 0f; revealSeek.isEnabled = true; p.revealGoto(-1) } else { p.revealStop(); revealSeek.isEnabled = false }; view.invalidate() } })
        revealSeek = Slider(this).apply { isEnabled = false; valueFrom = 0f; valueTo = 1f; stepSize = 1f
            addOnChangeListener { _, v, _ -> if (revealOn) { page?.revealGoto(v.toLong()); revealVal.text = "${v.toInt() + 1}/${page?.revealStepCount()}"; view.invalidate() } } }
        revealVal = body("")
        rrow.addView(revealSeek, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)); rrow.addView(revealVal)
        panel.addSpaced(rrow)

        // layout
        panel.addSpaced(divider()); panel.addSpaced(section("Layout (engine)"))
        panel.addSpaced(slider("line spacing \u00d7100", 100, 220, 100) { v -> view.lineSpacing = v / 100f; view.fillHeight = false; view.relayout(); view.resetView(); hud() })
        panel.addSpaced(slider("pad top", 0, 120, 12) { v -> view.padTop = v * d; view.relayout(); view.resetView(); hud() })
        panel.addSpaced(slider("pad bottom", 0, 120, 12) { v -> view.padBottom = v * d; view.relayout(); view.resetView(); hud() })
        panel.addSpaced(row(
            toggleButton("Fill screen height") { view.fillHeight = it; view.relayout(); view.resetView(); hud() },
            textButton("Leading to fill") { page?.let { p -> view.fillHeight = false; view.lineSpacing = p.layoutLineSpacingToFill(view.layoutSpec()); view.relayout(); view.resetView(); hud() } }))
        panel.addSpaced(hint("Leading only grows \u2014 the printed lineSpacing is the floor, so the lines never close up \u2014 and the text width is always the screen's."))

        // letters
        panel.addSpaced(divider()); panel.addSpaced(section("Letters"))
        buildLetterPanel(panel)

        panel.addSpaced(divider()); panel.addSpaced(section("Page")); meta = body(""); panel.addSpaced(meta)
        panel.addSpaced(divider()); panel.addSpaced(section("Engine")); hud = body("").apply { typeface = Typeface.MONOSPACE; textSize = 10.5f }; panel.addSpaced(hud)

        root = scaffold
        setContentView(scaffold)
        ViewCompat.setOnApplyWindowInsetsListener(scaffold) { _, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            appBar.updatePadding(top = bars.top, left = bars.left, right = bars.right)
            panel.updatePadding(bottom = dp(24) + bars.bottom)
            sideInset = maxOf(bars.left, bars.right).toFloat()
            topInset = bars.top.toFloat(); bottomInset = bars.bottom.toFloat()
            appBar.post { fitPage() }
            insets
        }
        ViewCompat.requestApplyInsets(scaffold)
        setPaper(theme)
        loadPage(savedInstanceState?.getInt(KEY_PAGE) ?: intent.getIntExtra(KEY_PAGE, pages.first()))
        appBar.addOnLayoutChangeListener { _, _, t, _, b, _, _, _, _ ->
            if (b - t != appBarHeight) { appBarHeight = b - t; fitPage() }
        }
        view.post { hud() }
    }

    /** Keep the page clear of the chrome. The app bar and the collapsed sheet sit over the page,
     * so the engine lays the text out inside a margin that leaves room for them; with the chrome
     * gone the page takes the whole screen but for the display's own cutouts. */
    private fun fitPage() {
        val top = if (chromeOn) appBarHeight.toFloat() else topInset
        val bottom = bottomInset
        view.padTop = top + dp(12); view.padBottom = bottom + dp(12); view.padSide = sideInset + dp(8)
        view.relayout(); view.resetView(); hud()
    }

    /** Show or hide everything that is not the page. */
    private fun setChrome(on: Boolean) {
        chromeOn = on
        appBar.visibility = if (on) View.VISIBLE else View.GONE
        sheetBehavior.state = BottomSheetBehavior.STATE_HIDDEN
        val c = WindowCompat.getInsetsController(window, view)
        c.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        if (on) c.show(WindowInsetsCompat.Type.systemBars()) else c.hide(WindowInsetsCompat.Type.systemBars())
        fitPage()
    }

    /** Come back to the page and the sheet the reader left, the way any Android screen restores
     * itself after the system takes the process away. */
    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putInt(KEY_PAGE, if (pending > 0) pending else pageNo)   // a page still loading counts
    }

    /** What the zoom control says it is on, so the reader can see what a pinch did. */
    private fun showZoom() {
        val l = page?.currentLayout
        val steps = view.zoomSteps.joinToString(" · ") { "×%.2f".format(it) }
        zoomLabel.text = if (view.zoom.step > 0 || view.zoom.zoom > 1.0001f)
            "step ${view.zoom.step} · ×%.2f · %d rows".format(view.zoom.zoom, l?.rows ?: 0)
        else "printed · steps $steps"
        hud()
    }

    /** Every control in the sheet is spaced the same, rather than each one carrying its own
     * padding. `gap` is the space a child leaves under itself. */
    private var LinearLayout.gap: Int
        get() = getTag(R.id.qvp_gap) as? Int ?: 0
        set(v) = setTag(R.id.qvp_gap, v)
    private fun LinearLayout.addSpaced(v: View) = addView(v, LinearLayout.LayoutParams(
        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { bottomMargin = gap })

    // ---- Material 3 building blocks -------------------------------------------------------
    // Every control below is the Material component for its job, built in code because this demo
    // has no layout files. The style attribute in each constructor is what makes it Material.

    private fun divider() = MaterialDivider(this)
    private fun section(t: String) = TextView(this, null, 0, com.google.android.material.R.style.TextAppearance_Material3_TitleSmall).apply {
        text = t; setPadding(0, dp(8), 0, 0)
        setTextColor(MaterialColors.getColor(this, com.google.android.material.R.attr.colorPrimary))
    }
    private fun body(t: String) = TextView(this, null, 0, com.google.android.material.R.style.TextAppearance_Material3_BodySmall).apply { text = t }
    private fun hint(t: String) = body(t).apply {
        setTextColor(MaterialColors.getColor(this, com.google.android.material.R.attr.colorOnSurfaceVariant))
        setPadding(0, dp(2), 0, dp(4))
    }
    private fun row(vararg v: View) = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
        v.forEach { addView(it, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }) }
    }

    private fun textButton(t: String, on: () -> Unit) =
        MaterialButton(this, null, com.google.android.material.R.attr.materialButtonOutlinedStyle).apply {
            text = t; setOnClickListener { on() }
        }
    private fun iconButton(t: String, label: String, on: () -> Unit) =
        MaterialButton(this, null, com.google.android.material.R.attr.materialIconButtonStyle).apply {
            text = t; contentDescription = label; setOnClickListener { on() }
        }

    /** Say what just happened. A snackbar is the Material 3 form of this, and unlike a toast it
     * belongs to the window, so it sits above the sheet instead of over the system bars. */
    private fun say(t: String, long: Boolean = false) =
        Snackbar.make(root, t, if (long) Snackbar.LENGTH_LONG else Snackbar.LENGTH_SHORT).show()
    /** A Material button that stays down: the M3 replacement for ToggleButton. */
    private fun toggleButton(t: String, checked: Boolean = false, on: (Boolean) -> Unit) =
        MaterialButton(this, null, com.google.android.material.R.attr.materialButtonOutlinedStyle).apply {
            text = t; isCheckable = true; isChecked = checked
            addOnCheckedChangeListener { _, c -> on(c) }
        }
    private fun segButton(t: String, on: () -> Unit) =
        MaterialButton(this, null, com.google.android.material.R.attr.materialButtonOutlinedStyle).apply {
            text = t; setOnClickListener { on() }
        }

    private class Box(val layout: TextInputLayout, val editText: TextInputEditText)
    /** An outlined text field: the Material form of every text input here. */
    private fun textBox(label: String, hintText: String?, numeric: Boolean = false, rtl: Boolean = false,
                        live: (() -> Unit)? = null, done: ((String) -> Unit)? = null): Box {
        val til = TextInputLayout(this, null, com.google.android.material.R.attr.textInputOutlinedStyle).apply {
            hint = label; isHintEnabled = true
        }
        if (hintText != null) til.placeholderText = hintText
        val et = TextInputEditText(til.context).apply {
            setSingleLine()
            if (numeric) inputType = InputType.TYPE_CLASS_NUMBER
            if (rtl) textDirection = View.TEXT_DIRECTION_RTL
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_GO
            if (done != null) setOnEditorActionListener { _, _, _ -> done(text.toString()); true }
            if (live != null) addTextChangedListener(object : android.text.TextWatcher {
                override fun afterTextChanged(s: android.text.Editable?) { live() }
                override fun beforeTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
                override fun onTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {} })
        }
        til.addView(et)
        return Box(til, et)
    }

    /** An exposed dropdown menu: the Material replacement for Spinner. */
    private fun menuBox(label: String, items: List<String>, at: Int = 0, on: (Int) -> Unit): View {
        val til = TextInputLayout(this, null, com.google.android.material.R.attr.textInputOutlinedExposedDropdownMenuStyle).apply { hint = label }
        val tv = MaterialAutoCompleteTextView(til.context).apply {
            setSimpleItems(items.toTypedArray())
            setText(items[at], false)
            setOnItemClickListener { _, _, pos, _ -> on(pos) }
        }
        til.addView(tv)
        return til
    }

    /** A Material slider with its label and its value beside it. */
    private fun slider(label: String, min: Int, max: Int, init: Int, on: (Int) -> Unit): View {
        val r = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        val lbl = body(label).apply { minWidth = dp(96) }
        val v = body("$init").apply { minWidth = dp(34); gravity = Gravity.END }
        val s = Slider(this).apply {
            valueFrom = min.toFloat(); valueTo = max.toFloat(); stepSize = 1f; value = init.toFloat()
            addOnChangeListener { _, value, fromUser -> v.text = "${value.toInt()}"; if (fromUser) on(value.toInt()) }
        }
        r.addView(lbl); r.addView(s, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)); r.addView(v)
        return r
    }

    /** The reader's paper and ink. The controls keep the Material colours: only the page follows
     * this choice, which is why nothing here repaints the panel. */
    private fun setPaper(t: String) {
        choices.theme = t
        val (ink, paper, _) = themes[t]!!
        view.paperColor = paper
        // The screen is the page: the app bar and the ground behind it take the paper colour and
        // the title and the icons take the ink, so the reader sees one sheet and not a page in a
        // frame of another colour.
        // The ink in `themes` is the engine's RGBA, which Android would read as ARGB and draw
        // almost transparent. Android takes the same colour with the alpha moved to the front.
        val inkArgb = (ink ushr 8) or (ink shl 24)
        val night = if (t == "dark") AppCompatDelegate.MODE_NIGHT_YES else AppCompatDelegate.MODE_NIGHT_NO
        if (AppCompatDelegate.getDefaultNightMode() != night) { AppCompatDelegate.setDefaultNightMode(night); return }
        root.setBackgroundColor(paper)
        appBar.setBackgroundColor(paper)
        toolbar.setTitleTextColor(inkArgb)
        for (i in 0 until toolbar.menu.size()) toolbar.menu.getItem(i).icon?.setTint(inkArgb)
        WindowCompat.getInsetsController(window, view).let {
            it.isAppearanceLightStatusBars = t != "dark"
            it.isAppearanceLightNavigationBars = t != "dark"
        }
        page?.setDefaultColor(ink); view.invalidate()
    }

    // ---- dress: another mushaf's ornaments, and the labels round the page -----------------
    // The engine places every ornament and every label. This panel only says which, and the
    // readout is the engine's.

    private val kindLabel = mapOf(QvpOrnamentKind.AYAH_MARK to "medallion", QvpOrnamentKind.SURAH_HEADER to "band",
                                  QvpOrnamentKind.PAGE_FRAME to "border", QvpOrnamentKind.MARGIN_FRAME to "margin frame", QvpOrnamentKind.LETTERING to "lettering")
    private val labelNames = mapOf(QvpDressLabel.SURAH_NAME to "surah name", QvpDressLabel.SURAH_NUMBER to "surah number",
                                   QvpDressLabel.JUZ to "juz", QvpDressLabel.PAGE_NUMBER to "page number", QvpDressLabel.MARGIN_MARK to "margin marks")
    private fun styleLabel(style: String, riwayah: String) = style + if (riwayah.isNotEmpty()) ", $riwayah" else ""
    private fun noneLabel(kind: QvpOrnamentKind) = when (kind) {
        QvpOrnamentKind.PAGE_FRAME -> "none"
        QvpOrnamentKind.MARGIN_FRAME -> "plain medallion"
        QvpOrnamentKind.LETTERING -> "the border's own"
        else -> "as printed"
    }

    /** What a script starts the app with, for a screenshot:
     * `am start -n ws.quran.qvp.demo/.MainActivity --ei page 440 --es dress qalun-kfgqpc-1441 --es labels juz,page_number --es theme dark`. */
    private fun readIntent() {
        intent.getStringExtra("theme")?.takeIf { it in themes }?.let { choices.theme = it }
        dressPresets.firstOrNull { it.style == intent.getStringExtra("dress") }?.let { choosePreset(it) }
        intent.getStringExtra("labels")?.split(',')?.forEach { name -> QvpDressLabel.entries.firstOrNull { it.name.lowercase() == name }?.let { choices.labels.add(it) } }
    }

    /** Take the medallion, the band, the border and the margin frame of one mushaf, or the page as printed. */
    private fun choosePreset(s: QvpOrnamentStyle?) {
        DRESS_KINDS.forEach { choices.ornaments.remove(it) }
        listOfNotNull(s?.ayahMark, s?.surahHeader, s?.pageFrame, s?.marginFrame).forEach { choices.ornaments[it.kind] = it.index }
        choices.colors.clear(); choices.ayahMarkScale = 0f
    }

    private fun buildDressPanel(panel: LinearLayout) {
        val set = ornaments
        val (styleView, styleBox) = dropdown("Mushaf", listOf("as printed") + dressPresets.map { styleLabel(it.style, it.riwayah) }) { pos ->
            choosePreset(dressPresets.getOrNull(pos - 1))
            showDressChoice(); showMarkScale(); dressSwatches(); applyDress()
        }
        dressStyleBox = styleBox
        panel.addSpaced(styleView)
        // one ornament of a kind, for mixing one mushaf's medallion with another's border
        for (kind in DRESS_KINDS) panel.addSpaced(ornamentBox(kind))

        // the labels, each on its own. They stand in the border's plaques, or beside the page.
        panel.addSpaced(body("Labels"))
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row(*labelNames.map { (l, name) ->
            toggleButton(name, l in choices.labels) { on -> if (on) choices.labels.add(l) else choices.labels.remove(l); dressSwatches(); applyDress() }.apply { isEnabled = set != null }
        }.toTypedArray())) })
        panel.addSpaced(ornamentBox(QvpOrnamentKind.LETTERING))
        panel.addSpaced(hint("The first two pages carry no labels, as in the prints."))
        if (set == null) (listOf(styleBox) + dressKindBoxes.values).forEach { (it.parent?.parent as? View)?.isEnabled = false; it.isEnabled = false }

        // line art: a kind drawn as its pen lines alone, in one ink
        panel.addSpaced(body("Line art"))
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row(*DRESS_KINDS.map { kind ->
            toggleButton(kindLabel[kind]!!, kind in choices.lineArt) { on ->
                if (on) choices.lineArt.add(kind) else choices.lineArt.remove(kind)
                choices.colors.clear(); dressSwatches(); applyDress()
            }
        }.toTypedArray())) })

        panel.addSpaced(slider("breathing space", 0, 30, choices.gap.toInt()) { choices.gap = it.toFloat(); applyDress() })
        panel.addSpaced(slider("band inset", 0, 24, choices.bandGap.toInt()) { choices.bandGap = it.toFloat(); applyDress() })
        val (markView, markSlider, markValue) = scaleSlider("medallion size", 0.5f, 2.5f, 1f) { choices.ayahMarkScale = it; applyDress() }
        dressMarkSlider = markSlider; dressMarkValue = markValue
        panel.addSpaced(markView)
        // the lowest stop leaves the border's size to the engine
        val auto = 0.45f
        panel.addSpaced(scaleSlider("border size", auto, 2f, maxOf(choices.pageFrameScale, auto), { if (it > auto) "×%.2f".format(it) else "auto" }) { choices.pageFrameScale = if (it > auto) it else 0f; applyDress() }.first)
        panel.addSpaced(scaleSlider("label size", 0.6f, 2f, choices.labelScale) { choices.labelScale = it; applyDress() }.first)
        panel.addSpaced(row(textButton("As printed") { choosePreset(null); showDressChoice(); showMarkScale(); dressSwatches(); applyDress() }))
        // one colour well per printed part of each chosen ornament
        dressParts = ChipGroup(this)
        panel.addSpaced(dressParts)
        dressInfo = body("")
        panel.addSpaced(dressInfo)
        showDressChoice(); showMarkScale(); dressSwatches()
    }

    /** The menu of one kind of ornament. */
    private fun ornamentBox(kind: QvpOrnamentKind): View {
        val options = ornaments?.ofKind(kind).orEmpty()
        val (v, box) = dropdown(kindLabel[kind]!!.replaceFirstChar { it.uppercase() }, listOf(noneLabel(kind)) + options.map { styleLabel(it.style, it.riwayah) }) { pos ->
            val o = options.getOrNull(pos - 1)
            if (o != null) choices.ornaments[kind] = o.index else choices.ornaments.remove(kind)
            choices.colors.clear()
            if (kind == QvpOrnamentKind.AYAH_MARK) { choices.ayahMarkScale = 0f; showMarkScale() }
            showDressChoice(); dressSwatches(); applyDress()
        }
        dressKindBoxes[kind] = box
        return v
    }

    /** The ornament chosen for each kind. The margin frame counts when the page shows the marks it goes around. */
    private fun chosenOrnaments() = DRESS_KINDS.filter { it != QvpOrnamentKind.MARGIN_FRAME || QvpDressLabel.MARGIN_MARK in choices.labels }
        .mapNotNull { choices.ornaments[it] }

    /** Dress the page as the panel says, or take the dress off, and show the engine's readout. */
    private fun applyDress() {
        val p = page ?: return
        val set = ornaments; val c = choices
        val chosen = chosenOrnaments()
        if (set == null || (chosen.isEmpty() && c.labels.isEmpty())) {
            p.undress()
            dressInfo.text = if (set == null) "no ornament set (put ornaments.qvo beside the pages)" else "as printed"
        } else {
            val ref = { k: QvpOrnamentKind -> c.ornaments[k]?.let { QvpOrnamentRef.Index(it) } }
            val info = p.dress(set, QvpDressSpec(
                ayahMark = ref(QvpOrnamentKind.AYAH_MARK), surahHeader = ref(QvpOrnamentKind.SURAH_HEADER), pageFrame = ref(QvpOrnamentKind.PAGE_FRAME),
                marginFrame = ref(QvpOrnamentKind.MARGIN_FRAME), lettering = ref(QvpOrnamentKind.LETTERING), labels = c.labels.toSet(),
                gap = c.gap, bandGap = c.bandGap,
                ayahMarkScale = c.ayahMarkScale, pageFrameScale = c.pageFrameScale, labelScale = c.labelScale,
                lineArt = c.lineArt.toSet(), dark = theme == "dark", colors = c.colors.toList()))
            dressInfo.text = if (info == null) "the engine refused that dress" else buildString {
                append("${info.ayahMarks} medallions · ${info.surahHeaders} bands · ")
                append(if (info.pageFrame == null) "no border" else "${info.frameRepeats} border repeats")
                append(" · ${info.labels} labels")
                for (o in (chosen + listOfNotNull(info.lettering)).map { set.list[it] }) {
                    val l = o.licence
                    append("\n${o.style} ${kindLabel[o.kind]}: ${l.id.ifEmpty { "licence unstated" }}, ${l.status}, redistributable: ${l.redistributable}")
                }
            }
        }
        // the page's own size changes with its border and its labels, so it is fitted again
        view.resetView()
    }

    /** The mushaf picker shows the preset the four kinds are, or "mixed"; each kind shows its own. */
    private fun showDressChoice() {
        val set = ornaments ?: return
        for ((kind, box) in dressKindBoxes) box.setText(choices.ornaments[kind]?.let { set.list[it] }?.let { styleLabel(it.style, it.riwayah) } ?: noneLabel(kind), false)
        val chosen = DRESS_KINDS.map { choices.ornaments[it] }
        val preset = dressPresets.firstOrNull { s -> listOf(s.ayahMark, s.surahHeader, s.pageFrame, s.marginFrame).map { it?.index } == chosen }
        dressStyleBox.setText(when {
            chosen.all { it == null } -> "as printed"
            preset != null -> styleLabel(preset.style, preset.riwayah)
            else -> "mixed"
        }, false)
    }

    /** The medallion slider shows the design's own size until the reader moves it. */
    private fun showMarkScale() {
        val set = choices.ayahMarkScale
        val o = choices.ornaments[QvpOrnamentKind.AYAH_MARK]?.let { ornaments?.list?.getOrNull(it) }
        val now = if (set > 0f) set else if (o?.lineage == QvpLineage.SCAN) QvpDefaults.AYAH_MARK_SCALE_SCAN else 1f
        dressMarkSlider.value = now
        dressMarkValue.text = "×%.2f".format(now) + if (set > 0f) "" else " (design)"
    }

    /** One colour well per printed part of each chosen ornament. A kind drawn as line art has one
     * ink, the page's own until the reader picks another, so it gets one well. */
    private fun dressSwatches() {
        dressParts.removeAllViews()
        val set = ornaments ?: return
        for (i in chosenOrnaments()) {
            val o = set.list[i]; val kind = o.kind; val line = kind in choices.lineArt
            val parts = if (line) o.parts.filter { it.name == "line" } else o.parts.filter { it.color and 0xff != 0 }
            for (part in parts) {
                val now = choices.colors.firstOrNull { it.ornament == i && it.part == part.index }?.color ?: if (line) themes[theme]!!.first else part.color
                dressParts.addView(Chip(this).apply {
                    text = "${kindLabel[kind]} ${part.name}"
                    chipIcon = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(QvpColor.argb(now)); setStroke(dp(1), Color.GRAY) }
                    isChipIconVisible = true
                    setOnClickListener { pickColour("${kindLabel[kind]} ${part.name}") { c ->
                        choices.colors.removeAll { it.ornament == i && it.part == part.index }
                        if (c != null) choices.colors.add(QvpPartColor(i, part.index, c))
                        dressSwatches(); applyDress()
                    } }
                })
            }
        }
    }

    /** A small palette for a colour well: Android has no colour input of its own. Null is the
     * design's own colour. */
    private fun pickColour(title: String, on: (Int?) -> Unit) {
        val palette = listOf("the design's own" to null, "ink" to 0x231f20ff.toInt(), "gold" to 0xb8860bff.toInt(),
                             "crimson" to 0xc62828ff.toInt(), "navy" to 0x1a3a6eff, "green" to 0x0a7d32ff, "teal" to 0x00796bff,
                             "blue" to 0x1a73e8ff, "paper" to 0xfffdf7ff.toInt(), "white" to 0xffffffff.toInt())
        MaterialAlertDialogBuilder(this).setTitle(title)
            .setItems(palette.map { it.first }.toTypedArray()) { _, k -> on(palette[k].second) }
            .show()
    }

    /** An exposed dropdown menu whose text the panel can set: the dress pickers show "mixed". */
    private fun dropdown(label: String, items: List<String>, on: (Int) -> Unit): Pair<View, MaterialAutoCompleteTextView> {
        val til = TextInputLayout(this, null, com.google.android.material.R.attr.textInputOutlinedExposedDropdownMenuStyle).apply { hint = label }
        val tv = MaterialAutoCompleteTextView(til.context).apply {
            setSimpleItems(items.toTypedArray())
            setText(items[0], false)
            setOnItemClickListener { _, _, pos, _ -> on(pos) }
        }
        til.addView(tv)
        return til to tv
    }

    /** A size slider with its value beside it, in steps of 0.05. */
    private fun scaleSlider(label: String, from: Float, to: Float, at: Float, show: (Float) -> String = { "×%.2f".format(it) }, on: (Float) -> Unit): Triple<View, Slider, TextView> {
        val r = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        val lbl = body(label).apply { minWidth = dp(96) }
        val v = body(show(at)).apply { minWidth = dp(34); gravity = Gravity.END }
        val s = Slider(this).apply {
            valueFrom = from; valueTo = to; stepSize = 0.05f; value = at
            addOnChangeListener { _, value, fromUser -> if (fromUser) { v.text = show(value); on(value) } }
        }
        r.addView(lbl); r.addView(s, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)); r.addView(v)
        return Triple(r, s, v)
    }

    // ---- letters: colour single letters and marks (docs/EXAMPLE-APP.md, feature 12) -------
    // The engine finds the letter under the finger and the paths of each rule. This panel only
    // says which rule to add.

    private fun buildLetterPanel(panel: LinearLayout) {
        val targets = MaterialButtonToggleGroup(this).apply { isSingleSelection = true; isSelectionRequired = true }
        LetterTarget.entries.forEach { t ->
            val b = segButton(t.name.lowercase()) { letterTarget = t }.apply { id = View.generateViewId() }
            targets.addView(b); letterControls.add(b)
        }
        targets.check(targets.getChildAt(0).id)
        panel.addSpaced(row(body("Tap"), targets))

        val colours = ChipGroup(this).apply { isSingleSelection = true; isSelectionRequired = true; isSingleLine = true }
        LETTER_COLORS.forEach { c ->
            val chip = Chip(this).apply {
                id = View.generateViewId()
                text = "#%06X".format(c ushr 8); isCheckable = true; isChecked = c == letterColor
                chipIcon = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(QvpColor.argb(c)); setStroke(dp(1), Color.GRAY) }
                isChipIconVisible = true
                setOnCheckedChangeListener { _, on -> if (on) letterColor = c }
            }
            colours.addView(chip); letterControls.add(chip)
        }
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(colours) })

        val every = toggleButton("Every match on the page") { letterEvery = it }
        val clear = textButton("Clear letters") { clearLetters() }
        letterControls.add(every); letterControls.add(clear)
        panel.addSpaced(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(row(every, clear)) })

        letterInfo = body("")
        panel.addSpaced(letterInfo)
    }

    /** Attach the page's letter layer, NNN.qvl, when the example has it. The engine refuses a
     * layer of another page file, and then the page has none. */
    private fun attachLetters(p: QvpPage, name: String) {
        val bytes = runCatching { assets.open("$DATA/$name.qvl").use { it.readBytes() } }.getOrNull() ?: return
        p.attachLetters(bytes)
    }

    /** A tap colours letters only when the reader asked for it and the page has a layer. */
    private fun letterMode() = letterTarget != LetterTarget.WORD && page?.hasLetters() == true

    /** Enable the controls when the page has a layer, and show the last hit. */
    private fun showLetters(text: String?) {
        val on = page?.hasLetters() == true
        letterControls.forEach { it.isEnabled = on }
        letterInfo.text = if (!on) "no letter layer for this page" else text ?: "tap a letter or a mark"
    }

    /** Colour what the tap hit, as feature 12 says. Each tap adds at most one rule. */
    private fun letterTap() {
        val p = page ?: return
        val hit = view.letterAt(tapX, tapY)
        val letter = hit?.takeIf { it.letter >= 0 }?.let { p.letter(it.word, it.letter) }
        if (hit == null || letter == null) {
            showLetters(if (hit == null) "no letter here" else "a word-level mark (${hit.markName}) of ${p.words[hit.word].wordKey}: no letter")
            return
        }
        // a tap on the ink of a mark. Each other hit with a letter counts as a tap on the body
        val onMark = hit.isExact && !hit.isBody && hit.mark != 0
        val layer = QvpLayer.TOP
        val handle = when (letterTarget) {
            LetterTarget.LETTER ->
                if (letterEvery) p.styleLetters(QvpLetterQuery(Target.page(), letter.text, part = QvpLetterPart.BODY_AND_DOTS), letterColor, 200, layer)
                else p.style(Selector.letter(hit.word, hit.letter, QvpLetterPart.BODY_AND_DOTS), letterColor, 200, layer)
            LetterTarget.MARK -> when {
                letterEvery && onMark -> p.styleLetters(QvpLetterQuery(Target.page(), mark = hit.mark, part = QvpLetterPart.MARKS), letterColor, 200, layer)
                letterEvery -> 0
                onMark -> p.style(Selector.letterMarkNamed(hit.word, hit.letter, hit.mark), letterColor, 200, layer)
                else -> p.style(Selector.letter(hit.word, hit.letter, QvpLetterPart.MARKS), letterColor, 200, layer)
            }
            LetterTarget.WORD -> 0
        }
        if (handle != 0) letterHandles.add(handle)
        showLetters(buildString {
            append("${letter.text} U+%04X · word ${p.words[hit.word].wordKey} · letter ${letter.index} · offset ${letter.at} · ${letter.nMarks} marks".format(letter.codePoint))
            if (onMark) append(" · mark ${hit.markName}")
            append(if (hit.isExact) " · exact" else " · near")
        })
        view.invalidate()
    }

    /** Remove the letter rules alone: every other style of the page stays. */
    private fun clearLetters() {
        val p = page ?: return
        letterHandles.forEach { p.removeStyle(it) }; letterHandles.clear()
        showLetters(null); view.invalidate()
    }

    // ---- tajweed: a printed mushaf's colours on the letters --------------------------------
    // The engine finds the letters of each class and colours them. This panel only says which
    // classes are on, and reads the labels and colours from the scheme's header.

    /** The legend and the class labels, from the header JSON. A label is the Arabic, with the
     * English beside it when the scheme has one. */
    private fun readTajweedHeader(t: QvpTajweed) {
        val header = JSONObject(t.headerJson)
        fun label(o: JSONObject?): String {
            val ar = o?.optString("ar").orEmpty(); val en = o?.optString("en").orEmpty()
            return if (en.isEmpty()) ar else "$ar · $en"
        }
        val classes = header.getJSONArray("classes")
        tajweedClassLabels = List(classes.length()) { label(classes.getJSONObject(it).optJSONObject("label")) }
        val legend = header.getJSONArray("legend")
        tajweedLegend = List(legend.length()) { i ->
            val e = legend.getJSONObject(i)
            val ks = e.getJSONArray("classes")
            LegendEntry(label(e.optJSONObject("label")), QvpColor.parse(e.getString("color")), IntArray(ks.length()) { ks.getInt(it) })
        }
        legendOn = BooleanArray(tajweedLegend.size) { true }
        tajweedOn = true
    }

    private fun buildTajweedPanel(panel: LinearLayout) {
        val t = tajweedScheme
        if (t == null) {
            panel.addSpaced(hint("No scheme in this build. scripts/sync-example-data.sh android copies dar-al-maarifa.qtd into the assets when dist/tajweed/ has it."))
            return
        }
        panel.addSpaced(body(JSONObject(t.headerJson).optJSONObject("name")?.let { it.optString("en").ifEmpty { it.optString("ar") } }.orEmpty()))
        val toggle = toggleButton("Tajweed") { on -> tajweedOn = on; applyTajweed() }
        toggle.isChecked = tajweedOn
        tajweedToggle = toggle; tajweedControls.add(toggle)
        panel.addSpaced(row(toggle))
        // one chip per legend entry: an entry turns its classes on and off together
        val chipsBox = ChipGroup(this)
        tajweedLegend.forEachIndexed { i, e ->
            val chip = Chip(this).apply {
                text = e.label; textDirection = View.TEXT_DIRECTION_RTL
                isCheckable = true; isChecked = legendOn[i]
                chipIcon = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(QvpColor.argb(e.rgba)); setStroke(dp(1), Color.GRAY) }
                isChipIconVisible = true
                setOnCheckedChangeListener { _, on -> legendOn[i] = on; applyTajweed() }
            }
            chipsBox.addView(chip); tajweedControls.add(chip)
        }
        panel.addSpaced(chipsBox)
        tajweedInfo = body("")
        panel.addSpaced(tajweedInfo)
    }

    /** Colour the page as the scheme does: one handle per class of each entry that is on. The
     * handles of the last call go first, so a call after a page turn or a legend change starts
     * clean. The colours take letters, so a page with no letter layer gets none. */
    private fun applyTajweed() {
        val p = page ?: return
        val t = tajweedScheme ?: return
        tajweedHandles.forEach { p.removeStyle(it) }; tajweedHandles.clear()
        if (tajweedOn && p.hasLetters()) {
            tajweedLegend.forEachIndexed { i, e ->
                if (legendOn[i]) e.classes.forEach { k -> p.styleTajweed(t, classIndex = k, transitionMs = 200).let { if (it != 0) tajweedHandles.add(it) } }
            }
        }
        showTajweed(null)
        view.invalidate()
    }

    /** Enable the legend when the page has a layer, and show the last tap's class. */
    private fun showTajweed(text: String?) {
        if (tajweedScheme == null) return
        val on = page?.hasLetters() == true
        tajweedControls.forEach { it.isEnabled = on }
        tajweedInfo.text = when {
            !on -> "no letter layer for this page: tajweed colours single letters"
            !tajweedOn -> "off"
            else -> text ?: "tap a coloured letter for its rule"
        }
    }

    /** The class of the letter under the finger: the engine's letter hit test, then the scheme. */
    private fun tajweedTap() {
        val p = page ?: return
        val t = tajweedScheme ?: return
        if (!tajweedOn || !p.hasLetters()) return
        val hit = view.letterAt(tapX, tapY)?.takeIf { it.at >= 0 } ?: return
        val k = p.tajweedClassAt(t, hit.word, hit.at)
        val label = k?.let { tajweedClassLabels.getOrNull(it) }
        showTajweed(label?.let { "${p.words[hit.word].wordKey}: $it" } ?: "${p.words[hit.word].wordKey}: no tajweed rule here")
        if (label != null) say(label)
    }

    private fun stepPage(dir: Int) {
        val i = pages.indexOf(pageNo)
        pages.getOrNull(i + dir)?.let { turnDir = dir; loadPage(it) }
    }
    private fun goto(s: String) {
        val a = atlas ?: return
        Regex("^(\\d+):(\\d+)").find(s)?.let { g -> val su = g.groupValues[1].toInt(); val ay = g.groupValues[2].toInt(); a.pageOf(su, ay)?.let { loadPage(it); selectAyah(su, ay) }; return }
        Regex("^juz\\s*(\\d+)", RegexOption.IGNORE_CASE).find(s)?.let { g -> a.juz(g.groupValues[1].toInt())?.let { loadPage(it.page) }; return }
        a.searchSurahs(s).firstOrNull()?.let { loadPage(it.page) }
    }

    /** Reading the page off disk and decoding it is work, and doing it on the main thread makes
     * a page turn wait in front of the reader. It happens on a thread of its own and the page is
     * handed over when it is ready. */
    private fun loadPage(n: Int) {
        val target = if (n in pages) n else pages.minByOrNull { kotlin.math.abs(it - n) }!!
        val name = "%03d".format(target)
        pending = target
        // the page the reader is turning to is often already sitting in the neighbour cache
        ready.remove(target)?.let { showPage(it, target); return }
        Thread {
            var t0 = 0L
            val opened = runCatching {
                val read = assets.open("$DATA/$name.qvp").use { it.readBytes() }
                t0 = System.nanoTime()
                read to QvpPage(read)
            }
            val (bytes, p) = opened.getOrElse { e -> runOnUiThread { sayNoPage(target, name, e) }; return@Thread }
            val ms = (System.nanoTime() - t0) / 1e6
            attachLetters(p, name)
            runOnUiThread {
                // another turn may have overtaken this one while it loaded, or the screen itself
                // may be gone: switching paper between day and night builds the activity again
                if (isFinishing || isDestroyed || pending != target) { p.close(); return@runOnUiThread }
                loadMs = ms; pageBytes = bytes.size
                showPage(p, target)
            }
        }.start()
    }

    /** A page that did not open says why and offers to ask for it again. */
    private fun sayNoPage(target: Int, name: String, why: Throwable) {
        if (isFinishing || isDestroyed || pending != target) return
        Snackbar.make(root, "Page $target did not open. $DATA/$name.qvp: ${why.message}", Snackbar.LENGTH_INDEFINITE)
            .setAction("Retry") { loadPage(target) }
            .show()
    }

    private var pending = -1
    /** Which way the last turn went: +1 towards the next page, 0 for a jump. */
    private var turnDir = 0
    /** Neighbours decoded ahead of the reader. Nothing in here has ever been shown, so no
     * highlight or style of an earlier reading can ride along with it. */
    private val ready = HashMap<Int, QvpPage?>()   // a null entry is a decode in flight

    /** Decode the pages on either side while the reader is looking at this one, so the next
     * turn only has to draw. */
    private fun prepareNeighbours() {
        val i = pages.indexOf(pageNo)
        val want = listOf(i - 1, i + 1).mapNotNull { pages.getOrNull(it) }
        ready.keys.filter { it !in want }.forEach { ready.remove(it)?.close() }
        for (n in want) {
            if (n in ready) continue
            ready[n] = null                 // claim the slot so two turns cannot both fetch it
            val name = "%03d".format(n)
            Thread {
                val p = runCatching { QvpPage(assets.open("$DATA/$name.qvp").readBytes()) }.getOrNull()
                p?.let { attachLetters(it, name) }
                runOnUiThread {
                    if (isFinishing || isDestroyed) { p?.close(); return@runOnUiThread }
                    if (p == null) { ready.remove(n); return@runOnUiThread }
                    if (!ready.containsKey(n) || ready[n] != null) p.close() else ready[n] = p
                }
            }.start()
        }
    }

    private fun showPage(p: QvpPage, target: Int) {
        stopPlay(); page?.close(); page = p; pageNo = target
        pageField.setText("$target")
        toolbar.title = "Page $target"
        selWordIdx = -1; selAyah = null; hlSel = 0; hlAyah = 0; hlSearch = 0; hlPlay = 0; pathHandles.clear(); markColorsH = 0; hideMarksH = 0; ayahMarksH = 0; revealOn = false; revealSeek.isEnabled = false
        p.setDefaultColor(themes[theme]!!.first)
        view.page = p
        applyDress()
        letterHandles.clear(); showLetters(null)
        tajweedHandles.clear(); applyTajweed()
        showSelection(); showMeta(); runSearch()
        slideIn(); prepareNeighbours()
    }

    /** A turn that swaps the ink in place reads as a glitch. The new page comes in from the
     * side it would come from in the book: the musḥaf is read right to left, so the next page
     * arrives from the left. */
    private fun slideIn() {
        val d = turnDir; turnDir = 0
        if (d == 0) return
        view.animate().cancel()
        view.translationX = -d * view.width * 0.16f
        view.alpha = 0.55f
        view.animate().translationX(0f).alpha(1f).setDuration(150)
            .setInterpolator(DecelerateInterpolator()).start()
    }
    private fun showMeta() {
        val p = page ?: return
        val su = p.surahs().joinToString(", ") { "${it.number}${if (it.latin.isNotEmpty()) " " + it.latin else ""}${if (it.hasSurahHeader) " (banner)" else ""}" }
        val dv = p.divisions().joinToString(", ") { "${it.division.name.lowercase()} ${it.number} at ${it.surah}:${it.ayah}" }
        val j = atlas?.juzOf(p.words[0].surah, p.words[0].ayah)
        meta.text = "surahs: $su" + (if (dv.isNotEmpty()) "\nstarts here: $dv" else "") + (if (j != null) "\njuz $j · pages ${atlas!!.pagesOfJuz(j)}" else "") + "\nayahs: " + p.ayahKeys().joinToString(" ") { "${it.first}:${it.second}" }
    }

    private fun selectWord(i: Int) {
        val p = page ?: return
        selAyah = null; view.clearSelection(); if (hlAyah != 0) { p.removeHighlight(hlAyah); hlAyah = 0 }
        pathHandles.values.forEach { p.removeStyle(it) }; pathHandles.clear()
        if (i < 0 || i == selWordIdx) { selWordIdx = -1; if (hlSel != 0) { p.removeHighlight(hlSel); hlSel = 0 } }
        else {
            selWordIdx = i
            val st = QvpHighlightStyle(mode = hlMode, ink = 0x1a73e8ff.toInt(), band = QvpColor.withAlpha(0x1a73e8ff.toInt(), 0.18f), radius = 1.5f, transitionMs = hlMs, layer = QvpLayer.SELECTION)
            if (hlSel != 0) p.moveHighlight(hlSel, Target.word(i)) else hlSel = p.highlight(Target.word(i), st)
        }
        showSelection(); view.invalidate()
    }
    private fun selectAyah(s: Int, a: Int) {
        val p = page ?: return
        if (hlSel != 0) { p.removeHighlight(hlSel); hlSel = 0 }; selWordIdx = -1; view.clearSelection()
        selAyah = s to a
        val st = QvpHighlightStyle(mode = hlMode, ink = 0x0a7d32ff.toInt(), band = QvpColor.withAlpha(0x0a7d32ff.toInt(), 0.14f), radius = 1.5f, transitionMs = hlMs, layer = QvpLayer.SELECTION)
        if (hlAyah != 0) p.moveHighlight(hlAyah, Target.ayah(s, a)) else hlAyah = p.highlight(Target.ayah(s, a), st)
        showSelection(); view.invalidate()
    }
    private fun showSelection() {
        val p = page ?: return
        chips.removeAllViews()
        val sel = p.selection()
        if (sel.size > 1) { selWord.text = p.text(Target.words(sel)); selInfo.text = "selection · ${sel.size} words · ${p.citation(sel)}"; return }
        val w = if (selWordIdx >= 0) p.words[selWordIdx] else null
        if (w == null) {
            selAyah?.let { (s, a) -> val (count, complete) = p.ayahWordCount(s, a); selWord.text = p.text(Target.ayah(s, a)); selInfo.text = "ayah $s:$a · $count words${if (complete) "" else " (continues on another page)"}"; return }
            selWord.text = "—"; selInfo.text = ""; return
        }
        selWord.text = p.wordTextStandard(w.index)
        selInfo.text = buildString {
            append("wordKey ${w.wordKey} · line ${w.line} · ${w.nPaths} paths\n")
            val signs = p.wordSigns(w.index)
            if (signs.isNotEmpty()) append("signs ${signs.joinToString(" ") { it.sign }}\n")
            append(p.wordLabel(w.index))
        }
        for (i in w.firstPath until w.firstPath + w.nPaths) {
            val kind = p.pathKind(i); val nth = p.pathNthMark(i)
            val label = if (kind == QvpKind.MARK) "${QvpEngine.markName(p.pathMark(i))} #$nth" else QvpEngine.kindName(kind)
            chips.addView(Chip(this).apply { text = label; isCheckable = true; isChecked = pathHandles.containsKey(i)
                setOnCheckedChangeListener { _, c -> if (c) pathHandles[i] = if (kind == QvpKind.MARK && nth >= 0) p.style(Selector.wordMark(w.index, nth), 0xef6c00ff.toInt(), 200, QvpLayer.TOP) else p.style(Selector.path(i), 0xef6c00ff.toInt(), 200, QvpLayer.TOP)
                    else pathHandles.remove(i)?.let { p.removeStyle(it) }; view.invalidate() } })
        }
    }
    private fun copySelection() {
        val p = page ?: return
        val text = when { p.selection().isNotEmpty() -> p.selectionText(citation = true); selAyah != null -> "${p.text(Target.ayah(selAyah!!.first, selAyah!!.second))} (${selAyah!!.first}:${selAyah!!.second})"; selWordIdx >= 0 -> "${p.text(Target.word(selWordIdx))} (${p.citation(intArrayOf(selWordIdx))})"; else -> return }
        (getSystemService(CLIPBOARD_SERVICE) as android.content.ClipboardManager).setPrimaryClip(android.content.ClipData.newPlainText("quran", text))
        say(text)
    }
    private fun cropSelection() {
        val p = page ?: return
        val t = when { p.selection().isNotEmpty() -> Target.words(p.selection()); selAyah != null -> Target.ayah(selAyah!!.first, selAyah!!.second); selWordIdx >= 0 -> Target.word(selWordIdx); else -> return }
        val svg = p.cropSvg(t, 3f, true, QvpColor.rgba(themes[theme]!!.second)) ?: return
        val cb = p.cropBounds(t, 3f, true)
        say("SVG ${svg.length / 1024} KB · box ${"%.0f×%.0f".format(cb!!.x1 - cb.x0, cb.y1 - cb.y0)} units · marker ${if (cb.ayahMarkDecoration >= 0) "kept" else "no"}", long = true)
    }
    private fun runSearch() {
        val p = page ?: return
        results.removeAllViews()
        if (hlSearch != 0) { p.removeHighlight(hlSearch); hlSearch = 0 }
        val q = searchField.text.toString().trim()
        if (q.isEmpty()) { view.invalidate(); return }
        val m = p.search(q)
        if (m.isNotEmpty()) hlSearch = p.highlight(Target.words(m.map { it.word }), QvpHighlightStyle(mode = HighlightMode.BOTH, ink = 0xc62828ff.toInt(), band = QvpColor.withAlpha(0xc62828ff.toInt(), 0.12f), height = BandHeight.INK, padY = 1f, radius = 1f, transitionMs = hlMs))
        for (x in m.take(8)) results.addView(TextView(this).apply { text = "${p.wordTextStandard(x.word)}  ${x.wordKey}${if (x.isLooseMatch) " ~" else ""}"; textDirection = View.TEXT_DIRECTION_RTL; textSize = 14f; setPadding(4, 2, 4, 2); setOnClickListener { selectWord(x.word) } })
        if (m.isEmpty()) results.addView(TextView(this).apply { text = "no match on this page"; textSize = 11f; alpha = 0.6f })
        view.invalidate()
    }
    private fun clearAll() {
        val p = page ?: return
        p.clearStyles(); p.clearHighlights(); p.removeMask(); p.revealStop(); view.clearSelection()
        hlSel = 0; hlAyah = 0; hlSearch = 0; hlPlay = 0; markColorsH = 0; hideMarksH = 0; ayahMarksH = 0; pathHandles.clear(); letterHandles.clear(); tajweedHandles.clear(); selWordIdx = -1; selAyah = null; revealOn = false; revealSeek.isEnabled = false
        searchField.setText(""); stopPlay(); showSelection(); view.invalidate()
    }
    private fun startPlay() {
        val p = page ?: return
        playing = true; playIdx = if (selWordIdx >= 0) selWordIdx else 0
        val st = QvpHighlightStyle(mode = hlMode, ink = 0xd81b60ff.toInt(), band = QvpColor.withAlpha(0xd81b60ff.toInt(), 0.14f), radius = 1.5f, transitionMs = hlMs)
        hlPlay = p.highlight(Target.word(playIdx), st)
        val tick = object : Runnable { override fun run() {
            if (!playing) return
            val pg = page ?: return
            playIdx++
            if (playIdx >= pg.nWords) { stepPage(+1); return }
            pg.moveHighlight(hlPlay, Target.word(playIdx)); view.invalidate(); handler.postDelayed(this, 320)
        } }
        handler.postDelayed(tick, 320); view.invalidate()
    }
    private fun stopPlay() { playing = false; handler.removeCallbacksAndMessages(null); page?.let { if (hlPlay != 0) { it.removeHighlight(hlPlay); hlPlay = 0 } }; view.invalidate() }

    private fun hud() {
        val p = page ?: return
        val l = p.currentLayout
        hud.text = "engine v${QvpEngine.version()} · JNI over qvp.h${if (atlas != null) " · atlas" else ""}\n" +
            "page %03d      %d KB, load %.2f ms\n".format(pageNo, pageBytes / 1024, loadMs) +
            "content       ${p.nWords} words · ${p.nPaths} paths · ${p.nLines} lines\n" +
            "base layer    ${view.lastBasePaths} paths in %.2f ms (cached)\n".format(view.lastBaseMs) +
            "overlay       ${view.lastOverlayPaths} styled + ${view.lastBands} bands in %.2f ms\n".format(view.lastOverlayMs) +
            "hit-test      %.1f µs · %d handles · %d highlights\n".format(view.lastHitUs, p.styleHandles().size, p.highlightHandles().size) +
            "dress         ${view.lastOrnamentDraws} draws in %.2f ms (cached)\n".format(view.lastOrnamentMs) +
            "layout        ${if (view.fillHeight) "fill height" else "spacing ×%.2f".format(view.lineSpacing)} · lineSpacing %.1f u".format(l?.lineSpacing ?: 0f)
        handler.postDelayed({ hud() }, 1000)
    }
    override fun onDestroy() {
        stopPlay(); page?.close()
        ready.values.forEach { it?.close() }; ready.clear()
        atlas?.close(); ornaments?.close(); tajweedScheme?.close(); super.onDestroy()
    }
}
