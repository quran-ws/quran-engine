# Flutter

A dart:ffi plugin (no method channels, no Kotlin) over `libqvp_ffi` — the one
Rust core in `crates/qvp-core`. The engine computes everything (layout,
hit-testing, style resolution, highlights, masks, search, text); the plugin
only marshals the C ABI in `crates/qvp-ffi/include/qvp.h` and draws with a
`CustomPainter`. Method names are identical to `web/qvp.js`, so the web docs
apply one to one. The package ships **no page data**.

## Show a page

Put `042.qvp` in `assets/` and declare it in `pubspec.yaml`. Paths that start with `lib/`,
`test/` or `tool/` on this page are in `packages/flutter/qvp_flutter`.

<!-- snippet: flutter/page.dart#page -->
```dart
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:qvp_flutter/qvp_flutter.dart';

class MushafPage extends StatelessWidget {
  const MushafPage({super.key, this.asset = 'assets/042.qvp'});
  final String asset;

  Future<QvpPage> _load() async {
    final engine = kIsWeb ? await QvpEngine.initWeb() : QvpEngine.open();
    final data = await rootBundle.load(asset);
    return engine.loadPage(data.buffer.asUint8List());
  }

  @override
  Widget build(BuildContext context) => FutureBuilder<QvpPage>(
    future: _load(),
    builder: (context, loaded) {
      if (loaded.hasData) return QvpPageView(page: loaded.data!);
      // show the reason: an empty screen tells the reader nothing
      if (loaded.hasError) return Center(child: Text('${loaded.error}'));
      return const Center(child: CircularProgressIndicator());
    },
  );
}
```
<!-- /snippet -->

## Draw one line, word or letter alone

<!-- snippet: flutter/page.dart#alone -->
```dart
/// Draws the given paths of a page with nothing else, [box] filling the canvas's width.
class AlonePainter extends CustomPainter {
  AlonePainter(this.page, this.paths, this.box);
  final QvpPage page;
  final List<int> paths;
  final Rect box;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / box.width);
    canvas.translate(-box.left, -box.top);
    final ink = Paint()..color = const Color(0xff231f20);
    for (final i in paths) {
      canvas.drawPath(page.path(i), ink);
    }
  }

  @override
  bool shouldRepaint(AlonePainter old) =>
      old.paths != paths || old.page != page;
}

List<int> _pathsOfWord(QvpPage page, int w) =>
    List.generate(page.words[w].nPaths, (k) => page.words[w].firstPath + k);

Rect _boxOfWord(QvpPage page, int w) => Rect.fromLTRB(
  page.words[w].x0,
  page.words[w].y0,
  page.words[w].x1,
  page.words[w].y1,
);

AlonePainter lineAlone(QvpPage page, int line) {
  final words = page.targetWords(T.line(line));
  return AlonePainter(
    page,
    [for (final w in words) ..._pathsOfWord(page, w)],
    words
        .map((w) => _boxOfWord(page, w))
        .reduce((a, b) => a.expandToInclude(b)),
  );
}

AlonePainter wordAlone(QvpPage page, int w) =>
    AlonePainter(page, _pathsOfWord(page, w), _boxOfWord(page, w));

/// Needs the letter layer: `page.attachLetters(bytes)`.
AlonePainter letterAlone(QvpPage page, int w, int letter) {
  final l = page.letter(w, letter)!;
  return AlonePainter(page, [
    for (final m in page.letterMembers(w, letter)) m.path,
  ], Rect.fromLTRB(l.x0, l.y0, l.x1, l.y1));
}
```
<!-- /snippet -->

## Depend on it

```yaml
dependencies:
  qvp_flutter: ^1.0.1
```

The pub.dev package supports Android, iOS, macOS, Windows, Linux, and Web.
When developing this repository, produce the native engines with:

```sh
# Android: arm64-v8a, armeabi-v7a, x86_64
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/27.2.12479018
bash scripts/build-engine-android.sh

# iOS & macOS: QvpEngine.xcframework, copied into ios/qvp_flutter and macos/qvp_flutter
bash scripts/build-engine-ios.sh

# Windows: target/dist/qvp_ffi.dll
powershell scripts/build-engine-windows.ps1    # or: cargo build -p qvp-ffi --profile dist

# Host lib for `flutter test` on Linux: target/release/libqvp_ffi.so
cargo build -p qvp-ffi --release

# Web: assets/wasm/qvp_ffi.wasm and assets/js/qvp.js (a copy of web/qvp.js)
bash scripts/sync-flutter-web-engine.sh
```

On iOS and macOS the plugin builds with Swift Package Manager or with CocoaPods. Flutter
picks Swift Package Manager when `flutter config --enable-swift-package-manager` is on and
CocoaPods when it is off. `ios/qvp_flutter/Package.swift` and `ios/qvp_flutter.podspec`
(and the two `macos` twins) build the same C source and link the same
`QvpEngine.xcframework`. The pub.dev package does not carry the framework (39 MB): either
tool downloads it from the GitHub release on the first build and checks its checksum. The
Swift package needs a Flutter version whose Swift Package Manager support provides the
`FlutterFramework` package. The CocoaPods build has no such limit. Git does not track the
framework. In a clone without it, both tools stop until `scripts/build-engine-ios.sh`
runs.

The pub.dev package carries the Windows (x64) and Linux (x64, arm64) libraries. The Linux
ones are built on Ubuntu 22.04.

Run the web step before `flutter test` or `flutter build web`. The pubspec declares the
two asset directories, and the repository does not track the files. The release workflow
builds them from the tagged commit and puts them in the pub.dev package, next to the
Android libraries.

Flutter bundles a declared asset on every platform. A native app that depends on this
package carries about 620 KB of web engine that it does not load. Flutter has no
per-platform asset declaration, so the package cannot leave the two files out of a native
build.

### Consuming from git

A `git:` or `path:` dependency has no web engine: the pubspec declares the two asset
directories, which git tracks with a README each, and a native build runs without the
files. For web, run `scripts/sync-flutter-web-engine.sh` once in the checkout. The pub.dev
package needs no step.

Page data comes from the converter: `cargo run -p qvp-convert --release -- batch pages dist/pages`
→ `dist/pages/NNN.qvp` and `atlas.qva`.

## API (mirrors web/qvp.js)

```dart
import 'package:qvp_flutter/qvp_flutter.dart';

final engine = QvpEngine.open();                        // Android: libqvp_ffi.so from the plugin; host: $QVP_LIB or path:
engine.markName(7); engine.kindName(QvpKind.mark); engine.categoryName(1); engine.familyName(1);
engine.strip(s); engine.fold(s); engine.normalize(s); engine.looseKey(s);          // Arabic text tools
page.layoutLineSpacingToFill(spec); page.layoutWastedFraction(spec); page.grid; page.lineSpacing;

final page = engine.loadPage(bytes);                    // geometry copied once: page.ops / page.pts / page.table (stride 8)
page.words / ayahs / lines / decorations;  page.wordTextStandard(i);  page.wordSigns(i);  page.findWord(2, 255, 3);
page.targetWords('2:255');                                  // targets: 'page' | '2:255' | '2:255:3' | '2:255-257' | 'line:7' | 'surah:2' | T.word(i) | [w0, w1]
page.surahs(); page.divisions(); page.ayahMarks(); page.rosettes(); page.sajdahs(); page.ayahKeys();
page.ayahWordCount(2, 255); page.reciteMap(2, 255, 4); page.wordLabel(i); page.ayahLabel(ayahIndex);
page.text('2:255'); page.search('الله', mode: 'includes'); page.citation(words);
page.hitTestExact(x, y); page.hitTest(x, y, QvpHitOptions(maxDistance: 6));         // page units, exact / gap-aware
page.hitTestExactView(viewX, viewY); page.hitTestView(viewX, viewY);                             // viewport px through the layout
page.lineBands(); page.hitAreas(); page.hitAreasView(); page.ayahMarksView();          // the *View twins: viewport px through the layout
final l = page.layout(QvpLayoutSpec(viewportW: 690, viewportH: 1100, padTop: 50, padBottom: 50, fillHeight: true)); // l.scale, l.lineDy[line]
page.wordBoundsView(i); page.viewToLayout(view, vx, vy); page.viewAnchor(view, w, nx, ny, toX, toY, vw, vh);
engine.viewPan(view, dx, dy); engine.viewClamp(view, cw, ch, vw, vh); engine.swipePages(dx, dy, vx, vy);   // pan, clamp, page turn
final h = page.style(Sel.wordMark(w, 1), '#ef6c00', transitionMs: 200, layer: QvpLayer.top);  // Sel.path/word/ayah/line/mark/category/family/kind/decoration…
page.styleTarget('2:255', color); page.recolorStyle(h, color); page.removeStyle(h); page.hide(Sel.kind(QvpKind.mark));
page.theme(QvpTheme(diacritics: '#1a73e8', marks: {'shaddah': '#0a7d32'})); page.setDefaultColor('#231f20'); page.clearStyles(); page.clearLayer(QvpLayer.theme);
page.tick(nowMs);                                       // true while animating — keep drawing frames
page.colors(); page.styledPaths(); page.colorOf(i);            // display list (per-path colours)
final hl = page.highlight('2:255', QvpHighlightStyle(mode: 'both', transitionMs: 200)); page.moveHighlight(hl, T.word(3)); page.removeHighlight(hl);
page.highlightBoxesView(); page.wordBands(words); page.wordBandsView(words);   // boxes; draw each id as one nonzero path behind the ink
page.select(anchor, focus); page.selection(); page.selectionText(citation: true); page.clearSelection();
page.mask('2:255', 'hide'); page.unmaskNext(); page.maskBack(); page.removeMask(); page.maskHidden(); page.maskBoxesView();
page.revealStart(lit: 2); page.revealGoto(3); page.revealPosition(); page.revealStepCount(); page.revealStop();
page.cropBounds('2:255'); page.cropSvg('2:255:1', background: '#fffdf7');
page.dispose();                                          // frees the native page

final atlas = engine.loadAtlas(atlasBytes);
atlas.pageOf(2, 255); atlas.pageRange(42); atlas.surah(36); atlas.surahs(); atlas.pageOfSurah(36);
atlas.juz(30); atlas.hizb(1); atlas.rubuAlHizb(1); atlas.juzOf(2, 255); atlas.pagesOfJuz(30); atlas.searchSurahs('cow');

QvpColor.toColor(0x1a73e8ff); QvpColor.fromColor(Colors.blue); rgba('#d6a326', 0.3);   // 0xRRGGBBAA ↔ Color
```

### Widget

```dart
QvpPageView(
  page: page,
  layout: QvpViewLayout(padTop: 24, padBottom: 24, padSide: 16, lineSpacing: 1, fillHeight: false),
  // spacing only opens up: lineSpacing < 1 is clamped to "as printed"
  paper: Color(0xfffffdf7), defaultInk: '#231f20', controller: QvpViewController(),
  onWordTap: (word, hit) {}, onDecorationTap: (decoration, hit) {}, onEmptyTap: () {}, onSelectionChanged: (words) {},
  onSwipe: (pages) {},
)
```

Draw order per frame: cached ornament layer → highlight bands → cached base
ink (every non-styled path, recorded once as a `ui.Picture` in layout units,
replayed under the view transform and rebuilt only when the styled set, ink or
layout changes) → styled paths → mask boxes. Each frame calls
`page.tick()` first and keeps a `Ticker` running while it returns true. Tap →
`hitTestView` (gap-aware); long-press-drag → whole-word selection via
`page.select` with a band highlight in `QvpLayer.selection`; pinch / pan on
top of the engine layout; a sideways swipe calls `onSwipe` with +1
(next page) or -1 (page before); double-tap fits.

## Letters

A page can take its letter layer (`NNN.qvl`). The layer names the letters of each word and
the paths that draw them. It also cuts an outline that joins two letters into pieces, so one
letter can take its own colour.

```dart
page.attachLetters(qvlBytes);                             // false: the engine refused the file
final ba = page.letter(0, 0);                             // ba.text, ba.codePoint, ba.at, ba.members, ba.marks
page.style(Sel.letter(0, 0), '#c62828');                  // QvpLetterPart.bodyAndDots or .marks for a part
page.style(Sel.letterMarkNamed(0, 0, 'fathah'), '#1a73e8');
page.style(Sel.wordChars(0, 0, 1), '#0a7d32');            // code-point offsets in the text, both included
page.findLetters(const QvpLetterQuery(text: 'ل'));        // [(word: 0, letter: 1), …]
page.styleLetters(const QvpLetterQuery(text: 'ن', mark: 'shaddah'), '#c62828');
final hit = page.hitTestLetterView(viewX, viewY);         // hit.word, hit.letter, hit.path, hit.mark, hit.markName, hit.isExact
```

`QvpPageView` draws the layer with no extra code. A host that draws the page itself calls,
per frame: `tick`, then `colors()` or `styledPaths()`, then `layoutDrawRevision()`, then
`layoutDrawList` when the revision, the layout or the band changed.

After a successful attach, the arrays that you got from the page before it are stale:
`ops`, `pts`, `table`, `colors()`, the paths from `buildPaths()` and every array that you sized
from `nPaths`. Read them again.

A letter's `text` is its character and `codePoint` the same as a number. A query's `text` is
one character or a code point. '' and 0 are any letter. A string of more than one character
throws an `ArgumentError`. A letter's `marks` are its members that are not body, in
the engine's order. A member and a hit give the mark as its id (`mark`) and its name
(`markName`).

The letter layer adds members to the exported `QvpBackend` interface. A class outside this
package that implements `QvpBackend` does not compile until it adds them.

## Passages

```dart
final passage = QvpPassage.load([page], 2, 255);          // the pages can be disposed after this
final layout = passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing,
                                             maxRows: 2, keepAyahMark: true, ellipsisWidth: 12));
paintPassage(canvas, layout!, {42: page}, ink);           // every path under its placement
// the letters the page colours, in their colours: the last layout's draws as the page styles them
paintPassage(canvas, layout, {42: page}, ink, draws: passage.styledDrawList([page]), pageColors: true);
final basmalah = QvpPassage.basmalah([page], 2);          // one row, no words; throws for surahs 1 and 9
final mark = QvpPassage.ayahMark([page], 2, 255);         // the medallion alone, for omitAyahMarks: true
passage.dress(set, spec);  // the page's QvpDressSpec: its medallion on every ring; lay out again, and paintPassage paints layout.ornaments behind the ink
passage.close();
```

## Dress

A page can wear another mushaf's ornaments: an ayah medallion, a surah band and a page
border from an ornament set (`ornaments.qvo`). It can also show labels around its text: the
surah's name and number, the juz, the page number and the margin marks. Each label is on or
off by itself, with a border and without one.

The border and the labels are part of the page. Its layout holds them inside the padding, and
the engine fits them to any screen: it repeats the pattern of a border a whole number of times
and never stretches it. `QvpPageView` paints them behind the ink.

Take the ornament files from a data release that the engine reads: see
[which engine reads which set](ornaments.md#which-engine-reads-which-set). Add the
[files of what the page wears](ornaments.md#dress-a-page), or load the whole `ornaments.qvo` when
the reader can pick any style without a wait. With a set in
another format, `loadOrnaments` throws a `FormatException`.

```dart
// `file` answers the bytes of ornaments/<name>.qvo
final set = engine.loadOrnaments(await file('qalun-kfgqpc-1441/page-frames'));
for (final kind in ['surah-headers', 'ayah-markers', 'labels']) {
  set.add(await file('qalun-kfgqpc-1441/$kind'));
}
set.add(await file('font-003-regular/ayah-markers'));
final info = page.dress(set, const QvpDressSpec(          // null when refused
    style: 'qalun-kfgqpc-1441', labels: {QvpDressLabel.surahName, QvpDressLabel.juz, QvpDressLabel.pageNumber}));
final mark = set.find(QvpOrnamentKind.ayahMark, 'warsh-kfgqpc-1440');
page.dress(set, QvpDressSpec(style: 'qalun-kfgqpc-1441', ayahMark: mark, gap: 8, dark: true,
    lineArt: {QvpOrnamentKind.pageFrame}, colors: [(mark!, 1, '#8a5a1a')]));
for (final l in page.dressLabels()) { /* l.isDrawn false: write it in the place l.x0, l.y0, l.x1, l.y1 */ }
for (final d in page.dressDrawList()) { /* path, transform, color or gradient, stroke, placement */ }
page.undress();
set.dispose();                                            // after the pages dressed with it
```

`gap` is the air between the text and the border. 0 for `pageFrameScale` leaves the border's
size to the engine. `marginFrame` is the ornament around the words of a margin mark, and shows
with the `marginMark` label. A lettering holds the drawn names, digits and marks of one mushaf.
With `lettering` null, the labels take the one that belongs to the border. [API reference](../reference/README.md) "Dress", has the rules in full.

Each ornament carries its `licence`. Read it before you publish a dressed page.

## Tajweed

A tajweed scheme (`<scheme>.qtd` of `@quran.ws/tajweed-schemes`) colours a page as a printed
mushaf does, by word and letter. The scheme is optional: bundle only the one the app offers.
The rules take letters, so the page needs its letter layer (`NNN.qvl`).

```dart
final tajweed = engine.loadTajweed(bytes);                // dar-al-maarifa.qtd; FormatException when not QTD1
page.attachLetters(qvl);
final all = page.styleTajweed(tajweed);                   // one handle, every class in its own colour
final madd = page.styleTajweed(tajweed, classIndex: 0, color: '#ffffff');   // one class, one colour; 0 for a class the scheme lacks
for (final e in tajweed.legend) { /* e.label['ar'], e.label['en'], e.color, e.classes */ }
final hit = page.hitTestLetterView(x, y);
final cls = hit == null ? null : page.tajweedClassAt(tajweed, hit.word, hit.at);   // an index of tajweed.classes, or null
page.removeStyle(all);
tajweed.dispose();                                        // a page coloured from it keeps its colours
```

## Bindings

`package:ffigen` generates `lib/src/bindings.dart` from `crates/qvp-ffi/include/qvp.h`.
Do not edit it. After a header change, regenerate it and commit the
result:

```sh
cd packages/flutter/qvp_flutter && dart run tool/ffigen.dart
```

ffigen needs libclang: Xcode or the Command Line Tools on macOS, `libclang-dev` on Linux.
The pubspec pins ffigen to one version. The tool formats the file with the Dart SDK that
runs it, so generate it with the Flutter version the Flutter workflow pins.
`scripts/check-flutter-bindings.sh` generates a fresh copy and fails when it differs from
the committed file. The Flutter workflow runs it.

## Tests

```sh
cargo build -p qvp-ffi --release
bash scripts/sync-flutter-web-engine.sh               # the declared web assets must exist
cd packages/flutter/qvp_flutter && flutter test        # uses $QVP_LIB or target/release/libqvp_ffi.so (.dylib on macOS) + dist/pages/042.qvp, 604.qvp, atlas.qva
flutter test --platform chrome test/qvp_web_test.dart  # the web backend: assets/js/qvp.js, assets/wasm/qvp_ffi.wasm + the same data
```

`test/shared/api_cases.dart` and `test/shared/letter_cases.dart` hold the cases that
drive the public API alone. The letter cases replay `conformance/scenarios/letters.json`
and need no page data. Both
backends run them: `qvp_flutter_test.dart` on `dart:ffi` and `qvp_web_test.dart` on the
web engine, so the two must give the same answers. A case that needs `dart:io`, a library
path or the native backend stays in `qvp_flutter_test.dart`. Name the web file in a Chrome
run: the `dart:ffi` suite does not compile for the web. Chrome must be installed. Set
`CHROME_EXECUTABLE` when Flutter does not find it.

CI runs the `dart:ffi` suite on Linux and macOS and the web cases in Chrome. It builds the
example for Android, web, macOS, the iOS simulator and Windows. The macOS and simulator
builds run once with Swift Package Manager and once with CocoaPods.

## Example — Mushaf Vector Reader

`qvp_flutter/example` reproduces `web/example/app.js`: page nav + goto (ayah key,
surah name, `juz N`), search, selection panel with per-path chips, copy with
citation, crop → SVG, highlight modes + fade, follow-words, mark colours /
hide marks / gold markers, themes, memorisation (mask, reveal, greyed page),
layout controls, a dress panel (another mushaf's ornaments, and labels around the text), a
tajweed panel (the scheme's colours, with a legend whose entries turn each colour on and off),
page metadata and engine stats. It bundles pages 001–021, 440–445, 582, 604, `atlas.qva` and
`ornaments.qvo` (when present) as its own assets (copy from `dist/pages`), and one tajweed
scheme, `assets/tajweed/dar-al-maarifa.qtd` (copy from `dist/tajweed`).

```sh
bash scripts/build-engine-android.sh
cd packages/flutter/qvp_flutter/example
flutter build apk --debug && adb install -r build/app/outputs/flutter-apk/app-debug.apk
flutter run                                        # or: adb shell am start -n ws.quran.qvp_flutter_example/.MainActivity
flutter build web                                  # the same app as a web bundle, in build/web
```
