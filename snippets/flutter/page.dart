// The Flutter samples. packages/flutter/qvp_flutter/test/snippets_test.dart compiles and runs
// this file.
import 'dart:ui' as ui;

// snippet:page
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
// end

Future<Widget> bundledPage() async {
  // snippet:readme
  final engine = QvpEngine.open();
  final data = await rootBundle.load('assets/042.qvp');
  final page = engine.loadPage(data.buffer.asUint8List());
  // in build():
  return QvpPageView(page: page);
  // end
}

// snippet:tajweed
/// Colour [page] by tajweed. [letters] are the bytes of the page's `042.qvl`, and [scheme]
/// those of `<scheme>.qtd` for the same mushaf.
void colourTajweed(
  QvpEngine engine,
  QvpPage page,
  Uint8List letters,
  Uint8List scheme,
) {
  page.attachLetters(letters);
  page.styleTajweed(engine.loadTajweed(scheme));
}
// end

// snippet:alone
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
// end

List<int> searchPage(QvpPage page) {
  // snippet:search
  // the words of this page that match, in reading order
  final found = page.search('الله');
  final marks = [for (final match in found) page.highlight(T.word(match.word))];
  // end
  return marks;
}

Future<String> copyAyah(QvpPage page, int first, int last) async {
  // snippet:copy
  // `first` and `last` are word indices, such as the `word` of a hit
  page.select(first, last);
  final text = page.selectionText(
    citation: true,
  ); // standard Unicode, with the citation
  await Clipboard.setData(ClipboardData(text: text));
  // end
  return text;
}

void undressPage(QvpPage page) {
  // snippet:undress
  page.undress(); // the printed ayah marks and bands come back, the labels go
  // end
}

void hideSelector(QvpPage page) {
  // snippet:hide-selector
  final handle = page.hide(
    Sel.kind(QvpKind.mark),
  ); // a reading view without vowel marks
  // to show them again
  page.removeStyle(handle);
  // end
}

Widget colouredPage(QvpPage page) {
  // snippet:colours
  return QvpPageView(
    page: page,
    paper: const Color(0xfffbf5e6), // the paper
    defaultInk: '#3b2f1e', // the ink
  );
  // end
}

void highlightAyah(QvpPage page) {
  // snippet:highlight
  final handle = page.highlight(
    T.ayah(2, 255),
    const QvpHighlightStyle(mode: 'band', band: '#d6a3264d', transitionMs: 200),
  );
  page.moveHighlight(
    handle,
    T.ayah(2, 256),
  ); // the band slides to the next ayah
  page.removeHighlight(handle);
  // end
}

Future<ui.Image> passageCard(QvpPage page) async {
  // snippet:passage
  // 2:255 as a card: the words of the ayah on rows of the card, with its medallion
  page.style(
    Sel.word(page.findWord(2, 255, 1)),
    '#c62828',
  ); // a colour of your own
  final passage = QvpPassage.load([page], 2, 255);
  final layout = passage.layout(
    QvpPassageSpec(
      width: 366,
      scale: 22 / passage.lineSpacing,
      keepAyahMark: true,
    ),
  )!;
  final recorder = ui.PictureRecorder();
  paintPassage(
    Canvas(recorder),
    layout,
    {page.page: page},
    const Color(0xff231f20),
    draws: passage.styledDrawList([page]),
    pageColors: true,
  );
  final card = await recorder.endRecording().toImage(
    layout.width.ceil(),
    layout.height.ceil(),
  );
  passage.close();
  // end
  return card;
}

Future<(ByteData?, String?)> exportAyah(QvpPage page, ui.Image card) async {
  // snippet:export
  final png = await card.toByteData(format: ui.ImageByteFormat.png); // the card
  final svg = page.cropSvg(T.ayah(2, 255)); // one ayah, as an SVG document
  // end
  return (png, svg);
}
