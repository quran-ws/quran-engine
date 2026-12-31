# Android

`qvp` is the Kotlin/JNI SDK for loading original `.qvp` pages and drawing them with Android
Canvas. The AAR contains the Rust engine for `arm64-v8a`, `armeabi-v7a`, and `x86_64`; applications
supply their own page data. Its 64-bit libraries support 16 KiB memory-page devices. The minimum
Android API is 24.

## Show a page

The app needs the `INTERNET` permission for this sample.

<!-- snippet: android/PageActivity.kt#page -->
```kotlin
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
    private val base = "https://cdn.quran.ws/qvp/v1.1.0/hafs-kfgqpc-1441"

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
```
<!-- /snippet -->

## Draw one line, word or letter alone

<!-- snippet: android/PageActivity.kt#alone -->
```kotlin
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
```
<!-- /snippet -->

## Install

Releases are available from Maven Central:

```kotlin
dependencies {
    implementation("ws.quran:qvp-android:1.0.1")
}
```

Each code release also includes `qvp-android-X.Y.Z.aar` and its SHA-256 checksum. To use the
release artifact directly, verify the download, copy the AAR into the application's `libs/`
directory, and add it as a file dependency:

```kotlin
dependencies {
    implementation(files("libs/qvp-android-1.0.1.aar"))
}
```

## Build an AAR

Install JDK 17, Android SDK 35, NDK 27.2.12479018, Rust, and `cargo-ndk`, then run:

```sh
scripts/package-android.sh 1.0.1
```

The versioned AAR and its checksum are written to `dist/android/`. To publish the same component
to Maven Local for development:

```sh
scripts/build-engine-android.sh
cd packages/android
./gradlew :qvp:publishToMavenLocal
```

The build file's default `qvpVersion` is the workspace version, which `scripts/set-version.sh`
stamps. Pass `-PqvpVersion=X.Y.Z` to publish under another number.

Or consume a Maven-local build:

```kotlin
repositories { mavenLocal(); google(); mavenCentral() }
dependencies { implementation("ws.quran:qvp-android:1.0.1") }
```

The AAR's consumer rules preserve the name-based JNI bridge when the application enables R8.

## Load and draw a page

```kotlin
val page = assets.open("pages/001.qvp").use { QvpPage(it.readBytes()) }
val view = QvpPageView(context).apply {
    this.page = page
    onWordTap = { word, _ -> println(word.wordKey) }
}

// The caller owns the native page. Clear the view reference, then close it.
view.page = null
page.close()
```

`QvpPage` and `QvpAtlas` are `AutoCloseable`. Closing either object is idempotent; engine operations
after close throw `IllegalStateException`. Keep application-specific Compose surfaces,
accessibility nodes, navigation, and state outside the SDK and use `QvpPage.buildPaths()`,
`targetWords()`, `cropBounds()`, `hitAreas()`, and the style/mask APIs as their data layer.

## Lay out a passage

A passage is a range of complete ayahs shown away from its page: a card, a tooltip, a list
row. The engine lays it out; the pages can close once it is loaded.

```kotlin
val passage = QvpPassage.load(listOf(page), surah = 2, from = 255)
val layout = passage.layout(QvpPassageSpec(width = 366f, scale = 22f / passage.lineSpacing,
                                           maxRows = 2, keepAyahMark = true, ellipsisWidth = 12f))
layout?.draw(canvas, mapOf(42 to page), paint)       // every path under its placement
// the letters the page colours, in their colours: the last layout's draws as the page styles them
layout?.draw(canvas, mapOf(42 to page), paint, draws = passage.styledDrawList(listOf(page)), pageColors = true)
val basmalah = QvpPassage.basmalah(listOf(page), surah = 2)   // one row, no words; throws for surahs 1 and 9
val mark = QvpPassage.ayahMark(listOf(page), surah = 2, ayah = 255)   // the medallion alone, for omitAyahMarks = true
passage.dress(set, spec)   // the page's QvpDressSpec: its medallion on every ring; lay out again, and draw paints layout.ornaments behind the ink
passage.close()
```

## Dress a page in another mushaf's ornaments

An ornament set (`ornaments.qvo`, from the data release) holds the medallions, bands and
borders of other mushafs and fonts. A page can also show labels around its text: the surah's
name and number, the juz, the page number and the margin marks. Each label is on or off by
itself, with a border and without one.

The border and the labels are part of the page. Its layout holds them inside the padding, and
the engine fits them to any screen: it repeats the pattern of a border a whole number of times
and never stretches it. `QvpPageView` paints them behind the ink. A dress lays the page out
again, so call `resetView()` after it.

Take the ornament files from a data release that the engine reads: see
[which engine reads which set](ornaments.md#which-engine-reads-which-set). Add the
[files of what the page wears](ornaments.md#dress-a-page), or load the whole `ornaments.qvo` when
the reader can pick any style without a wait. With a set in
another format, `QvpOrnaments` throws an `IllegalArgumentException`.

```kotlin
fun file(name: String) = assets.open("ornaments/$name.qvo").readBytes()
val set = QvpOrnaments(file("qalun-kfgqpc-1441/page-frames"))
for (kind in listOf("surah-headers", "ayah-markers", "labels")) set.add(file("qalun-kfgqpc-1441/$kind"))
set.add(file("font-003-regular/ayah-markers"))
val labels = setOf(QvpDressLabel.SURAH_NAME, QvpDressLabel.JUZ, QvpDressLabel.PAGE_NUMBER)
val info = page.dress(set, QvpDressSpec(style = "qalun-kfgqpc-1441", labels = labels))   // null when refused
view.resetView()
val marker = set.find(QvpOrnamentKind.AYAH_MARK, "font-003-regular")
page.dress(set, QvpDressSpec(style = "qalun-kfgqpc-1441", ayahMark = marker, dark = true))   // a kind overrides the style
for (label in page.dressLabels()) if (!label.isDrawn) {
    // write it in a font of your own: label.label, label.number, and its place from (x0, y0) to (x1, y1)
}
for (o in set.list) println("${o.style} ${o.kind}: ${o.licence.id}, ${o.licence.status}")
page.undress()
```

`gap` is the air between the text and the border. 0 for `pageFrameScale` leaves the border's
size to the engine. `marginFrame` is the ornament around the words of a margin mark, and shows
with the `MARGIN_MARK` label. A lettering holds the drawn names, digits and marks of one mushaf.
With `lettering` null, the labels take the one that belongs to the border. [API reference](../reference/README.md) "Dress", has the rules in full.

Each ornament carries its licence. Read it before you publish a dressed page.

## Colour and tap single letters

A letter layer (`NNN.qvl`) names the letters of each word and the paths that draw them. Where
two letters share one outline, the layer cuts the outline into pieces. Attach the layer, then
address a letter, its marks or a range of characters.

```kotlin
if (!page.attachLetters(assets.open("pages/003.qvl").readBytes())) error("not this page's layer")
// the pieces come after the page's own paths: nPaths grew, and no index below it changed
val lam = page.letters(4).first { it.text == "ل" }   // text is the character, codePoint the number
page.style(Selector.letter(4, lam.index), QvpColor.parse("#c0392b"))
page.style(Selector.letterMarkNamed(4, lam.index, "shaddah"), QvpColor.parse("#1a73e8"))
page.style(Selector.wordChars(4, 0, 2), QvpColor.parse("#2e7d32"))           // characters 0 to 2 of the text
page.styleLetters(QvpLetterQuery.of(text = "ن", mark = "shaddah"), QvpColor.parse("#8e44ad"))
val hit = page.hitTestLetterView(x, y)       // the letter or mark under a tap, or null: mark and markName
val same = view.letterAt(x, y)               // the same from a point of the view, through pan and zoom
```

`QvpPageView` draws a page with a layer with no extra work. A cut path draws as its pieces
while its letters differ in colour. A host that draws the page itself reads, each frame:
`tick`, then `colors()` or `styledPaths()`, then `layoutDrawRevision()`, then
`layoutDrawList()` when the revision, the layout or the band changed.

After a successful `attachLetters`, the arrays that you got from the page before it are stale:
`ops`, `pts`, `table`, `colors()`, the paths from `buildPaths()` and every array that you sized
from `nPaths`. Read them again.

A query's `text` is one character, or "" for any letter. A text of more than one character
throws an `IllegalArgumentException`. `QvpLetterQuery(codePoint = …)` takes the number. A
letter's `marks` are its members that are not body, in the engine's order. A member and a hit
give the mark as its id (`mark`) and its name (`markName`).

## Verify and benchmark

Unit tests do not need page data:

```sh
cd packages/android
./gradlew :qvp:testDebugUnitTest
```

Instrumentation uses a checksummed page from the data release:

```sh
scripts/sync-android-test-data.sh
cd packages/android
./gradlew :qvp:connectedDebugAndroidTest
```

The script also copies the letter scenarios (`conformance/scenarios/letters.json`) and the
synthetic pages and letter layers that they load. `QvpLettersConformanceTest` replays them.

`QvpAndroidBenchmarkTest` reports `QvpBenchmark` JSON containing median page-load, Android Path
construction, first-draw, and cached-draw times. It deliberately has no duration threshold because
emulators and physical devices have different performance. Compare results on the same device and
build type when evaluating a renderer change.
