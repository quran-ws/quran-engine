// Dress through the public API: conformance/scenarios/dress.json replayed on its page and on its
// passages, and what one draw of the ornament display list paints. The ornaments are the plain
// shapes of conformance/qvo2-dress.hex, which every wrapper loads. Both backends run these cases:
// dart:ffi in qvp_flutter_test.dart and the web in qvp_web_test.dart. No dart:io here: each runner
// reads the files its own way.
import 'dart:async';
import 'dart:convert';
import 'dart:math' as math;
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter_test/flutter_test.dart';
import 'package:qvp_flutter/qvp_flutter.dart';

import 'letter_cases.dart' show fromHex;

/// The engine and the files the dress cases read.
class DressFixture {
  DressFixture({
    required this.engine,
    required this.scenario,
    required this.ornaments,
    required this.page042,
  });

  final QvpEngine engine;

  /// conformance/scenarios/dress.json
  final String scenario;

  /// The ornament set the scenario names, conformance/qvo2-dress.hex, as text.
  final String ornaments;

  /// 042.qvp, the page the scenario dresses.
  final Uint8List page042;
}

/// Registers the dress cases. [load] runs once, before the first of them.
void dressCases(FutureOr<DressFixture> Function() load) {
  late DressFixture fixture;
  late QvpEngine engine;
  late Map<String, dynamic> json;
  late double tolerance;
  late QvpOrnaments set;
  late QvpPage page;

  setUpAll(() async {
    fixture = await load();
    engine = fixture.engine;
    json = jsonDecode(fixture.scenario) as Map<String, dynamic>;
    tolerance = (json['tolerance'] as num).toDouble();
    set = engine.loadOrnaments(fromHex(fixture.ornaments));
    page = engine.loadPage(fixture.page042);
  });

  tearDownAll(() {
    page.dispose();
    set.dispose();
  });

  void close(double got, Object? want, String what) {
    final w = (want! as num).toDouble();
    expect(
      (got - w).abs() <= tolerance * math.max(1, w.abs()),
      isTrue,
      reason: '$what: got $got, engine says $w',
    );
  }

  /// The value of [values] a scenario names in snake_case.
  E named<E extends Enum>(List<E> values, Object? name) => values.firstWhere(
    (v) =>
        v.name.replaceAllMapped(
          RegExp('[A-Z]'),
          (m) => '_${m[0]!.toLowerCase()}',
        ) ==
        name,
  );

  /// The dress of one scenario as this wrapper takes it.
  QvpDressSpec dressOf(Map<String, dynamic> d) {
    double f(String k) => (d[k] as num).toDouble();
    return QvpDressSpec(
      ayahMark: d['ayahMark'] as int?,
      surahHeader: d['surahHeader'] as int?,
      pageFrame: d['pageFrame'] as int?,
      marginFrame: d['marginFrame'] as int?,
      lettering: d['lettering'] as int?,
      labels: {
        for (final l in d['labels'] as List) named(QvpDressLabel.values, l),
      },
      gap: f('gap'),
      bandGap: f('bandGap'),
      ayahMarkScale: f('ayahMarkScale'),
      pageFrameScale: f('pageFrameScale'),
      labelScale: f('labelScale'),
      atBinding: d['atBinding'] as bool,
      lineArt: {
        for (final k in d['lineArt'] as List) named(QvpOrnamentKind.values, k),
      },
      dark: d['dark'] as bool,
      colors: [
        for (final c in (d['colors'] as List).cast<List<dynamic>>())
          (c[0] as int, c[1] as int, c[2] as int),
      ],
    );
  }

  /// A row is placement, colour, flags, stroke width, part, the 6 numbers of the matrix, the
  /// box of the outline's points, then the offset and the colour of each stop.
  void same(List<QvpDressDraw> got, List<dynamic> rows, String tag) {
    expect(got.length, rows.length, reason: '$tag: draws');
    for (var i = 0; i < rows.length; i++) {
      final row = rows[i] as List<dynamic>, d = got[i];
      final what = '$tag draw $i', flags = row[2] as int;
      expect(d.placement, row[0] == 0xffffffff ? null : row[0], reason: what);
      expect(d.color, row[1], reason: '$what colour');
      expect(d.kind.index, flags & 0xff, reason: '$what kind');
      expect(
        (d.evenOdd, d.stroke, d.mitre),
        (flags & 0x100 != 0, flags & 0x200 != 0, flags & 0x400 != 0),
        reason: '$what flags',
      );
      expect(
        d.path.fillType,
        d.evenOdd ? ui.PathFillType.evenOdd : ui.PathFillType.nonZero,
        reason: '$what fill rule',
      );
      close(d.strokeWidth, row[3], '$what stroke width');
      expect(d.part, row[4], reason: '$what part');
      // the set's outlines are straight lines, so the path's box is the points'
      final b = d.path.getBounds(), m = d.transform;
      final numbers = [
        ...[m[0], m[1], m[4], m[5], m[12], m[13]],
        ...[b.left, b.top, b.right, b.bottom],
      ];
      for (var k = 0; k < numbers.length; k++) {
        close(numbers[k], row[5 + k], '$what number $k');
      }
      final stops = row.sublist(15), gradient = d.gradient;
      if (stops.isEmpty) {
        expect(gradient, isNull, reason: '$what is flat');
        continue;
      }
      expect(gradient!.radial, flags & 0x1000 != 0, reason: '$what gradient');
      expect(gradient.stops.length, stops.length ~/ 2, reason: '$what stops');
      for (var k = 0; k < gradient.stops.length; k++) {
        close(gradient.stops[k].offset, stops[2 * k], '$what stop $k');
        expect(gradient.stops[k].color, stops[2 * k + 1], reason: what);
      }
    }
  }

  test('the ornament set of the scenarios reads back', () {
    expect(set.count, 6);
    expect(set.list.map((o) => o.kind), [
      QvpOrnamentKind.ayahMark,
      QvpOrnamentKind.surahHeader,
      QvpOrnamentKind.pageFrame,
      QvpOrnamentKind.pageFrame,
      QvpOrnamentKind.lettering,
      QvpOrnamentKind.marginFrame,
    ]);
    expect(set.list.map((o) => o.lineage), [
      for (var i = 0; i < 4; i++) QvpLineage.scan,
      QvpLineage.vector,
      QvpLineage.scan,
    ]);
    expect(set.list.map((o) => o.hasPlaques), [
      ...[false, false, false],
      ...[true, false, false],
    ]);
    final mark = set.list[0], licence = mark.licence;
    expect((mark.style, mark.riwayah), ('test', "Hafs 'an 'Asim"));
    expect(
      (licence.id, licence.status, licence.redistributable),
      ('CC0-1.0', 'confirmed', true),
    );
    expect(licence.attribution, 'plain shapes for tests');
    expect(mark.parts.map((p) => p.name), ['slot', 'c1', 'c2', 's1', 'line']);
    final fill = mark.parts[1], line = mark.parts[4];
    expect((fill.index, fill.color, fill.stroke), (1, 0x00649bff, false));
    expect((line.index, line.color, line.stroke), (4, 0x303641ff, true));

    expect(set.find(QvpOrnamentKind.pageFrame, 'test')?.index, 2);
    expect(set.find(QvpOrnamentKind.ayahMark, 'nope'), isNull);
    expect(set.ofKind(QvpOrnamentKind.lettering).single.index, 4);
    // a style has up to one ornament of each kind; a lettering is no style
    final styles = set.styles();
    expect(styles.map((s) => s.style), ['test', 'test-plaques']);
    expect(styles.map((s) => s.isComplete), [true, false]);
    expect(
      [
        for (final s in styles)
          for (final k in QvpOrnamentKind.values) s.of(k)?.index,
      ],
      [
        // ayah mark, surah header, page frame, margin frame, lettering, opening frame
        ...[0, 1, 2, 5, null, null],
        ...[null, null, 3, null, null, null],
      ],
    );
    expect(
      () => engine.loadOrnaments(Uint8List.fromList([1, 2, 3])),
      throwsFormatException,
    );
  });

  test('dressed pages match the engine (conformance/scenarios/dress.json)', () {
    final cases = (json['cases'] as List).cast<Map<String, dynamic>>();
    expect(cases.length, 10);
    final ink = page.defaultInk;
    for (final c in cases) {
      final tag = c['name'] as String;
      final s = c['spec'] as Map<String, dynamic>;
      double f(String k) => (s[k] as num? ?? 0).toDouble();
      final reflow = s['reflow'] as Map<String, dynamic>?;
      final spec = QvpLayoutSpec(
        viewportW: f('viewportW'),
        viewportH: f('viewportH'),
        padTop: f('padTop'),
        padBottom: f('padBottom'),
        padLeft: f('padLeft'),
        padRight: f('padRight'),
        fillHeight: s['fillHeight'] as bool? ?? false,
        cropLeft: f('cropLeft'),
        cropRight: f('cropRight'),
        maxAspectSlack: f('maxAspectSlack'),
        keepSurround: s['keepSurround'] as bool? ?? false,
        reflow: reflow == null
            ? null
            : QvpReflowSpec(zoom: (reflow['zoom'] as num).toDouble()),
      );
      page.undress();
      page.layout(spec);
      final info = page.dress(set, dressOf(c['dress'] as Map<String, dynamic>));
      expect(info, isNotNull, reason: '$tag: the engine refused the dress');
      // a new ink comes after the dress, as a theme's does: the labels and the line art
      // follow it
      page.setDefaultColor(c['ink'] == 0 ? ink : c['ink'] as int);

      final l = page.currentLayout!;
      final want = c['layout'] as Map<String, dynamic>;
      close(l.scale, want['scale'], '$tag scale');
      close(l.offsetX, want['offsetX'], '$tag offsetX');
      close(l.offsetY, want['offsetY'], '$tag offsetY');
      close(l.contentW, want['contentW'], '$tag contentW');
      close(l.contentH, want['contentH'], '$tag contentH');
      close(l.fitScale, want['fitScale'], '$tag fitScale');
      close(l.fitX, want['fitX'], '$tag fitX');
      close(l.fitY, want['fitY'], '$tag fitY');
      close(
        page.layoutPrintedHeight(spec),
        c['printedHeight'],
        '$tag layoutPrintedHeight',
      );

      final read = page.dressInfo()!;
      final w = c['info'] as Map<String, dynamic>;
      expect(
        [
          ...[read.ayahMark, read.surahHeader, read.pageFrame],
          ...[read.marginFrame, read.lettering],
          ...[read.ayahMarks, read.surahHeaders, read.frameRepeats],
          ...[read.labels, read.draws],
        ],
        [
          ...[w['ayahMark'], w['surahHeader'], w['pageFrame']],
          ...[w['marginFrame'], w['lettering']],
          ...[w['ayahMarks'], w['surahHeaders'], w['frameRepeats']],
          ...[w['labels'], w['draws']],
        ],
        reason: tag,
      );
      expect(read.viewBox, info!.viewBox, reason: '$tag: an ink moves nothing');
      for (var k = 0; k < 4; k++) {
        close(read.viewBox[k], (w['viewBox'] as List)[k], '$tag viewBox[$k]');
      }

      final labels = page.dressLabels(), wantLabels = c['labels'] as List;
      expect(labels.length, wantLabels.length, reason: '$tag labels');
      for (var k = 0; k < labels.length; k++) {
        final got = labels[k], x = wantLabels[k] as Map<String, dynamic>;
        final what = '$tag label $k', number = x['number'] as int;
        final label = named(QvpPageLabelKind.values, x['label']);
        expect(
          (got.label, got.number, got.side, got.isDrawn, got.marginMark),
          (
            label,
            number,
            named(QvpLabelSide.values, x['side']),
            x['isDrawn'],
            label == QvpPageLabelKind.marginMark
                ? QvpMarginMark.values[number]
                : null,
          ),
          reason: what,
        );
        final place = [got.x0, got.y0, got.x1, got.y1];
        final inkBox = [got.inkX0, got.inkY0, got.inkX1, got.inkY1];
        for (var j = 0; j < 4; j++) {
          close(place[j], (x['place'] as List)[j], '$what place[$j]');
          close(inkBox[j], (x['ink'] as List)[j], '$what ink[$j]');
        }
        close(got.baseline, x['baseline'], '$what baseline');
      }
      final draws = page.dressDrawList();
      same(draws, c['draws'] as List, tag);
      expect(identical(page.dressDrawList(), draws), isTrue, reason: tag);
    }
    page.setDefaultColor(ink);
    page.undress();
    expect(page.dressInfo(), isNull);
    expect(page.dressSpec, isNull);
    expect(page.dressRevision(), 0);
    expect(page.dressDrawList(), isEmpty);
    expect(page.dressLabels(), isEmpty);
  });

  test('dressed passages match the engine (conformance/scenarios/dress.json passages)', () async {
    final passages = (json['passages'] as List).cast<Map<String, dynamic>>();
    expect(passages.length, 5);
    for (final c in passages) {
      final surah = c['surah'] as int, from = c['from'] as int;
      final alone = c['ayahMark'] as bool;
      final kind = alone ? ' medallion' : '';
      final tag = 'dressed passage $surah:$from-${c['to']}$kind';
      final s = c['spec'] as Map<String, dynamic>;
      final spec = QvpPassageSpec(
        width: (s['width'] as num).toDouble(),
        scale: (s['scale'] as num).toDouble(),
        align: QvpPassageAlign.values.byName(s['align'] as String),
        maxRows: s['maxRows'] as int,
        keepAyahMark: s['keepAyahMark'] as bool,
        omitAyahMarks: s['omitAyahMarks'] as bool,
        ellipsisWidth: (s['ellipsisWidth'] as num).toDouble(),
      );
      final passage = alone
          ? QvpPassage.ayahMark([page], surah, from)
          : QvpPassage.load([page], surah, from, to: c['to'] as int);
      passage.layout(spec);
      final dress = dressOf(c['dress'] as Map<String, dynamic>);
      expect(passage.dress(set, dress), isTrue, reason: tag);
      // the dress drops the layout
      expect(passage.currentLayout, isNull, reason: tag);
      final l = passage.layout(spec)!;
      final want = c['layout'] as Map<String, dynamic>;
      close(l.width, want['width'], '$tag width');
      close(l.height, want['height'], '$tag height');
      close(l.scale, want['scale'], '$tag scale');
      expect(
        (l.draws.length, l.words.length, l.placements.length),
        (want['draws'], want['words'], want['placements']),
        reason: tag,
      );
      same(l.ornaments, c['ornaments'] as List, tag);
      for (final o in l.ornaments) {
        expect(o.kind, QvpOrnamentKind.ayahMark, reason: tag);
        expect(o.placement, lessThan(l.placements.length), reason: tag);
      }
      // a pixel just inside the first filled design's left edge, where no ink is, shows it
      final flat = l.ornaments.where((o) => !o.stroke && o.gradient == null);
      if (flat.isNotEmpty && !alone) {
        final o = flat.first, b = o.path.getBounds(), m = o.transform;
        final x = b.left + b.width * 0.08, y = b.center.dy;
        final q = l.placements[o.placement!];
        final at = ui.Offset(
          l.scale * (q.kx * (m[0] * x + m[4] * y + m[12]) + q.dx),
          l.scale * (q.ky * (m[1] * x + m[5] * y + m[13]) + q.dy),
        );
        final shown = await _paint(l.width.ceil(), l.height.ceil(), (canvas) {
          paintPassage(canvas, l, {
            page.page: page,
          }, const ui.Color(0xff000000));
        });
        _near(shown(at.dx.toInt(), at.dy.toInt()), o.color, 2, tag);
      }
      passage.undress();
      expect(passage.layout(spec)!.ornaments, isEmpty, reason: tag);
      passage.close();
    }
  });

  test(
    'a page keeps the paths of a set it wears, and a refused dress leaves none',
    () {
      const spec = QvpLayoutSpec(viewportW: 400, viewportH: 700);
      const mark = QvpDressSpec(ayahMark: 0);
      final one = engine.loadOrnaments(fromHex(fixture.ornaments));
      page.layout(spec);
      page.dress(one, mark);
      final draws = page.dressDrawList();
      // every medallion is the same outlines, and another page wears the same paths
      final paths = draws.map((d) => d.path).toSet();
      expect(paths.length, lessThan(draws.length));
      final other = engine.loadPage(fixture.page042)..layout(spec);
      other.dress(one, mark);
      expect(other.dressDrawList().map((d) => d.path).toSet(), paths);
      // the set is freed and the dress stays
      one.dispose();
      final revision = page.dressRevision();
      page.layout(const QvpLayoutSpec(viewportW: 500, viewportH: 700));
      expect(page.dressRevision(), greaterThan(revision));
      expect(page.dressDrawList().map((d) => d.path).toSet(), paths);
      other.dispose();

      // a repaint moves the revision and not the layout
      final bare = page.currentLayout!;
      page.dress(
        set,
        const QvpDressSpec(ayahMark: 0, colors: [(0, 1, '#ff0000')]),
      );
      expect(page.currentLayout!.scale, bare.scale);
      expect(
        page.dressDrawList().where((d) => d.part == 1).map((d) => d.color),
        everyElement(0xff0000ff),
      );

      // a style takes its four kinds, a kind overrides it, and a border moves the text
      const border = QvpDressSpec(style: 'test', pageFrame: 'test-plaques');
      final info = page.dress(set, border)!;
      expect((info.ayahMark, info.surahHeader, info.pageFrame), (0, 1, 3));
      expect((info.marginFrame, info.lettering), (5, null));
      expect(page.currentLayout!.scale, lessThan(bare.scale));

      // refused: an ornament of another kind, one the set does not hold, or nothing asked for
      for (final refused in const [
        QvpDressSpec(ayahMark: 1),
        QvpDressSpec(pageFrame: 9),
        QvpDressSpec(style: 'nope'),
        QvpDressSpec(),
      ]) {
        expect(page.dress(set, refused), isNull);
        expect(page.dressSpec, isNull);
        expect(page.dressInfo(), isNull);
        expect(page.dressDrawList(), isEmpty);
        expect(page.currentLayout!.scale, bare.scale);
      }
    },
  );

  test('a spec copies with a field changed, cleared or kept', () {
    const spec = QvpDressSpec(style: 'test', lettering: 4, gap: 3, dark: true);
    final copy = spec.copyWith(
      lettering: null,
      labels: {QvpDressLabel.juz, QvpDressLabel.marginMark},
      labelScale: 2,
      atBinding: true,
    );
    expect((copy.style, copy.gap, copy.dark), ('test', 3, true));
    expect((spec.atBinding, copy.atBinding), (false, true));
    expect((copy.lettering, copy.labelScale), (null, 2));
    expect(copy.labelBits, 4 | 16);
    expect(spec.copyWith().lettering, 4);
    expect(const QvpDressSpec().gap, QvpDefaults.borderGap);
    // a lettering has no line art
    expect(
      QvpDressSpec(lineArt: QvpOrnamentKind.values.toSet()).lineArtBits,
      15,
    );
  });

  test(
    'a shade runs across the unit axis or the unit circle, and past its ends',
    () async {
      final square = ui.Path()..addRect(const ui.Rect.fromLTRB(-1, -1, 3, 1));
      Future<int Function(int, int)> shade({
        required bool radial,
        List<QvpOrnamentStop> stops = const [
          (offset: 0, color: 0xff0000ff),
          (offset: 1, color: 0x0000ffff),
        ],
      }) => _paint(400, 200, (canvas) {
        final gradient = QvpOrnamentGradient(radial: radial, stops: stops);
        canvas
          ..translate(100, 100)
          ..scale(100)
          ..drawPath(square, ui.Paint()..shader = gradient.toShader());
      });
      final linear = await shade(radial: false);
      _near(linear(20, 100), 0xff0000ff, 1, 'before the first stop');
      _near(linear(150, 20), 0x800080ff, 4, 'half way');
      _near(linear(300, 100), 0x0000ffff, 1, 'after the last stop');
      final radial = await shade(radial: true);
      _near(radial(100, 100), 0xff0000ff, 4, 'the centre');
      _near(radial(100, 50), 0x800080ff, 4, 'half way out');
      _near(radial(300, 100), 0x0000ffff, 1, 'outside the circle');
      final one = await shade(
        radial: false,
        stops: const [(offset: 0.5, color: 0x00ff00ff)],
      );
      _near(one(20, 100), 0x00ff00ff, 1, 'one stop is one colour');
      _near(one(300, 100), 0x00ff00ff, 1, 'one stop is one colour');
    },
  );
}

/// The pixels of a picture as 0xRRGGBBAA, by column and row.
Future<int Function(int x, int y)> _paint(
  int width,
  int height,
  void Function(ui.Canvas canvas) draw,
) async {
  final recorder = ui.PictureRecorder();
  draw(ui.Canvas(recorder));
  final picture = recorder.endRecording();
  final image = await picture.toImage(width, height);
  final data = (await image.toByteData())!;
  picture.dispose();
  image.dispose();
  return (x, y) => data.getUint32((y * width + x) * 4);
}

/// The largest difference of a channel of two 0xRRGGBBAA colours is at most [by].
void _near(int got, int want, int by, String what) {
  for (final shift in const [24, 16, 8, 0]) {
    expect(
      (got >> shift) & 0xff,
      closeTo((want >> shift) & 0xff, by),
      reason: '$what: got ${QvpColor.hex(got)}, want ${QvpColor.hex(want)}',
    );
  }
}
