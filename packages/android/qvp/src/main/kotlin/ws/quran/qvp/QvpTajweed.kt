// A printed mushaf's tajweed colours (draws/<scheme>.qtd of @quran.ws/tajweed-schemes), over the
// tajweed section of the C ABI in qvp.h. The engine finds the letters of each class; this file
// marshals the calls. Mirrors QvpTajweed in web/qvp.js. See docs/API.md, "Tajweed".
package ws.quran.qvp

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
    init { require(nativeHandle.isOpen) { "qvp_tajweed_load failed (not a QTD1 file, or a damaged one)" } }

    val isClosed: Boolean get() = !nativeHandle.isOpen
    /**
     * The scheme's header, as JSON: `format`, `scheme`, `name` {ar, en}, `riwayah`,
     * `corpusVersion`, `printed`, `edition` {id, sha256}, `classes` [{id, label, color, priority}],
     * `legend` [{label, color, classes}] and `missing`. A class index is its place in `classes`.
     */
    val headerJson: String = QvpNative.tajweedHeader(h)
    /** How many classes the scheme has. */
    val classCount: Int = QvpNative.tajweedClassCount(h)

    /** The colour of class [index], 0xRRGGBBAA; 0 when the scheme has no such class. */
    fun classColor(index: Int): Int = QvpNative.tajweedClassColor(h, index)

    /** Free the native scheme. A second call does nothing. */
    override fun close() = nativeHandle.close()
}
