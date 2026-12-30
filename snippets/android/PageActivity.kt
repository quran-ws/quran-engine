// The Android samples. The example app compiles this file.
// snippet:page
import android.app.Activity
import android.os.Bundle
import android.widget.TextView
import java.net.URL
import kotlin.concurrent.thread
import ws.quran.qvp.QvpPage
import ws.quran.qvp.QvpPageView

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
