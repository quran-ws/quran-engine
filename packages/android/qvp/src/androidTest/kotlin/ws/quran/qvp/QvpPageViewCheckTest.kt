package ws.quran.qvp

import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Rect
import android.graphics.RectF
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.widget.FrameLayout
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** What a reader and a screen reader get from the view itself: the page label, the selection
 * band under a long press and under calls from code, and the frames of a dressed page. */
@RunWith(AndroidJUnit4::class)
class QvpPageViewCheckTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()

    private fun asset(name: String) = instrumentation.context.assets.open(name).use { it.readBytes() }

    private fun <T> onMain(block: () -> T): T {
        var result: Result<T>? = null
        instrumentation.runOnMainSync { result = runCatching(block) }
        return result!!.getOrThrow()
    }

    private fun newView() = QvpPageView(instrumentation.targetContext).apply { layout(0, 0, W, H) }

    private fun view(page: QvpPage) = newView().apply { this.page = page }

    private fun frame(view: QvpPageView): Bitmap =
        Bitmap.createBitmap(W, H, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }

    /** The same frame from a view that has never drawn this page. */
    private fun fresh(page: QvpPage): Bitmap {
        val other = view(page)
        try { return frame(other) } finally { other.page = null }
    }

    /** The box around every pixel that differs between two frames, or null when none does. */
    private fun changed(a: Bitmap, b: Bitmap): Rect? {
        val x = IntArray(W * H).also { a.getPixels(it, 0, W, 0, 0, W, H) }
        val y = IntArray(W * H).also { b.getPixels(it, 0, W, 0, 0, W, H) }
        var box: Rect? = null
        for (i in x.indices) if (x[i] != y[i]) {
            val px = i % W; val py = i / W
            box?.union(px, py, px + 1, py + 1) ?: run { box = Rect(px, py, px + 1, py + 1) }
        }
        return box
    }

    /** A word's box on the view. */
    private fun boxOf(view: QvpPageView, page: QvpPage, word: Int): RectF {
        val w = page.words[word]
        return RectF(w.x0, w.y0, w.x1, w.y1).also { view.lineMatrix(w.lineIndex).mapRect(it) }
    }

    /** The frame changed at [word] and nowhere far from it. A band reaches past its word to the
     * edges of the line, so a line's spacing of slack is allowed on every side. */
    private fun assertBandAt(view: QvpPageView, page: QvpPage, word: Int, box: Rect?) {
        assertNotNull("no pixel changed: no band was drawn", box)
        val at = boxOf(view, page, word)
        val slack = page.lineSpacing * at.width() / (page.words[word].x1 - page.words[word].x0)
        assertTrue("the change $box misses the word $at", box!!.contains(at.centerX().toInt(), at.centerY().toInt()))
        val near = RectF(at).apply { inset(-slack, -slack) }
        assertTrue("the change $box reaches past $near", near.contains(RectF(box)))
    }

    private fun longPress(view: QvpPageView, x: Float, y: Float) {
        val down = SystemClock.uptimeMillis()
        fun send(action: Int) = onMain {
            val event = MotionEvent.obtain(down, SystemClock.uptimeMillis(), action, x, y, 0)
            view.dispatchTouchEvent(event)
            event.recycle()
        }
        send(MotionEvent.ACTION_DOWN)
        // the detector posts the long press to the main thread, which is left free for it
        SystemClock.sleep(ViewConfiguration.getLongPressTimeout() + 500L)
        send(MotionEvent.ACTION_UP)
        instrumentation.waitForIdleSync()
    }

    /** A window's root, attached, so a view added to it is attached at once. */
    private fun window(): Pair<BlankActivity, FrameLayout> {
        val intent = Intent(instrumentation.targetContext, BlankActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        val activity = instrumentation.startActivitySync(intent) as BlankActivity
        val attached = CountDownLatch(1)
        val root = onMain {
            FrameLayout(activity).also {
                it.addOnAttachStateChangeListener(object : View.OnAttachStateChangeListener {
                    override fun onViewAttachedToWindow(v: View) = attached.countDown()
                    override fun onViewDetachedFromWindow(v: View) = Unit
                })
                activity.setContentView(it)
                if (it.isAttachedToWindow) attached.countDown()
            }
        }
        assertTrue("the window never attached", attached.await(10, TimeUnit.SECONDS))
        return activity to root
    }

    @Test
    fun aScreenReaderGetsThePageLabel() {
        val (activity, root) = window()
        try {
            onMain {
                QvpPage(asset("042.qvp")).use { page ->
                    QvpPage(asset("001.qvp")).use { first ->
                        // Android leaves the node of a detached view empty
                        val view = view(page).also { root.addView(it) }
                        assertTrue(view.isAttachedToWindow)
                        fun read() = view.createAccessibilityNodeInfo().contentDescription?.toString()
                        assertEquals("Mushaf page 42", view.contentDescription.toString())
                        assertEquals("Mushaf page 42", read())
                        view.labelLanguage = QvpLanguage.ARABIC
                        assertEquals("صفحة المصحف 42", view.contentDescription.toString())
                        assertEquals("صفحة المصحف 42", read())
                        view.page = first
                        assertEquals("صفحة المصحف 1", read())
                        view.page = null

                        // the app's own words stay, whether it set them before the page or after
                        val own = newView().also { root.addView(it) }
                        own.contentDescription = "Today's reading"
                        own.page = page
                        own.labelLanguage = QvpLanguage.ARABIC
                        assertEquals("Today's reading", own.createAccessibilityNodeInfo().contentDescription.toString())
                        own.contentDescription = "Again"
                        own.page = first
                        assertEquals("Again", own.createAccessibilityNodeInfo().contentDescription.toString())
                        own.page = null
                        root.removeAllViews()
                    }
                }
            }
        } finally {
            onMain { activity.finish() }
        }
    }

    @Test
    fun aLongPressDrawsTheBandAndCodeMovesIt() {
        val page = onMain { QvpPage(asset("042.qvp")) }
        val view = onMain { view(page) }
        try {
            val told = mutableListOf<List<Int>>()
            val pressed = page.nWords / 4
            val other = page.nWords * 3 / 4
            val bare = onMain {
                view.onSelectionChanged = { told.add(it.toList()) }
                frame(view)
            }
            val at = onMain { boxOf(view, page, pressed) }
            longPress(view, at.centerX(), at.centerY())
            onMain {
                assertArrayEquals(intArrayOf(pressed), page.selection())
                assertEquals(listOf(listOf(pressed)), told)
                val banded = frame(view)
                assertBandAt(view, page, pressed, changed(bare, banded))

                // a selection from code takes the band with it
                page.select(other)
                val moved = frame(view)
                assertBandAt(view, page, other, changed(bare, moved))
                assertTrue(moved.sameAs(fresh(page)))

                view.clearSelection()
                assertTrue("the band stayed", frame(view).sameAs(bare))
            }
        } finally {
            onMain { view.page = null; page.close() }
        }
    }

    /** `docs/reference/styles.md`: the view gives a page its band when the reader first selects
     * on it. A page no finger has selected on has no band, whatever code selects. */
    @Test
    fun aSelectionFromCodeBeforeAnyTouchHasNoBandUntilThePageHasOne() = onMain {
        QvpPage(asset("042.qvp")).use { page ->
            val view = view(page)
            val word = page.nWords / 2
            val bare = frame(view)
            page.select(word)
            assertArrayEquals(intArrayOf(word), page.selection())
            assertTrue(frame(view).sameAs(bare))
            // the app that wants one asks the page for it
            page.selectionBand(QvpHighlightStyle(mode = HighlightMode.BAND, band = view.selectionBand, layer = QvpLayer.SELECTION))
            assertBandAt(view, page, word, changed(bare, frame(view)))
            view.clearSelection()
            assertTrue(frame(view).sameAs(bare))
            view.page = null
        }
    }

    /** The mushaf's page frame and what goes with it, without the decorated opening frames. */
    private fun ornaments() = QvpOrnaments(asset("page-frames.qvo")).apply {
        for (name in listOf("ayah-markers.qvo", "surah-headers.qvo", "labels.qvo")) add(asset(name))
    }

    private fun dress(page: QvpPage, set: QvpOrnaments) = assertNotNull(
        page.dress(set, QvpDressSpec(style = STYLE, labels = setOf(QvpDressLabel.SURAH_NAME, QvpDressLabel.JUZ, QvpDressLabel.PAGE_NUMBER))))

    /** The frame of a page dressed from a set that held everything from the start, on a view of
     * its own: what the view under test must show whatever happened before. */
    private fun asNew(number: String): Bitmap = ornaments().use { set ->
        set.add(asset("opening-frames.qvo"))
        QvpPage(asset("$number.qvp")).use { page -> dress(page, set); fresh(page) }
    }

    @Test
    fun anOpeningFrameAddedLateShowsOnPageOne() = onMain {
        ornaments().use { set ->
            QvpPage(asset("042.qvp")).use { page ->
                QvpPage(asset("001.qvp")).use { first ->
                    dress(page, set)
                    val view = view(page)
                    val dressed = frame(view)
                    assertTrue(dressed.sameAs(asNew("042")))

                    dress(first, set)
                    view.page = first
                    val plain = frame(view)
                    set.add(asset("opening-frames.qvo"))
                    dress(first, set)
                    view.resetView()
                    val opening = frame(view)
                    assertFalse("page 1 kept the ordinary border", opening.sameAs(plain))
                    assertTrue(opening.sameAs(asNew("001")))

                    view.page = page
                    val back = frame(view)
                    assertTrue(back.sameAs(dressed))
                    assertTrue(back.sameAs(asNew("042")))
                    view.page = null
                }
            }
        }
    }

    /** Three frames for a person to look at, in the run's additional test output. */
    @Test
    fun saveFramesToLookAt() {
        val folder = InstrumentationRegistry.getArguments().getString("additionalTestOutputDir")
        assertNotNull("the runner names no folder for test output", folder)
        fun save(name: String, frame: Bitmap) {
            val onWhite = Bitmap.createBitmap(W, H, Bitmap.Config.ARGB_8888)
            Canvas(onWhite).apply { drawColor(Color.WHITE); drawBitmap(frame, 0f, 0f, null) }
            File(folder, name).outputStream().use { assertTrue(onWhite.compress(Bitmap.CompressFormat.PNG, 100, it)) }
        }
        val set = onMain { ornaments().apply { add(asset("opening-frames.qvo")) } }
        val page = onMain { QvpPage(asset("042.qvp")).also { dress(it, set) } }
        val first = onMain { QvpPage(asset("001.qvp")).also { dress(it, set) } }
        val view = onMain { view(page) }
        try {
            onMain { save("page-042-dressed.png", frame(view)) }
            val at = onMain { boxOf(view, page, page.nWords / 4) }
            longPress(view, at.centerX(), at.centerY())
            onMain {
                save("page-042-band.png", frame(view))
                view.page = first
                save("page-001-opening.png", frame(view))
            }
        } finally {
            onMain { view.page = null; page.close(); first.close(); set.close() }
        }
    }

    private companion object {
        const val W = 1080
        const val H = 1920
        const val STYLE = "hafs-kfgqpc-1441"
    }
}
