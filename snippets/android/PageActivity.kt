// The Android samples. The example app compiles this file.
import android.content.ClipData
import android.graphics.Bitmap
import java.io.OutputStream
import ws.quran.qvp.QvpPassage
import ws.quran.qvp.QvpPassageSpec
import ws.quran.qvp.draw
import android.content.ClipboardManager
import ws.quran.qvp.QvpColor
import ws.quran.qvp.QvpHighlightStyle
import ws.quran.qvp.QvpKind
import ws.quran.qvp.Selector
// snippet:page
import android.app.Activity
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.os.Bundle
import android.view.View
import android.widget.TextView
import java.net.URL
import kotlin.concurrent.thread
import ws.quran.qvp.QvpPage
import ws.quran.qvp.QvpPageView
import ws.quran.qvp.QvpTajweed
import ws.quran.qvp.Target

class PageActivity : Activity() {
    // where one mushaf's files are
    private val base = "https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441"

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val view = QvpPageView(this)
        setContentView(view)
        thread {
            val loaded = runCatching { QvpPage(URL("$base/042.qvp").readBytes()) }
            runOnUiThread {
                loaded.onSuccess { view.page = it }
                    // show the reason: an empty screen tells the reader nothing
                    .onFailure { setContentView(TextView(this).apply { text = it.message }) }
            }
        }
    }
}
// end

/** A page from the app's own files, in an activity's `onCreate`. */
fun Activity.showBundledPage() {
    // snippet:readme
    val page = QvpPage(assets.open("042.qvp").use { it.readBytes() })
    setContentView(QvpPageView(this).apply { this.page = page })
    // end
}

// snippet:tajweed
/** Colour [page] by tajweed. [letters] are the bytes of the page's `042.qvl`, and [scheme] those
 * of `<scheme>.qtd` for the same mushaf. Call it before the view gets the page. */
fun colourTajweed(page: QvpPage, letters: ByteArray, scheme: ByteArray) {
    page.attachLetters(letters)
    page.styleTajweed(QvpTajweed(scheme))
}
// end

// snippet:alone
/** Draws the given paths of a page with nothing else, [box] filling the view's width. */
class AloneView(context: Context, private val page: QvpPage, private val paths: List<Int>,
                private val box: RectF) : View(context) {
    private val ink = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xff231f20.toInt() }

    override fun onDraw(canvas: Canvas) {
        val scale = width / box.width()
        canvas.scale(scale, scale)
        canvas.translate(-box.left, -box.top)
        for (i in paths) canvas.drawPath(page.path(i), ink)
    }
}

private fun QvpPage.pathsOfWord(w: Int) = (words[w].firstPath until words[w].firstPath + words[w].nPaths).toList()
private fun QvpPage.boxOfWord(w: Int) = words[w].let { RectF(it.x0, it.y0, it.x1, it.y1) }

fun Context.lineAlone(page: QvpPage, line: Int): View {
    val words = page.targetWords(Target.line(line)).toList()
    val box = RectF(page.boxOfWord(words.first()))
    words.forEach { box.union(page.boxOfWord(it)) }
    return AloneView(this, page, words.flatMap { page.pathsOfWord(it) }, box)
}

fun Context.wordAlone(page: QvpPage, word: Int): View =
    AloneView(this, page, page.pathsOfWord(word), page.boxOfWord(word))

/** Needs the letter layer: `page.attachLetters(bytes)`. */
fun Context.letterAlone(page: QvpPage, word: Int, letter: Int): View {
    val l = page.letter(word, letter)!!
    return AloneView(this, page, l.members.map { it.path }, RectF(l.x0, l.y0, l.x1, l.y1))
}
// end

fun searchPage(page: QvpPage): List<Int> {
    // snippet:search
    // the words of this page that match, in reading order
    val found = page.search("الله")
    val marks = found.map { page.highlight(Target.word(it.word)) }
    // end
    return marks
}

fun Context.copyAyah(page: QvpPage, first: Int, last: Int) {
    // snippet:copy
    // `first` and `last` are word indices, such as the `word` of a hit
    page.select(first, last)
    val text = page.selectionText(citation = true) // standard Unicode, with the citation
    getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("ayah", text))
    // end
}

fun undressPage(page: QvpPage, view: QvpPageView) {
    // snippet:undress
    page.undress() // the printed ayah marks and bands come back, the labels go
    view.invalidate()
    // end
}

fun hideSelector(page: QvpPage, view: QvpPageView) {
    // snippet:hide-selector
    val handle = page.hide(Selector.kind(QvpKind.MARK)) // a reading view without vowel marks
    view.invalidate()
    // to show them again
    page.removeStyle(handle)
    view.invalidate()
    // end
}

fun colours(page: QvpPage, view: QvpPageView) {
    // snippet:colours
    view.paperColor = QvpColor.parse("#fbf5e6") // the paper
    page.setDefaultColor(QvpColor.parse("#3b2f1e")) // the ink
    view.invalidate()
    // end
}

fun highlightAyah(page: QvpPage, view: QvpPageView) {
    // snippet:highlight
    val handle = page.highlight(Target.ayah(2, 255), QvpHighlightStyle(band = QvpColor.parse("#d6a3264d"), transitionMs = 200))
    page.moveHighlight(handle, Target.ayah(2, 256)) // the band slides to the next ayah
    page.removeHighlight(handle)
    view.invalidate()
    // end
}

fun passageCard(page: QvpPage): Bitmap {
    // snippet:passage
    // 2:255 as a card: the words of the ayah on rows of the card, with its medallion
    page.style(Selector.word(page.findWord(2, 255, 1)), QvpColor.parse("#c62828")) // a colour of your own
    val passage = QvpPassage.load(listOf(page), 2, 255)
    val layout = passage.layout(QvpPassageSpec(width = 366f, scale = 22 / passage.lineSpacing, keepAyahMark = true))!!
    val card = Bitmap.createBitmap(layout.width.toInt() + 1, layout.height.toInt() + 1, Bitmap.Config.ARGB_8888)
    layout.draw(Canvas(card), mapOf(page.pageNo to page), Paint(Paint.ANTI_ALIAS_FLAG),
        draws = passage.styledDrawList(listOf(page)), pageColors = true)
    passage.close()
    // end
    return card
}

fun exportAyah(page: QvpPage, card: Bitmap, out: OutputStream): String? {
    // snippet:export
    card.compress(Bitmap.CompressFormat.PNG, 100, out) // the card as a PNG
    return page.cropSvg(Target.ayah(2, 255)) // one ayah, as an SVG document
    // end
}
