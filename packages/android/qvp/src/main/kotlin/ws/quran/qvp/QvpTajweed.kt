// A printed mushaf's tajweed colours (draws/<scheme>.qtd of @quran.ws/tajweed-schemes), over the
// tajweed section of the C ABI in qvp.h. The engine finds the letters of each class; this file
// marshals the calls. Mirrors QvpTajweed in web/qvp.js. See docs/API.md, "Tajweed".
package ws.quran.qvp

/** One class of a tajweed scheme: a rule the printed mushaf colours, such as a necessary madd.
 * [color] is 0xRRGGBBAA, [label] its name by language code. */
data class QvpTajweedClass(val index: Int, val id: String, val label: Map<String, String>, val color: Int, val priority: Int)

/** One entry of a scheme's legend: a colour as the printed mushaf explains it, and the indices of
 * the classes it covers. */
data class QvpTajweedLegendEntry(val label: Map<String, String>, val color: Int, val classes: List<Int>)

/**
 * A tajweed colour scheme: the classes of one printed tajweed mushaf, with their labels and
 * colours, and which characters of each word take which class. It holds no Quranic text.
 * Optional: load one only to colour tajweed, and only the scheme the app offers. One scheme
 * serves every page, and [QvpPage.styleTajweed] colours a page that has its letter layer.
 * Call [close] when done; a page keeps no reference to the scheme.
 */
class QvpTajweed(bytes: ByteArray) : AutoCloseable {
    private val nativeHandle = NativeHandle("QvpTajweed", QvpNative.tajweedLoad(bytes), QvpNative::tajweedFree)
    private val h: Long get() = nativeHandle.get()
    /** The engine's handle, for a page to colour from. Throws once the scheme is closed. */
    internal val handle: Long get() = h
    init { require(nativeHandle.isOpen) { "qvp_tajweed_load failed: ${QvpNative.lastError()}" } }

    val isClosed: Boolean get() = !nativeHandle.isOpen
    /**
     * The scheme's header, as JSON: `format`, `scheme`, `name` {ar, en}, `riwayah`,
     * `corpusVersion`, `printed`, `edition` {id, sha256}, `classes` [{id, label, color, priority}],
     * `legend` [{label, color, classes}] and `missing`. A class index is its place in `classes`.
     */
    val headerJson: String = QvpNative.tajweedHeader(h)
    /** How many classes the scheme has. */
    val classCount: Int = QvpNative.tajweedClassCount(h)

    /** The scheme's id, such as `dar-al-maarifa`. */
    val scheme: String
    val riwayah: String
    /** The mushaf's name by language code, and its short name (empty in a scheme that has none). */
    val name: Map<String, String> = texts(0, 0)
    val shortName: Map<String, String> = texts(1, 0)
    /** The classes, in class order. */
    val classes: List<QvpTajweedClass> = List(classCount) { i ->
        QvpTajweedClass(i, QvpNative.tajweedClassId(h, i), texts(2, i),
            QvpNative.tajweedClassColor(h, i), QvpNative.tajweedClassPriority(h, i))
    }
    /** The printed legend: one entry a colour, with the classes it covers. */
    val legend: List<QvpTajweedLegendEntry> = List(QvpNative.tajweedLegendCount(h)) { i ->
        val v = QvpNative.tajweedLegend(h, i)!!
        QvpTajweedLegendEntry(texts(3, i), v[0], v.drop(1))
    }
    init {
        val s = QvpNative.tajweedInfoStrings(h)
        scheme = s[0]; riwayah = s[1]
    }

    private fun texts(of: Int, index: Int): Map<String, String> {
        val v = QvpNative.tajweedTexts(h, of, index)
        return (v.indices step 2).associate { v[it] to v[it + 1] }
    }

    /** The colour of class [index], 0xRRGGBBAA; 0 when the scheme has no such class. */
    fun classColor(index: Int): Int = QvpNative.tajweedClassColor(h, index)

    /** Free the native scheme. A second call does nothing. */
    override fun close() = nativeHandle.close()
}
