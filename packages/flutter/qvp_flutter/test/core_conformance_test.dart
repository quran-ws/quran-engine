// conformance/core.tsv: what the engine answers for the things 1.0 moved into the core. The
// fixtures are the hex files beside it, so this needs the host library and no page data.
@TestOn('vm')
library;

import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:qvp_flutter/qvp_flutter.dart';

void main() {
  var root = Directory.current;
  while (!File('${root.path}/conformance/core.tsv').existsSync()) {
    root = root.parent;
  }
  final folder = '${root.path}/conformance';
  final libPath =
      Platform.environment['QVP_LIB'] ??
      '${root.path}/target/release/libqvp_ffi.${Platform.isMacOS ? 'dylib' : 'so'}';
  List<List<String>> rows(String kind) => [
    for (final line in File('$folder/core.tsv').readAsLinesSync())
      if (line.startsWith('$kind\t')) line.split('\t').sublist(1),
  ];
  Uint8List bytes(String hex) {
    final digits = hex.replaceAll(RegExp(r'\s'), '');
    return Uint8List.fromList([
      for (var i = 0; i < digits.length; i += 2)
        int.parse(digits.substring(i, i + 2), radix: 16),
    ]);
  }

  Uint8List fixture(String name) =>
      bytes(File('$folder/$name').readAsStringSync());

  late QvpEngine engine;
  setUpAll(() => engine = QvpEngine.open(path: libPath));

  test('page labels', () {
    final page = engine.loadPage(fixture('qvp1-letters.hex'));
    for (final r in rows('label')) {
      expect(
        page.pageLabel(r[0] == 'ar' ? QvpLanguage.arabic : QvpLanguage.english),
        r[1],
      );
    }
    page.dispose();
  });

  test('the band follows the selection', () {
    final page = engine.loadPage(fixture('qvp1-letters.hex'));
    page.selectionBand(const QvpHighlightStyle(mode: 'band'));
    var now = 0.0;
    for (final r in rows('select')) {
      if (r[0] == '-') {
        page.clearSelection();
      } else {
        page.select(int.parse(r[0]), int.parse(r[1]));
      }
      now += 10000;
      page.tick(now);
      final under = page.highlightHandles().expand(page.highlightWords);
      expect(under.isEmpty ? '-' : under.join(','), r[2], reason: '$r');
    }
    page.dispose();
  });

  test('ornament styles', () {
    final set = engine.loadOrnaments(fixture('qvo2-dress.hex'));
    expect([
      for (final s in set.styles())
        [
          s.style,
          s.riwayah,
          s.lineage.name,
          for (final o in [
            s.ayahMark,
            s.surahHeader,
            s.pageFrame,
            s.marginFrame,
          ])
            o == null ? '-' : '${o.index}',
        ],
    ], rows('style'));
    set.dispose();
  });

  test('a tajweed scheme', () {
    final t = engine.loadTajweed(fixture('qtd1.hex'));
    String hex(int c) => c.toRadixString(16).padLeft(8, '0');
    expect([
      t.scheme,
      t.riwayah,
      t.name['ar'] ?? '-',
      t.name['en'] ?? '-',
      t.shortName['en'] ?? '-',
    ], rows('scheme').first);
    expect([
      for (final c in t.classes)
        [
          '${c.index}',
          c.id,
          hex(c.color),
          '${c.priority}',
          c.label['ar'] ?? '-',
          c.label['en'] ?? '-',
        ],
    ], rows('class'));
    expect([
      for (final e in t.legend)
        [
          hex(e.color),
          e.classes.join(','),
          e.label['ar'] ?? '-',
          e.label['en'] ?? '-',
        ],
    ], rows('legend'));
    t.dispose();
  });

  test('a failed load says why', () {
    for (final r in rows('error')) {
      final b = bytes(r[1]);
      expect(
        () => switch (r[0]) {
          'page' => engine.loadPage(b),
          'atlas' => engine.loadAtlas(b),
          'ornaments' => engine.loadOrnaments(b),
          _ => engine.loadTajweed(b),
        },
        throwsA(
          isA<FormatException>().having(
            (e) => e.message,
            'message',
            endsWith(': ${r[2]}'),
          ),
        ),
      );
    }
  });
}
