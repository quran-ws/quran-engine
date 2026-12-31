// The ornaments of other mushafs and fonts (ornaments.qvo), over the dress section of the C ABI in
// qvp.h. The engine places every ornament; this file marshals the calls and paints what they
// answer. Mirrors QvpOrnaments in web/qvp.js. See docs/API.md, "Dress".
package ws.quran.qvp

import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RadialGradient
import android.graphics.Shader

/**
 * A set of ornaments: the medallions, bands and borders of other mushafs and fonts, and the
 * letterings of the labels printed around their pages. None of these outlines is part of a page.
 * Each ornament says what it may be published under in its [QvpOrnament.licence]. A page that wears
 * an ornament keeps what it needs, so the set can be closed after a dress. Call [close] when done.
 */
class QvpOrnaments(bytes: ByteArray) : AutoCloseable {
    private val nativeHandle = NativeHandle("QvpOrnaments", QvpNative.ornamentsLoad(bytes), QvpNative::ornamentsFree)
    private val h: Long get() = nativeHandle.get()
    /** The engine's handle, for a page to dress from. Throws once the set is closed. */
    internal val handle: Long get() = h
    init { require(nativeHandle.isOpen) { "qvp_ornaments_load failed: ${QvpNative.lastError()}" } }
    /** The paths built from the set so far, shared by every page that wears it. */
    internal val paths = OrnamentPaths()

    val isClosed: Boolean get() = !nativeHandle.isOpen
    /** How many ornaments the set holds. */
    var count: Int = QvpNative.ornamentCount(h)
        private set
    /** Every ornament, in the set's order: `list[i].index == i`. */
    var list: List<QvpOrnament> = try {
        List(count) { ornament(it) }
    } catch (e: Throwable) {
        // the set is not handed out, so nobody could close it
        close()
        throw e
    }
        private set

    /** Add the ornaments of another file, at any time: the small files of a mushaf, one kind each,
     * or a style's `opening-<style>.qvo`, the decorated frame of its pages 1 and 2. An ornament the
     * set has already is left as it is, and no index changes. A page that wears the set keeps its
     * look until it is dressed again; dress it, then call the view's `resetView()`. Call it on the
     * thread that dresses pages with the set, which in an app is the main thread; pages that wear
     * the set can draw on other threads meanwhile. Throws [IllegalStateException] with the
     * engine's reason when the bytes are refused; the set then stays as it was. */
    fun add(bytes: ByteArray) {
        check(QvpNative.ornamentsAdd(h, bytes) != 0) { "qvp_ornaments_add failed: ${QvpNative.lastError()}" }
        count = QvpNative.ornamentCount(h)
        list = List(count) { ornament(it) }
    }

    private fun ornament(i: Int): QvpOrnament {
        val v = QvpNative.ornamentInfo(h, i) ?: error("qvp_ornament_info failed for $i")
        val s = QvpNative.ornamentStrings(h, i) ?: error("qvp_ornament_info failed for $i")
        val parts = List(v[2]) { k ->
            val p = QvpNative.ornamentPart(h, i, k) ?: error("qvp_ornament_part failed for $i, $k")
            QvpOrnamentPart(k, p[0], p[1] != 0, QvpNative.ornamentPartName(h, i, k) ?: "")
        }
        return QvpOrnament(i, kindOf(v[0], i), lineageOf(v[1], i), s[0], s[1], v[3] != 0,
                           QvpLicence(s[2], s[3], v[4] != 0, s[4]), parts)
    }

    private fun kindOf(k: Int, i: Int) = QvpOrnamentKind.entries.getOrNull(k)
        ?: throw IllegalStateException("ornament $i has an unknown kind $k")
    private fun lineageOf(l: Int, i: Int) = QvpLineage.entries.getOrNull(l)
        ?: throw IllegalStateException("ornament $i has an unknown lineage $l")

    /** The ornament of [kind] in [style], or null when that mushaf has none of that kind. */
    fun find(kind: QvpOrnamentKind, style: String): QvpOrnament? =
        QvpNative.ornamentFind(h, kind.id, style).let { if (it < 0) null else list[it] }

    /** The ornaments of one kind. */
    fun ofKind(kind: QvpOrnamentKind): List<QvpOrnament> = list.filter { it.kind == kind }

    /** Every style in the set, with the ornament it has of each kind or null, in the set's order. */
    fun styles(): List<QvpOrnamentStyle> = List(QvpNative.ornamentStyleCount(h)) { i ->
        val v = QvpNative.ornamentStyle(h, i)!!
        val t = QvpNative.ornamentStyleStrings(h, i)!!
        fun of(k: Int) = if (v[k] < 0) null else list[v[k]]
        QvpOrnamentStyle(t[0], t[1], QvpLineage.entries.first { it.id == v[0] }, of(1), of(2), of(3), of(4))
    }

    /** Free the native set. A second call does nothing. */
    override fun close() = nativeHandle.close()
}

/** One stop of a gradient: where it is, 0 to 1, and its colour, 0xRRGGBBAA. */
data class QvpOrnamentStop(val offset: Float, val color: Int)

/** The gradient of one draw, in the units of its path: from (0, 0) to (1, 0), or when [radial] from
 * (0, 0) out to the unit circle. Its end colours run on past both ends. */
data class QvpOrnamentGradient(val radial: Boolean, val stops: List<QvpOrnamentStop>) {
    /** The gradient as Android paints it. */
    internal val shader: Shader by lazy(LazyThreadSafetyMode.PUBLICATION) {
        // one colour is a gradient to the engine; Android wants two
        val at = if (stops.size == 1) stops + stops else stops
        val colors = IntArray(at.size) { QvpColor.argb(at[it].color) }
        val offsets = FloatArray(at.size) { at[it].offset }
        if (radial) RadialGradient(0f, 0f, 1f, colors, offsets, Shader.TileMode.CLAMP)
        else LinearGradient(0f, 0f, 1f, 0f, colors, offsets, Shader.TileMode.CLAMP)
    }
}

/**
 * One draw of a dressed page's ornament layer. Paint it behind the page ink, under the layout
 * placement [placement] (the same index a page draw carries); null is the border, the labels and
 * their frames, which are drawn in layout space with the identity placement. [path] is in units of its own, every
 * page that wears the set shares it, and [transform] takes it into page units.
 *
 * A [stroke] draw is stroked [strokeWidth] wide, in the path's units, with round caps and round
 * joins, or with joins mitred up to 8 times the width when [mitre]. Any other draw is filled, with
 * the even-odd rule when [evenOdd], which the path is set to. [color] is 0xRRGGBBAA; with a
 * [gradient] to paint with it is the gradient's middle colour. [part] is the part of the
 * ornament's design the draw paints.
 */
class QvpOrnamentDraw(val path: Path, val transform: Matrix, val color: Int, val gradient: QvpOrnamentGradient?, val kind: QvpOrnamentKind,
                      val evenOdd: Boolean, val stroke: Boolean, val strokeWidth: Float, val mitre: Boolean, val part: Int, val placement: Int?) {
    /** Paint the draw on [canvas], whose matrix takes page units to its pixels. [paint] keeps none
     * of what this sets. */
    internal fun paint(canvas: Canvas, paint: Paint) {
        paint.shader = gradient?.shader
        paint.color = if (gradient != null) Color.BLACK else QvpColor.argb(color)
        if (stroke) {
            paint.style = Paint.Style.STROKE; paint.strokeWidth = strokeWidth; paint.strokeCap = Paint.Cap.ROUND
            paint.strokeJoin = if (mitre) Paint.Join.MITER else Paint.Join.ROUND; paint.strokeMiter = 8f
        } else paint.style = Paint.Style.FILL
        canvas.save(); canvas.concat(transform)
        canvas.drawPath(path, paint)
        canvas.restore()
        paint.shader = null
    }
}

/**
 * The paths of an ornament set, by outline number, each built the first time a draw names it. A
 * number is one outline for as long as the set is loaded, so a page turn builds no path. A border
 * has other outlines at other counts of repeats, and a margin frame at another height: past [LIMIT]
 * every path is dropped and the next draws build theirs again.
 */
internal class OrnamentPaths {
    private val paths = HashMap<Long, Path>()
    private var points = 0
    /** How many paths are kept now. */
    val size: Int @Synchronized get() = paths.size

    /** The path of one outline under one fill rule. [ops] and [pts] ask the engine for the outline. */
    @Synchronized fun path(number: Int, evenOdd: Boolean, ops: (Int) -> ByteArray, pts: (Int) -> FloatArray): Path {
        val key = (number.toLong() and 0xffffffffL) * 2 + if (evenOdd) 1 else 0
        paths[key]?.let { return it }
        val xy = pts(number)
        if (points + xy.size / 2 > LIMIT) { paths.clear(); points = 0 }
        val path = buildPath(ops(number), 0, xy, 0)
        path.fillType = if (evenOdd) Path.FillType.EVEN_ODD else Path.FillType.WINDING
        points += xy.size / 2; paths[key] = path
        return path
    }

    companion object {
        /** How many points the set keeps: 5 borders of the deepest design. */
        const val LIMIT = 1_000_000
    }
}

/** The path of [count] ops from [firstOp] on, whose points start at [firstPt], as QvpGeometry has
 * them: move, line, quad, cubic and close. */
internal fun buildPath(ops: ByteArray, firstOp: Int, pts: FloatArray, firstPt: Int, count: Int = ops.size - firstOp): Path {
    val p = Path(); var k = firstPt
    for (o in firstOp until firstOp + count) when (ops[o].toInt()) {
        0 -> { p.moveTo(pts[k], pts[k + 1]); k += 2 }
        1 -> { p.lineTo(pts[k], pts[k + 1]); k += 2 }
        2 -> { p.quadTo(pts[k], pts[k + 1], pts[k + 2], pts[k + 3]); k += 4 }
        3 -> { p.cubicTo(pts[k], pts[k + 1], pts[k + 2], pts[k + 3], pts[k + 4], pts[k + 5]); k += 6 }
        4 -> p.close()
    }
    return p
}

/** The draws of an ornament display list, from the records of qvp_jni.c: 14 ints a draw and 2 a
 * stop. [path] answers the path of an outline under a fill rule. */
internal fun ornamentDraws(draws: IntArray, stops: IntArray, path: (Int, Boolean) -> Path): List<QvpOrnamentDraw> = List(draws.size / 14) { i ->
    val r = i * 14
    val f = { k: Int -> Float.fromBits(draws[r + k]) }
    val flags = draws[r + 2]; val first = draws[r + 6]; val n = draws[r + 7]
    val evenOdd = flags and DRAW_EVENODD != 0
    // the engine's [a b c d tx ty], as the rows of an Android matrix
    val transform = Matrix().apply { setValues(floatArrayOf(f(8), f(10), f(12), f(9), f(11), f(13), 0f, 0f, 1f)) }
    val gradient = if (n == 0) null else QvpOrnamentGradient(flags and DRAW_RADIAL != 0, List(n) { k ->
        QvpOrnamentStop(Float.fromBits(stops[(first + k) * 2]), stops[(first + k) * 2 + 1])
    })
    QvpOrnamentDraw(path(draws[r], evenOdd), transform, draws[r + 1], gradient, QvpOrnamentKind.entries[flags and 0xff], evenOdd,
                    flags and DRAW_STROKE != 0, f(3), flags and DRAW_MITRE != 0, draws[r + 4], draws[r + 5].let { if (it == -1) null else it })
}

/** QVP_DRAW_*: a dress draw's flags above its kind. */
private const val DRAW_EVENODD = 1 shl 8
private const val DRAW_STROKE = 2 shl 8
private const val DRAW_MITRE = 4 shl 8
private const val DRAW_RADIAL = 16 shl 8
