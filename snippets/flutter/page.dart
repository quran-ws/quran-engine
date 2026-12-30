// The Flutter samples. packages/flutter/qvp_flutter/test/snippets_test.dart compiles and runs
// this file.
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
void colourTajweed(QvpEngine engine, QvpPage page, Uint8List letters, Uint8List scheme) {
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
  bool shouldRepaint(AlonePainter old) => old.paths != paths || old.page != page;
}

List<int> _pathsOfWord(QvpPage page, int w) =>
    List.generate(page.words[w].nPaths, (k) => page.words[w].firstPath + k);

Rect _boxOfWord(QvpPage page, int w) => Rect.fromLTRB(
    page.words[w].x0, page.words[w].y0, page.words[w].x1, page.words[w].y1);

AlonePainter lineAlone(QvpPage page, int line) {
  final words = page.targetWords(T.line(line));
  return AlonePainter(
    page,
    [for (final w in words) ..._pathsOfWord(page, w)],
    words.map((w) => _boxOfWord(page, w)).reduce((a, b) => a.expandToInclude(b)),
  );
}

AlonePainter wordAlone(QvpPage page, int w) =>
    AlonePainter(page, _pathsOfWord(page, w), _boxOfWord(page, w));

/// Needs the letter layer: `page.attachLetters(bytes)`.
AlonePainter letterAlone(QvpPage page, int w, int letter) {
  final l = page.letter(w, letter)!;
  return AlonePainter(
    page,
    [for (final m in page.letterMembers(w, letter)) m.path],
    Rect.fromLTRB(l.x0, l.y0, l.x1, l.y1),
  );
}
// end
