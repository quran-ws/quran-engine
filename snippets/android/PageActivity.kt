// The Android samples. The example app compiles this file.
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
