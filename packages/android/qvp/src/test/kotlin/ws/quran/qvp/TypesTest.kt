package ws.quran.qvp

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class TypesTest {
    @Test
    fun colorsRoundTripBetweenRgbaAndArgb() {
        val rgba = 0x1a73e8cc
        assertEquals(rgba, QvpColor.rgba(QvpColor.argb(rgba)))
        assertEquals(0x1a73e8ff, QvpColor.parse("#1a73e8"))
        assertEquals(0xaabbccff.toInt(), QvpColor.parse("#abc"))
        // alpha rounds to the nearest step: 0.5 is 0x80 in every wrapper, not 0x7f
        assertEquals(0x1a73e880, QvpColor.withAlpha(0x1a73e8ff, 0.5f))
        assertEquals(0x1a73e880, QvpColor.parse("#1a73e8", 0.5f))
        assertEquals(0xd6a3264d.toInt(), QvpColor.parse("#d6a326", 0.3f))
        // a NaN alpha is 0 and an out-of-range one clamps, in every wrapper
        assertEquals(0x1a73e800, QvpColor.parse("#1a73e8", Float.NaN))
        assertEquals(0x1a73e8ff, QvpColor.withAlpha(0x1a73e800, 2f))
    }

    /** `QvpDefaults.all` names every constant of the object, so a host that reads the table whole misses none. */
    @Test
    fun defaultsTableListsEveryConstant() {
        val camel = { name: String -> name.lowercase().split('_').let { it[0] + it.drop(1).joinToString("") { p -> p.replaceFirstChar(Char::uppercase) } } }
        val constants = QvpDefaults::class.java.declaredFields
            .filter { java.lang.reflect.Modifier.isStatic(it.modifiers) && it.type.isPrimitive }
            .map { camel(it.name) }.toSet()
        assertEquals(constants, QvpDefaults.all.keys)
        assertEquals(QvpDefaults.SELECTION_PAD_X, QvpDefaults.all["selectionPadX"])
    }

    /** What the React Native bridge exports equals the decimals in qvp.h, not a widened float
     * (0.6f widened is 0.6000000238418579). The header copy is read from the module's sources. */
    @Test
    fun exportedDefaultsEqualTheHeaderDecimals() {
        val header = generateSequence(java.io.File(System.getProperty("user.dir"))) { it.parentFile }
            .flatMap { sequenceOf(java.io.File(it, "src/main/cpp/qvp.h"), java.io.File(it, "packages/android/qvp/src/main/cpp/qvp.h")) }
            .firstOrNull { it.isFile } ?: error("qvp.h not found above " + System.getProperty("user.dir"))
        val camel = { name: String -> name.lowercase().split('_').let { it[0] + it.drop(1).joinToString("") { p -> p.replaceFirstChar(Char::uppercase) } } }
        val fromHeader = Regex("""#define QVP_DEFAULT_([A-Z_]+)\s+(0x[0-9a-fA-F]+u?|[0-9.]+f?)""").findAll(header.readText()).associate { m ->
            val raw = m.groupValues[2]
            // `u` closes a hex colour and `f` a decimal; a hex digit f is part of the number
            camel(m.groupValues[1]) to (if (raw.startsWith("0x")) raw.removePrefix("0x").removeSuffix("u").toLong(16).toDouble() else raw.removeSuffix("f").toDouble())
        }
        assertEquals(fromHeader, QvpDefaults.decimal)
        assertEquals(0.6, QvpDefaults.decimal["selectionPadX"])
        assertEquals(1.2, QvpDefaults.decimal["highlightPadX"])
    }

    /** conformance/parsing.tsv: the strings every wrapper reads alike, through the engine. */
    @Test
    fun parsingFollowsTheSharedCases() {
        var dir = java.io.File("").absoluteFile
        while (!java.io.File(dir, "conformance/parsing.tsv").exists()) dir = dir.parentFile
        var n = 0
        for (line in java.io.File(dir, "conformance/parsing.tsv").readLines()) {
            if (line.startsWith("#")) continue
            val f = line.split('\t')
            n++
            if (f[2] == "-") {
                assertThrows(line, IllegalArgumentException::class.java) { if (f[0] == "color") QvpColor.parse(f[1]) else Target.parse(f[1]) }
            } else if (f[0] == "color") {
                assertEquals(line, f[2].toLong(16).toInt(), QvpColor.parse(f[1]))
                // a given alpha applies only to a colour that states none
                val alpha = if (f[3] == "1") f[2].toLong(16).toInt() else QvpColor.withAlpha(f[2].toLong(16).toInt(), 0.5f)
                assertEquals(line, alpha, QvpColor.parse(f[1], 0.5f))
            } else if (!f[2].startsWith("word")) {
                assertArrayEquals(line, f[2].split(' ').map { it.toInt() }.toIntArray(), Target.parse(f[1]).arr)
            } else {
                // a word key with no page to look it up in names no word
                assertArrayEquals(line, Target.words(IntArray(0)).arr, Target.parse(f[1]).arr)
            }
        }
        assertEquals(34, n)
    }

    @Test
    fun anUnknownMarkNameIsAnError() {
        assertThrows(IllegalArgumentException::class.java) { markId("no_such_mark") }
        assertThrows(IllegalArgumentException::class.java) { Selector.mark("no_such_mark") }
        assertEquals(255, markId("unknown"))
    }

    @Test
    fun targetParserMatchesTypedTargets() {
        assertArrayEquals(Target.page().arr, Target.parse("page").arr)
        assertArrayEquals(Target.ayah(2, 255).arr, Target.parse("2:255").arr)
        assertArrayEquals(Target.ayahRange(2, 255, 257).arr, Target.parse("2:255-257").arr)
        assertArrayEquals(Target.line(7).arr, Target.parse("line:7").arr)
        assertArrayEquals(Target.surah(36).arr, Target.parse("surah:36").arr)
        assertThrows(IllegalArgumentException::class.java) { Target.parse("not-a-target") }
        // ASCII digits only, as on iOS and the web
        for (key in listOf("line:٧", "surah:٣٦", "٢:٢٥٥", "٢:٢٥٥:٣", "٢:٢٥٥-٢٥٧"))
            assertThrows(key, IllegalArgumentException::class.java) { Target.parse(key) }
    }

    /** The letter selectors carry the header's ids (QVP_SELECTOR_LETTER 16 to WORD_CHARS 19) and
     * their arguments in the order qvp_jni.c reads them: {selector, a, b, c}. */
    @Test
    fun letterSelectorsCarryTheHeaderIds() {
        assertArrayEquals(intArrayOf(16, 3, 1, 0), Selector.letter(3, 1).arr)
        assertArrayEquals(intArrayOf(16, 3, 1, 2), Selector.letter(3, 1, QvpLetterPart.MARKS).arr)
        assertArrayEquals(intArrayOf(17, 3, 1, 4), Selector.letterMark(3, 1, 4).arr)
        assertArrayEquals(intArrayOf(18, 3, 1, 16), Selector.letterMarkNamed(3, 1, 16).arr)
        assertArrayEquals(intArrayOf(19, 3, 0, 2), Selector.wordChars(3, 0, 2).arr)
        // QVP_NONE goes in as -1, which the bridge passes on as 0xFFFFFFFF
        assertArrayEquals(intArrayOf(19, 0, -1, -1), Selector.wordChars(0, -1, -1).arr)
        assertEquals(listOf(0, 1, 2), listOf(QvpLetterPart.ALL, QvpLetterPart.BODY_AND_DOTS, QvpLetterPart.MARKS))
    }

    /** A query reaches the bridge as {text, mark, part}, then the scope's target record. */
    @Test
    fun letterQueryRecordMatchesTheBridge() {
        assertArrayEquals(intArrayOf(0, 0, 0, 0, 0, 0, 0), QvpLetterQuery().ints())
        assertArrayEquals(intArrayOf(0x644, 16, 1, 1, 2, 0, 0), QvpLetterQuery(Target.word(2), 0x644, 16, QvpLetterPart.BODY_AND_DOTS).ints())
        assertArrayEquals(intArrayOf(0, 0, 2, 2, 0, 0, 0, 1, 1, 5), QvpLetterQuery(Target.words(intArrayOf(1, 1, 5)), part = QvpLetterPart.MARKS).ints())
        assertArrayEquals(intArrayOf(0, 255, 0, 4, 1, 1, 2), QvpLetterQuery(Target.ayahRange(1, 1, 2), mark = 255).ints())
        // a letter given as a character goes in as its code point; no mark name needs the engine here
        assertArrayEquals(intArrayOf(0x1F600, 0, 0, 0, 0, 0, 0), QvpLetterQuery.of(text = "\uD83D\uDE00").ints())
        assertArrayEquals(intArrayOf(0x644, 0, 0, 0, 0, 0, 0), QvpLetterQuery.of(text = "\u0644").ints())
        assertArrayEquals(intArrayOf(0x644, 16, 1, 1, 2, 0, 0), QvpLetterQuery(Target.word(2), "\u0644", 16, QvpLetterPart.BODY_AND_DOTS).ints())
    }

    /** A query's text is its character and its code point the same as a number; "" is any
     * letter, and a text that is not one Unicode scalar throws, as a bad target does. */
    @Test
    fun letterQueryTextIsOneCharacter() {
        val lam = QvpLetterQuery(text = "\u0644")
        assertEquals("\u0644", lam.text)
        assertEquals(0x644, lam.codePoint)
        assertArrayEquals(lam.ints(), QvpLetterQuery(codePoint = 0x644).ints())
        assertEquals("\uD83D\uDE00", QvpLetterQuery(text = "\uD83D\uDE00").text)
        assertEquals(0x1F600, QvpLetterQuery(text = "\uD83D\uDE00").codePoint)
        for (any in listOf(QvpLetterQuery(text = ""), QvpLetterQuery.of(), QvpLetterQuery.of(text = ""), QvpLetterQuery())) {
            assertEquals(0, any.codePoint)
            assertEquals("", any.text)
        }
        for (bad in listOf("\u0644\u0627", "\u0628\u064E", "\uD800", "\uDE00", "ab")) {
            assertThrows(IllegalArgumentException::class.java) { QvpLetterQuery(text = bad) }
            assertThrows(IllegalArgumentException::class.java) { QvpLetterQuery.of(text = bad) }
        }
        // a code point goes to the engine as it is: the engine refuses one that is no Unicode scalar
        assertArrayEquals(intArrayOf(0x110000, 0, 0, 0, 0, 0, 0), QvpLetterQuery(codePoint = 0x110000).ints())
        assertEquals("", QvpLetterQuery(codePoint = 0x110000).text)
    }

    /** The bridge's letter records map to the friendly types field by field: a swap of two fields
     * shows here without a device. */
    @Test
    fun letterRecordsMatchTheBridge() {
        val names = mapOf(0 to "", 1 to "fathah", 12 to "omitted_alif", 16 to "dot")
        val name = { m: Int -> names.getValue(m) }
        val bits = { f: Float -> f.toRawBits() }
        val members = QvpLetterMember.list(intArrayOf(8, 0, 0, 1, 1, 1, 0, 16, 0, 0, 2, 1, 1, 0, 0, 7, -1, 12, 0, 0), name)
        assertEquals(listOf(QvpLetterMember(8, 0, 0, "", isBody = true, isCut = true),
                            QvpLetterMember(1, 0, 16, "dot", isBody = false, isCut = false),
                            QvpLetterMember(2, 1, 1, "fathah", isBody = false, isCut = false),
                            QvpLetterMember(7, -1, 12, "omitted_alif", isBody = false, isCut = false)), members)
        val letter = QvpLetter.of(intArrayOf(4, 1, 2, 0x628, 4, 3, 5, 1, bits(50f), bits(6f), bits(60.5f), bits(24f), 1), members)
        assertEquals(QvpLetter(4, 1, 2, 0x628, "\u0628", 5, 1, 4, 3, 50f, 6f, 60.5f, 24f, true, members), letter)
        assertEquals("\u0628", letter.text)
        assertEquals(0x628, letter.codePoint)
        assertEquals(listOf(1, 2, 7), letter.marks.map { it.path })
        assertEquals(false, QvpLetter.of(intArrayOf(0, 0, -1, 0x648, 0, 0, -1, 0, 0, 0, 0, 0, 0), emptyList()).hasInk)
        val hit = QvpLetterHit.of(intArrayOf(2, -1, 5, 3, 1, 0, bits(0.25f), 12, 0, 1), name)
        assertEquals(QvpLetterHit(2, -1, 5, 3, 1, 0, 0.25f, 12, "omitted_alif", isExact = false, isBody = true), hit)
        assertEquals(QvpLetterHit(0, 0, 8, 0, 0, -1, 0f, 0, "", isExact = true, isBody = false),
                     QvpLetterHit.of(intArrayOf(0, 0, 8, 0, 0, -1, 0, 0, 1, 0), name))
    }

    /** The record the JNI bridge reads a passage spec from, in the order qvp_jni.c states. */
    @Test
    fun passageSpecRecordMatchesTheBridge() {
        assertArrayEquals(floatArrayOf(0f, 1f, 1f, 2f, 0f, 0f, 0f, 0f, QvpDefaults.REFLOW_MAX_STRETCH, 0f), QvpPassageSpec().floats(), 0f)
        val spec = QvpPassageSpec(width = 366f, scale = 0.8f, lineSpacing = 1.2f, padding = 4f, align = QvpPassageAlign.JUSTIFIED,
                                  maxRows = 2, keepAyahMark = true, ellipsisWidth = 12f, maxStretch = -1f)
        assertArrayEquals(floatArrayOf(366f, 0.8f, 1.2f, 4f, 2f, 1f, 2f, 12f, -1f, 0f), spec.floats(), 0f)
        // omitAyahMarks is the last number, so the bridge reads the other nine where it read them before
        assertArrayEquals(floatArrayOf(366f, 0.8f, 1.2f, 4f, 2f, 1f, 2f, 12f, -1f, 1f), spec.copy(omitAyahMarks = true).floats(), 0f)
    }

    /** The dress spec and readout records, in the order qvp_jni.c states. */
    @Test
    fun dressRecordsMatchTheBridge() {
        assertEquals(0, QvpDressSpec().lineArtBits())
        assertEquals(15, QvpDressSpec(lineArt = QvpDressSpec.ALL_LINE_ART).lineArtBits())
        assertEquals(2, QvpDressSpec(lineArt = setOf(QvpOrnamentKind.SURAH_HEADER)).lineArtBits())
        assertEquals(8, QvpDressSpec(lineArt = setOf(QvpOrnamentKind.MARGIN_FRAME)).lineArtBits())
        assertEquals("a lettering has no line art", 0, QvpDressSpec(lineArt = setOf(QvpOrnamentKind.LETTERING)).lineArtBits())
        assertEquals(0, QvpDressSpec().labelBits())
        assertEquals(31, QvpDressSpec(labels = QvpDressSpec.ALL_LABELS).labelBits())
        assertEquals(12, QvpDressSpec(labels = setOf(QvpDressLabel.PAGE_NUMBER, QvpDressLabel.JUZ)).labelBits())
        assertArrayEquals(floatArrayOf(QvpDefaults.BORDER_GAP, 0f, 0f, 0f, 0f, 0f), QvpDressSpec().sizes(), 0f)
        assertArrayEquals(floatArrayOf(8f, 2f, 1.2f, 0.9f, 1.4f, 0f),
                          QvpDressSpec(gap = 8f, bandGap = 2f, ayahMarkScale = 1.2f, pageFrameScale = 0.9f, labelScale = 1.4f).sizes(), 0f)
        assertEquals(null, QvpDressSpec().colorTriples())
        assertArrayEquals(intArrayOf(2, 0, 0xff0000ff.toInt(), 1, 1, 0x00ff00ff),
                          QvpDressSpec(colors = listOf(QvpPartColor(2, 0, 0xff0000ff.toInt()), QvpPartColor(1, 1, 0x00ff00ff))).colorTriples())
        val bits = { f: Float -> f.toRawBits() }
        val info = QvpDressInfo.of(intArrayOf(0, 1, -1, 5, 4, 7, 1, 0, 5, 18, 3, bits(-34.5f), bits(-23.5f), bits(414f), bits(622f)))
        assertEquals(QvpDressInfo(0, 1, null, 5, 4, 7, 1, 0, 5, 18, 3, QvpViewBox(-34.5f, -23.5f, 414f, 622f)), info)
        val labels = floatArrayOf(0f, 2f, 1f, 2f, 300f, 12f, 360f, 30f, 310f, 14f, 358f, 28f, 26f,
                                  5f, 0f, 0f, 1f, 4f, 200f, 24f, 230f, 0f, 0f, 0f, 0f, 215f)
        assertEquals(QvpPageLabel(QvpPageLabelKind.SURAH_NAME, 2, null, 300f, 12f, 360f, 30f, QvpLabelSide.RIGHT, true, 310f, 14f, 358f, 28f, 26f), QvpPageLabel.of(labels, 0))
        assertEquals(QvpPageLabel(QvpPageLabelKind.MARGIN_MARK, 1, QvpMarginMark.NISF_AL_HIZB, 4f, 200f, 24f, 230f, QvpLabelSide.LEFT, false, 0f, 0f, 0f, 0f, 215f), QvpPageLabel.of(labels, 1))
    }

    @Test
    fun theOrnamentLayerIsTheBandTheBaseInkIs() {
        // The page's top is 483 px down the screen, and the band starts 12 px down the page: its
        // content is drawn 12 px up the bitmap, and the bitmap goes 12 px below the page's top.
        assertEquals(QvpPageView.BandBitmap(1626, -12f, 495f), QvpPageView.bandBitmap(12f, 1625.2f, 483f))
        // a magnified band far down the page: one screen of slack above the reader
        assertEquals(QvpPageView.BandBitmap(4096, -2544f, 456f), QvpPageView.bandBitmap(2544f, 4096f, -2088f))
        // under one row it still has one
        assertEquals(1, QvpPageView.bandBitmap(0f, 0.2f, 0f).rows)
    }

    @Test
    fun aBandBitmapHasWholeRowsAndAtLeastOne() {
        // the base ink and the ornament layer of a dressed page take the same rows
        assertEquals(1000, QvpPageView.bandRows(999.2f))
        assertEquals(1000, QvpPageView.bandRows(1000f))
        assertEquals(647, QvpPageView.bandRows(646.7246f))
        assertEquals(1, QvpPageView.bandRows(0f))
        assertEquals(1, QvpPageView.bandRows(0.2f))
        assertEquals(1, QvpPageView.bandRows(-5f))
        assertEquals(1, QvpPageView.bandRows(Float.NaN))
    }
}
