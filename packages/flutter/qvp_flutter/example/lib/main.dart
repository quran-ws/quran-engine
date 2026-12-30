// Mushaf Vector Reader — Flutter demo of the QVP engine (mirrors web/app.js).
//
// The engine decides everything (layout, hit-testing, styles, highlights,
// masks, search, text); this app only wires UI controls to QvpPage calls and
// lets QvpPageView draw. Page data is bundled as example assets only — the
// plugin ships no data.
import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:http/http.dart' as http;
import 'package:qvp_flutter/qvp_flutter.dart';

void main() => runApp(const MushafApp());

/// Where the files are (docs/EXAMPLE-APP.md, "Data"): an address whose folders are those of
/// the CDN, or '' for the files that ship with the app. A release sets https://cdn.quran.ws.
const String kQvpBase = String.fromEnvironment('QVP_BASE');
const String kDataVersion = 'v1.0.0', kTajweedVersion = 'v0.6.0';
const List<String> kMushafs = ['hafs-kfgqpc-1441', 'hafs-kfgqpc-1405'];

/// The pages that ship with the example, for each mushaf. With a [kQvpBase] it reads the same
/// ones from the server.
const List<int> kPages = [
  1,
  2,
  3,
  4,
  5,
  6,
  7,
  8,
  9,
  10,
  11,
  12,
  13,
  14,
  15,
  16,
  17,
  18,
  19,
  20,
  21,
  440,
  441,
  442,
  443,
  444,
  445,
  582,
  604,
];

String _pad(int n) => n.toString().padLeft(3, '0');

/// Where a file is, as the error sentence names it.
String fileName(String path) =>
    kQvpBase.isEmpty ? 'assets/$path' : '$kQvpBase/$path';

/// The bytes of a file of the CDN's layout, or an error that says which file and why.
Future<Uint8List> readFile(String path) async {
  final name = fileName(path);
  if (kQvpBase.isEmpty) {
    try {
      return (await rootBundle.load(name)).buffer.asUint8List();
    } catch (_) {
      throw Exception('$name: not among the files of the app');
    }
  }
  final http.Response r;
  try {
    r = await http.get(Uri.parse(name));
  } catch (e) {
    throw Exception('$name: $e');
  }
  if (r.statusCode != 200) {
    throw Exception('$name: ${r.statusCode} ${r.reasonPhrase}');
  }
  return r.bodyBytes;
}

/// A file the app works without, or null.
Future<Uint8List?> readOptional(String path) async {
  try {
    return await readFile(path);
  } catch (_) {
    return null;
  }
}

/// UI palette per theme (the CSS variables of web/app.html).
class Palette {
  const Palette({
    required this.bg,
    required this.paper,
    required this.fg,
    required this.muted,
    required this.panel,
    required this.line,
    required this.ink,
    required this.grey,
    required this.brightness,
    required this.seed,
  });
  final Color bg, paper, fg, muted, panel, line, seed;
  final int ink, grey;
  final Brightness brightness;

  static const light = Palette(
    bg: Color(0xfff6f1e7),
    paper: Color(0xffffffff),
    fg: Color(0xff1f1b16),
    muted: Color(0xff6b6257),
    panel: Color(0xffffffff),
    line: Color(0xffe6ded0),
    ink: 0x231f20ff,
    grey: 0xc9c4b8ff,
    brightness: Brightness.light,
    seed: Color(0xff0a7d32),
  );
  static const sepia = Palette(
    bg: Color(0xffe9dcc3),
    paper: Color(0xfff3e7cf),
    fg: Color(0xff3b2a14),
    muted: Color(0xff7a6a52),
    panel: Color(0xfff8efdd),
    line: Color(0xffd9c9a8),
    ink: 0x3b2a14ff,
    grey: 0xc9c4b8ff,
    brightness: Brightness.light,
    seed: Color(0xff8a5a1a),
  );
  static const dark = Palette(
    bg: Color(0xff15171b),
    paper: Color(0xff1e2126),
    fg: Color(0xffe8e4dc),
    muted: Color(0xff9a948b),
    panel: Color(0xff1b1e23),
    line: Color(0xff2c3138),
    ink: 0xe8e4dcff,
    grey: 0x4a4f57ff,
    brightness: Brightness.dark,
    seed: Color(0xff4caf50),
  );
  static const byName = {'light': light, 'sepia': sepia, 'dark': dark};
}

/// Mark-category colours (the "Mark colours" theme + legend).
/// The colours of the letter controls (docs/EXAMPLE-APP.md, feature 12).
const List<String> kLetterColors = ['#c62828', '#1a73e8', '#0a7d32', '#ef6c00'];

const Map<int, String> kPalette = {
  QvpCategory.harakah: '#1a73e8',
  QvpCategory.tanwin: '#8e24aa',
  QvpCategory.letterDot: '#c62828',
  QvpCategory.waqf: '#0a7d32',
  QvpCategory.dabt: '#ef6c00',
  QvpCategory.orthographic: '#00838f',
  QvpCategory.standalone: '#6d4c41',
};

class MushafApp extends StatefulWidget {
  const MushafApp({super.key});
  @override
  State<MushafApp> createState() => _MushafAppState();
}

class _MushafAppState extends State<MushafApp> {
  String themeName = 'light';

  @override
  Widget build(BuildContext context) {
    final p = Palette.byName[themeName]!;
    final scheme = ColorScheme.fromSeed(
      seedColor: p.seed,
      brightness: p.brightness,
      surface: p.panel,
    );
    return MaterialApp(
      title: 'Mushaf Vector Reader',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        useMaterial3: true,
        colorScheme: scheme,
        scaffoldBackgroundColor: p.bg,
        appBarTheme: AppBarTheme(
          backgroundColor: p.panel,
          foregroundColor: p.fg,
        ),
        visualDensity: VisualDensity.compact,
        inputDecorationTheme: const InputDecorationTheme(
          isDense: true,
          border: OutlineInputBorder(),
          contentPadding: EdgeInsets.symmetric(horizontal: 10, vertical: 8),
        ),
      ),
      home: ReaderPage(
        palette: p,
        themeName: themeName,
        onTheme: (t) => setState(() => themeName = t),
      ),
    );
  }
}

class ReaderPage extends StatefulWidget {
  const ReaderPage({
    super.key,
    required this.palette,
    required this.themeName,
    required this.onTheme,
  });
  final Palette palette;
  final String themeName;
  final ValueChanged<String> onTheme;
  @override
  State<ReaderPage> createState() => _ReaderPageState();
}

class _ReaderPageState extends State<ReaderPage>
    with SingleTickerProviderStateMixin {
  // ── engine & data ──
  QvpEngine? engine;
  QvpAtlas? atlas;
  QvpOrnaments? ornaments;
  QvpPage? page;
  String? loadError, pageError;
  String mushaf = kMushafs.first, openingNote = '';
  int errorPage = kPages.first;
  // style -> why its decorated frame for pages 1 and 2 is missing, '' when the set has it
  final Map<String, String> openings = {};
  String dataPath(String name) => 'qvp/$kDataVersion/$mushaf/$name';
  int n = kPages.first, bytes = 0;
  double loadMs = 0, initMs = 0;
  final viewKey = GlobalKey<QvpPageViewState>();
  final view = QvpViewController();

  // ── state (S in app.js) ──
  int selWord = -1;
  (int, int)? selAyah;
  int hlSel = 0,
      hlAyah = 0,
      hlSearch = 0,
      hlPlay = 0,
      tajweedHandle = 0,
      hideHandle = 0,
      ayahMarksHandle = 0;
  final Map<int, int> pathHandles = {};
  bool tajweed = false, hideMarks = false, goldAyahMarks = false;
  bool playing = false;
  int playIdx = 0;
  Timer? playTimer;
  String hlMode = 'both';
  int hlMs = 250;
  int ink = Palette.light.ink;
  bool revealOn = false;
  int revealPos = -1, revealStepCount = 0;
  String maskMode = 'hide';
  QvpViewLayout layout = const QvpViewLayout(
    padTop: 24,
    padBottom: 24,
    padSide: 16,
    maxAspectSlack: QvpDefaults.aspectSlack,
  );
  final searchCtl = TextEditingController();
  final gotoCtl = TextEditingController();
  final pageCtl = TextEditingController(text: '1');
  String searchMode = 'includes';
  List<QvpMatch> results = const [];
  String? cropInfo;
  String copied = '';
  bool panelOpen = true;
  double lastHitUs = 0;
  // ── dress: the ornament of each kind (an index of the set, or null for the print's own), and
  // the labels round the text. A size of 0 is the design's own, and for the border the engine's
  // choice for the screen. ──
  final Map<QvpOrnamentKind, int?> dressPicks = {};
  Set<QvpDressLabel> dressLabels = {};
  double dressGap = QvpDefaults.borderGap,
      dressBandGap = 0,
      dressMarkScale = 0,
      dressFrameScale = 0,
      dressLabelScale = 1;
  Set<QvpOrnamentKind> dressLineArt = {};
  List<(int, int, int)> dressColors = [];
  // ── letters: the optional letter layer NNN.qvl ──
  bool hasLetterLayer = false, letterEvery = false;
  String letterTarget = 'word', letterColor = kLetterColors.first;
  final List<int> letterHandles = [];
  String letterInfo = '';
  // ── tajweed: the optional scheme assets/tajweed/dar-al-maarifa.qtd ──
  QvpTajweed? tajweedScheme;
  bool tajweedOn = true;
  // the legend entries turned off, as indices of tajweedScheme.legend
  final Set<int> tajweedOff = {};
  final List<int> tajweedHandles = [];
  String tajweedInfo = '';
  Offset? tapAt; // where the last tap went up, in the page view's local space
  late final TabController tabs = TabController(length: 11, vsync: this);

  Palette get pal => widget.palette;

  @override
  void initState() {
    super.initState();
    _init();
  }

  Future<void> _init() async {
    try {
      final sw = Stopwatch()..start();
      final e = kIsWeb ? await QvpEngine.initWeb() : QvpEngine.open();
      initMs = sw.elapsedMicroseconds / 1000;
      engine = e;
      // on the web the address of the app can name the mushaf and the page: ?mushaf=…&p=…
      final asked = kIsWeb ? Uri.base.queryParameters : const <String, String>{};
      if (kMushafs.contains(asked['mushaf'])) mushaf = asked['mushaf']!;
      await _loadMushaf();
      await loadPage(int.tryParse(asked['p'] ?? '') ?? kPages.first);
    } catch (err, st) {
      debugPrint('qvp init failed: $err\n$st');
      setState(() => loadError = '$err');
    }
  }

  /// The files of the mushaf in view: its atlas, its ornament set and its tajweed scheme. Each
  /// is optional, and the panel that needs one says when it is missing.
  Future<void> _loadMushaf() async {
    final e = engine!;
    final ab = await readOptional(dataPath('atlas.qva'));
    final ob = await readOptional(dataPath('ornaments.qvo'));
    final tb = await readOptional(
      'tajweed/$kTajweedVersion/$mushaf/dar-al-maarifa.qtd',
    );
    V? tryLoad<V>(Uint8List? bytes, V Function(Uint8List) load) {
      try {
        return bytes == null ? null : load(bytes);
      } catch (err) {
        debugPrint('qvp: $err');
        return null;
      }
    }

    atlas?.dispose();
    ornaments?.dispose();
    tajweedScheme?.dispose();
    openings.clear();
    openingNote = '';
    atlas = tryLoad(ab, e.loadAtlas);
    ornaments = tryLoad(ob, e.loadOrnaments);
    tajweedScheme = tryLoad(tb, e.loadTajweed);
    tajweedOff.clear();
    // the page wears the border of its own mushaf until the reader says otherwise
    final own = ornaments?.find(QvpOrnamentKind.pageFrame, mushaf)?.style;
    final style = ornaments?.styles().where((s) => s.style == own).firstOrNull;
    for (final k in _dressKinds) {
      dressPicks[k] = style?.of(k)?.index;
    }
    dressColors = [];
    dressMarkScale = 0;
    setState(() {});
  }

  /// Takes every file of the other mushaf before a page of it opens.
  Future<void> useMushaf(String id) async {
    final old = page;
    _stopPlay(notify: false);
    setState(() {
      page = null;
      mushaf = id;
    });
    WidgetsBinding.instance.addPostFrameCallback((_) => old?.dispose());
    await _loadMushaf();
    await loadPage(n);
  }

  /// Pages 1 and 2 wear the decorated frame of the worn style, a large file of its own that is
  /// read the first time one of them shows. A set takes it only while nothing wears the set.
  Future<void> _addOpening(int target) async {
    final set = ornaments, frame = dressPicks[QvpOrnamentKind.pageFrame];
    if (set == null || frame == null || target > 2) return;
    final style = set.list[frame].style;
    if (!openings.containsKey(style)) {
      final name = dataPath('opening/opening-$style.qvo');
      final bytes = await readOptional(name);
      if (bytes == null) {
        openings[style] =
            'no decorated frame for pages 1 and 2 (${fileName(name)})';
      } else {
        try {
          if (page?.dressSpec != null) page!.undress();
          set.add(bytes);
          openings[style] = '';
        } catch (e) {
          openings[style] = 'decorated frame refused: $e';
        }
      }
    }
    openingNote = openings[style]!;
  }

  @override
  void dispose() {
    playTimer?.cancel();
    page?.dispose();
    ornaments?.dispose();
    tajweedScheme?.dispose();
    atlas?.dispose();
    engine?.dispose();
    tabs.dispose();
    view.dispose();
    super.dispose();
  }

  @override
  void didUpdateWidget(ReaderPage old) {
    super.didUpdateWidget(old);
    if (old.themeName != widget.themeName) {
      ink = pal.ink;
      _applyTheme();
      _applyDress(); // the engine paints the ornaments for a dark page or a light one
    }
  }

  // ── page loading ──
  Future<void> loadPage(int want) async {
    final e = engine;
    if (e == null) return;
    var target = want;
    if (!kPages.contains(target)) {
      target = kPages.reduce(
        (a, b) => (b - want).abs() < (a - want).abs() ? b : a,
      );
    }
    final Uint8List data;
    final Stopwatch sw;
    final QvpPage np;
    try {
      data = await readFile(dataPath('${_pad(target)}.qvp'));
      sw = Stopwatch()..start();
      np = e.loadPage(data);
    } catch (err) {
      final name = fileName(dataPath('${_pad(target)}.qvp'));
      setState(() {
        errorPage = target;
        pageError = '$err'.contains(name)
            ? 'Page $target did not open. $err'
            : 'Page $target did not open. $name: $err';
      });
      return;
    }
    final words = await readOptional(dataPath('${_pad(target)}.words.json'));
    if (words != null) {
      try {
        np.attachWords(utf8.decode(words));
      } catch (_) {}
    }
    // The letter layer is optional. A missing file or a refused attach disables the controls.
    var letters = false;
    final qvl = await readOptional(dataPath('${_pad(target)}.qvl'));
    if (qvl != null) {
      try {
        letters = np.attachLetters(qvl);
      } catch (_) {}
    }
    await _addOpening(target);
    loadMs = sw.elapsedMicroseconds / 1000;
    final old = page;
    _stopPlay(notify: false);
    setState(() {
      pageError = null;
      page = np;
      n = target;
      bytes = data.length;
      selWord = -1;
      selAyah = null;
      playIdx = 0;
      hlSel = hlAyah = hlSearch = hlPlay = 0;
      pathHandles.clear();
      revealOn = false;
      revealPos = -1;
      tajweedHandle = hideHandle = ayahMarksHandle = 0;
      cropInfo = null;
      // the rules of the old page go with it
      hasLetterLayer = letters;
      letterHandles.clear();
      letterInfo = '';
      tajweedHandles.clear();
      tajweedInfo = '';
      pageCtl.text = '$target';
    });
    if (old != null) {
      WidgetsBinding.instance.addPostFrameCallback((_) => old.dispose());
    }
    _applyTheme();
    _applyToggles();
    _applyTajweed();
    _applyDress();
    runSearch();
  }

  // ── dress: another mushaf's ornaments and labels. The engine places everything. This panel
  // only says which, and the readout is the engine's. ──
  void _applyDress() {
    final p = page, set = ornaments;
    if (p == null) return;
    if (set == null || (_worn.isEmpty && dressLabels.isEmpty)) {
      if (p.dressSpec != null) p.undress();
    } else {
      p.dress(
        set,
        QvpDressSpec(
          ayahMark: dressPicks[QvpOrnamentKind.ayahMark],
          surahHeader: dressPicks[QvpOrnamentKind.surahHeader],
          pageFrame: dressPicks[QvpOrnamentKind.pageFrame],
          marginFrame: dressPicks[QvpOrnamentKind.marginFrame],
          lettering: dressPicks[QvpOrnamentKind.lettering],
          labels: dressLabels,
          gap: dressGap,
          bandGap: dressBandGap,
          ayahMarkScale: dressMarkScale,
          pageFrameScale: dressFrameScale,
          labelScale: dressLabelScale,
          lineArt: dressLineArt,
          dark: widget.themeName == 'dark',
          colors: dressColors,
        ),
      );
    }
    setState(() {});
  }

  /// The ornament chosen for each kind. The margin frame counts when the page shows the marks
  /// it goes around.
  List<int> get _worn => _dressKinds
      .where(
        (k) =>
            k != QvpOrnamentKind.marginFrame ||
            dressLabels.contains(QvpDressLabel.marginMark),
      )
      .map((k) => dressPicks[k])
      .whereType<int>()
      .toList();

  /// Takes the medallion, the band, the border and the margin frame from one mushaf, or the
  /// print's own when [style] is null.
  void _dressStyle(QvpOrnamentStyle? style) {
    for (final k in _dressKinds) {
      dressPicks[k] = style?.of(k)?.index;
    }
    dressColors = [];
    dressMarkScale = 0;
    _addOpening(n).then((_) => _applyDress());
  }

  // ── selection ──
  void selectWord(int i) {
    final p = page!;
    selAyah = null;
    viewKey.currentState?.clearSelection();
    if (hlAyah != 0) {
      p.removeHighlight(hlAyah);
      hlAyah = 0;
    }
    for (final h in pathHandles.values) {
      p.removeStyle(h);
    }
    pathHandles.clear();
    if (i < 0 || i == selWord) {
      selWord = -1;
      if (hlSel != 0) {
        p.removeHighlight(hlSel);
        hlSel = 0;
      }
    } else {
      selWord = i;
      final st = QvpHighlightStyle(
        mode: hlMode,
        ink: '#1a73e8',
        band: rgba('#1a73e8', 0.18),
        radius: 1.5,
        transitionMs: hlMs,
        layer: QvpLayer.selection,
      );
      if (hlSel != 0) {
        p.moveHighlight(hlSel, T.word(i));
      } else {
        hlSel = p.highlight(T.word(i), st);
      }
    }
    cropInfo = null;
    setState(() {});
    if (i >= 0) tabs.animateTo(1);
  }

  void selectAyah(int s, int a) {
    final p = page!;
    if (hlSel != 0) {
      p.removeHighlight(hlSel);
      hlSel = 0;
    }
    selWord = -1;
    viewKey.currentState?.clearSelection();
    selAyah = (s, a);
    final st = QvpHighlightStyle(
      mode: hlMode,
      ink: '#0a7d32',
      band: rgba('#0a7d32', 0.14),
      radius: 1.5,
      transitionMs: hlMs,
      layer: QvpLayer.selection,
    );
    if (hlAyah != 0) {
      p.moveHighlight(hlAyah, T.ayah(s, a));
    } else {
      hlAyah = p.highlight(T.ayah(s, a), st);
    }
    cropInfo = null;
    setState(() {});
    tabs.animateTo(1);
  }

  void _onDragSelection(List<int> ws) {
    if (ws.isEmpty) return;
    final p = page!;
    if (hlSel != 0) {
      p.removeHighlight(hlSel);
      hlSel = 0;
    }
    if (hlAyah != 0) {
      p.removeHighlight(hlAyah);
      hlAyah = 0;
    }
    selWord = -1;
    selAyah = null;
    cropInfo = null;
    setState(() {});
    tabs.animateTo(1);
  }

  // ── search ──
  void runSearch() {
    final p = page;
    if (p == null) return;
    final q = searchCtl.text.trim();
    if (hlSearch != 0) {
      p.removeHighlight(hlSearch);
      hlSearch = 0;
    }
    if (q.isEmpty) {
      setState(() => results = const []);
      return;
    }
    final m = p.search(q, mode: searchMode);
    if (m.isNotEmpty) {
      hlSearch = p.highlight(
        T.words(m.map((x) => x.word).toList()),
        QvpHighlightStyle(
          mode: 'both',
          ink: '#c62828',
          band: rgba('#c62828', 0.12),
          height: 'ink',
          padY: 1,
          radius: 1,
          transitionMs: hlMs,
        ),
      );
    }
    setState(() => results = m);
  }

  // ── goto ──
  Future<void> goto(String v) async {
    v = v.trim();
    final a = atlas;
    if (v.isEmpty || a == null) return;
    RegExpMatch? m;
    if ((m = RegExp(r'^(\d+):(\d+)').firstMatch(v)) != null) {
      final s = int.parse(m!.group(1)!), ay = int.parse(m.group(2)!);
      final pg = a.pageOf(s, ay);
      if (pg != null) {
        await loadPage(pg);
        if (page!.targetWords(T.ayah(s, ay)).isNotEmpty) selectAyah(s, ay);
      } else {
        _snack('no page for $s:$ay');
      }
      return;
    }
    if ((m = RegExp(r'^juz\s*(\d+)', caseSensitive: false).firstMatch(v)) !=
        null) {
      final j = a.juz(int.parse(m!.group(1)!));
      if (j != null) await loadPage(j.page);
      return;
    }
    var su = a.searchSurahs(v);
    if (su.isEmpty) {
      // UI nicety: loose latin spelling ("yasin" → "Ya-Sin") against the atlas list
      String fold(String t) =>
          t.toLowerCase().replaceAll(RegExp('[^a-z0-9]'), '');
      final q = fold(v);
      if (q.isNotEmpty) {
        su = a
            .surahs()
            .where(
              (s) => fold(s.latin).contains(q) || fold(s.english).contains(q),
            )
            .toList();
      }
    }
    if (su.isNotEmpty) {
      await loadPage(su.first.page);
    } else {
      _snack('no surah matches "$v"');
    }
  }

  void _snack(String s) => ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(s), duration: const Duration(seconds: 2)),
      );

  // ── copy / crop ──
  Future<void> copy() async {
    final p = page!;
    String text;
    if (p.selection().isNotEmpty) {
      text = p.selectionText('rasmUthmani', true);
    } else if (selAyah != null) {
      text =
          '${p.text(T.ayah(selAyah!.$1, selAyah!.$2))} (${selAyah!.$1}:${selAyah!.$2})';
    } else if (selWord >= 0) {
      text = '${p.words[selWord].text} (${p.citation([selWord])})';
    } else {
      return;
    }
    await Clipboard.setData(ClipboardData(text: text));
    setState(() => copied = 'copied');
    Timer(
      const Duration(milliseconds: 1500),
      () => mounted ? setState(() => copied = '') : null,
    );
  }

  QvpTarget? _selTarget() {
    final p = page!;
    final sel = p.selection();
    if (sel.isNotEmpty) return T.words(sel);
    if (selAyah != null) return T.ayah(selAyah!.$1, selAyah!.$2);
    if (selWord >= 0) return T.word(selWord);
    return null;
  }

  void crop() {
    final t = _selTarget();
    if (t == null) return;
    final p = page!;
    final svg = p.cropSvg(
      t,
      pad: 3,
      keepAyahMarks: true,
      background: QvpColor.fromColor(pal.paper),
    );
    final box = p.cropBounds(t, pad: 3);
    setState(
      () => cropInfo = svg == null || box == null
          ? 'crop failed'
          : 'SVG ${svg.length} chars · ${svg.substring(0, svg.indexOf('>') + 1).replaceAll(RegExp(r'\s+'), ' ')}\n'
              'box ${box.x0.toStringAsFixed(1)},${box.y0.toStringAsFixed(1)} → ${box.x1.toStringAsFixed(1)},${box.y1.toStringAsFixed(1)} · ${box.nWords} words${box.ayahMarkDecoration != qvpNone ? ' · ayahMark' : ''}',
    );
  }

  // ── follow words ──
  void _stopPlay({bool notify = true}) {
    playing = false;
    playTimer?.cancel();
    playTimer = null;
    if (hlPlay != 0 && page != null && !page!.isDisposed) {
      page!.removeHighlight(hlPlay);
    }
    hlPlay = 0;
    if (notify) setState(() {});
  }

  void togglePlay() {
    if (playing) {
      _stopPlay();
      return;
    }
    final p = page!;
    playing = true;
    playIdx = selWord >= 0 ? selWord : 0;
    final st = QvpHighlightStyle(
      mode: hlMode,
      ink: '#d81b60',
      band: rgba('#d81b60', 0.14),
      radius: 1.5,
      transitionMs: hlMs,
    );
    hlPlay = p.highlight(T.word(playIdx), st);
    playTimer = Timer.periodic(const Duration(milliseconds: 320), (_) async {
      final cur = page!;
      playIdx++;
      if (playIdx >= cur.nWords) {
        final i = kPages.indexOf(n);
        if (i + 1 < kPages.length) {
          await loadPage(kPages[i + 1]);
          playing = true;
          playIdx = 0;
          hlPlay = page!.highlight(T.word(0), st);
          setState(() {});
        } else {
          _stopPlay();
        }
        return;
      }
      cur.moveHighlight(hlPlay, T.word(playIdx));
    });
    setState(() {});
  }

  // ── styling toggles (each is one engine handle) ──
  void _applyToggles() {
    final p = page;
    if (p == null) return;
    if (tajweedHandle != 0) {
      p.removeStyle(tajweedHandle);
      tajweedHandle = 0;
    }
    if (tajweed) {
      tajweedHandle = p.theme(
        QvpTheme(
          diacritics: kPalette[QvpCategory.harakah],
          dots: kPalette[QvpCategory.letterDot],
          waqf: kPalette[QvpCategory.waqf],
          sifr: kPalette[QvpCategory.dabt],
          transitionMs: 200,
        ),
      );
    }
    if (hideHandle != 0) {
      p.removeStyle(hideHandle);
      hideHandle = 0;
    }
    if (hideMarks) hideHandle = p.hide(Sel.kind(QvpKind.mark));
    if (ayahMarksHandle != 0) {
      p.removeStyle(ayahMarksHandle);
      ayahMarksHandle = 0;
    }
    if (goldAyahMarks) {
      ayahMarksHandle = p.style(
        Sel.decoration(QvpDecorationKind.ayahMark),
        '#b8860b',
        transitionMs: 300,
        layer: QvpLayer.theme + 1,
      );
    }
    setState(() {});
  }

  void clearAll() {
    final p = page!;
    tajweed = hideMarks = goldAyahMarks = tajweedOn = false;
    p.clearStyles();
    p.clearHighlights();
    p.removeMask();
    p.revealStop();
    viewKey.currentState?.clearSelection();
    hlSel = hlAyah = hlSearch = hlPlay = 0;
    tajweedHandle = hideHandle = ayahMarksHandle = 0;
    pathHandles.clear();
    letterHandles.clear();
    letterInfo = '';
    tajweedHandles.clear();
    tajweedInfo = '';
    selWord = -1;
    selAyah = null;
    revealOn = false;
    revealPos = -1;
    searchCtl.clear();
    results = const [];
    cropInfo = null;
    _stopPlay(notify: false);
    _applyTheme();
    setState(() {});
  }

  void _applyTheme() {
    final p = page;
    if (p == null) return;
    p.setDefaultColor(ink);
    setState(() {});
  }

  // ── tajweed: the engine finds the letters each class colours. This code only says which. ──
  bool get _tajweedShown =>
      tajweedScheme != null && tajweedOn && hasLetterLayer && page != null;

  /// Colours the page with the legend entries that are on. Every entry on is one handle for
  /// every class; otherwise one handle for each class of each entry that is on.
  void _applyTajweed() {
    final p = page, t = tajweedScheme;
    if (p == null) return;
    for (final h in tajweedHandles) {
      p.removeStyle(h);
    }
    tajweedHandles.clear();
    if (t != null && tajweedOn && hasLetterLayer) {
      if (tajweedOff.isEmpty) {
        tajweedHandles.add(p.styleTajweed(t, transitionMs: 200));
      } else {
        for (var i = 0; i < t.legend.length; i++) {
          if (tajweedOff.contains(i)) continue;
          for (final c in t.legend[i].classes) {
            final h = p.styleTajweed(t, classIndex: c, transitionMs: 200);
            if (h != 0) tajweedHandles.add(h);
          }
        }
      }
    }
    setState(() {});
  }

  /// The name of a class: its Arabic label, and its English one when the scheme has it.
  static String _tajweedLabel(Map<String, String> label) {
    final ar = label['ar'] ?? '', en = label['en'];
    return en == null || en.isEmpty ? ar : '$ar · $en';
  }

  /// Says which class colours the letter under the last tap.
  void _tajweedTap() {
    final p = page, t = tajweedScheme, at = tapAt;
    if (!_tajweedShown || at == null) return;
    final v = view.toView(at);
    final h = p!.hitTestLetterView(
      v.dx,
      v.dy,
      const QvpHitOptions(maxDistance: QvpDefaults.tapDistance),
    );
    final c = h == null || h.at < 0 ? null : p.tajweedClassAt(t!, h.word, h.at);
    tajweedInfo = h == null
        ? ''
        : c == null
            ? '${h.wordKey}: no tajweed class here'
            : '${h.wordKey}: ${_tajweedLabel(t!.classes[c].label)}';
    if (c != null) _snack(tajweedInfo);
    setState(() {});
  }

  // ── memorisation ──
  void maskAyah() {
    final p = page!;
    final t = selAyah != null
        ? T.ayah(selAyah!.$1, selAyah!.$2)
        : selWord >= 0
            ? T.ayah(p.words[selWord].surah, p.words[selWord].ayah)
            : T.page();
    p.maskOptions(blockColor: QvpColor.fromColor(pal.line));
    p.mask(t, maskMode);
    setState(() {});
  }

  void toggleReveal() {
    final p = page!;
    revealOn = !revealOn;
    if (revealOn) {
      revealStepCount = p.revealStart(
        lit: 2,
        grey: pal.grey,
        ink: ink,
        transitionMs: 150,
      );
      revealPos = -1;
    } else {
      p.revealStop();
    }
    setState(() {});
  }

  // ── letters: the engine finds the letter and its paths. This code only picks the rule. ──
  bool get _letterTaps => hasLetterLayer && letterTarget != 'word';

  void _letterTap() {
    final p = page!, at = tapAt;
    if (at == null) return;
    final v = view.toView(at);
    final h = p.hitTestLetterView(
      v.dx,
      v.dy,
      const QvpHitOptions(maxDistance: QvpDefaults.tapDistance),
    );
    final l = h == null || h.letter < 0 ? null : p.letter(h.word, h.letter);
    if (h == null || l == null) {
      setState(
        () => letterInfo = h == null
            ? 'no letter here'
            : 'a word-level mark of ${h.wordKey}${h.markName.isNotEmpty ? ' (${h.markName})' : ''}',
      );
      return;
    }
    final onMark = h.isExact && !h.isBody && h.mark != 0;
    final cp =
        'U+${l.codePoint.toRadixString(16).toUpperCase().padLeft(4, '0')}';
    letterInfo =
        '${l.text} $cp · ${h.wordKey} · letter ${l.index} · at ${l.at} · '
        '${l.nMarks} mark${l.nMarks == 1 ? '' : 's'}'
        '${onMark ? ' · ${h.markName}' : ''} · ${h.isExact ? 'exact' : 'near'}';
    int handle = 0;
    if (letterTarget == 'letter') {
      handle = letterEvery
          ? p.styleLetters(
              QvpLetterQuery(
                text: l.codePoint,
                part: QvpLetterPart.bodyAndDots,
              ),
              letterColor,
              transitionMs: 200,
              layer: QvpLayer.top,
            )
          : p.style(
              Sel.letter(h.word, h.letter, QvpLetterPart.bodyAndDots),
              letterColor,
              transitionMs: 200,
              layer: QvpLayer.top,
            );
    } else if (onMark) {
      handle = letterEvery
          ? p.styleLetters(
              QvpLetterQuery(mark: h.mark, part: QvpLetterPart.marks),
              letterColor,
              transitionMs: 200,
              layer: QvpLayer.top,
            )
          : p.style(
              Sel.letterMarkNamed(h.word, h.letter, h.mark),
              letterColor,
              transitionMs: 200,
              layer: QvpLayer.top,
            );
    } else if (!letterEvery) {
      handle = p.style(
        Sel.letter(h.word, h.letter, QvpLetterPart.marks),
        letterColor,
        transitionMs: 200,
        layer: QvpLayer.top,
      );
    }
    if (handle != 0) letterHandles.add(handle);
    setState(() {});
  }

  void clearLetters() {
    final p = page!;
    for (final h in letterHandles) {
      p.removeStyle(h);
    }
    letterHandles.clear();
    setState(() {});
  }

  // ── layout ──
  void _setLayout(QvpViewLayout l) => setState(() => layout = l);

  void fitGap() {
    final p = page!;
    final vp = view.viewport;
    final spacing = p.layoutLineSpacingToFill(
      layout.toSpec(vp.width, vp.height),
    );
    _setLayout(layout.copyWith(fillHeight: false, lineSpacing: spacing));
  }

  // ═════════ UI ═════════
  @override
  Widget build(BuildContext context) {
    final p = page;
    if (loadError != null) {
      return Scaffold(
        body: Center(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Text('Engine failed to load:\n$loadError'),
          ),
        ),
      );
    }
    if (p == null && pageError == null) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }
    if (p == null) {
      return Scaffold(
        appBar: AppBar(title: Text(mushaf), actions: [_mushafButton()]),
        body: _errorView(),
      );
    }
    return LayoutBuilder(
      builder: (context, c) {
        final wide = c.maxWidth >= 800;
        final shown = Container(
          color: pal.bg,
          child: Listener(
            onPointerUp: (e) => tapAt = e.localPosition,
            child: QvpPageView(
              key: viewKey,
              page: p,
              controller: view,
              layout: layout,
              paper: pal.paper,
              paperShadow: true,
              defaultInk: ink,
              onWordTap: (w, hit) {
                lastHitUs =
                    hit.distance; // distance in page units of the gap-aware hit
                _tajweedTap();
                _letterTaps ? _letterTap() : selectWord(w.index);
              },
              onDecorationTap: (d, _) {
                if (_letterTaps) {
                  _letterTap();
                } else if (d.ayah > 0) {
                  selectAyah(d.surah, d.ayah);
                }
              },
              onEmptyTap: () => _letterTaps ? _letterTap() : selectWord(-1),
              onSelectionChanged: _onDragSelection,
            ),
          ),
        );
        final stage = pageError == null ? shown : _errorView();
        final panel = _panel(wide);
        return Scaffold(
          appBar: AppBar(
            titleSpacing: 12,
            title: const Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Mushaf Vector Reader',
                  style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
                ),
                Text(
                  'QVP engine via dart:ffi · host CustomPainter · every decision in the engine',
                  style: TextStyle(fontSize: 11),
                ),
              ],
            ),
            actions: [
              _mushafButton(),
              IconButton(
                tooltip: 'Fit page',
                icon: const Icon(Icons.fit_screen),
                onPressed: () => viewKey.currentState?.fit(),
              ),
              PopupMenuButton<String>(
                tooltip: 'Theme',
                icon: const Icon(Icons.palette_outlined),
                onSelected: widget.onTheme,
                itemBuilder: (_) => [
                  for (final t in Palette.byName.keys)
                    CheckedPopupMenuItem(
                      value: t,
                      checked: t == widget.themeName,
                      child: Text(t),
                    ),
                ],
              ),
              if (!wide)
                IconButton(
                  tooltip: panelOpen ? 'Hide panel' : 'Show panel',
                  icon: Icon(panelOpen ? Icons.expand_more : Icons.expand_less),
                  onPressed: () => setState(() => panelOpen = !panelOpen),
                ),
            ],
          ),
          body: Column(
            children: [
              _navBar(),
              Expanded(
                child: wide
                    ? Row(
                        children: [
                          Expanded(child: stage),
                          SizedBox(width: 360, child: panel),
                        ],
                      )
                    : Column(
                        children: [
                          Expanded(child: stage),
                          if (panelOpen)
                            SizedBox(height: c.maxHeight * 0.42, child: panel),
                        ],
                      ),
              ),
            ],
          ),
        );
      },
    );
  }

  // a reader never sees an empty page: the place of the page says why, and offers to try again
  Widget _errorView() => ColoredBox(
        color: pal.panel,
        child: Center(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  pageError ?? '',
                  key: const ValueKey('pageError'),
                  textAlign: TextAlign.center,
                  style: TextStyle(color: pal.fg),
                ),
                const SizedBox(height: 12),
                FilledButton(
                  onPressed: () => loadPage(errorPage),
                  child: const Text('Try again'),
                ),
              ],
            ),
          ),
        ),
      );

  Widget _mushafButton() => PopupMenuButton<String>(
        key: const ValueKey('mushaf'),
        tooltip: 'Mushaf',
        onSelected: useMushaf,
        itemBuilder: (_) => [
          for (final m in kMushafs)
            CheckedPopupMenuItem(
                value: m, checked: m == mushaf, child: Text(m)),
        ],
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 8),
          child: Center(child: Text(mushaf.substring(mushaf.length - 4))),
        ),
      );

  Widget _navBar() {
    return Material(
      color: pal.panel,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
        child: Row(
          children: [
            Expanded(
              child: TextField(
                controller: gotoCtl,
                decoration: const InputDecoration(
                  hintText: '2:255 · Ya-Sin · juz 30',
                  prefixIcon: Icon(Icons.explore_outlined, size: 18),
                ),
                onSubmitted: goto,
                textInputAction: TextInputAction.go,
              ),
            ),
            const SizedBox(width: 6),
            IconButton(
              tooltip: 'Previous page',
              icon: const Icon(Icons.navigate_before),
              onPressed: () => loadPage(
                kPages[(kPages.indexOf(n) - 1).clamp(0, kPages.length - 1)],
              ),
            ),
            SizedBox(
              width: 58,
              child: TextField(
                controller: pageCtl,
                textAlign: TextAlign.center,
                keyboardType: TextInputType.number,
                onSubmitted: (v) => loadPage(int.tryParse(v) ?? n),
              ),
            ),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 4),
              child: Text(
                '/ ${kPages.last}',
                style: TextStyle(color: pal.muted, fontSize: 12),
              ),
            ),
            IconButton(
              tooltip: 'Next page',
              icon: const Icon(Icons.navigate_next),
              onPressed: () => loadPage(
                kPages[(kPages.indexOf(n) + 1).clamp(0, kPages.length - 1)],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _panel(bool wide) {
    final sections = <(String, Widget Function())>[
      ('Search', _searchSection),
      ('Selection', _selectionSection),
      ('Highlights', _highlightSection),
      ('Styling', _stylingSection),
      ('Tajweed', _tajweedSection),
      ('Memorise', _memoSection),
      ('Layout', _layoutSection),
      ('Dress', _dressSection),
      ('Page', _pageSection),
      ('Engine', _engineSection),
      ('Letters', _lettersSection),
    ];
    if (wide) {
      return Material(
        color: pal.panel,
        child: ListView(
          key: const ValueKey('panel'),
          padding: const EdgeInsets.all(12),
          children: [
            for (final s in sections) ...[
              _h2(s.$1),
              s.$2(),
              const SizedBox(height: 12),
            ],
          ],
        ),
      );
    }
    return Material(
      color: pal.panel,
      child: Column(
        children: [
          TabBar(
            controller: tabs,
            isScrollable: true,
            tabAlignment: TabAlignment.start,
            labelPadding: const EdgeInsets.symmetric(horizontal: 12),
            tabs: [for (final s in sections) Tab(text: s.$1, height: 36)],
          ),
          Expanded(
            child: TabBarView(
              controller: tabs,
              children: [
                for (final s in sections)
                  SingleChildScrollView(
                    padding: const EdgeInsets.all(12),
                    child: s.$2(),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _h2(String t) => Padding(
        padding: const EdgeInsets.only(bottom: 6),
        child: Text(
          t.toUpperCase(),
          style: TextStyle(
            fontSize: 11,
            fontWeight: FontWeight.w600,
            letterSpacing: 0.6,
            color: pal.muted,
          ),
        ),
      );
  Widget _hint(String t) =>
      Text(t, style: TextStyle(color: pal.muted, fontSize: 12));
  TextStyle get _ar => const TextStyle(fontSize: 26, height: 1.6);

  // ── Search ──
  Widget _searchSection() {
    final p = page!;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Expanded(
              child: TextField(
                controller: searchCtl,
                textDirection: TextDirection.rtl,
                decoration: const InputDecoration(
                  hintText: 'الله · الرحمان · كتاب',
                  hintTextDirection: TextDirection.rtl,
                ),
                onChanged: (_) => runSearch(),
              ),
            ),
            const SizedBox(width: 6),
            DropdownButton<String>(
              value: searchMode,
              items: [
                for (final m in ['includes', 'exact', 'prefix'])
                  DropdownMenuItem(value: m, child: Text(m)),
              ],
              onChanged: (v) {
                searchMode = v!;
                runSearch();
              },
            ),
          ],
        ),
        const SizedBox(height: 6),
        if (searchCtl.text.trim().isNotEmpty && results.isEmpty)
          _hint(
            'no match on this page${atlas != null ? ' — try the goto box for surah names' : ''}',
          ),
        if (results.isNotEmpty)
          ConstrainedBox(
            constraints: const BoxConstraints(maxHeight: 160),
            child: ListView(
              shrinkWrap: true,
              children: [
                for (final m in results)
                  InkWell(
                    onTap: () => selectWord(m.word),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(
                        vertical: 3,
                        horizontal: 4,
                      ),
                      child: Directionality(
                        textDirection: TextDirection.rtl,
                        child: Row(
                          children: [
                            Text(m.text, style: const TextStyle(fontSize: 18)),
                            const SizedBox(width: 8),
                            Text(
                              '${m.wordKey}${m.isLooseMatch ? ' ~' : ''}',
                              style: TextStyle(color: pal.muted, fontSize: 12),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        if (results.isNotEmpty)
          _hint(
            '${results.length} match${results.length == 1 ? '' : 'es'} on page ${p.page}',
          ),
      ],
    );
  }

  // ── Selection ──
  Widget _selectionSection() {
    final p = page!;
    final sel = p.selection();
    final w = selWord >= 0 ? p.words[selWord] : null;
    final rows = <(String, String, bool)>[];
    String big = '—';
    final chips = <Widget>[];
    if (sel.length > 1) {
      big = p.text(T.words(sel));
      rows.add((
        'selection',
        '${sel.length} words · ${p.citation(sel)}',
        false,
      ));
      rows.add(('search form', p.text(T.words(sel), 'search'), true));
    } else if (w != null) {
      big = w.text;
      rows.add(('wordKey', w.wordKey, false));
      rows.add(('line', '${w.line}', false));
      for (final f in ['rasmImlai', 'qpc', 'rasm', 'search']) {
        final v = p.wordForm(w.index, f);
        if (v.isNotEmpty) rows.add((f, v, true));
      }
      rows.add(('label', p.wordLabel(w.index), false));
      rows.add(('paths', '${w.nPaths}', false));
      for (var i = w.firstPath; i < w.firstPath + w.nPaths; i++) {
        final kind = p.pathKind(i),
            mark = p.pathMark(i),
            nth = p.pathNthMark(i);
        final label = kind == QvpKind.mark
            ? '${engine!.markName(mark)} #$nth'
            : engine!.kindName(kind);
        final on = pathHandles.containsKey(i);
        chips.add(
          FilterChip(
            label: Text(label, style: const TextStyle(fontSize: 11)),
            selected: on,
            visualDensity: VisualDensity.compact,
            tooltip:
                'engine path $i · ${engine!.categoryName(p.pathCategory(i))}',
            onSelected: (_) {
              if (on) {
                p.removeStyle(pathHandles.remove(i)!);
              } else {
                pathHandles[i] = kind == QvpKind.mark && nth >= 0
                    ? p.style(
                        Sel.wordMark(w.index, nth),
                        '#ef6c00',
                        transitionMs: 200,
                        layer: QvpLayer.top,
                      )
                    : p.style(
                        Sel.path(i),
                        '#ef6c00',
                        transitionMs: 200,
                        layer: QvpLayer.top,
                      );
              }
              setState(() {});
            },
          ),
        );
      }
    } else if (selAyah != null) {
      final (s, a) = selAyah!;
      final ws = p.targetWords(T.ayah(s, a));
      final c = p.ayahWordCount(s, a);
      big = p.text(T.ayah(s, a));
      rows.add((
        'ayah',
        '$s:$a · ${c.count} words${c.isComplete ? '' : ' (continues on another page)'}',
        false,
      ));
      if (ws.isNotEmpty) {
        rows.add(('label', p.ayahLabel(p.words[ws.first].ayahIndex), false));
      }
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SizedBox(
          width: double.infinity,
          child: Text(
            big,
            textDirection: TextDirection.rtl,
            textAlign: TextAlign.right,
            style: _ar,
          ),
        ),
        for (final r in rows)
          Padding(
            padding: const EdgeInsets.only(bottom: 2),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                SizedBox(
                  width: 84,
                  child: Text(
                    r.$1,
                    style: TextStyle(color: pal.muted, fontSize: 13),
                  ),
                ),
                Expanded(
                  child: Text(
                    r.$2,
                    textDirection: r.$3 ? TextDirection.rtl : null,
                    textAlign: r.$3 ? TextAlign.right : null,
                    style: TextStyle(fontSize: r.$3 ? 16 : 13),
                  ),
                ),
              ],
            ),
          ),
        if (chips.isNotEmpty) Wrap(spacing: 4, runSpacing: -6, children: chips),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            OutlinedButton.icon(
              onPressed: copy,
              icon: const Icon(Icons.copy, size: 16),
              label: const Text('Copy with citation'),
            ),
            OutlinedButton.icon(
              onPressed: crop,
              icon: const Icon(Icons.crop, size: 16),
              label: const Text('Crop → SVG'),
            ),
            if (copied.isNotEmpty) _hint(copied),
          ],
        ),
        if (cropInfo != null)
          Padding(
            padding: const EdgeInsets.only(top: 6),
            child: Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                border: Border.all(color: pal.line),
                borderRadius: BorderRadius.circular(6),
              ),
              child: Text(
                cropInfo!,
                style: const TextStyle(fontSize: 11, fontFamily: 'monospace'),
              ),
            ),
          ),
        const SizedBox(height: 6),
        _hint(
          'Tap a word. Long-press and drag across words to select (whole words, gap-aware). Tap an ayah mark for the ayah. Chips recolour one path — e.g. the 2nd diacritic only.',
        ),
      ],
    );
  }

  // ── Highlights ──
  Widget _highlightSection() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            const Text('mode '),
            DropdownButton<String>(
              value: hlMode,
              items: const [
                DropdownMenuItem(value: 'both', child: Text('band + ink')),
                DropdownMenuItem(value: 'band', child: Text('band only')),
                DropdownMenuItem(value: 'ink', child: Text('ink only')),
              ],
              onChanged: (v) {
                hlMode = v!;
                if (selWord >= 0) {
                  final i = selWord;
                  selWord = -1;
                  selectWord(i);
                } else {
                  setState(() {});
                }
              },
            ),
            const SizedBox(width: 12),
            FilledButton.tonalIcon(
              onPressed: togglePlay,
              icon: Icon(playing ? Icons.stop : Icons.play_arrow, size: 18),
              label: Text(playing ? 'Stop' : 'Follow words'),
            ),
          ],
        ),
        Row(
          children: [
            const Text('fade '),
            Expanded(
              child: Slider(
                value: hlMs.toDouble(),
                min: 0,
                max: 800,
                divisions: 16,
                label: '$hlMs ms',
                onChanged: (v) => setState(() => hlMs = v.round()),
              ),
            ),
            SizedBox(
              width: 56,
              child: Text('$hlMs ms', style: const TextStyle(fontSize: 12)),
            ),
          ],
        ),
        _hint(
          'Highlights are engine state: the band slides and the ink fades over the transition time when the target moves (moveHighlight).',
        ),
      ],
    );
  }

  // ── Styling ──
  Widget _stylingSection() {
    Widget toggle(String label, bool on, VoidCallback f) =>
        FilterChip(label: Text(label), selected: on, onSelected: (_) => f());
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Wrap(
          spacing: 6,
          runSpacing: 4,
          children: [
            toggle('Mark colours', tajweed, () {
              tajweed = !tajweed;
              _applyToggles();
            }),
            toggle('Hide marks', hideMarks, () {
              hideMarks = !hideMarks;
              _applyToggles();
            }),
            toggle('Gold ayah marks', goldAyahMarks, () {
              goldAyahMarks = !goldAyahMarks;
              _applyToggles();
            }),
            ActionChip(label: const Text('Clear all'), onPressed: clearAll),
          ],
        ),
        const SizedBox(height: 8),
        Row(
          children: [
            const Text('Theme '),
            DropdownButton<String>(
              value: widget.themeName,
              items: [
                for (final t in ['light', 'sepia', 'dark'])
                  DropdownMenuItem(value: t, child: Text(t)),
              ],
              onChanged: (v) => widget.onTheme(v!),
            ),
            const SizedBox(width: 12),
            const Text('Ink '),
            for (final c in [
              pal.ink,
              0x1a3a6aff,
              0x0a4d2aff,
              0x6a1a1aff,
              0x000000ff,
            ])
              Padding(
                padding: const EdgeInsets.only(right: 4),
                child: InkWell(
                  onTap: () {
                    ink = c;
                    _applyTheme();
                  },
                  child: Container(
                    width: 22,
                    height: 22,
                    decoration: BoxDecoration(
                      color: QvpColor.toColor(c),
                      borderRadius: BorderRadius.circular(4),
                      border: Border.all(
                        color: ink == c
                            ? Theme.of(context).colorScheme.primary
                            : pal.line,
                        width: ink == c ? 2 : 1,
                      ),
                    ),
                  ),
                ),
              ),
          ],
        ),
        const SizedBox(height: 6),
        Wrap(
          spacing: 10,
          runSpacing: 4,
          children: [
            for (final e in kPalette.entries.take(5))
              Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Container(
                    width: 12,
                    height: 12,
                    margin: const EdgeInsets.only(right: 4),
                    decoration: BoxDecoration(
                      color: QvpColor.toColor(rgba(e.value)),
                      borderRadius: BorderRadius.circular(3),
                    ),
                  ),
                  _hint(engine!.categoryName(e.key)),
                ],
              ),
          ],
        ),
      ],
    );
  }

  // ── Tajweed ──
  Widget _tajweedSection() {
    final t = tajweedScheme;
    if (t == null) {
      return KeyedSubtree(
        key: const ValueKey('tajweed'),
        child: _hint(
          'no tajweed scheme (${fileName('tajweed/$kTajweedVersion/$mushaf/dar-al-maarifa.qtd')})',
        ),
      );
    }
    final on = tajweedOn && hasLetterLayer;
    return Column(
      key: const ValueKey('tajweed'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Wrap(
          spacing: 6,
          runSpacing: 4,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            FilterChip(
              label: const Text('Tajweed'),
              selected: tajweedOn,
              onSelected: (v) {
                tajweedOn = v;
                _applyTajweed();
              },
            ),
            // the scheme's name, {ar, en} in its header
            _hint(
              _tajweedLabel({
                for (final MapEntry(:key, :value)
                    in ((t.header['name'] as Map?) ?? {'ar': t.scheme}).entries)
                  if (value is String) key as String: value,
              }),
            ),
          ],
        ),
        const SizedBox(height: 6),
        if (!hasLetterLayer)
          _hint('tajweed needs the letter layer, and this page has none')
        else ...[
          Wrap(
            spacing: 6,
            runSpacing: 4,
            children: [
              for (var i = 0; i < t.legend.length; i++)
                FilterChip(
                  avatar: Container(
                    width: 12,
                    height: 12,
                    decoration: BoxDecoration(
                      color: QvpColor.toColor(t.legend[i].color),
                      borderRadius: BorderRadius.circular(3),
                    ),
                  ),
                  label: Text(_tajweedLabel(t.legend[i].label)),
                  selected: !tajweedOff.contains(i),
                  showCheckmark: false,
                  onSelected: on
                      ? (v) {
                          v ? tajweedOff.remove(i) : tajweedOff.add(i);
                          _applyTajweed();
                        }
                      : null,
                ),
            ],
          ),
          const SizedBox(height: 6),
          _hint(
            tajweedInfo.isNotEmpty
                ? tajweedInfo
                : 'tap a letter to see its tajweed class',
          ),
        ],
      ],
    );
  }

  // ── Memorisation ──
  Widget _memoSection() {
    final p = page!;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Wrap(
          spacing: 6,
          runSpacing: 4,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            FilledButton.tonal(
              onPressed: maskAyah,
              child: const Text('Mask selected ayah'),
            ),
            DropdownButton<String>(
              value: maskMode,
              items: const [
                DropdownMenuItem(value: 'hide', child: Text('hide')),
                DropdownMenuItem(value: 'block', child: Text('block')),
              ],
              onChanged: (v) => setState(() => maskMode = v!),
            ),
            OutlinedButton(
              onPressed: () {
                p.unmaskNext(1);
                setState(() {});
              },
              child: const Text('Reveal next'),
            ),
            OutlinedButton(
              onPressed: () {
                p.maskBack(1);
                setState(() {});
              },
              child: const Text('Hide back'),
            ),
            OutlinedButton(
              onPressed: () {
                p.removeMask();
                setState(() {});
              },
              child: const Text('Unmask'),
            ),
          ],
        ),
        if (p.maskWords().isNotEmpty)
          _hint(
            '${p.maskHidden().length} of ${p.maskWords().length} masked words hidden',
          ),
        const SizedBox(height: 6),
        Row(
          children: [
            FilterChip(
              label: const Text('Greyed page'),
              selected: revealOn,
              onSelected: (_) => toggleReveal(),
            ),
            Expanded(
              child: Slider(
                value: revealPos.toDouble(),
                min: -1,
                max: revealOn && revealStepCount > 0
                    ? (revealStepCount - 1).toDouble()
                    : 0,
                divisions:
                    revealOn && revealStepCount > 0 ? revealStepCount : null,
                onChanged: revealOn
                    ? (v) {
                        revealPos = v.round();
                        p.revealGoto(revealPos);
                        setState(() {});
                      }
                    : null,
              ),
            ),
            SizedBox(
              width: 48,
              child: _hint(
                revealOn ? '${revealPos + 1}/${p.revealStepCount()}' : '',
              ),
            ),
          ],
        ),
        _hint(
          'Mask hides (or blocks) the words of the selected ayah — or the whole page when nothing is selected. The greyed page lights a two-word window that the slider moves.',
        ),
      ],
    );
  }

  // ── Layout ──
  Widget _layoutSection() {
    Widget row(
      String label,
      double v,
      double min,
      double max,
      int div,
      String text,
      ValueChanged<double> f,
    ) =>
        Row(
          children: [
            SizedBox(
              width: 84,
              child: Text(label, style: const TextStyle(fontSize: 12)),
            ),
            Expanded(
              child: Slider(
                value: v,
                min: min,
                max: max,
                divisions: div,
                onChanged: f,
              ),
            ),
            SizedBox(
              width: 44,
              child: Text(text, style: const TextStyle(fontSize: 12)),
            ),
          ],
        );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        row(
          'line spacing',
          layout.lineSpacing,
          1.0,
          2.2,
          24,
          '×${layout.lineSpacing.toStringAsFixed(2)}',
          (v) => _setLayout(layout.copyWith(lineSpacing: v, fillHeight: false)),
        ),
        row(
          'pad top',
          layout.padTop,
          0,
          120,
          30,
          '${layout.padTop.round()}',
          (v) => _setLayout(layout.copyWith(padTop: v)),
        ),
        row(
          'pad bottom',
          layout.padBottom,
          0,
          120,
          30,
          '${layout.padBottom.round()}',
          (v) => _setLayout(layout.copyWith(padBottom: v)),
        ),
        Wrap(
          spacing: 6,
          children: [
            FilterChip(
              label: const Text('Fill screen height'),
              selected: layout.fillHeight,
              onSelected: (_) =>
                  _setLayout(layout.copyWith(fillHeight: !layout.fillHeight)),
            ),
            ActionChip(label: const Text('Leading to fill'), onPressed: fitGap),
          ],
        ),
        _hint(
          'Layout is computed by the engine (per-line dy, lineSpacing, scale); the view only applies pan and zoom on top. Double-tap the page to fit. Leading only grows — the printed lineSpacing is the floor — and the text width is always the viewport\'s.',
        ),
      ],
    );
  }

  // ── Dress ──
  /// The kinds a mushaf is chosen for as a whole. The lettering of the labels is apart.
  static const _dressKinds = [
    QvpOrnamentKind.ayahMark,
    QvpOrnamentKind.surahHeader,
    QvpOrnamentKind.pageFrame,
    QvpOrnamentKind.marginFrame,
  ];
  static const _kindLabel = {
    QvpOrnamentKind.ayahMark: 'medallion',
    QvpOrnamentKind.surahHeader: 'band',
    QvpOrnamentKind.pageFrame: 'border',
    QvpOrnamentKind.marginFrame: 'margin frame',
    QvpOrnamentKind.lettering: 'lettering',
  };
  static const _labelLabel = {
    QvpDressLabel.surahName: 'surah name',
    QvpDressLabel.surahNumber: 'surah number',
    QvpDressLabel.juz: 'juz',
    QvpDressLabel.pageNumber: 'page number',
    QvpDressLabel.marginMark: 'margin marks',
  };
  static const _swatches = [
    0x231f20ff,
    0x1a3a6aff,
    0x0a4d2aff,
    0x6a1a1aff,
    0xb8860bff,
    0x00649bff,
    0xd6a326ff,
    0xfffdf7ff,
  ];

  Widget _dressSection() {
    final set = ornaments, p = page!;
    if (set == null) {
      return _hint('no ornament set (put ornaments.qvo beside the pages)');
    }
    String label(QvpOrnament o) =>
        '${o.style}${o.riwayah.isNotEmpty ? ', ${o.riwayah}' : ''}';
    void pick(QvpOrnamentKind k, int? i) {
      dressPicks[k] = i;
      if (k == QvpOrnamentKind.ayahMark) dressMarkScale = 0;
      dressColors = [];
      _applyDress();
    }

    // the mushafs that have a border, and the one the four choices come from
    final presets = set.styles().where((s) => s.pageFrame != null).toList();
    final isPrinted = _dressKinds.every((k) => dressPicks[k] == null);
    final preset = presets
        .where((s) => _dressKinds.every((k) => s.of(k)?.index == dressPicks[k]))
        .firstOrNull;
    final styleValue = isPrinted ? null : preset?.style ?? 'mixed';

    // the medallion slider shows the design's own size until the reader moves it
    final markIndex = dressPicks[QvpOrnamentKind.ayahMark];
    final mark = markIndex == null ? null : set.list[markIndex];
    final ownMarkScale = mark != null && mark.lineage == QvpLineage.scan
        ? QvpDefaults.ayahMarkScaleScan
        : 1.0;
    final markScale = dressMarkScale > 0 ? dressMarkScale : ownMarkScale;

    Widget dropdown<V>(
      String text,
      V value,
      List<DropdownMenuItem<V>> items,
      ValueChanged<V?> f,
    ) =>
        Row(
          children: [
            SizedBox(
              width: 84,
              child: Text(text, style: const TextStyle(fontSize: 12)),
            ),
            Expanded(
              child: DropdownButton<V>(
                isExpanded: true,
                value: value,
                items: items,
                onChanged: f,
              ),
            ),
          ],
        );
    Widget slider(
      String text,
      double v,
      double min,
      double max,
      int div,
      String shown,
      ValueChanged<double> f,
    ) =>
        Row(
          children: [
            SizedBox(
              width: 84,
              child: Text(text, style: const TextStyle(fontSize: 12)),
            ),
            Expanded(
              child: Slider(
                value: v,
                min: min,
                max: max,
                divisions: div,
                onChanged: f,
              ),
            ),
            SizedBox(
              width: 76,
              child: Text(shown, style: const TextStyle(fontSize: 12)),
            ),
          ],
        );

    // One colour well per part of each chosen ornament. A kind drawn as line art has one ink.
    // Line art starts at the page's ink, which is what the engine draws it in.
    final wells = <Widget>[];
    for (final i in _worn) {
      final o = set.list[i], isLineArt = dressLineArt.contains(o.kind);
      final parts = isLineArt
          ? o.parts.where((x) => x.name == 'line')
          : o.parts.where((x) => (x.color & 0xff) != 0);
      for (final part in parts) {
        final repainted = dressColors
            .where((c) => c.$1 == i && c.$2 == part.index)
            .firstOrNull;
        final own = isLineArt ? ink : part.color;
        final shown = repainted?.$3 ?? own;
        wells.add(
          PopupMenuButton<int>(
            tooltip: '${_kindLabel[o.kind]} ${part.name}',
            onSelected: (c) {
              dressColors = [
                for (final x in dressColors)
                  if (!(x.$1 == i && x.$2 == part.index)) x,
              ];
              if (c != own) dressColors.add((i, part.index, c));
              _applyDress();
            },
            itemBuilder: (_) => [
              for (final c in [own, ..._swatches])
                PopupMenuItem(
                  value: c,
                  child: Row(
                    children: [
                      Container(
                        width: 18,
                        height: 18,
                        decoration: BoxDecoration(
                          color: QvpColor.toColor(c | 0xff),
                          border: Border.all(color: pal.line),
                        ),
                      ),
                      const SizedBox(width: 8),
                      Text(
                        c == own
                            ? (isLineArt
                                ? 'the page\'s ink'
                                : 'the design\'s own')
                            : QvpColor.hex(c),
                      ),
                    ],
                  ),
                ),
            ],
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  width: 18,
                  height: 18,
                  decoration: BoxDecoration(
                    color: QvpColor.toColor(shown | 0xff),
                    borderRadius: BorderRadius.circular(3),
                    border: Border.all(color: pal.line),
                  ),
                ),
                const SizedBox(width: 4),
                _hint('${_kindLabel[o.kind]} ${part.name}'),
              ],
            ),
          ),
        );
      }
    }

    // the readout is the engine's
    final info = p.dressInfo();
    String readout;
    if (_worn.isEmpty && dressLabels.isEmpty) {
      readout = 'as printed';
    } else if (info == null) {
      readout = 'the engine refused that dress';
    } else {
      readout = '${info.ayahMarks} medallions · ${info.surahHeaders} bands · '
          '${info.pageFrame == null ? 'no border' : '${info.frameRepeats} border repeats'}'
          ' · ${info.labels} labels';
      for (final i in [..._worn, info.lettering].whereType<int>()) {
        final o = set.list[i], l = o.licence;
        readout += '\n${o.style} ${_kindLabel[o.kind]}: '
            '${l.id.isEmpty ? 'licence unstated' : l.id}, ${l.status}, '
            'redistributable: ${l.redistributable}';
      }
    }

    Widget chips<K>(
      String text,
      Map<K, String> names,
      Set<K> on,
      ValueChanged<Set<K>> f,
    ) =>
        Wrap(
          spacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Text(text, style: const TextStyle(fontSize: 12)),
            for (final e in names.entries)
              FilterChip(
                label: Text(e.value),
                selected: on.contains(e.key),
                onSelected: (v) =>
                    f({...on.where((x) => x != e.key), if (v) e.key}),
              ),
          ],
        );

    Widget ornament(QvpOrnamentKind k, String none) => dropdown<int?>(
        _kindLabel[k]!,
        dressPicks[k],
        [
          DropdownMenuItem(value: null, child: Text(none)),
          for (final o in set.ofKind(k))
            DropdownMenuItem(
              value: o.index,
              child: Text(label(o), overflow: TextOverflow.ellipsis),
            ),
        ],
        (v) => pick(k, v));

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        dropdown<String?>(
          'mushaf',
          styleValue,
          [
            const DropdownMenuItem(value: null, child: Text('as printed')),
            for (final s in presets)
              DropdownMenuItem(
                value: s.style,
                child: Text(
                  '${s.style}${s.riwayah.isNotEmpty ? ', ${s.riwayah}' : ''}',
                  overflow: TextOverflow.ellipsis,
                ),
              ),
            if (styleValue == 'mixed')
              const DropdownMenuItem(value: 'mixed', child: Text('mixed')),
          ],
          (v) {
            if (v == 'mixed') return;
            _dressStyle(presets.where((s) => s.style == v).firstOrNull);
          },
        ),
        ornament(QvpOrnamentKind.ayahMark, 'as printed'),
        ornament(QvpOrnamentKind.surahHeader, 'as printed'),
        ornament(QvpOrnamentKind.pageFrame, 'none'),
        ornament(QvpOrnamentKind.marginFrame, 'plain medallion'),
        chips('labels', _labelLabel, dressLabels, (v) {
          dressLabels = v;
          _applyDress();
        }),
        ornament(QvpOrnamentKind.lettering, 'the border\'s own'),
        _hint('The first two pages carry no labels, as in the prints.'),
        chips(
          'line art',
          {for (final k in _dressKinds) k: _kindLabel[k]!},
          dressLineArt,
          (v) {
            dressLineArt = v;
            dressColors = [];
            _applyDress();
          },
        ),
        slider(
          'breathing space',
          dressGap,
          0,
          30,
          30,
          dressGap.round().toString(),
          (v) {
            dressGap = v;
            _applyDress();
          },
        ),
        slider(
          'band inset',
          dressBandGap,
          0,
          24,
          24,
          dressBandGap.round().toString(),
          (v) {
            dressBandGap = v;
            _applyDress();
          },
        ),
        slider(
          'medallion size',
          markScale,
          0.5,
          2.5,
          40,
          '×${markScale.toStringAsFixed(2)}${dressMarkScale > 0 ? '' : ' (design)'}',
          (v) {
            dressMarkScale = v;
            _applyDress();
          },
        ),
        // the lowest stop leaves the size to the engine
        slider(
          'border size',
          dressFrameScale > 0 ? dressFrameScale : 0.45,
          0.45,
          2,
          31,
          dressFrameScale > 0
              ? '×${dressFrameScale.toStringAsFixed(2)}'
              : 'auto',
          (v) {
            dressFrameScale = v < 0.475 ? 0 : v;
            _applyDress();
          },
        ),
        slider(
          'label size',
          dressLabelScale,
          0.6,
          2,
          28,
          '×${dressLabelScale.toStringAsFixed(2)}',
          (v) {
            dressLabelScale = v;
            _applyDress();
          },
        ),
        if (wells.isNotEmpty)
          Padding(
            padding: const EdgeInsets.only(bottom: 6),
            child: Wrap(spacing: 10, runSpacing: 6, children: wells),
          ),
        OutlinedButton(
          onPressed: () {
            dressLabels = {};
            _dressStyle(null);
          },
          child: const Text('As printed'),
        ),
        const SizedBox(height: 6),
        _hint(readout),
      ],
    );
  }

  // ── Page ──
  Widget _pageSection() {
    final p = page!;
    final su = p.surahs(), dv = p.divisions();
    final names = [
      for (final s in su)
        '${s.number}${s.latin.isNotEmpty ? ' ${s.latin}' : ''}${s.arabic.isNotEmpty ? ' ${s.arabic}' : ''}${s.hasSurahHeader ? ' (banner)' : ''}',
    ];
    var t = 'surahs: ${names.join(', ')}';
    if (dv.isNotEmpty) {
      t +=
          '\nstarts here: ${dv.map((d) => '${d.division} ${d.number} at ${d.surah}:${d.ayah}').join(', ')}';
    }
    final a = atlas;
    if (a != null && p.words.isNotEmpty) {
      final j = a.juzOf(p.words.first.surah, p.words.first.ayah);
      if (j != null) t += '\njuz $j · pages ${a.pagesOfJuz(j)?.join('–')}';
      final r = a.pageRange(p.page);
      if (r != null) {
        t += '\nrange ${r.first.$1}:${r.first.$2} → ${r.last.$1}:${r.last.$2}';
      }
    }
    final ros = p.rosettes(), saj = p.sajdahs();
    if (ros.isNotEmpty) {
      t +=
          '\nrosettes: ${ros.map((r) => 'hizb ${r.hizb} rubuAlHizb ${r.rubuAlHizbInHizb}').join(', ')}';
    }
    if (saj.isNotEmpty) {
      t += '\nsajdah: ${saj.map((s) => '${s.surah}:${s.ayah}').join(', ')}';
    }
    t += '\nayahs: ${p.ayahKeys().map((k) => '${k.$1}:${k.$2}').join(' ')}';
    return _hint(t);
  }

  // ── Letters ──
  Widget _lettersSection() {
    final on = hasLetterLayer;
    return Column(
      key: const ValueKey('letters'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SegmentedButton<String>(
          segments: const [
            ButtonSegment(value: 'word', label: Text('word')),
            ButtonSegment(value: 'letter', label: Text('letter')),
            ButtonSegment(value: 'mark', label: Text('mark')),
          ],
          selected: {letterTarget},
          showSelectedIcon: false,
          onSelectionChanged:
              on ? (v) => setState(() => letterTarget = v.single) : null,
        ),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          runSpacing: 4,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            for (final c in kLetterColors)
              InkWell(
                onTap: on ? () => setState(() => letterColor = c) : null,
                child: Container(
                  width: 22,
                  height: 22,
                  decoration: BoxDecoration(
                    color: QvpColor.toColor(rgba(c, on ? 1 : 0.35)),
                    borderRadius: BorderRadius.circular(4),
                    border: Border.all(
                      color: letterColor == c
                          ? Theme.of(context).colorScheme.primary
                          : pal.line,
                      width: letterColor == c ? 2 : 1,
                    ),
                  ),
                ),
              ),
            FilterChip(
              label: const Text('every match on the page'),
              selected: letterEvery,
              onSelected: on ? (v) => setState(() => letterEvery = v) : null,
            ),
            ActionChip(
              label: const Text('clear letters'),
              onPressed: on ? clearLetters : null,
            ),
          ],
        ),
        const SizedBox(height: 6),
        _hint(on ? letterInfo : 'no letter layer for this page'),
      ],
    );
  }

  // ── Engine HUD ──
  Widget _engineSection() {
    final p = page!;
    return ListenableBuilder(
      listenable: Listenable.merge([p, view]),
      builder: (context, _) {
        final st = viewKey.currentState?.stats;
        final l = p.currentLayout;
        final anim = viewKey.currentState?.animating ?? false;
        final dpr = MediaQuery.devicePixelRatioOf(context);
        final text =
            'engine        ${engine!.engineName} v${engine!.version} (dart:ffi), open ${initMs.toStringAsFixed(1)} ms${atlas != null ? ' · atlas loaded (${atlas!.pages} pages)' : ''}\n'
            'page ${_pad(n)}      ${(bytes / 1024).toStringAsFixed(0)} KB, load+decode ${loadMs.toStringAsFixed(2)} ms\n'
            'content       ${p.nWords} words · ${p.nPaths} paths · ${p.nAyahs} ayah fragments · ${p.nLines} lines\n'
            'base layer    ${st?.basePaths ?? 0} paths in ${(st?.baseMs ?? 0).toStringAsFixed(2)} ms (cached image)\n'
            'overlay       ${st?.overlayPaths ?? 0} styled paths + ${st?.bands ?? 0} band boxes in ${(st?.overlayMs ?? 0).toStringAsFixed(2)} ms\n'
            'hit-test      gap-aware, engine (last distance ${lastHitUs.toStringAsFixed(2)} u)\n'
            'styles        ${p.styleHandles().length} handles · ${p.highlightHandles().length} highlights${anim ? ' · animating' : ''}\n'
            'layout        ${layout.fillHeight ? 'fill height' : 'spacing ×${layout.lineSpacing.toStringAsFixed(2)}'} · lineSpacing ${(l?.lineSpacing ?? 0).toStringAsFixed(1)} u · pad ${layout.padTop.round()}/${layout.padBottom.round()}\n'
            'zoom          ${(view.scale * (l?.scale ?? 1) * dpr).toStringAsFixed(2)}× device px per unit';
        return Text(
          text,
          style: TextStyle(
            fontFamily: 'monospace',
            fontSize: 11,
            height: 1.6,
            color: pal.muted,
          ),
        );
      },
    );
  }
}
