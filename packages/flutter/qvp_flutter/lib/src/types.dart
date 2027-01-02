// Plain data types of the Dart API: the structs the engine reads back, and the specs it takes.
import 'dart:ui' show Color, Gradient, Offset, Path, Rect, Shader;

import 'package:flutter/foundation.dart';

/// `QVP_NONE`: absent index.
const int qvpNone = 0xffffffff;

// ───────────── enums (ints, so they interoperate with the geometry table) ─────────────

/// `QVP_KIND_*`
abstract final class QvpKind {
  /// The path kinds. [body] is a letter's body and [mark] a mark on a word. [ayahNumber]
  /// is the numeral in an ayah mark, and [ayahMarkOrnament] the ring around it.
  /// [headerInk] is the ink of a surah header, and [ornament] a printed ornament, such as
  /// the frame around a surah name. [pageNumber] is the printed page number, and [runningHead] the surah name and
  /// juz printed above the page. [other] is a path the source did not classify.
  static const int body = 0,
      mark = 1,
      ayahNumber = 2,
      ayahMarkOrnament = 3,
      headerInk = 4,
      ornament = 5,
      pageNumber = 6,
      runningHead = 7,
      other = 255;
}

/// `QVP_FAMILY_*`
abstract final class QvpFamily {
  /// The families: [none] for a path that is not a mark, then [diacritic], [tanwin], [dots],
  /// [waqf], [sifr], [sajdah] and [readingSign] as the source classes them.
  static const int none = 0,
      diacritic = 1,
      tanwin = 2,
      dots = 3,
      waqf = 4,
      sifr = 5,
      sajdah = 6,
      readingSign = 7;
}

/// `QVP_CATEGORY_*`
abstract final class QvpCategory {
  /// The categories of the mark taxonomy: [none] for a path that is not a mark, then
  /// [harakah], [tanwin], [letterDot], [orthographic], [dabt], [waqf], [readingSign] and
  /// [standalone].
  static const int none = 0,
      harakah = 1,
      tanwin = 2,
      letterDot = 3,
      orthographic = 4,
      dabt = 5,
      waqf = 6,
      readingSign = 7,
      standalone = 8;
}

/// `QVP_DECORATION_*`
abstract final class QvpDecorationKind {
  /// The decoration kinds: an ayah mark, a surah name, the basmalah, a division mark, a
  /// sajdah mark, the printed page number and the running head. [other] is a decoration
  /// the source did not classify.
  static const int ayahMark = 0,
      surahName = 1,
      basmalah = 2,
      divisionMark = 3,
      sajdahMark = 4,
      pageNumber = 5,
      runningHead = 6,
      other = 255;
}

/// `QVP_LETTER_PART_*`: what part of a letter a letter selector ([Sel.letter]) or a letter
/// query ([QvpLetterQuery]) takes.
abstract final class QvpLetterPart {
  /// The parts. [all] takes every member of the letter. [bodyAndDots] takes each member at
  /// the letter's own offset: the body, its dots, and a sign that is part of the code point,
  /// such as a hamzah. [marks] takes every other member.
  static const int all = 0, bodyAndDots = 1, marks = 2;
}

/// What a sign written beside a word is (`QVP_SIGN_*`), in the order of the codes.
enum QvpSignKind {
  /// The division sign, before its word.
  division,

  /// A waqf sign.
  waqf,

  /// The sajdah sign.
  sajdah,

  /// The line of a sajdah.
  sajdahLine,
}

/// On which side of its word a sign is written.
enum QvpSignSide {
  /// Written before the word.
  before,

  /// Written after the word.
  after,
}

/// A sign written beside a word ([QvpPage.wordSigns]); [sign] is its character.
@immutable
final class QvpSign {
  /// The backend fills one from `qvp_word_signs`.
  const QvpSign({required this.kind, required this.side, required this.sign});

  /// What the sign is.
  final QvpSignKind kind;

  /// Before or after its word.
  final QvpSignSide side;

  /// The sign's character.
  final String sign;

  @override
  bool operator ==(Object other) =>
      other is QvpSign &&
      other.kind == kind &&
      other.side == side &&
      other.sign == sign;
  @override
  int get hashCode => Object.hash(kind, side, sign);
  @override
  String toString() => 'QvpSign($kind, $side, $sign)';
}

/// `QVP_LAYER_*` — style layers (higher wins).
abstract final class QvpLayer {
  /// The named layers. A rule on a higher layer wins over one on a lower layer.
  static const int base = 0,
      theme = 10,
      highlight = 50,
      selection = 60,
      top = 100;
}

/// The defaults every wrapper shares (`QVP_DEFAULT_*` in qvp.h; the parity check compares them).
/// Colours are 0xRRGGBBAA, lengths page units.
abstract final class QvpDefaults {
  /// The colours, 0xRRGGBBAA: the page ink, a highlight's ink and band, the selection band, a
  /// mask block and the grey of a reveal.
  static const int ink = 0x231f20ff,
      highlightInk = 0x1a73e8ff,
      highlightBand = 0xd6a3264d,
      selectionBand = 0x2d6fd640,
      maskBlock = 0xd9d4c8ff,
      revealGrey = 0xc9c4b8ff;

  /// The pads, the seam, [tapDistance], [maskPad], [maskRadius] and [cropPad] are page
  /// units. The others are ratios. [gapBias] is the share of a gap the hit test gives the
  /// word before it. [aspectSlack] bounds how wide a view's content gets.
  /// [ayahMarkScaleScan] is a scanned medallion's size in a dress, against the printed ring.
  /// [borderGap] is the free space between the text and the border, in page units.
  static const double highlightPadX = 1.2,
      highlightPadY = 0,
      highlightSeam = 0.25,
      selectionPadX = 0.6,
      gapBias = 0.6,
      tapDistance = 6,
      aspectSlack = 1.15,
      maskPad = 0.6,
      maskRadius = 0.8,
      cropPad = 2,
      ayahMarkScaleScan = 1.5,
      borderGap = 12,
      borderGapY = 1;

  /// The lines of a mushaf page's grid, and how many steps a reveal lights at once.
  static const int gridLines = 15, revealLit = 1;

  /// The reader's pinch and swipe: the engine's own limits, which every platform holds to.
  static const double minZoom = 0.5, maxZoom = 12, zoomedThreshold = 1.02;

  /// What makes a drag a page swipe. It must be [swipeAxisRatio] times longer across than
  /// down. It must also go [swipeDistance] px, or end at [swipeVelocity] px per second.
  static const double swipeAxisRatio = 1.5,
      swipeDistance = 40,
      swipeVelocity = 500;

  /// [zoomSnapHysteresis] is how far past the midpoint between two zoom steps a pinch must
  /// reach before it commits to the next step, either way, as a factor: 0.03 means 1.03 times
  /// the midpoint going up, and the midpoint divided by 1.03 going down. When a short reach
  /// from the current step is nearer than the midpoint, the factor applies to that reach. It
  /// holds a finger that rests on the line from flickering between two layouts.
  /// [zoomQuantum] is the smallest change in reflow zoom a free pinch asks the page for.
  static const double zoomSnapHysteresis = 0.03, zoomQuantum = 0.01;

  /// How far a justified row's gaps may open, as a multiple of the usual air between two
  /// words: what a reflowed page and a passage stretch to unless the host says otherwise.
  static const double reflowMaxStretch = 2;

  /// How far a reflowed row much shorter than its neighbours opens towards them, as a share
  /// of the difference.
  static const double reflowRelax = 0.5;

  /// The tallest band of ink a view draws at once, in viewport px: what
  /// [QvpPage.layoutInkBand] holds a band to by default.
  static const double maxInkHeight = 4096;

  /// How long a view takes to fade the surround of an enlarged page out, and back, in
  /// milliseconds, and the ink the text has at the start of it.
  static const double surroundFadeMs = 220, surroundFadeInk = 0.4;
}

/// The engine's name tables (`QVP_NAMES_*`), loaded from the engine when a [QvpEngine] opens.
/// No table lives in this package.
abstract final class QvpNames {
  /// The table ids, as `QVP_NAMES_*` numbers them.
  static const int mark = 0,
      kind = 1,
      family = 2,
      category = 3,
      decoration = 4,
      division = 5,
      place = 6;
  static final Map<int, List<String>> _tables = {};

  /// Every name of a table, index = id. Empty until a [QvpEngine] has opened.
  static void setTable(int table, List<String> names) => _tables[table] = names;

  /// Every name of [table], at the index of its id. Empty until a [QvpEngine] has opened.
  static List<String> of(int table) => _tables[table] ?? const [];

  /// A name's id in a table; 'unknown' is 255. Throws an [ArgumentError] for
  /// a name the table does not have.
  static int idOf(int table, Object v) {
    if (v is int) return v;
    final i = of(table).indexOf(v as String);
    if (i >= 0) return i;
    if (v == 'unknown') return 255;
    throw ArgumentError('the engine has no name \'$v\'');
  }
}

/// `QVP_DIVISION_*`
abstract final class QvpDiv {
  /// The division ids.
  static const int juz = 0, hizb = 1, nisf = 2, rubuAlHizb = 3;

  /// Every division name, at the index of its id.
  static List<String> get names => QvpNames.of(QvpNames.division);

  /// The division id of [k]: an int passes through, and a name resolves through the engine's
  /// table. `rubuAlHizb` and `rubu_al_hizb` both work; an unknown name is 255.
  static int of(Object k) => k is int
      ? k
      : QvpNames.idOf(
          QvpNames.division,
          k == 'rubuAlHizb' ? 'rubu_al_hizb' : k,
        );
}

/// Mark ids ↔ names, from the engine. Index = id; 255 = unknown.
abstract final class QvpMark {
  /// Every mark name, at the index of its id.
  static List<String> get names => QvpNames.of(QvpNames.mark);

  /// Mark id from a name or an id. 'unknown' is 255; a name the engine does not have throws an
  /// [ArgumentError].
  static int id(Object m) {
    if (m is int) return m;
    final i = QvpNames.idOf(QvpNames.mark, m);
    return i == 0 ? 255 : i;
  }
}

/// Path opcodes in [QvpPage.ops].
abstract final class QvpOp {
  /// The opcodes. [moveTo] and [lineTo] read one point from [QvpPage.pts], [quadTo] two,
  /// [cubicTo] three, and [close] none.
  static const int moveTo = 0, lineTo = 1, quadTo = 2, cubicTo = 3, close = 4;
}

// ───────────── colours ─────────────

/// An alpha of 0..1 as 0..255, rounded to the nearest step; NaN and out-of-range values clamp first.
int _alpha8(double alpha) =>
    ((alpha.isNaN ? 0.0 : alpha.clamp(0.0, 1.0)) * 255).round();

/// An option of [byName] given by its code or its name; anything else throws an
/// [ArgumentError].
int qvpCode(String what, Map<String, int> byName, Object v) {
  if (v is int && byName.containsValue(v)) return v;
  final code = byName[v];
  if (code != null) return code;
  throw ArgumentError('$what: \'$v\' is not one of ${byName.keys.join(', ')}');
}

/// The engine's readers of colour and target strings. A [QvpEngine] sets them when it opens.
abstract final class QvpParsers {
  /// `qvp_color_parse`: null for a string that is no colour.
  static ({int rgba, bool statesAlpha})? Function(String text)? color;

  /// `qvp_target_parse`: null for a string that names no target.
  static QvpTarget? Function(String text)? target;

  static F _open<F>(F? f) =>
      f ??
      (throw StateError(
        'open a QvpEngine first: it reads colours and targets',
      ));
}

/// 0xRRGGBBAA from an int (passed through), a `#rgb` / `#rgba` / `#rrggbb` / `#rrggbbaa`
/// string, or a Flutter [Color]. [alpha] (0..1) applies to strings without alpha and replaces
/// that of Colors. Throws an [ArgumentError] for anything else. The engine reads the string.
int rgba(Object c, [double? alpha]) {
  if (c is int) return c & 0xffffffff;
  if (c is Color) return QvpColor.fromColor(c, alpha);
  final read = c is String ? QvpParsers._open(QvpParsers.color)(c) : null;
  if (read == null) {
    throw ArgumentError(
      'bad colour \'$c\': #rgb, #rgba, #rrggbb, #rrggbbaa, 0xRRGGBBAA or a Color',
    );
  }
  if (read.statesAlpha || alpha == null) return read.rgba;
  return QvpColor.withAlpha(read.rgba, alpha);
}

/// 0xRRGGBBAA ↔ Flutter [Color].
abstract final class QvpColor {
  /// The Flutter [Color] of a 0xRRGGBBAA value.
  static Color toColor(int rgba) => Color.fromARGB(
    rgba & 0xff,
    (rgba >> 24) & 0xff,
    (rgba >> 16) & 0xff,
    (rgba >> 8) & 0xff,
  );

  /// The 0xRRGGBBAA value of [c]. [alpha] (0 to 1) replaces its alpha.
  static int fromColor(Color c, [double? alpha]) {
    final a = alpha != null ? _alpha8(alpha) : (c.a * 255).round();
    return (((c.r * 255).round() << 24) |
            ((c.g * 255).round() << 16) |
            ((c.b * 255).round() << 8) |
            a) &
        0xffffffff;
  }

  /// CSS-style string `#rrggbbaa`.
  static String hex(int rgba) => '#${rgba.toRadixString(16).padLeft(8, '0')}';

  /// [rgba] with its alpha set to [alpha], 0 to 1.
  static int withAlpha(int rgba, double alpha) =>
      (rgba & 0xffffff00) | _alpha8(alpha);
}

// ───────────── selectors & targets ─────────────

/// What a style rule applies to (`QvpSelector`, `QVP_SELECTOR_*`). Build with [Sel].
@immutable
final class QvpSelector {
  /// A selector from its `QVP_SELECTOR_*` code and up to three arguments. [Sel] builds them by
  /// name.
  const QvpSelector(this.selector, [this.a = 0, this.b = 0, this.c = 0]);

  /// The `QVP_SELECTOR_*` code, and its arguments in the order [Sel] takes them; unused ones
  /// are 0.
  final int selector, a, b, c;

  /// The same as [selector].
  int get code => selector;

  /// The same as [a].
  int get argA => a;

  /// The same as [b].
  int get argB => b;

  /// The same as [c].
  int get argC => c;

  @override
  String toString() => 'Sel($selector,$a,$b,$c)';
}

/// Selector constructors (same names as web/qvp.js `Sel`).
abstract final class Sel {
  /// Every path on the page.
  static QvpSelector page() => const QvpSelector(0);

  /// One path, by its index in the path table.
  static QvpSelector path(int i) => QvpSelector(1, i);

  /// The [n]th path of word [w], from 0, in file order.
  static QvpSelector wordPath(int w, int n) => QvpSelector(2, w, n);

  /// The [n]th mark of word [w], from 0, counting marks only.
  static QvpSelector wordMark(int w, int n) => QvpSelector(3, w, n);

  /// The [n]th mark named [mark] in word [w], from 0. [mark] is a mark id or name.
  static QvpSelector wordMarkNamed(int w, Object mark, [int n = 0]) =>
      QvpSelector(4, w, QvpMark.id(mark), n);

  /// The letter bodies of word [w], without its marks.
  static QvpSelector wordBody(int w) => QvpSelector(5, w);

  /// The marks of word [w], without its letter bodies.
  static QvpSelector wordMarks(int w) => QvpSelector(6, w);

  /// Every path of word [w].
  static QvpSelector word(int w) => QvpSelector(7, w);

  /// Every path of ayah [a] of surah [s] on this page.
  static QvpSelector ayah(int s, int a) => QvpSelector(8, s, a);

  /// Every path on printed line [n], from 1.
  static QvpSelector line(int n) => QvpSelector(9, n);

  /// Every mark named [m] on the page. [m] is a mark id or name, such as `shaddah`.
  static QvpSelector mark(Object m) => QvpSelector(10, QvpMark.id(m));

  /// Every mark of [QvpCategory] [c].
  static QvpSelector category(int c) => QvpSelector(11, c);

  /// Every path of [QvpFamily] [f].
  static QvpSelector family(int f) => QvpSelector(12, f);

  /// Every path of [QvpKind] [k].
  static QvpSelector kind(int k) => QvpSelector(13, k);

  /// Every path of the decorations of [QvpDecorationKind] [k].
  static QvpSelector decoration(int k) => QvpSelector(14, k);

  /// Every path of decoration [i], by its index in [QvpPage.decorations].
  static QvpSelector decorationIndex(int i) => QvpSelector(15, i);

  // The letter selectors read the page's letter layer ([QvpPage.attachLetters]). With no
  // layer they select nothing, and a rule added before the layer takes it when it comes.

  /// A part ([QvpLetterPart]) of letter [l] of word [w]. A part above 2 is a bad selector.
  static QvpSelector letter(int w, int l, [int part = QvpLetterPart.all]) =>
      QvpSelector(16, w, l, part);

  /// The [n]th mark of letter [l] of word [w], from 0, in text order. Dots count; a body
  /// never does.
  static QvpSelector letterMark(int w, int l, int n) =>
      QvpSelector(17, w, l, n);

  /// Every member of letter [l] of word [w] whose path has the mark [mark], an id or a name.
  /// A body that the page stores as a mark, such as an omitted alif, counts.
  static QvpSelector letterMarkNamed(int w, int l, Object mark) =>
      QvpSelector(18, w, l, QvpMark.id(mark));

  /// The paths that draw sign [index] of word [w], as [QvpPage.wordSigns] counts them.
  static QvpSelector wordSign(int w, int index) => QvpSelector(20, w, index);

  /// The ink of the characters of the `text` of word [w] from code-point offset [from] to [to], both
  /// included, a word-level mark included. Leave out [to] for one character. [from] above
  /// [to] is a bad selector.
  static QvpSelector wordChars(int w, int from, [int? to]) =>
      QvpSelector(19, w, from, to ?? from);
}

/// What resolves to a word list (`QvpTarget`, `QVP_TARGET_*`). Build with [T]
/// or pass a string anywhere a target is accepted: 'page', '2:255', '2:255:3',
/// '2:255-257', 'line:7', 'surah:2'. A `List<int>` of word indices is a target too.
@immutable
final class QvpTarget {
  /// A target from its `QVP_TARGET_*` code and arguments. [T] builds them by name, and [of]
  /// parses the string form.
  const QvpTarget(
    this.target, {
    this.a = 0,
    this.b = 0,
    this.c = 0,
    this.words,
    this.wordKey,
  });

  /// The `QVP_TARGET_*` code, and its arguments in the order [T] takes them; unused ones are 0.
  final int target, a, b, c;

  /// The word indices of a [T.words] target; null for every other kind.
  final List<int>? words;

  /// Numeric code for the target kind.
  int get code => target;

  /// The same as [a].
  int get argA => a;

  /// The same as [b].
  int get argB => b;

  /// The same as [c].
  int get argC => c;

  /// `[surah, ayah, word]` for the '2:255:3' string form; resolved per page via `findWord`.
  final List<int>? wordKey;

  /// Parses the string form: 'page', '2:255', '2:255:3', '2:255-257', 'line:7' or 'surah:2'.
  /// Throws an [ArgumentError] for anything else. The engine reads the string.
  static QvpTarget parse(String s) =>
      QvpParsers._open(QvpParsers.target)(s) ??
      (throw ArgumentError('bad target $s'));

  /// Coerces a String / QvpTarget / `List<int>` to a target.
  static QvpTarget of(Object t) {
    if (t is QvpTarget) return t;
    if (t is String) return parse(t);
    if (t is List<int>) return T.words(t);
    throw ArgumentError('bad target $t');
  }
}

/// Target constructors (same names as web/qvp.js `T`).
abstract final class T {
  /// Every word on the page.
  static QvpTarget page() => const QvpTarget(0);

  /// Word [i], by its index on the page.
  static QvpTarget word(int i) => QvpTarget(1, a: i);

  /// The words at the indices [ws].
  static QvpTarget words(List<int> ws) => QvpTarget(2, words: ws);

  /// The words of ayah [a] of surah [s] on this page.
  static QvpTarget ayah(int s, int a) => QvpTarget(3, a: s, b: a);

  /// The words of ayahs [a] to [b] of surah [s] on this page, both included.
  static QvpTarget ayahRange(int s, int a, int b) =>
      QvpTarget(4, a: s, b: a, c: b);

  /// The words on printed line [n], from 1.
  static QvpTarget line(int n) => QvpTarget(5, a: n);

  /// The words of surah [s] on this page.
  static QvpTarget surah(int s) => QvpTarget(6, a: s);

  /// The words from index [a] to index [b], both included, in either order.
  static QvpTarget range(int a, int b) => QvpTarget(7, a: a, b: b);
}

/// Letters by what they are (`QvpLetterQuery`), for [QvpPage.findLetters] and
/// [QvpPage.styleLetters]: the letters in [scope] that are one character, carry one mark, or
/// both.
@immutable
final class QvpLetterQuery {
  /// [scope] takes anything a target takes: a [QvpTarget], a string such as 'page' or
  /// '2:255', or a `List<int>` of word indices. [text] is the letter's character, one Unicode
  /// scalar, or its code point; '' and 0 take any letter. [mark] is a mark id or name that one of the letter's members
  /// carries; 0 takes any. [part] ([QvpLetterPart]) is what of each letter a style rule takes;
  /// it does not filter [QvpPage.findLetters].
  const QvpLetterQuery({
    this.scope = 'page',
    this.text = '',
    this.mark = 0,
    this.part = QvpLetterPart.all,
  });

  /// The words to look in.
  final Object scope;

  /// The letter's character, one Unicode scalar, or its code point. '' and 0 take any letter.
  final Object text;

  /// A mark id or name. 0 takes any.
  final Object mark;

  /// A [QvpLetterPart] code.
  final int part;

  /// [scope] as a [QvpTarget].
  QvpTarget get target => QvpTarget.of(scope);

  /// [text] as a code point, 0 for ''. Throws an [ArgumentError] for a string that is not one
  /// Unicode scalar. A code point goes to the engine as it is, which refuses one that is no
  /// Unicode scalar.
  int get codePoint {
    final t = text;
    if (t is int) return t;
    final runes = (t as String).runes;
    if (runes.isEmpty) return 0;
    if (runes.length != 1 || (runes.first >= 0xD800 && runes.first <= 0xDFFF)) {
      throw ArgumentError.value(
        t,
        'text',
        'a letter query takes one character',
      );
    }
    return runes.first;
  }

  /// [mark] as a mark id.
  int get markId => QvpMark.id(mark);
}

// ───────────── records ─────────────

/// One word of a page ([QvpPage.words]), in page units.
@immutable
final class QvpWordInfo {
  /// The backend fills one from `qvp_word_info`.
  const QvpWordInfo({
    required this.index,
    required this.surah,
    required this.ayah,
    required this.word,
    required this.line,
    required this.ayahIndex,
    required this.lineIndex,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.text,
    required this.firstPath,
    required this.nPaths,
  });

  /// [index] is the word's position in [QvpPage.words]. [surah], [ayah] and [word] are its key,
  /// each from 1. [line] is the printed line number, from 1, and [lineIndex] and [ayahIndex]
  /// are positions in [QvpPage.lines] and [QvpPage.ayahs]. The word's paths are [nPaths]
  /// paths from [firstPath] in the path table.
  final int index,
      surah,
      ayah,
      word,
      line,
      ayahIndex,
      lineIndex,
      firstPath,
      nPaths;

  /// The word's ink box: left, top, right, bottom.
  final double x0, y0, x1, y1;

  /// `rasm_uthmani`, the text of record (inline in the QVP file).
  final String text;

  /// `surah:ayah:word`
  String get wordKey => '$surah:$ayah:$word';

  /// `surah:ayah`
  String get ayahKey => '$surah:$ayah';
}

/// One ayah fragment of a page ([QvpPage.ayahs]): the part of an ayah on one printed line,
/// in page units.
@immutable
final class QvpAyahInfo {
  /// The backend fills one from `qvp_ayah_info`.
  const QvpAyahInfo({
    required this.index,
    required this.surah,
    required this.ayah,
    required this.fragment,
    required this.fragments,
    required this.flags,
    required this.rubuAlHizb,
    required this.firstWord,
    required this.nWords,
    required this.ayahMarkDecoration,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
  });

  /// [index] is the fragment's position in [QvpPage.ayahs], and [surah] and [ayah] its key.
  /// [fragment] counts from 1 up to [fragments], the number of lines the ayah covers. [flags]
  /// marks a division that starts at the ayah: 1 juz, 2 hizb, 4 `rubu_al_hizb`, 8 nisf. When
  /// any is set, [rubuAlHizb] is the number (1 to 240) that starts there, else 0. The
  /// fragment's words are [nWords] words from [firstWord].
  final int index,
      surah,
      ayah,
      fragment,
      fragments,
      flags,
      rubuAlHizb,
      firstWord,
      nWords;

  /// Deco index of the ayah mark or [qvpNone].
  final int ayahMarkDecoration;

  /// The fragment's ink box: left, top, right, bottom.
  final double x0, y0, x1, y1;
}

/// One printed line of a page ([QvpPage.lines]), in page units.
@immutable
final class QvpLineInfo {
  /// The backend fills one from `qvp_line_info`.
  const QvpLineInfo({
    required this.index,
    required this.lineNumber,
    required this.isHeader,
    required this.firstWord,
    required this.nWords,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.bandY0,
    required this.bandY1,
    required this.center,
  });

  /// [index] is the line's position in [QvpPage.lines], and [lineNumber] its printed number,
  /// from 1. Its words are [nWords] words from [firstWord]; a header line has none.
  final int index, lineNumber, firstWord, nWords;

  /// True for a line that holds a surah name or the basmalah and no words.
  final bool isHeader;

  /// The line's ink box (left, top, right, bottom), its line-spacing band from [bandY0] to
  /// [bandY1], and the y of its body's centre.
  final double x0, y0, x1, y1, bandY0, bandY1, center;
}

/// One decoration of a page ([QvpPage.decorations]): an ayah mark, a surah name, the
/// basmalah, a division mark, a sajdah sign or page furniture, in page units.
@immutable
final class QvpDecorationInfo {
  /// The backend fills one from `qvp_decoration_info`.
  const QvpDecorationInfo({
    required this.index,
    required this.decoration,
    required this.surah,
    required this.ayah,
    required this.line,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.text,
    required this.firstPath,
    required this.nPaths,
  });

  /// [index] is the position in [QvpPage.decorations], and [decoration] the [QvpDecorationKind].
  /// [surah] and [ayah] are the ayah it belongs to, 0 when it has none. [line] is the line
  /// index of its first path, so every decoration has a real line. Its paths are [nPaths]
  /// paths from [firstPath].
  final int index, decoration, surah, ayah, line, firstPath, nPaths;

  /// The decoration's ink box: left, top, right, bottom.
  final double x0, y0, x1, y1;

  /// The decoration's text, such as a surah name; empty when it has none.
  final String text;
}

/// The one hit shape for every hit test (`QvpHit`); the exact variants report distance 0.
/// `isExact` is true only when the point is inside an outline. Indices are -1 when absent.
@immutable
final class QvpHit {
  /// The backend fills one from a hit test, and the page adds [wordKey] and [ayahKey].
  const QvpHit({
    required this.word,
    required this.path,
    required this.decoration,
    required this.line,
    required this.sign,
    required this.distance,
    required this.isExact,
    this.wordKey,
    this.ayahKey,
  });

  /// The word, path, decoration and line index that were hit; -1 for each that is absent.
  final int word, path, decoration, line;

  /// The sign of [word] that [path] draws, as [QvpPage.wordSigns] counts them; -1 for none.
  final int sign;

  /// How far the point is from the ink of the word it chose, in page units; 0 for an exact hit.
  final double distance;

  /// True when the point is inside an outline. A hit on a box alone is false.
  final bool isExact;

  /// `surah:ayah:word` and `surah:ayah` of the word hit; null when no word was hit.
  final String? wordKey, ayahKey;
  @override
  String toString() =>
      'QvpHit(word: $word, path: $path, decoration: $decoration, line: $line, sign: $sign, distance: $distance, isExact: $isExact)';
}

/// One path of a letter ([QvpPage.letterMembers]): a page path, or a piece cut from an
/// outline that joins letters, at an index past the page's own paths. Draw it with the
/// page's geometry and colours, as any other path.
@immutable
final class QvpLetterMember {
  /// The backend fills one from `qvp_letter_members`.
  const QvpLetterMember({
    required this.path,
    required this.at,
    required this.mark,
    required this.markName,
    required this.isBody,
    required this.isCut,
  });

  /// The path index.
  final int path;

  /// The path's code-point offset in the word's `text`, -1 when none. A body and its dots carry the letter's.
  final int at;

  /// The mark id of the path ([QvpMark]); 0 for body ink and for a piece.
  final int mark;

  /// The name of [mark], as the engine names it ([QvpEngine.markName]); '' for body ink.
  final String markName;

  /// True for a body member of the letter.
  final bool isBody;

  /// True for a piece cut from an outline that joins letters.
  final bool isCut;

  @override
  bool operator ==(Object other) =>
      other is QvpLetterMember &&
      other.path == path &&
      other.at == at &&
      other.mark == mark &&
      other.markName == markName &&
      other.isBody == isBody &&
      other.isCut == isCut;

  @override
  int get hashCode => Object.hash(path, at, mark, markName, isBody, isCut);

  @override
  String toString() =>
      'QvpLetterMember(path: $path, at: $at, mark: $mark, markName: $markName, isBody: $isBody, isCut: $isCut)';
}

/// One letter of a word ([QvpPage.letter], [QvpPage.letters]), with its members.
@immutable
final class QvpLetter {
  /// The backend fills one from `qvp_letter_info` and `qvp_letter_members`.
  const QvpLetter({
    required this.word,
    required this.index,
    required this.at,
    required this.codePoint,
    required this.nMembers,
    required this.nMarks,
    required this.moreAt,
    required this.nMoreAt,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.hasInk,
    required this.members,
  });

  /// The word, and the letter's index in it.
  final int word, index;

  /// The letter's code-point offset in the word's `text` in its word, -1 when none.
  final int at;

  /// The letter's character, as a code point.
  final int codePoint;

  /// How many members the letter has, and how many of them are not body, dots included.
  final int nMembers, nMarks;

  /// The first other offset the body draws, such as a tatweel, -1 when none, and how many
  /// such offsets there are. [QvpPage.letterAtOffset] gives the letter of each one.
  final int moreAt, nMoreAt;

  /// The letter's box in page units: the union of its members' boxes. A piece can reach past
  /// its word's box.
  final double x0, y0, x1, y1;

  /// False when no member has an outline.
  final bool hasInk;

  /// The paths of the letter, in the engine's order: the bodies first, then the marks in text
  /// order.
  final List<QvpLetterMember> members;

  /// The letter's character, as a string.
  String get text => String.fromCharCode(codePoint);

  /// The members that are not body, in text order: `marks[n]` is what
  /// `Sel.letterMark(word, index, n)` takes.
  List<QvpLetterMember> get marks => [
    for (final m in members)
      if (!m.isBody) m,
  ];

  @override
  String toString() =>
      'QvpLetter(word: $word, index: $index, at: $at, text: $text, members: $members)';
}

/// The letter under a point ([QvpPage.hitTestLetter]). Indices are -1 when absent.
@immutable
final class QvpLetterHit {
  /// The backend fills one from `qvp_hit_test_letter`, and the page adds [wordKey].
  const QvpLetterHit({
    required this.word,
    required this.letter,
    required this.path,
    required this.at,
    required this.line,
    required this.sign,
    required this.distance,
    required this.mark,
    required this.markName,
    required this.isExact,
    required this.isBody,
    this.wordKey,
  });

  /// The word, the letter's index in it (-1 for a word-level mark), the path hit, its
  /// offset, and the word's printed line index.
  final int word, letter, path, at, line;

  /// The sign of [word] that [path] draws, -1 for none.
  final int sign;

  /// 0 on ink and in a letter's counter; otherwise the distance to the letter's box, in page
  /// units.
  final double distance;

  /// The mark id of the path hit: 0 for body ink and a near hit, the mark's id for a body
  /// that the page stores as a mark.
  final int mark;

  /// The name of [mark], as the engine names it ([QvpEngine.markName]); '' for body ink.
  final String markName;

  /// True when the point is on the ink of [path].
  final bool isExact;

  /// True when [path] is a body member of its letter.
  final bool isBody;

  /// `surah:ayah:word` of [word].
  final String? wordKey;

  @override
  String toString() =>
      'QvpLetterHit(word: $word, letter: $letter, path: $path, at: $at, line: $line, sign: $sign, distance: $distance, mark: $mark, markName: $markName, isExact: $isExact, isBody: $isBody)';
}

/// Options of the gap-aware hit test.
@immutable
final class QvpHitOptions {
  /// The defaults: no distance limit, the engine's gap bias, and an exact hit first.
  const QvpHitOptions({
    this.maxDistance = 0,
    this.gapBias = QvpDefaults.gapBias,
    this.preferExact = true,
  });

  /// Page units; <= 0 unlimited.
  final double maxDistance;

  /// The share of a gap between two words that goes to the word before it, 0 to 1. A
  /// negative value is the engine default, [QvpDefaults.gapBias].
  final double gapBias;

  /// True to take a point inside an outline before the nearest word.
  final bool preferExact;
}

/// A band / mask box in layout viewport px (`QvpBox`).
@immutable
final class QvpBox {
  /// The backend fills one from `qvp_highlight_boxes_view`, `qvp_word_bands`,
  /// `qvp_word_bands_view` or `qvp_mask_boxes_view`.
  const QvpBox({
    required this.id,
    required this.line,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.color,
    required this.radius,
  });

  /// [id] is the highlight handle of a highlight band, 0 for a word band or a mask box. [line]
  /// is the line index for a box on a printed page. On a reflowed page a highlight band and a
  /// band from [QvpPage.wordBandsView] carry their row instead. A band from
  /// [QvpPage.wordBands] is in page units and carries the printed line index, and so does a
  /// mask box.
  /// [color] is 0xRRGGBBAA, mid-transition included; 0 for a word band.
  final int id, line, color;

  /// The box (left, top, right, bottom) and its corner radius.
  final double x0, y0, x1, y1, radius;
}

/// The gap-aware box of one word ([QvpPage.hitAreas]): the ink box grown to meet its
/// neighbours and to fill the line band.
@immutable
final class QvpHitArea {
  /// The backend fills one from `qvp_hit_areas` or `qvp_hit_areas_view`.
  const QvpHitArea({
    required this.word,
    required this.line,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.inkX0,
    required this.inkY0,
    required this.inkX1,
    required this.inkY1,
  });

  /// The word index, and the printed line index. On a reflowed page an area from
  /// [QvpPage.hitAreasView] carries its row index instead.
  final int word, line;

  /// The gap-aware box (left, top, right, bottom), and the word's ink box inside it.
  final double x0, y0, x1, y1, inkX0, inkY0, inkX1, inkY1;
}

/// The vertical band of one printed line ([QvpPage.lineBands]), in page units.
@immutable
final class QvpLineBand {
  /// The backend fills one from `qvp_line_bands`.
  const QvpLineBand({
    required this.line,
    required this.lineNumber,
    required this.y0,
    required this.y1,
    required this.mid,
    required this.inkY0,
    required this.inkY1,
  });

  /// The line index, and the printed line number, from 1.
  final int line, lineNumber;

  /// The band from the line spacing ([y0] to [y1]), its middle, and the ink's top and bottom.
  final double y0, y1, mid, inkY0, inkY1;
}

/// How a page reflows when the reader zooms in: the ink grows, fewer words fit a row, the rest
/// move down and the page scrolls. Every field but [zoom] is a typographic knob with a default
/// the engine chose; a reader's control only ever moves [zoom].
@immutable
final class QvpReflowSpec {
  /// The defaults are the engine's: centred rows, fitted breaks, uniform gaps, at a zoom of 1.
  const QvpReflowSpec({
    this.zoom = 1,
    this.fill = 'centered',
    this.breaks = 'fitted',
    this.gaps = 'uniform',
    this.wordGap = 1,
    this.maxStretch = QvpDefaults.reflowMaxStretch,
    this.relax = QvpDefaults.reflowRelax,
  });

  /// 1 or less is the printed page; [QvpPage.zoomSpec] hands back 0 there, as the C header
  /// does. The largest this page can reach is [QvpPage.reflowMaxZoom].
  final double zoom;

  /// `ragged` | `justified` | `centered`; `greedy` | `even` | `fitted` | `printed`; `printed` | `uniform`.
  final String fill, breaks, gaps;

  /// [wordGap] multiplies every gap between words; 0 is 1. [maxStretch] caps how far a justified
  /// row's gaps open, as a multiple of the usual gap: 0 is the engine default and a negative
  /// value is no cap. [relax] is how far a row much shorter than its neighbour opens towards
  /// it, 0 to 1; a negative value is the engine default.
  final double wordGap, maxStretch, relax;

  /// [fill] as the engine's code: 0 ragged, 1 justified, 2 centred. Any other name throws.
  int get fillCode => qvpCode('reflow fill', const {
    'ragged': 0,
    'justified': 1,
    'centered': 2,
  }, fill);

  /// [breaks] as the engine's code: 0 greedy, 1 even, 2 fitted, 3 printed. Any other name
  /// throws.
  int get breaksCode => qvpCode('reflow breaks', const {
    'greedy': 0,
    'even': 1,
    'fitted': 2,
    'printed': 3,
  }, breaks);

  /// [gaps] as the engine's code: 0 printed, 1 uniform (the page's median gap).
  int get gapsCode =>
      qvpCode('reflow gaps', const {'printed': 0, 'uniform': 1}, gaps);

  /// This spec with the given fields changed.
  QvpReflowSpec copyWith({
    double? zoom,
    String? fill,
    String? breaks,
    String? gaps,
    double? wordGap,
    double? maxStretch,
    double? relax,
  }) => QvpReflowSpec(
    zoom: zoom ?? this.zoom,
    fill: fill ?? this.fill,
    breaks: breaks ?? this.breaks,
    gaps: gaps ?? this.gaps,
    wordGap: wordGap ?? this.wordGap,
    maxStretch: maxStretch ?? this.maxStretch,
    relax: relax ?? this.relax,
  );

  @override
  bool operator ==(Object other) =>
      other is QvpReflowSpec &&
      other.zoom == zoom &&
      other.fill == fill &&
      other.breaks == breaks &&
      other.gaps == gaps &&
      other.wordGap == wordGap &&
      other.maxStretch == maxStretch &&
      other.relax == relax;

  @override
  int get hashCode =>
      Object.hash(zoom, fill, breaks, gaps, wordGap, maxStretch, relax);
}

/// What a pinch does to the page.
enum QvpZoomMode {
  /// The pinch lands on the page's own zoom steps and the page reflows onto one. The default:
  /// a reader never ends up at a zoom that breaks the page badly.
  stepped,

  /// The pinch drives the reflow zoom freely, between the printed page and [QvpPage.reflowMaxZoom].
  continuous,

  /// The pinch scales the printed page as it is. The rows never change.
  magnify,
}

/// Where the reader's zoom control stands. A host keeps this beside its [QvpView]. The
/// default, `QvpZoom()`, is stepped and on the printed page, at zoom 1.
@immutable
final class QvpZoom {
  /// The default control: stepped, on the printed page.
  const QvpZoom({
    this.mode = QvpZoomMode.stepped,
    this.step = 0,
    this.zoom = 1,
  });

  /// What a pinch does under this control.
  final QvpZoomMode mode;

  /// 0 is the printed page, 1 upwards the page's own steps. What [QvpZoomMode.stepped] reads.
  final int step;

  /// The size in force, 1 at the printed page, whichever field the mode steers by.
  final double zoom;

  @override
  bool operator ==(Object other) =>
      other is QvpZoom &&
      other.mode == mode &&
      other.step == step &&
      other.zoom == zoom;

  @override
  int get hashCode => Object.hash(mode, step, zoom);
}

/// [QvpPage.layoutInkBand]: the band of the layout a host keeps drawn, in layout px. It sits
/// on the screen at `view.offsetY + view.scale·y`.
@immutable
final class QvpInkBand {
  /// The backend fills one from `qvp_layout_ink_band`.
  const QvpInkBand({required this.top, required this.height});

  /// The band's top and height in layout px. Pass `top` and `top + height` to
  /// [QvpPage.layoutDrawList].
  final double top, height;

  @override
  bool operator ==(Object other) =>
      other is QvpInkBand && other.top == top && other.height == height;

  @override
  int get hashCode => Object.hash(top, height);

  @override
  String toString() => 'QvpInkBand(top: $top, height: $height)';
}

/// A point `p` draws at `offset + scale · p`. The reader's pan and zoom, which the engine moves.
@immutable
final class QvpView {
  /// The defaults are no zoom and no pan.
  const QvpView({this.scale = 1, this.offsetX = 0, this.offsetY = 0});

  /// The zoom, and the pan in viewport px.
  final double scale, offsetX, offsetY;

  @override
  bool operator ==(Object other) =>
      other is QvpView &&
      other.scale == scale &&
      other.offsetX == offsetX &&
      other.offsetY == offsetY;

  @override
  int get hashCode => Object.hash(scale, offsetX, offsetY);
}

/// What a gesture produced: the control to keep, the view to draw with, and whether the page was
/// laid out again under it.
@immutable
final class QvpZoomChange {
  /// The backend fills one from `qvp_zoom_pinch` or `qvp_zoom_to_step`.
  const QvpZoomChange({
    required this.zoom,
    required this.view,
    required this.relaid,
  });

  /// The control to keep for the next gesture.
  final QvpZoom zoom;

  /// The view to draw with.
  final QvpView view;

  /// True when the page was laid out again: read [QvpPage.readLayout] and redraw.
  final bool relaid;
}

/// What a sideways drag means on the page in hand.
enum QvpSideways {
  /// Pan the page. Only a magnified page pans.
  pan,

  /// Turn the page: the page is fitted or reflowed, so it has no sideways travel.
  turnPage,
}

/// Where a group of paths is drawn: `x' = kx · x + dx`, `y' = ky · y + dy`, in page units.
@immutable
final class QvpPlacement {
  /// A placement that shifts by [dx], [dy] and scales by [kx], [ky].
  const QvpPlacement(this.dx, this.dy, this.kx, this.ky);

  /// The placement that leaves a path where it is.
  static const identity = QvpPlacement(0, 0, 1, 1);

  /// The shift in page units, and the scale on each axis.
  final double dx, dy, kx, ky;
}

/// One stroke of a layout: the path to draw, under the placement of that index.
@immutable
final class QvpDraw {
  /// The backend fills one from `qvp_layout_draw_list`.
  const QvpDraw(this.path, this.placement);

  /// The path index on the page, and the index into [QvpPage.layoutPlacements].
  final int path, placement;
}

/// Input of [QvpPage.layout]; lengths in viewport px. Spacing only opens up:
/// `lineSpacing` < 1 is clamped by the engine. `gridLines` 0 = the page's own grid.
final class QvpLayoutSpec {
  /// Every field defaults to the printed page with no padding. Set the viewport size before
  /// you lay out.
  const QvpLayoutSpec({
    this.viewportW = 0,
    this.viewportH = 0,
    this.padTop = 0,
    this.padBottom = 0,
    this.padLeft = 0,
    this.padRight = 0,
    this.lineSpacing = 1,
    this.fillHeight = false,
    this.gridLines = 0,
    this.cropLeft = 0,
    this.cropRight = 0,
    this.maxAspectSlack = 0,
    this.reflow,
    this.bannerZoom = 0,
    this.surahHeaderFrames = true,
    this.keepSurround = false,
  });

  /// The viewport size and the padding inside it, in viewport px. [lineSpacing] multiplies the
  /// printed spacing: 1 is as printed, and a value below 1 is 1.
  final double viewportW,
      viewportH,
      padTop,
      padBottom,
      padLeft,
      padRight,
      lineSpacing;

  /// Reflow the page onto rows of the viewport's own width, or null for the printed page.
  /// The reader's zoom control writes this: see [QvpPage.zoomSpec].
  final QvpReflowSpec? reflow;

  /// True to open the line spacing until the page fills the padded height.
  final bool fillHeight;

  /// The grid to lay the page out inside, in lines; 0 is the page's own ([QvpPage.grid]).
  final int gridLines;

  /// Printed side margins to cut, in page units (0 = keep the print's margins).
  final double cropLeft, cropRight;

  /// The page inside the padding is never wider than its height there times
  /// `pageW / pageH · maxAspectSlack` (0 = no bound).
  final double maxAspectSlack;

  /// How big a banner — a surah name, a basmalah — may get as the reader zooms in, as a
  /// multiple of its PRINTED size. 0 leaves it uncapped: the drawing grows with the words
  /// around it until it fills the row. 1 holds it at the printed size however far the reader
  /// zooms, which is what a host drawing its own frame around the name wants.
  ///
  /// It sits here and not on [reflow] because it must survive the zoom control: a host that
  /// pinches never builds a [QvpReflowSpec] itself — [QvpPage.zoomSpec] does, from this spec.
  final double bannerZoom;

  /// Draw source-native frames around surah names on the printed page. Reflow stays frameless.
  final bool surahHeaderFrames;

  /// Keep a dressed page's border and labels when the reader enlarges it. By default an enlarged
  /// page leaves them out and the text takes the whole width.
  final bool keepSurround;

  /// The reflow zoom the engine reads: [QvpReflowSpec.zoom], or 0 without [reflow].
  double get reflowZoomValue => reflow?.zoom ?? 0;

  /// [QvpReflowSpec.fillCode], or 255 (the engine default) without [reflow].
  int get reflowFillCode => reflow?.fillCode ?? 255;

  /// [QvpReflowSpec.breaksCode], or 255 (the engine default) without [reflow].
  int get reflowBreaksCode => reflow?.breaksCode ?? 255;

  /// [QvpReflowSpec.gapsCode], or 1 (the median gap) without [reflow].
  int get reflowGapsCode => reflow?.gapsCode ?? 1;

  /// [QvpReflowSpec.wordGap], or 1 without [reflow].
  double get reflowWordGapValue => reflow?.wordGap ?? 1;

  /// [QvpReflowSpec.maxStretch], or 0 (the engine default) without [reflow].
  double get reflowMaxStretchValue => reflow?.maxStretch ?? 0;

  /// [QvpReflowSpec.relax], or -1 (the engine default) without [reflow].
  double get reflowRelaxValue => reflow?.relax ?? -1;

  /// This spec with the given fields changed. A null [reflow] keeps the current one.
  QvpLayoutSpec copyWith({
    double? viewportW,
    double? viewportH,
    double? padTop,
    double? padBottom,
    double? padLeft,
    double? padRight,
    double? lineSpacing,
    bool? fillHeight,
    int? gridLines,
    double? cropLeft,
    double? cropRight,
    double? maxAspectSlack,
    QvpReflowSpec? reflow,
    double? bannerZoom,
    bool? surahHeaderFrames,
    bool? keepSurround,
  }) => QvpLayoutSpec(
    viewportW: viewportW ?? this.viewportW,
    viewportH: viewportH ?? this.viewportH,
    padTop: padTop ?? this.padTop,
    padBottom: padBottom ?? this.padBottom,
    padLeft: padLeft ?? this.padLeft,
    padRight: padRight ?? this.padRight,
    lineSpacing: lineSpacing ?? this.lineSpacing,
    fillHeight: fillHeight ?? this.fillHeight,
    gridLines: gridLines ?? this.gridLines,
    cropLeft: cropLeft ?? this.cropLeft,
    cropRight: cropRight ?? this.cropRight,
    maxAspectSlack: maxAspectSlack ?? this.maxAspectSlack,
    reflow: reflow ?? this.reflow,
    bannerZoom: bannerZoom ?? this.bannerZoom,
    surahHeaderFrames: surahHeaderFrames ?? this.surahHeaderFrames,
    keepSurround: keepSurround ?? this.keepSurround,
  );

  @override
  bool operator ==(Object other) =>
      other is QvpLayoutSpec &&
      other.viewportW == viewportW &&
      other.viewportH == viewportH &&
      other.padTop == padTop &&
      other.padBottom == padBottom &&
      other.padLeft == padLeft &&
      other.padRight == padRight &&
      other.lineSpacing == lineSpacing &&
      other.fillHeight == fillHeight &&
      other.gridLines == gridLines &&
      other.cropLeft == cropLeft &&
      other.cropRight == cropRight &&
      other.maxAspectSlack == maxAspectSlack &&
      other.reflow == reflow &&
      other.bannerZoom == bannerZoom &&
      other.surahHeaderFrames == surahHeaderFrames &&
      other.keepSurround == keepSurround;

  @override
  int get hashCode => Object.hash(
    viewportW,
    viewportH,
    padTop,
    padBottom,
    padLeft,
    padRight,
    lineSpacing,
    fillHeight,
    gridLines,
    cropLeft,
    cropRight,
    maxAspectSlack,
    reflow,
    bannerZoom,
    surahHeaderFrames,
    keepSurround,
  );
}

/// Output of [QvpPage.layout]. Page → viewport: `viewX = offsetX + x*scale`, `viewY = offsetY + (y + lineDy[line])*scale`,
/// except on an opening page in a page frame, whose lines are bigger too: there
/// `QvpPage.layoutPlacements()[line]` maps a line.
@immutable
final class QvpLayout {
  /// The backend fills one from `qvp_layout` or `qvp_layout_current`.
  const QvpLayout({
    required this.scale,
    required this.offsetX,
    required this.offsetY,
    required this.contentW,
    required this.contentH,
    required this.lineSpacing,
    required this.lineDy,
    required this.slots,
    this.fitScale = 1,
    this.fitX = 0,
    this.fitY = 0,
    this.reflowed = false,
    this.rows = 0,
  });

  /// [scale], [offsetX] and [offsetY] map page units to viewport px, as the class block says.
  /// [contentW] and [contentH] are the laid-out content in viewport px, padding included. On a
  /// dressed page the content holds the border and the labels too.
  /// [lineSpacing] is the spacing the layout produced, in page units.
  final double scale, offsetX, offsetY, contentW, contentH, lineSpacing;

  /// Whether the page was reflowed onto rows of the viewport's width, and how many rows it made.
  /// When it was, [lineDy] and [slots] describe the rows rather than the printed lines.
  final bool reflowed;

  /// How many rows a reflowed page made; 0 when it was not reflowed.
  final int rows;

  /// The view transform for the content: draw at `fitX + fitScale*viewX`,
  /// `fitY + fitScale*viewY`, and put the host's pan and zoom on top. On a printed page
  /// [fitScale] shrinks the content to fit both the viewport width and height (never above
  /// 1), and the content is centred. On a reflowed page [fitScale] is 1 and the host
  /// scrolls: the content is centred across the viewport, and its top is at the top of the
  /// viewport.
  final double fitScale, fitX, fitY;

  /// Per-line vertical shift in page units (index = line record index).
  final Float32List lineDy;

  /// Per-line `(top, bottom)` slot in viewport px.
  final List<(double, double)> slots;
}

/// One highlight description. Colours accept anything [rgba] does.
@immutable
final class QvpHighlightStyle {
  /// The default is a band at the line spacing's height, in the default highlight colours,
  /// with no fade, on [QvpLayer.highlight].
  const QvpHighlightStyle({
    this.mode = 'band',
    this.height = 'lineSpacing',
    this.ink = QvpDefaults.highlightInk,
    this.band = QvpDefaults.highlightBand,
    this.padX = QvpDefaults.highlightPadX,
    this.padY = 0,
    this.radius = 0,
    this.seam = QvpDefaults.highlightSeam,
    this.transitionMs = 0,
    this.layer = QvpLayer.highlight,
  });

  /// 'ink' | 'band' | 'both'
  final String mode;

  /// 'lineSpacing' | 'ink'
  final String height;

  /// The colour of the words' ink and of the band behind them. Each is anything [rgba] takes.
  final Object ink, band;

  /// Lengths in page units. [padX] pads the band at the sides and [padY] above and below.
  /// [radius] rounds its corners. [seam] is how far the boxes of two neighbouring lines
  /// overlap, so no hairline shows between them.
  final double padX, padY, radius, seam;

  /// The fade in milliseconds, and the style layer the ink colour goes on (see [QvpLayer]).
  final int transitionMs, layer;

  /// [mode] as the engine's code: 0 ink, 1 band, 2 both. Any other name throws.
  int get modeCode =>
      qvpCode('highlight mode', const {'ink': 0, 'band': 1, 'both': 2}, mode);

  /// [height] as the engine's code: 0 line spacing, 1 ink.
  int get heightCode =>
      qvpCode('band height', const {'lineSpacing': 0, 'ink': 1}, height);

  /// [ink] as 0xRRGGBBAA.
  int get inkRgba => rgba(ink);

  /// [band] as 0xRRGGBBAA.
  int get bandRgba => rgba(band);
}

/// A theme: every colour is optional (0 / null = leave alone); `marks` maps mark name or id → colour.
@immutable
final class QvpTheme {
  /// Every colour defaults to null, which leaves it alone.
  const QvpTheme({
    this.ink,
    this.diacritics,
    this.dots,
    this.waqf,
    this.sifr,
    this.ayahMark,
    this.ayahNumber,
    this.surahHeader,
    this.marks = const {},
    this.transitionMs = 0,
  });

  /// The colours, each anything [rgba] takes. [ink] colours the page. [diacritics] colours
  /// harakah, tanwin and maddah. [dots] colours letter dots, [waqf] waqf signs and [sifr] the
  /// sifr family. [ayahMark] colours the ring of an ayah mark and [ayahNumber] its number.
  /// [surahHeader] colours the ink of a surah header.
  final Object? ink,
      diacritics,
      dots,
      waqf,
      sifr,
      ayahMark,
      ayahNumber,
      surahHeader;

  /// A colour for each mark named, keyed by mark id or name.
  final Map<Object, Object> marks;

  /// The fade in milliseconds.
  final int transitionMs;
}

/// One surah on a page ([QvpPage.surahs]): a surah with words here, or one whose name banner
/// or basmalah is here.
@immutable
final class QvpSurah {
  /// The backend fills one from `qvp_surah_at`.
  const QvpSurah({
    required this.number,
    required this.ayahCount,
    required this.hasSurahHeader,
    required this.hasBasmalah,
    required this.place,
    required this.surahHeaderDecoration,
    required this.arabic,
    required this.latin,
    required this.english,
  });

  /// The surah's number, from 1. [ayahCount] is how many ayahs it has in all, but only when
  /// its name banner or basmalah is on this page; a surah that continues from an earlier page
  /// has 0. [surahHeaderDecoration] is the index in [QvpPage.decorations] of its name banner, or
  /// [qvpNone] when the banner is on another page.
  final int number, ayahCount, surahHeaderDecoration;

  /// Whether this page prints the surah's name banner, and whether it prints the basmalah,
  /// which sits below the name and above the surah's first ayah.
  final bool hasSurahHeader, hasBasmalah;

  /// 'makkah' | 'madinah' | '', and the names in Arabic, Latin letters and English. Like
  /// [ayahCount], they come from the name banner or the basmalah on this page: a surah that
  /// continues from an earlier page has every one empty. [QvpAtlas.surah] has them for every
  /// surah.
  final String place, arabic, latin, english;
}

/// A juz, hizb, nisf or `rubu_al_hizb` that starts on a page ([QvpPage.divisions]).
@immutable
final class QvpDivision {
  /// The backend fills one from `qvp_divisions`.
  const QvpDivision({
    required this.division,
    required this.line,
    required this.number,
    required this.surah,
    required this.ayah,
    required this.ayahIndex,
  });

  /// 'juz' | 'hizb' | 'nisf' | 'rubuAlHizb'
  final String division;

  /// The printed line number it starts on, and its number (a juz is 1 to 30). It starts at
  /// ayah [ayah] of surah [surah], which is [QvpPage.ayahs] entry [ayahIndex].
  final int line, number, surah, ayah, ayahIndex;
}

/// A surah heading on a page, in page units ([QvpPage.surahHeaders]) or in viewport px
/// ([QvpPage.surahHeadersView]).
@immutable
final class QvpSurahHeader {
  /// The backend fills one from `qvp_surah_headers` or `qvp_surah_headers_view`.
  const QvpSurahHeader({
    required this.decoration,
    required this.surah,
    required this.line,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.titleX0,
    required this.titleY0,
    required this.titleX1,
    required this.titleY1,
  });

  /// Its index in [QvpPage.decorations], the surah number, and the line index it sits in.
  final int decoration, surah, line;

  /// The box a frame fills: the page's text block wide, the heading's row tall.
  final double x0, y0, x1, y1;

  /// The title ink inside that box, with any native frame left out.
  final double titleX0, titleY0, titleX1, titleY1;
}

/// An ayah medallion on a page, in page units ([QvpPage.ayahMarks]) or in viewport px
/// ([QvpPage.ayahMarksView]).
@immutable
final class QvpAyahMark {
  /// The backend fills one from `qvp_ayah_marks` or `qvp_ayah_marks_view`.
  const QvpAyahMark({
    required this.decoration,
    required this.surah,
    required this.ayah,
    required this.line,
    required this.cx,
    required this.cy,
    required this.r,
    required this.ornamentPath,
    required this.ayahNumberPath,
  });

  /// Its index in [QvpPage.decorations], the ayah it closes, and the line index it is laid out
  /// with. [ornamentPath] is the first path of its ring and [ayahNumberPath] the path of its
  /// number; each is [qvpNone] when the medallion has none. Restyle or hide them by these.
  final int decoration, surah, ayah, line, ornamentPath, ayahNumberPath;

  /// The medallion's centre and radius.
  final double cx, cy, r;
}

/// A drawn hizb rosette on a page ([QvpPage.rosettes]).
@immutable
final class QvpRosette {
  /// The backend fills one from `qvp_rosettes`.
  const QvpRosette({
    required this.decoration,
    required this.surah,
    required this.ayah,
    required this.juz,
    required this.hizb,
    required this.nisf,
    required this.rubuAlHizb,
    required this.rubuAlHizbInHizb,
  });

  /// Its index in [QvpPage.decorations], and the ayah it marks. [juz], [hizb], [nisf] and
  /// [rubuAlHizb] are the division numbers it shows, 0 for each it does not. [rubuAlHizbInHizb]
  /// is which quarter of the hizb it marks, 1 to 4, or 0.
  final int decoration,
      surah,
      ayah,
      juz,
      hizb,
      nisf,
      rubuAlHizb,
      rubuAlHizbInHizb;
}

/// A sajdah sign on a page ([QvpPage.sajdahs]).
@immutable
final class QvpSajdah {
  /// The backend fills one from `qvp_sajdahs`.
  const QvpSajdah({
    required this.decoration,
    required this.surah,
    required this.ayah,
    required this.signPath,
  });

  /// Its index in [QvpPage.decorations], the ayah it belongs to, and the path that draws the
  /// sign.
  final int decoration, surah, ayah, signPath;
}

/// One search hit on a page ([QvpPage.search]).
@immutable
final class QvpMatch {
  /// The backend fills one from `qvp_search`.
  const QvpMatch({
    required this.word,
    required this.index,
    required this.isLooseMatch,
    this.wordKey = '',
    this.text = '',
  });

  /// The word index, and the byte offset of the match in the word's normalised text.
  final int word, index;

  /// True when only the loose fallback found it ([QvpEngine.looseKey]). Tell the reader: the
  /// loose key merges different words.
  final bool isLooseMatch;

  /// The word's `surah:ayah:word`, and its `rasm_uthmani` text.
  final String wordKey, text;
}

/// The crop box of a target ([QvpPage.cropBounds]), in page units.
@immutable
final class QvpCropBounds {
  /// The backend fills one from `qvp_crop_bounds`.
  const QvpCropBounds({
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.nWords,
    required this.ayahMarkDecoration,
  });

  /// The box (left, top, right, bottom), padding included.
  final double x0, y0, x1, y1;

  /// How many words are inside, and the decoration index of the medallion kept in the box, or
  /// [qvpNone].
  final int nWords, ayahMarkDecoration;
}

/// One surah of the atlas ([QvpAtlas.surah]).
@immutable
final class QvpAtlasSurah {
  /// The backend fills one from `qvp_atlas_surah`.
  const QvpAtlasSurah({
    required this.number,
    required this.page,
    required this.ayahCount,
    required this.place,
    required this.arabic,
    required this.latin,
    required this.english,
  });

  /// The surah's number, from 1, the page it starts on, and how many ayahs it has.
  final int number, page, ayahCount;

  /// 'makkah', 'madinah' or '' for the place, and the surah's name in Arabic, in Latin letters
  /// and in English.
  final String place, arabic, latin, english;
}

/// Where a division starts, from the atlas ([QvpAtlas.division]).
@immutable
final class QvpAtlasRubuAlHizb {
  /// The backend fills one from `qvp_atlas_division`.
  const QvpAtlasRubuAlHizb({
    required this.rubuAlHizb,
    required this.surah,
    required this.ayah,
    required this.page,
  });

  /// The `rubu_al_hizb` it starts at (1 to 240), its first ayah, and the page of that ayah.
  final int rubuAlHizb, surah, ayah, page;

  /// `surah:ayah` of the first ayah.
  String get ayahKey => '$surah:$ayah';
}

/// One entry of [QvpPage.styledPaths].
typedef QvpStyledPath = ({int path, int color});

// ───────────── dress: another mushaf's ornaments, and the labels round the page ─────────────

/// What an ornament is for. The order is `QVP_ORNAMENT_*`.
enum QvpOrnamentKind {
  /// The medallion that closes an ayah.
  ayahMark,

  /// The band that carries a surah's name.
  surahHeader,

  /// The border around the page.
  pageFrame,

  /// The ornament around the words of a margin mark.
  marginFrame,

  /// The drawn surah names, juz names, page numbers and margin marks that the labels use.
  lettering,

  /// The decorated frame of the two opening pages, from a file of its own: see
  /// `QvpOrnaments.add`.
  openingFrame,
}

/// Where an ornament's artwork came from. The order is `QVP_LINEAGE_*`.
enum QvpLineage {
  /// A printed mushaf, traced from a scan.
  scan,

  /// A font.
  font,

  /// The outlines of the print's own files.
  vector,
}

/// What an ornament may be redistributed under. Read it before you publish a page wearing it.
@immutable
final class QvpOrnamentLicence {
  /// The backend fills one from `qvp_ornament_info`.
  const QvpOrnamentLicence({
    required this.id,
    required this.status,
    required this.redistributable,
    required this.attribution,
  });

  /// An SPDX id, or empty when the source does not state one.
  final String id;

  /// How sure the catalogue is of [id]: 'confirmed', 'provisional' or 'pending'.
  final String status;

  /// True when [status] is confirmed, so a page wearing the ornament may be published.
  final bool redistributable;

  /// The credit line to show with the ornament.
  final String attribution;
}

/// One printed colour of an ornament's design. A part with alpha 0 is a window the design
/// leaves open (its slot).
@immutable
final class QvpOrnamentPart {
  /// The backend fills one from `qvp_ornament_part`.
  const QvpOrnamentPart({
    required this.index,
    required this.color,
    required this.stroke,
    required this.name,
  });

  /// Its position in [QvpOrnament.parts]: the part number a repaint in [QvpDressSpec.colors]
  /// names.
  final int index;

  /// 0xRRGGBBAA.
  final int color;

  /// True for a line-art part, drawn as constant-width strokes.
  final bool stroke;

  /// The part's name in the catalogue.
  final String name;
}

/// One ornament of a [QvpOrnaments] set.
@immutable
final class QvpOrnament {
  /// The backend fills one from `qvp_ornament_info`.
  const QvpOrnament({
    required this.index,
    required this.kind,
    required this.lineage,
    required this.style,
    required this.riwayah,
    required this.hasPlaques,
    required this.licence,
    required this.parts,
  });

  /// Its index in the set, which is what [QvpDressInfo] reports.
  final int index;

  /// What the ornament is for.
  final QvpOrnamentKind kind;

  /// Where its artwork came from.
  final QvpLineage lineage;

  /// The mushaf or font it comes from.
  final String style;

  /// The riwayah the mushaf prints; empty for a font.
  final String riwayah;

  /// True when a border has plaques of its own for the surah's name, the juz and the page
  /// number.
  final bool hasPlaques;

  /// What the ornament may be redistributed under.
  final QvpOrnamentLicence licence;

  /// The design's printed palette, one entry per colour.
  final List<QvpOrnamentPart> parts;
}

/// A style of a [QvpOrnaments] set, with the ornament it has of each kind or null. A lettering
/// is no part of a style: [QvpOrnaments.ofKind] lists the letterings.
@immutable
final class QvpOrnamentStyle {
  /// [QvpOrnaments.styles] builds these from the set.
  const QvpOrnamentStyle({
    required this.style,
    required this.riwayah,
    required this.lineage,
    this.ayahMark,
    this.surahHeader,
    this.pageFrame,
    this.marginFrame,
  });

  /// The style's name, and the riwayah its mushaf prints (empty for a font).
  final String style, riwayah;

  /// Where its artwork came from.
  final QvpLineage lineage;

  /// The style's medallion, band, border and margin frame; null for each kind it lacks.
  final QvpOrnament? ayahMark, surahHeader, pageFrame, marginFrame;

  /// The ornament of [kind], or null.
  QvpOrnament? of(QvpOrnamentKind kind) => switch (kind) {
    QvpOrnamentKind.ayahMark => ayahMark,
    QvpOrnamentKind.surahHeader => surahHeader,
    QvpOrnamentKind.pageFrame => pageFrame,
    QvpOrnamentKind.marginFrame => marginFrame,
    QvpOrnamentKind.lettering || QvpOrnamentKind.openingFrame => null,
  };

  /// True when the style has all four kinds.
  bool get isComplete =>
      ayahMark != null &&
      surahHeader != null &&
      pageFrame != null &&
      marginFrame != null;
}

/// One label a dressed page can carry. Each is asked for on its own. The order is
/// `QVP_LABELS_*`.
enum QvpDressLabel {
  /// The name of each surah on the page, in the running head.
  surahName,

  /// The number of each surah on the page, in the running head.
  surahNumber,

  /// The juz, or the hizb for a mushaf that prints it there, in the running head.
  juz,

  /// The page's number, under the text.
  pageNumber,

  /// The marks in the margin: the quarters of a hizb, a new juz, a sajdah and a saktah.
  marginMark,
}

/// What [QvpPage.dress] puts on the page. [style] names a mushaf and takes its medallion,
/// band, border and margin frame together. Each of [ayahMark], [surahHeader], [pageFrame] and
/// [marginFrame] is a [QvpOrnament], its index, or a style name, and overrides [style] for that
/// kind. [labels] goes round the text with a border or without one. Lengths are page units.
@immutable
final class QvpDressSpec {
  /// The default asks for nothing, so set [style], one of the kinds or [labels]. The sizes
  /// default to 0, which leaves them to the design and the screen.
  const QvpDressSpec({
    this.style,
    this.ayahMark,
    this.surahHeader,
    this.pageFrame,
    this.marginFrame,
    this.lettering,
    this.labels = const {},
    this.gap = QvpDefaults.borderGap,
    this.gapY = 0,
    this.bandGap = 0,
    this.ayahMarkScale = 0,
    this.pageFrameScale = 0,
    this.labelScale = 0,
    this.atBinding = false,
    this.lineArt = const {},
    this.dark = false,
    this.colors = const [],
  });

  /// A mushaf whose four ornaments are taken together. A style that lacks one of them leaves
  /// that one off.
  final String? style;

  /// A [QvpOrnament], its index or a style name. Null takes [style].
  final Object? ayahMark, surahHeader, pageFrame;

  /// The ornament around the words of a margin mark, chosen as the kinds above. It shows with
  /// [QvpDressLabel.marginMark]. Without one the words stand in the plain medallion of the
  /// lettering.
  final Object? marginFrame;

  /// The lettering the labels are drawn in: a [QvpOrnament], its index or a style name. Null
  /// takes the one of the border's mushaf, or of the worn mushaf, or of `hafs-kfgqpc-1441`, or the first by style id.
  final Object? lettering;

  /// The labels to show. `QvpDressLabel.values.toSet()` is all of them.
  final Set<QvpDressLabel> labels;

  /// The free space between the text and the border beside it.
  final double gap;

  /// The same above the text and below it. 0 takes the default, and a negative value is none.
  final double gapY;

  /// How far a band stays inside the text's column, on each side.
  final double bandGap;

  /// The medallion's size against the printed ring. 0 takes the design's own:
  /// [QvpDefaults.ayahMarkScaleScan] for a scanned mushaf and 1 for a font marker.
  final double ayahMarkScale;

  /// The border's size against its printed proportion. 0 is that proportion, made slimmer on
  /// a phone. The pattern scales as a whole and repeats whole flowers, so nothing is
  /// stretched.
  final double pageFrameScale;

  /// The size of the labels outside a border, and of the margin frame, against the print's.
  /// 0 is the print's own.
  final double labelScale;

  /// True on a page of an open mushaf: it stands at the binding, on the left of an odd page
  /// and on the right of an even one. The room for the margin marks, and what a border leaves
  /// blank beside itself, are then on the outer side of every page, with a mark or without
  /// one, so the text keeps its place as the reader turns the pages. Otherwise a page stands
  /// in the middle of its room.
  final bool atBinding;

  /// The kinds drawn as line art, in the page's ink: their constant-width strokes and solid
  /// shapes alone. A lettering has none.
  final Set<QvpOrnamentKind> lineArt;

  /// True on a dark page: the engine turns the design's paper and ink tones round and keeps
  /// its hues.
  final bool dark;

  /// Repaints: `(ornament, part, colour)`. The ornament is a [QvpOrnament] or its index, and the
  /// colour is anything [rgba] takes, drawn as given on a dark page too. A part left out keeps
  /// the design's own colour.
  final List<(Object, int, Object)> colors;

  /// This spec with the given fields changed. [style] stays. For [ayahMark], [surahHeader],
  /// [pageFrame], [marginFrame] and [lettering], an argument left out keeps the field and null
  /// clears it.
  QvpDressSpec copyWith({
    Object? ayahMark = _keep,
    Object? surahHeader = _keep,
    Object? pageFrame = _keep,
    Object? marginFrame = _keep,
    Object? lettering = _keep,
    Set<QvpDressLabel>? labels,
    double? gap,
    double? gapY,
    double? bandGap,
    double? ayahMarkScale,
    double? pageFrameScale,
    double? labelScale,
    bool? atBinding,
    Set<QvpOrnamentKind>? lineArt,
    bool? dark,
    List<(Object, int, Object)>? colors,
  }) => QvpDressSpec(
    style: style,
    ayahMark: identical(ayahMark, _keep) ? this.ayahMark : ayahMark,
    surahHeader: identical(surahHeader, _keep) ? this.surahHeader : surahHeader,
    pageFrame: identical(pageFrame, _keep) ? this.pageFrame : pageFrame,
    marginFrame: identical(marginFrame, _keep) ? this.marginFrame : marginFrame,
    lettering: identical(lettering, _keep) ? this.lettering : lettering,
    labels: labels ?? this.labels,
    gap: gap ?? this.gap,
    gapY: gapY ?? this.gapY,
    bandGap: bandGap ?? this.bandGap,
    ayahMarkScale: ayahMarkScale ?? this.ayahMarkScale,
    pageFrameScale: pageFrameScale ?? this.pageFrameScale,
    labelScale: labelScale ?? this.labelScale,
    atBinding: atBinding ?? this.atBinding,
    lineArt: lineArt ?? this.lineArt,
    dark: dark ?? this.dark,
    colors: colors ?? this.colors,
  );

  /// [lineArt] as the engine's `QVP_LINE_ART_*` bits.
  int get lineArtBits => lineArt.fold(
    0,
    (acc, k) =>
        k == QvpOrnamentKind.lettering || k == QvpOrnamentKind.openingFrame
        ? acc
        : acc | (1 << k.index),
  );

  /// [labels] as the engine's `QVP_LABELS_*` bits.
  int get labelBits => labels.fold(0, (acc, l) => acc | (1 << l.index));

  static const Object _keep = Object();
}

/// The readout of a dressed page.
@immutable
final class QvpDressInfo {
  /// The backend fills one from `qvp_dress_info`.
  const QvpDressInfo({
    required this.ayahMark,
    required this.surahHeader,
    required this.pageFrame,
    required this.marginFrame,
    required this.lettering,
    required this.ayahMarks,
    required this.surahHeaders,
    required this.frameRepeats,
    required this.labels,
    required this.draws,
    required this.revision,
    required this.viewBox,
  });

  /// The ornament index of each kind on the page, or null. [lettering] is the one the labels
  /// are drawn in, null without labels.
  final int? ayahMark, surahHeader, pageFrame, marginFrame, lettering;

  /// How many medallions and bands were placed.
  final int ayahMarks, surahHeaders;

  /// How many repeats of the pattern the border's four sides hold together.
  final int frameRepeats;

  /// How many labels [QvpPage.dressLabels] lists.
  final int labels;

  /// How many entries [QvpPage.dressDrawList] holds.
  final int draws;

  /// Counts up when what the ornament layer shows can have changed: a new dress, a layout that
  /// differs from the one before it, or a new page ink. Key an ornament raster on the page and
  /// on this: each page counts its own.
  final int revision;

  /// `x, y, w, h` in page units: everything the page shows, the border and the labels
  /// included.
  final List<double> viewBox;
}

/// One stop of a [QvpOrnamentGradient].
typedef QvpOrnamentStop = ({double offset, int color});

/// The shade of a draw. A linear one runs from (0, 0) to (1, 0) and a radial one from (0, 0)
/// out to the unit circle, in the units of the draw's path. It goes on past both ends in the
/// colour of the end.
@immutable
final class QvpOrnamentGradient {
  /// The backend fills one from a draw's stops.
  const QvpOrnamentGradient({required this.radial, required this.stops});

  /// True for a radial shade, false for a linear one.
  final bool radial;

  /// The stops in the order of their offsets, 0 to 1. A colour is 0xRRGGBBAA.
  final List<QvpOrnamentStop> stops;

  /// The gradient as a [Shader] for a canvas in the units of the draw's path.
  Shader toShader() {
    // one stop is one colour: `Gradient` takes two or more
    final two = stops.length == 1 ? [stops[0], stops[0]] : stops;
    final colors = [for (final s in two) QvpColor.toColor(s.color)];
    final offsets = stops.length == 1
        ? const [0.0, 1.0]
        : [for (final s in two) s.offset];
    return radial
        ? Gradient.radial(Offset.zero, 1, colors, offsets)
        : Gradient.linear(Offset.zero, const Offset(1, 0), colors, offsets);
  }
}

/// One entry of the ornament display list, in drawing order. Paint it behind the page ink.
@immutable
final class QvpDressDraw {
  /// The backend fills one from `qvp_dress_draw_list`.
  const QvpDressDraw({
    required this.path,
    required this.transform,
    required this.color,
    required this.gradient,
    required this.kind,
    required this.evenOdd,
    required this.stroke,
    required this.strokeWidth,
    required this.mitre,
    required this.part,
    required this.placement,
  });

  /// The outline, with the fill rule already set, in units of its own. Every page that wears
  /// the set shares it.
  final Path path;

  /// From the units of [path] to page units: a 4 by 4 matrix in column order, as a canvas
  /// transform takes it.
  final Float64List transform;

  /// 0xRRGGBBAA. With a [gradient] it is the shade's middle colour.
  final int color;

  /// The shade to paint with in place of [color], or null.
  final QvpOrnamentGradient? gradient;

  /// The kind of ornament the draw belongs to, so a host can paint or skip one kind.
  final QvpOrnamentKind kind;

  /// True when [path] fills with the even-odd rule. [path] has the rule set already.
  final bool evenOdd;

  /// True to stroke the path with [strokeWidth] and round caps. False to fill it.
  final bool stroke;

  /// In the units of [path].
  final double strokeWidth;

  /// True for a stroke with mitred joins, up to 8 times its width. False for round joins.
  final bool mitre;

  /// The part of the ornament's palette it draws.
  final int part;

  /// The index into [QvpPage.layoutPlacements] to draw it under, as a page draw. Null for the
  /// border, the labels and their frames, which are drawn in layout space.
  final int? placement;
}

/// What a label around the text says. The order is `QVP_LABEL_*`.
enum QvpPageLabelKind {
  /// The name of a surah.
  surahName,

  /// The number of a surah.
  surahNumber,

  /// A juz.
  juz,

  /// A hizb.
  hizb,

  /// The page's number.
  pageNumber,

  /// A mark in the margin: [QvpPageLabel.marginMark] says which.
  marginMark,
}

/// The side of its place a label is set at. The order is `QVP_SIDE_*`.
enum QvpLabelSide {
  /// At the left edge.
  left,

  /// In the middle.
  center,

  /// At the right edge.
  right,
}

/// What a mark in the margin says. The order is `QVP_MARGIN_MARK_*`.
enum QvpMarginMark {
  /// The first quarter of a hizb.
  rubuAlHizb,

  /// The half of a hizb.
  nisfAlHizb,

  /// Three quarters of a hizb.
  thalathatArbaAlHizb,

  /// The start of a hizb.
  hizb,

  /// The start of a juz.
  juz,

  /// A sajdah.
  sajdah,

  /// A saktah.
  saktah,
}

/// One label around the text, in viewport px through the current layout.
@immutable
final class QvpPageLabel {
  /// The backend fills one from `qvp_dress_labels`.
  const QvpPageLabel({
    required this.label,
    required this.number,
    required this.marginMark,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.side,
    required this.isDrawn,
    required this.inkX0,
    required this.inkY0,
    required this.inkX1,
    required this.inkY1,
    required this.baseline,
  });

  /// What the label says.
  final QvpPageLabelKind label;

  /// The surah, juz, hizb or page it names. For a margin mark it is the index of
  /// [marginMark].
  final int number;

  /// What a mark in the margin says; null for every other label.
  final QvpMarginMark? marginMark;

  /// The free place the label stands in, for a host that writes it in a font of its own. The
  /// labels on one side of the running head share a place, and a margin mark has the place
  /// inside its frame, or its plain medallion.
  final double x0, y0, x1, y1;

  /// The side of its place the label is set at.
  final QvpLabelSide side;

  /// False when the set has no drawing for the label. Its ink box is then empty.
  final bool isDrawn;

  /// The box of the label's words.
  final double inkX0, inkY0, inkX1, inkY1;

  /// The label's baseline, or for a margin mark the middle of the line it is level with.
  final double baseline;
}

// ───────────── passage ─────────────

/// Where the rows of a passage start. The order is `QVP_ALIGN_*`.
enum QvpPassageAlign {
  /// At the right edge, as Arabic text starts.
  right,

  /// In the middle of the width.
  center,

  /// Across the width.
  justified,
}

/// What a layout of a passage asks for. Lengths are layout px.
@immutable
final class QvpPassageSpec {
  /// The defaults put the passage on one row at the printed size.
  const QvpPassageSpec({
    this.width = 0,
    this.scale = 1,
    this.lineSpacing = 1,
    this.padding = 2,
    this.align = QvpPassageAlign.right,
    this.maxRows = 0,
    this.keepAyahMark = false,
    this.ellipsisWidth = 0,
    this.maxStretch = QvpDefaults.reflowMaxStretch,
    this.omitAyahMarks = false,
  });

  /// The width of the rows. 0 or less puts the passage on one row, as wide as it is.
  final double width;

  /// Layout px per page unit. It shrinks only when one word and its signs are wider than the
  /// rows.
  final double scale;

  /// The distance between two rows' baselines, as a multiple of the printed one. At least 1: a
  /// row moves down further when its ink needs the room.
  final double lineSpacing;

  /// The empty margin on every side.
  final double padding;

  /// Where each row starts.
  final QvpPassageAlign align;

  /// The most rows to show; 0 shows every row. A cut passage has
  /// [QvpPassageLayout.isTruncated] set.
  final int maxRows;

  /// After a cut, put the medallion of the last ayah after the ellipsis, so the reader still
  /// sees which ayah it is.
  final bool keepAyahMark;

  /// The room the host needs for its ellipsis after a cut.
  final double ellipsisWidth;

  /// How far a justified row's gaps may open, as a multiple of the usual air between two
  /// words. 0 is the engine default, and a negative value lifts the cap.
  final double maxStretch;

  /// Lay the words out with no ayah medallions, and no room kept for them. A division mark and
  /// a sajdah sign stay. [QvpPassage.ayahMark] gives the medallion of an ayah alone.
  final bool omitAyahMarks;

  /// [align] as the engine's `QVP_ALIGN_*` code.
  int get alignCode => align.index;

  @override
  bool operator ==(Object other) =>
      other is QvpPassageSpec &&
      other.width == width &&
      other.scale == scale &&
      other.lineSpacing == lineSpacing &&
      other.padding == padding &&
      other.align == align &&
      other.maxRows == maxRows &&
      other.keepAyahMark == keepAyahMark &&
      other.ellipsisWidth == ellipsisWidth &&
      other.maxStretch == maxStretch &&
      other.omitAyahMarks == omitAyahMarks;

  @override
  int get hashCode => Object.hash(
    width,
    scale,
    lineSpacing,
    padding,
    align,
    maxRows,
    keepAyahMark,
    ellipsisWidth,
    maxStretch,
    omitAyahMarks,
  );
}

/// One ayah of a passage, with its text from the page's own word records.
@immutable
final class QvpPassageText {
  /// The backend fills one from `qvp_passage_ayah_text`.
  const QvpPassageText({
    required this.surah,
    required this.ayah,
    required this.text,
  });

  /// The ayah's key.
  final int surah, ayah;

  /// The ayah's text, joined from the page's own word texts.
  final String text;

  /// `surah:ayah`
  String get ayahKey => '$surah:$ayah';
}

/// One row of a laid-out passage, in layout px: the box of the row's ink, and the height its
/// words sit on.
@immutable
final class QvpPassageRow {
  /// The backend fills one from `qvp_passage_rows`.
  const QvpPassageRow({
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.baseline,
  });

  /// The box of the row's ink (left, top, right, bottom), and the y its words sit on.
  final double x0, y0, x1, y1, baseline;
}

/// One word of a laid-out passage with the signs that go with it, in layout px.
@immutable
final class QvpPassageWord {
  /// The backend fills one from `qvp_passage_words`.
  const QvpPassageWord({
    required this.surah,
    required this.ayah,
    required this.word,
    required this.page,
    required this.row,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
    required this.wordX0,
    required this.wordY0,
    required this.wordX1,
    required this.wordY1,
  });

  /// The word's key, the page number it was printed on, and the index of its row in
  /// [QvpPassageLayout.rows].
  final int surah, ayah, word, page, row;

  /// The box of the word with its signs, such as the medallion that closes its ayah, and from
  /// [wordX0] to [wordY1] the box of the word alone.
  final double x0, y0, x1, y1, wordX0, wordY0, wordX1, wordY1;

  /// `surah:ayah:word`
  String get wordKey => '$surah:$ayah:$word';
}

/// The bounds of one ayah that a layout shows, in layout px.
@immutable
final class QvpPassageAyah {
  /// The backend fills one from `qvp_passage_ayahs`.
  const QvpPassageAyah({
    required this.surah,
    required this.ayah,
    required this.x0,
    required this.y0,
    required this.x1,
    required this.y1,
  });

  /// The ayah's key.
  final int surah, ayah;

  /// The box of the ayah's words that the layout shows.
  final double x0, y0, x1, y1;
}

/// One path that a passage layout draws: its page, its index on that page, and which of
/// [QvpPassageLayout.placements] it goes under.
@immutable
final class QvpPassageDraw {
  /// The backend fills one from `qvp_passage_draw_list` or `qvp_passage_styled_draw_list`.
  const QvpPassageDraw(this.page, this.path, this.placement);

  /// The page number, the path index on that page, and the index into
  /// [QvpPassageLayout.placements].
  final int page, path, placement;

  @override
  bool operator ==(Object other) =>
      other is QvpPassageDraw &&
      other.page == page &&
      other.path == path &&
      other.placement == placement;

  @override
  int get hashCode => Object.hash(page, path, placement);
}

/// A laid-out passage.
@immutable
final class QvpPassageLayout {
  /// The backend fills one from `qvp_passage_layout`.
  const QvpPassageLayout({
    required this.width,
    required this.height,
    required this.scale,
    required this.lineSpacing,
    required this.rows,
    required this.words,
    required this.ayahs,
    required this.draws,
    required this.placements,
    required this.isTruncated,
    required this.ellipsis,
    this.ornaments = const [],
  });

  /// The passage's size in layout px. [scale] is the layout px per page unit it was laid out
  /// at, and [lineSpacing] the printed line spacing in page units.
  final double width, height, scale, lineSpacing;

  /// The rows, from the top.
  final List<QvpPassageRow> rows;

  /// The words the layout shows, in reading order.
  final List<QvpPassageWord> words;

  /// The ayahs with at least one word shown.
  final List<QvpPassageAyah> ayahs;

  /// Every path to draw, in drawing order. Draw each with its page's geometry. A point `(x, y)`
  /// goes to `scale · (kx · x + dx)`, `scale · (ky · y + dy)` under its placement.
  final List<QvpPassageDraw> draws;

  /// What [QvpPassageDraw.placement] indexes.
  final List<QvpPlacement> placements;

  /// True when [QvpPassageSpec.maxRows] cut the passage.
  final bool isTruncated;

  /// Where the host draws its ellipsis after a cut, from the last row's top to its baseline;
  /// null when the passage was not cut.
  final Rect? ellipsis;

  /// A dressed passage's medallions ([QvpPassage.dress]), in page units: paint them behind the
  /// ink, each under the placement its [QvpDressDraw.placement] indexes. Empty when undressed.
  final List<QvpDressDraw> ornaments;
}

/// Decodes QVP curve opcodes into [path]. Shared by the page's paths and an ornament set's.
void decodeQvpPath(
  Path path,
  Uint8List ops,
  int opStart,
  int opCount,
  Float32List pts,
  int ptStart,
) {
  var o = opStart;
  final oe = opStart + opCount;
  var k = ptStart;
  for (; o < oe; o++) {
    switch (ops[o]) {
      case QvpOp.moveTo:
        path.moveTo(pts[k], pts[k + 1]);
        k += 2;
      case QvpOp.lineTo:
        path.lineTo(pts[k], pts[k + 1]);
        k += 2;
      case QvpOp.quadTo:
        path.quadraticBezierTo(pts[k], pts[k + 1], pts[k + 2], pts[k + 3]);
        k += 4;
      case QvpOp.cubicTo:
        path.cubicTo(
          pts[k],
          pts[k + 1],
          pts[k + 2],
          pts[k + 3],
          pts[k + 4],
          pts[k + 5],
        );
        k += 6;
      case QvpOp.close:
        path.close();
    }
  }
}

/// The language of a text the engine writes for a reader.
enum QvpLanguage {
  /// English.
  english,

  /// Arabic.
  arabic,
}
