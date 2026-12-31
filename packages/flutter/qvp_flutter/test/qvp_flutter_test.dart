// dart:ffi tests against the host build of libqvp_ffi.
//
// Library: $QVP_LIB, else <repo>/target/release/libqvp_ffi.so, or libqvp_ffi.dylib on
// macOS (build with `cargo build -p qvp-ffi --release`). On Windows the probe also
// accepts <repo>/target/dist/qvp_ffi.dll and the plugin directory's copy.
// Data: <repo>/dist/pages/042.qvp, 042.qvl, atlas.qva
// (`cargo run -p qvp-convert --release -- batch pages dist/pages`), and
// <repo>/dist/tajweed/dar-al-maarifa.qtd (scripts/sync-tajweed.sh).
//
// The letter replay reads <repo>/conformance/scenarios/letters.json and its hex fixtures.
//
// The cases in shared/api_cases.dart and shared/letter_cases.dart run here and in
// qvp_web_test.dart. This file keeps
// what needs a library path, dart:io or the native backend.
@TestOn('vm')
library;

import 'dart:convert';
import 'dart:math' as math;
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:qvp_flutter/qvp_flutter.dart';
import 'package:qvp_flutter/src/styled_draws.dart';

import 'shared/api_cases.dart';
import 'shared/dress_cases.dart';
import 'shared/letter_cases.dart';

/// The repository root: `QVP_REPO` if set, else the nearest ancestor of the working
/// directory that holds the engine header.
String _findRepo() {
  final env = Platform.environment['QVP_REPO'];
  if (env != null) return env;
  var d = Directory.current;
  for (var i = 0; i < 6; i++) {
    if (File('${d.path}/crates/qvp-ffi/include/qvp.h').existsSync()) {
      return d.path;
    }
    d = d.parent;
  }
  throw StateError('repository root not found; set QVP_REPO');
}

/// The first path that exists, else the last one.
String _firstExisting(List<String> paths) =>
    paths.firstWhere((p) => File(p).existsSync(), orElse: () => paths.last);

/// What the repaint boundary at [key] shows, in the pixels of the screen, four bytes each.
Future<Uint8List> pixelsOf(WidgetTester tester, GlobalKey key) async {
  final box = key.currentContext!.findRenderObject()!;
  final pixels = await tester.runAsync(() async {
    final image = await (box as RenderRepaintBoundary).toImage(
      pixelRatio: tester.view.devicePixelRatio,
    );
    final data = await image.toByteData();
    image.dispose();
    return data!.buffer.asUint8List();
  });
  return pixels!;
}

/// How many pixels of [a] and [b] differ by more than 48 in a channel. The screen cuts a curve
/// where an image does not, and the renderer then steps along it in another way, which changes
/// a few pixels a little. A shift, or a strip that is not drawn, changes many pixels a lot.
int pixelsApart(Uint8List a, Uint8List b) {
  var apart = 0;
  for (var i = 0; i < a.length; i += 4) {
    for (var c = i; c < i + 4; c++) {
      if ((a[c] - b[c]).abs() <= 48) continue;
      apart++;
      break;
    }
  }
  return apart;
}

void main() {
  final repo = _findRepo();
  final libPath =
      Platform.environment['QVP_LIB'] ??
      (Platform.isWindows
          ? _firstExisting([
              '$repo/target/dist/qvp_ffi.dll',
              '$repo/target/release/qvp_ffi.dll',
              '$repo/packages/flutter/qvp_flutter/windows/qvp_ffi.dll',
            ])
          : Platform.isMacOS
          ? '$repo/target/release/libqvp_ffi.dylib'
          : '$repo/target/release/libqvp_ffi.so');
  final pagePath = '$repo/dist/pages/042.qvp';
  final atlasPath = '$repo/dist/pages/atlas.qva';

  late QvpEngine engine;
  late QvpPage page;

  setUpAll(() {
    expect(
      File(libPath).existsSync(),
      isTrue,
      reason: 'engine library not found at $libPath',
    );
    expect(
      File(pagePath).existsSync(),
      isTrue,
      reason: 'page not found at $pagePath',
    );
    engine = QvpEngine.open(path: libPath);
    page = engine.loadPage(File(pagePath).readAsBytesSync());
  });

  // conformance/parsing.tsv: the strings every wrapper reads alike, through the engine.
  // A page stamps a transition with the time of its last tick, so a page shown again in another
  // view must not see time start over.
  testWidgets('the clock a view ticks with does not restart with the view', (
    tester,
  ) async {
    // its own page: the view leaves real time on the page's clock, and the shared cases tick
    // the shared page from zero
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    addTearDown(p.dispose);
    Future<double> shown(Key key) async {
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: QvpPageView(key: key, page: p),
        ),
      );
      final now = tester
          .state<QvpPageViewState>(find.byType(QvpPageView))
          .nowMs;
      await tester.pumpWidget(const SizedBox());
      return now;
    }

    final first = await shown(const ValueKey(1));
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 30)),
    );
    expect(await shown(const ValueKey(2)), greaterThanOrEqualTo(first + 20));
  });

  test('parsing follows the shared cases', () {
    var n = 0;
    for (final line in File(
      '../../../conformance/parsing.tsv',
    ).readAsLinesSync()) {
      if (line.startsWith('#')) continue;
      final f = line.split('\t');
      n++;
      Object? run() => f[0] == 'color' ? rgba(f[1]) : QvpTarget.parse(f[1]);
      if (f[2] == '-') {
        expect(run, throwsArgumentError, reason: line);
      } else if (f[0] == 'color') {
        final value = int.parse(f[2], radix: 16);
        expect(run(), value, reason: line);
        // a given alpha applies only to a colour that states none
        expect(
          rgba(f[1], 0.5),
          f[3] == '1' ? value : QvpColor.withAlpha(value, 0.5),
          reason: line,
        );
      } else {
        final t = QvpTarget.parse(f[1]);
        final got = t.wordKey != null
            ? 'word ${t.wordKey!.join(' ')}'
            : '${t.target} ${t.a} ${t.b} ${t.c}';
        expect(got, f[2], reason: line);
      }
    }
    expect(n, 34);
  });

  test('an unknown name is an error', () {
    expect(() => QvpMark.id('no_such_mark'), throwsArgumentError);
    expect(QvpMark.id('unknown'), 255);
  });

  tearDownAll(() {
    page.dispose();
    engine.dispose();
  });

  apiCases(
    () => ApiFixture(
      engine: engine,
      page: page,
      atlas: File(atlasPath).existsSync()
          ? File(atlasPath).readAsBytesSync()
          : null,
      page042: File(pagePath).readAsBytesSync(),
      letters042: File('$repo/dist/pages/042.qvl').existsSync()
          ? File('$repo/dist/pages/042.qvl').readAsBytesSync()
          : null,
      tajweed: File('$repo/dist/tajweed/dar-al-maarifa.qtd').existsSync()
          ? File('$repo/dist/tajweed/dar-al-maarifa.qtd').readAsBytesSync()
          : null,
      layoutScenarios: File('$repo/conformance/scenarios/layout.json')
          .readAsStringSync(),
    ),
  );

  final dressOrnaments = File('$repo/conformance/qvo2-dress.hex');
  dressCases(
    () => DressFixture(
      engine: engine,
      scenario: File('$repo/conformance/scenarios/dress.json')
          .readAsStringSync(),
      ornaments: dressOrnaments.readAsStringSync(),
      page042: File(pagePath).readAsBytesSync(),
    ),
  );

  letterCases(() {
    final scenario = File('$repo/conformance/scenarios/letters.json')
        .readAsStringSync();
    return LetterFixture(
      engine: engine,
      scenario: scenario,
      signs: File('$repo/conformance/scenarios/signs.json').readAsStringSync(),
      hex: {
        for (final f in letterHexFiles(scenario))
          f: File('$repo/conformance/$f').readAsStringSync(),
      },
    );
  });

  test('zoom scenarios match the engine (conformance/scenarios/zoom.json)', () {
    final json = jsonDecode(
      File('$repo/conformance/scenarios/zoom.json').readAsStringSync(),
    ) as Map<String, dynamic>;
    final tolerance = (json['tolerance'] as num).toDouble();
    void close(double a, num b, String what) => expect(
      (a - b).abs() <= tolerance * (b.abs() < 1 ? 1 : b.abs()),
      isTrue,
      reason: '$what: got $a, engine says $b',
    );
    double f(Map<String, dynamic> o, String k) => (o[k] as num).toDouble();
    QvpView view(Map<String, dynamic> o) => QvpView(
      scale: f(o, 'scale'),
      offsetX: f(o, 'offsetX'),
      offsetY: f(o, 'offsetY'),
    );
    void same(QvpView v, Map<String, dynamic> want, String what) {
      close(v.scale, want['scale'] as num, '$what scale');
      close(v.offsetX, want['offsetX'] as num, '$what offsetX');
      close(v.offsetY, want['offsetY'] as num, '$what offsetY');
    }

    QvpZoom zoom(Map<String, dynamic> o) => QvpZoom(
      mode: QvpZoomMode.values.byName(o['mode'] as String),
      step: o['step'] as int,
      zoom: f(o, 'zoom'),
    );
    final s = json['spec'] as Map<String, dynamic>;
    final r = s['reflow'] as Map<String, dynamic>;
    final spec = QvpLayoutSpec(
      viewportW: f(s, 'viewportW'),
      viewportH: f(s, 'viewportH'),
      padTop: f(s, 'padTop'),
      padBottom: f(s, 'padBottom'),
      padLeft: f(s, 'padLeft'),
      padRight: f(s, 'padRight'),
      lineSpacing: f(s, 'lineSpacing'),
      fillHeight: s['fillHeight'] as bool,
      gridLines: s['gridLines'] as int,
      cropLeft: f(s, 'cropLeft'),
      cropRight: f(s, 'cropRight'),
      maxAspectSlack: f(s, 'maxAspectSlack'),
      surahHeaderFrames: s['surahHeaderFrames'] as bool,
      reflow: QvpReflowSpec(
        zoom: f(r, 'zoom'),
        fill: r['fill'] as String,
        wordGap: f(r, 'wordGap'),
        maxStretch: f(r, 'maxStretch'),
      ),
    );
    final l = page.layout(spec);
    final fit = json['fit'] as Map<String, dynamic>;
    close(l.fitScale, fit['fitScale'] as num, 'fit fitScale');
    close(l.fitX, fit['fitX'] as num, 'fit fitX');
    close(l.fitY, fit['fitY'] as num, 'fit fitY');
    close(l.contentW, fit['contentW'] as num, 'fit contentW');
    close(l.contentH, fit['contentH'] as num, 'fit contentH');

    for (final c in (json['zoomAbout'] as List).cast<Map<String, dynamic>>()) {
      final got = engine.viewZoomAbout(
        view(c['view'] as Map<String, dynamic>),
        f(c, 'focalX'),
        f(c, 'focalY'),
        f(c, 'factor'),
        min: f(c, 'min'),
        max: f(c, 'max'),
      );
      same(
        got,
        c['result'] as Map<String, dynamic>,
        'zoomAbout x${c['factor']} max ${c['max']}',
      );
    }
    final pan = json['pan'] as Map<String, dynamic>;
    same(
      engine.viewPan(
        view(pan['view'] as Map<String, dynamic>),
        f(pan, 'dx'),
        f(pan, 'dy'),
      ),
      pan['result'] as Map<String, dynamic>,
      'pan',
    );
    for (final c in (json['clamp'] as List).cast<Map<String, dynamic>>()) {
      final v = view(c['view'] as Map<String, dynamic>);
      same(
        engine.viewClamp(
          v,
          l.contentW,
          l.contentH,
          spec.viewportW,
          spec.viewportH,
        ),
        c['result'] as Map<String, dynamic>,
        'clamp of ${v.offsetX}, ${v.offsetY}',
      );
    }
    final toLayout = json['viewToLayout'] as Map<String, dynamic>;
    final held = view(toLayout['view'] as Map<String, dynamic>);
    for (final p in (toLayout['points'] as List).cast<List>()) {
      final got = page.viewToLayout(
        held,
        (p[0] as num).toDouble(),
        (p[1] as num).toDouble(),
      );
      close(got.x, p[2] as num, 'viewToLayout(${p[0]}, ${p[1]}) x');
      close(got.y, p[3] as num, 'viewToLayout(${p[0]}, ${p[1]}) y');
    }
    for (final c in (json['isZoomed'] as List).cast<Map<String, dynamic>>()) {
      final v = view(c['view'] as Map<String, dynamic>);
      expect(
        page.isZoomed(
          zoom(c['zoom'] as Map<String, dynamic>),
          v,
          f(c, 'fitScale'),
        ),
        c['result'] as bool,
        reason: 'isZoomed at scale ${v.scale}',
      );
    }
    final fitted = QvpView(scale: l.fitScale, offsetX: l.fitX, offsetY: l.fitY);
    for (final c in (json['pinches'] as List).cast<Map<String, dynamic>>()) {
      final tag = '${c['mode']} pinch';
      // each pinch starts from the printed layout, as the generator did
      page.layout(spec);
      final got = page.zoomPinch(
        spec,
        zoom(c['start'] as Map<String, dynamic>),
        fitted,
        f(c, 'factor'),
        f(c, 'focalX'),
        f(c, 'focalY'),
      );
      final want = zoom(c['zoom'] as Map<String, dynamic>);
      expect(got.zoom.mode, want.mode, reason: tag);
      expect(got.zoom.step, want.step, reason: tag);
      close(got.zoom.zoom, want.zoom, '$tag zoom');
      same(got.view, c['view'] as Map<String, dynamic>, tag);
      expect(got.relaid, c['relaid'] as bool, reason: tag);
      expect(
        page.isZoomed(got.zoom, got.view, l.fitScale),
        c['zoomedAfter'] as bool,
        reason: '$tag zoomed after',
      );
      // the spec the control asks for comes back whole: the zoom in force and the host's knobs
      final w = c['spec'] as Map<String, dynamic>;
      final asks = page.zoomSpec(spec, got.zoom);
      final reflow = asks.reflow;
      expect(reflow, isNotNull, reason: '$tag reflows');
      close(asks.viewportW, w['viewportW'] as num, '$tag spec viewportW');
      close(asks.padTop, w['padTop'] as num, '$tag spec padTop');
      expect(
        asks.surahHeaderFrames,
        w['surahHeaderFrames'] as bool,
        reason: '$tag spec surahHeaderFrames',
      );
      close(reflow!.zoom, w['reflowZoom'] as num, '$tag spec reflow zoom');
      expect(reflow.fill, w['fill'] as String, reason: '$tag spec fill');
      close(reflow.wordGap, w['wordGap'] as num, '$tag spec wordGap');
      close(reflow.maxStretch, w['maxStretch'] as num, '$tag spec maxStretch');
    }
    // On the printed page the control reflows nothing, and the host's knobs come back as it
    // set them.
    final printed = json['printedSpec'] as Map<String, dynamic>;
    final pw = printed['spec'] as Map<String, dynamic>;
    final asks = page.zoomSpec(
      spec,
      zoom(printed['zoom'] as Map<String, dynamic>),
    );
    final kept = asks.reflow;
    expect(kept, isNotNull, reason: 'printed spec keeps the reflow knobs');
    close(asks.viewportW, pw['viewportW'] as num, 'printed spec viewportW');
    close(asks.padTop, pw['padTop'] as num, 'printed spec padTop');
    expect(asks.surahHeaderFrames, pw['surahHeaderFrames'] as bool);
    close(kept!.zoom, pw['reflowZoom'] as num, 'printed spec reflow zoom');
    expect(kept.fill, pw['fill'] as String, reason: 'printed spec fill');
    close(kept.wordGap, pw['wordGap'] as num, 'printed spec wordGap');
    close(kept.maxStretch, pw['maxStretch'] as num, 'printed spec maxStretch');
    // A pinch whose fingers drift, replayed as a page view runs it: the engine works from the
    // control and the focal point the gesture began on, with the factor of the whole gesture;
    // the magnifying glass zooms the view the pinch began on, and the reflowing controls take
    // the view the last frame returned. The host pans the answer by the drift and holds it.
    for (final g in (json['drifts'] as List).cast<Map<String, dynamic>>()) {
      page.layout(spec);
      final start = zoom(g['start'] as Map<String, dynamic>);
      final began = view(g['view'] as Map<String, dynamic>);
      final fx = f(g, 'focalX'), fy = f(g, 'focalY');
      var base = began;
      final frames = (g['frames'] as List).cast<Map<String, dynamic>>();
      for (var i = 0; i < frames.length; i++) {
        final fr = frames[i];
        final tag = '${g['mode']} drifting pinch, frame $i';
        final c = page.zoomPinch(
          spec,
          start,
          start.mode == QvpZoomMode.magnify ? began : base,
          f(fr, 'factor'),
          fx,
          fy,
        );
        base = c.view;
        final l = page.readLayout()!;
        final drawn = engine.viewClamp(
          engine.viewPan(c.view, f(fr, 'focalX') - fx, f(fr, 'focalY') - fy),
          l.contentW,
          l.contentH,
          spec.viewportW,
          spec.viewportH,
        );
        final want = zoom(fr['zoom'] as Map<String, dynamic>);
        expect(c.zoom.mode, want.mode, reason: tag);
        expect(c.zoom.step, want.step, reason: tag);
        close(c.zoom.zoom, want.zoom, '$tag zoom');
        expect(c.relaid, fr['relaid'] as bool, reason: '$tag relaid');
        same(drawn, fr['view'] as Map<String, dynamic>, tag);
      }
    }
    page.layout(spec);
  });

  // The exact and the gap-aware hit tests on a word's outline, a word's box
  // alone, a decoration's outline and a decoration's box alone, in page units
  // and in viewport px.
  test('hit scenarios match the engine (conformance/scenarios/hit.json)', () {
    final json = jsonDecode(
      File('$repo/conformance/scenarios/hit.json').readAsStringSync(),
    ) as Map<String, dynamic>;
    final tolerance = (json['tolerance'] as num).toDouble();
    final cases = json['cases'] as List<dynamic>;
    final s = json['spec'] as Map<String, dynamic>;
    double f(String k) => (s[k] as num).toDouble();
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    p.layout(
      QvpLayoutSpec(
        viewportW: f('viewportW'),
        viewportH: f('viewportH'),
        padTop: f('padTop'),
        padBottom: f('padBottom'),
        padLeft: f('padLeft'),
        padRight: f('padRight'),
      ),
    );
    void same(QvpHit? got, Object? want, String what) {
      if (want == null) {
        expect(got, isNull, reason: '$what: got a hit, engine says none');
        return;
      }
      expect(got, isNotNull, reason: '$what: got no hit');
      final w = want as Map<String, dynamic>;
      expect(
        [got!.word, got.path, got.decoration, got.line, got.isExact],
        [w['word'], w['path'], w['decoration'], w['line'], w['isExact']],
        reason: what,
      );
      expect(
        (got.distance - (w['distance'] as num)).abs() <= tolerance,
        isTrue,
        reason:
            '$what distance: got ${got.distance}, engine says ${w['distance']}',
      );
    }

    for (final c in cases) {
      final x = (c['x'] as num).toDouble(), y = (c['y'] as num).toDouble();
      final view = c['units'] == 'view';
      final tag = 'hit ${c['name']} (${c['units']} $x, $y)';
      same(
        view ? p.hitTestExactView(x, y) : p.hitTestExact(x, y),
        c['exact'],
        '$tag exact',
      );
      same(
        view ? p.hitTestView(x, y) : p.hitTest(x, y),
        c['hit'],
        '$tag gap-aware',
      );
    }
    expect(cases.length, 8);
    p.dispose();
  });

  // The band of the page a host keeps drawn: a page that fits, a magnified page
  // drawn a band at a time, pans inside one step and across it, the host's own
  // limits, and no screen at all.
  test(
    'ink band scenarios match the engine (conformance/scenarios/ink-band.json)',
    () {
      final json = jsonDecode(
        File('$repo/conformance/scenarios/ink-band.json').readAsStringSync(),
      ) as Map<String, dynamic>;
      final tolerance = (json['tolerance'] as num).toDouble();
      final cases = json['cases'] as List<dynamic>;
      final s = json['spec'] as Map<String, dynamic>;
      double f(String k) => (s[k] as num).toDouble();
      void close(double got, num want, String what) => expect(
        (got - want).abs() <= tolerance * math.max(1, want.abs()),
        isTrue,
        reason: '$what: got $got, engine says $want',
      );
      final p = engine.loadPage(File(pagePath).readAsBytesSync());
      final l = p.layout(
        QvpLayoutSpec(
          viewportW: f('viewportW'),
          viewportH: f('viewportH'),
          padTop: f('padTop'),
          padBottom: f('padBottom'),
          padLeft: f('padLeft'),
          padRight: f('padRight'),
        ),
      );
      close(l.contentH, json['contentH'] as num, 'contentH');
      for (final c in cases) {
        final v = c['view'] as Map<String, dynamic>;
        final got = p.layoutInkBand(
          QvpView(
            scale: (v['scale'] as num).toDouble(),
            offsetX: (v['offsetX'] as num).toDouble(),
            offsetY: (v['offsetY'] as num).toDouble(),
          ),
          (c['viewportW'] as num).toDouble(),
          (c['viewportH'] as num).toDouble(),
          maxHeight: (c['maxHeight'] as num).toDouble(),
          maxPixels: (c['maxPixels'] as num).toDouble(),
        );
        final want = c['band'] as Map<String, dynamic>;
        final tag = 'ink band ${c['name']}';
        close(got.top, want['top'] as num, '$tag top');
        close(got.height, want['height'] as num, '$tag height');
      }
      expect(cases.length, 14);
      p.dispose();
    },
  );

  test('the reader\'s zoom control reflows the page and one loop draws it', () {
    const spec = QvpLayoutSpec(
      viewportW: 390,
      viewportH: 844,
      padTop: 12,
      padBottom: 12,
      padLeft: 8,
      padRight: 8,
      surahHeaderFrames: false,
    );

    // a zeroed control is stepped, on the printed page, and asks for no reflow when the host
    // gave it no knobs
    const printed = QvpZoom();
    expect(printed.mode, QvpZoomMode.stepped);
    expect(page.zoomSpec(spec, printed).reflow, isNull);
    expect(page.zoomSpec(spec, printed).surahHeaderFrames, isFalse);

    // the host's reflow knobs survive the printed page, with zoom 0, so the first pinch that
    // leaves it reflows with them and not with the engine's defaults
    final knobbed = spec.copyWith(
      reflow: const QvpReflowSpec(
        fill: 'justified',
        maxStretch: 3,
        wordGap: 1.5,
      ),
    );
    final kept = page.zoomSpec(knobbed, printed).reflow;
    expect(kept, isNotNull);
    expect(kept!.zoom, 0);
    expect(kept.fill, 'justified');
    expect(kept.maxStretch, 3);
    expect(kept.wordGap, 1.5);
    expect(page.layout(page.zoomSpec(knobbed, printed)).reflowed, isFalse);

    // the page ships its own steps, each larger than the last
    final steps = page.zoomSteps(spec);
    expect(steps, isNotEmpty);
    for (var i = 1; i < steps.length; i++) {
      expect(steps[i], greaterThan(steps[i - 1]));
    }
    expect(page.zoomAtStep(spec, 0), 1);
    expect(page.zoomAtStep(spec, 1), closeTo(steps[0], 1e-4));
    expect(page.reflowMaxZoom(spec), greaterThan(1));

    // a size button lands on a step exactly, and the spec it asks for reflows to it
    final c = page.zoomToStep(spec, printed, 1, const QvpView());
    expect(c.zoom.step, 1);
    expect(c.relaid, isTrue);
    final reflowed = page.zoomSpec(spec, c.zoom);
    expect(reflowed.reflow, isNotNull);
    expect(reflowed.reflow!.zoom, closeTo(steps[0], 1e-4));
    expect(reflowed.surahHeaderFrames, isFalse);

    // laid out under it, the page is rows rather than the print's lines
    final l = page.layout(reflowed);
    expect(l.reflowed, isTrue);
    expect(l.rows, greaterThan(0));
    expect(page.readLayout()!.reflowed, isTrue);

    // and one loop draws it: every draw names a path and a placement that exists
    final places = page.layoutPlacements();
    final draws = page.layoutDrawList();
    expect(draws, isNotEmpty);
    expect(places, isNotEmpty);
    for (final d in draws) {
      expect(d.path, lessThan(page.nPaths));
      expect(d.placement, lessThan(places.length));
    }

    // a pinch that has not reached the next step commits nothing. The page is on the printed
    // layout first: the engine lays out a page that is at another step than its control.
    page.layout(spec);
    final held = page.zoomPinch(spec, printed, const QvpView(), 1.0, 195, 422);
    expect(held.relaid, isFalse);
    expect(held.zoom.step, 0);

    // the printed page is the floor: a magnifying pinch never shrinks it inside the screen
    final fit = page.layout(spec).fitScale;
    const mag = QvpZoom(mode: QvpZoomMode.magnify);
    final out = page.zoomPinch(spec, mag, QvpView(scale: fit), 0.2, 195, 422);
    expect(out.view.scale, greaterThanOrEqualTo(fit - 1e-4));

    // a page turn keeps the step, because every page's steps are its own
    expect(page.zoomCarried(spec, c.zoom).step, 1);

    // and the page laid out again is the printed one when the control goes back to it
    page.layout(spec);
  });

  test('passage scenarios match the engine (conformance/scenarios/passage.json)', () {
    final json = jsonDecode(
      File('$repo/conformance/scenarios/passage.json').readAsStringSync(),
    ) as Map<String, dynamic>;
    final tolerance = (json['tolerance'] as num).toDouble();
    final cases = json['cases'] as List<dynamic>;
    void close(double a, num b, String what) => expect(
      (a - b).abs() <= tolerance,
      isTrue,
      reason: '$what: got $a, engine says $b',
    );
    QvpPage load(int n) => engine.loadPage(
      File('$repo/dist/pages/${n.toString().padLeft(3, '0')}.qvp')
          .readAsBytesSync(),
    );
    for (final c in cases) {
      final numbers = (c['pages'] as List<dynamic>).cast<int>();
      final surah = c['surah'] as int,
          from = c['from'] as int,
          to = c['to'] as int;
      final basmalah = c['basmalah'] as bool? ?? false;
      final ayahMark = c['ayahMark'] as bool? ?? false;
      final pages = [for (final n in numbers) load(n)];
      final passage = basmalah
          ? QvpPassage.basmalah(pages, surah)
          : ayahMark
          ? QvpPassage.ayahMark(pages, surah, from)
          : QvpPassage.load(pages, surah, from, to: to);
      // The passage keeps what it needs.
      for (final p in pages) {
        p.dispose();
      }
      final s = c['spec'] as Map<String, dynamic>,
          want = c['layout'] as Map<String, dynamic>;
      double f(String k) => (s[k] as num).toDouble();
      final spec = QvpPassageSpec(
        width: f('width'),
        scale: f('scale'),
        lineSpacing: f('lineSpacing'),
        padding: f('padding'),
        align: QvpPassageAlign.values.byName(s['align'] as String),
        maxRows: s['maxRows'] as int,
        keepAyahMark: s['keepAyahMark'] as bool,
        ellipsisWidth: f('ellipsisWidth'),
        maxStretch: f('maxStretch'),
        omitAyahMarks: s['omitAyahMarks'] as bool? ?? false,
      );
      final kind = basmalah
          ? 'basmalah of '
          : ayahMark
          ? 'medallion of '
          : '';
      final tag =
          '$kind$surah:$from-$to at ${spec.width} ${s['align']} rows ${spec.maxRows}${spec.omitAyahMarks ? ' no medallions' : ''}';
      final l = passage.layout(spec);
      expect(l, isNotNull, reason: tag);
      expect(passage.currentLayout, same(l));
      close(l!.width, want['width'] as num, '$tag width');
      close(l.height, want['height'] as num, '$tag height');
      close(l.scale, want['scale'] as num, '$tag scale');
      close(l.lineSpacing, want['lineSpacing'] as num, '$tag lineSpacing');
      expect(l.isTruncated, want['isTruncated'] as bool, reason: tag);
      expect(l.draws.length, want['draws'] as int, reason: tag);
      final rows = want['rows'] as List<dynamic>,
          words = want['words'] as List<dynamic>;
      expect(l.rows.length, rows.length, reason: tag);
      expect(l.words.length, words.length, reason: tag);
      for (var i = 0; i < l.rows.length && i < rows.length; i++) {
        final r = l.rows[i], g = (rows[i] as List<dynamic>).cast<num>();
        close(r.x0, g[0], '$tag row $i x0');
        close(r.y0, g[1], '$tag row $i y0');
        close(r.x1, g[2], '$tag row $i x1');
        close(r.y1, g[3], '$tag row $i y1');
        close(r.baseline, g[4], '$tag row $i baseline');
      }
      for (var i = 0; i < l.words.length && i < words.length; i++) {
        final w = l.words[i], g = (words[i] as List<dynamic>).cast<num>();
        expect(
          [w.page, w.ayah, w.word, w.row],
          g.sublist(0, 4).map((v) => v.toInt()).toList(),
          reason: '$tag word $i',
        );
        close(w.x0, g[4], '$tag word $i x0');
        close(w.y0, g[5], '$tag word $i y0');
        close(w.x1, g[6], '$tag word $i x1');
        close(w.y1, g[7], '$tag word $i y1');
        close(w.wordX0, g[8], '$tag word $i wordX0');
        close(w.wordY0, g[9], '$tag word $i wordY0');
        close(w.wordX1, g[10], '$tag word $i wordX1');
        close(w.wordY1, g[11], '$tag word $i wordY1');
      }
      final e = (want['ellipsis'] as List<dynamic>?)?.cast<num>();
      if (e != null) {
        expect(l.ellipsis, isNotNull, reason: tag);
        close(l.ellipsis!.left, e[0], '$tag ellipsis x0');
        close(l.ellipsis!.top, e[1], '$tag ellipsis y0');
        close(l.ellipsis!.right, e[2], '$tag ellipsis x1');
        close(l.ellipsis!.bottom, e[3], '$tag ellipsis y1');
      } else {
        expect(l.ellipsis, isNull, reason: tag);
      }
      // every draw names a page of the passage, a path on it and a placement that exists
      for (final d in l.draws) {
        expect(numbers, contains(d.page), reason: tag);
        expect(d.placement, lessThan(l.placements.length), reason: tag);
      }
      // With no page given, the styled list is the draw list.
      expect(passage.styledDrawList(const []), l.draws, reason: tag);
      if (basmalah || ayahMark) {
        expect(passage.ayahs, isEmpty, reason: tag);
      } else {
        expect(passage.ayahs.length, to - from + 1, reason: tag);
        expect(passage.ayahs.first.text, isNotEmpty, reason: tag);
      }
      expect(passage.lineSpacing, greaterThan(0), reason: tag);
      passage.close();
      expect(passage.isDisposed, isTrue);
    }
    expect(cases.length, 76);
  });

  test('a basmalah passage has no ayahs; surah 1, surah 9 and a page without it fail to load', () {
    QvpPage load(int n) => engine.loadPage(
      File('$repo/dist/pages/${n.toString().padLeft(3, '0')}.qvp')
          .readAsBytesSync(),
    );
    final two = load(2), one = load(1), tawbah = load(187);
    final basmalah = QvpPassage.basmalah([two], 2);
    expect(basmalah.ayahs, isEmpty);
    final first = QvpPassage.load([two], 2, 1);
    expect(basmalah.lineSpacing, first.lineSpacing);
    expect(first.ayahs.single.ayahKey, '2:1');
    first.close();
    final l = basmalah.layout(
      QvpPassageSpec(
        width: 366,
        scale: 22 / basmalah.lineSpacing,
        align: QvpPassageAlign.center,
      ),
    );
    expect(l, isNotNull);
    expect(l!.rows.length, 1);
    expect(l.words, isEmpty);
    expect(l.draws, isNotEmpty);
    expect(() => QvpPassage.basmalah([one], 1), throwsFormatException);
    expect(() => QvpPassage.basmalah([tawbah], 9), throwsFormatException);
    expect(() => QvpPassage.basmalah([two], 3), throwsFormatException);
    expect(() => QvpPassage.load([two], 2, 1, to: 300), throwsFormatException);
    basmalah.close();
    basmalah.close();
    for (final p in [two, one, tawbah]) {
      p.dispose();
    }
    expect(() => QvpPassage.load([two], 2, 1), throwsStateError);
  });

  test('a removed highlight leaves no band once the clock passes its fade', () {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    final h = p.highlight(
      '2:255',
      const QvpHighlightStyle(mode: 'band', transitionMs: 200),
    );
    // part way through the fade, where the test above reads six boxes
    p.tick(100);
    expect(p.highlightBoxesView(), isNotEmpty);
    p.removeHighlight(h);
    // The engine drops a removed highlight inside its own moving window, so whoever reads the
    // boxes has to read them again after the clock has moved. QvpPageView does that by
    // keying its band cache on the page's clock as well. A cache keyed on page.revision alone
    // would hold these six boxes for ever, because tick() changes no revision.
    p.tick(400);
    p.tick(1000);
    expect(p.highlightBoxesView(), isEmpty);
    p.dispose();
  });

  test('batch notifies once', () {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    var n = 0;
    p.addListener(() => n++);
    p.batch(() {
      p.highlight('2:255');
      p.highlight('2:256');
      p.setDefaultColor(const Color(0xFF112233));
    });
    expect(n, 1);
    // and the memo behind ayahMarks() is dropped by a mutation, not held past it
    final marks = p.ayahMarks();
    expect(identical(p.ayahMarks(), marks), isTrue);
    p.highlight('2:255');
    expect(identical(p.ayahMarks(), marks), isFalse);
    p.dispose();
  });

  test('a dress that names what the set lacks is not applied in part', () {
    final set = engine.loadOrnaments(
      fromHex(dressOrnaments.readAsStringSync()),
    );
    const labels = {QvpDressLabel.pageNumber};
    expect(
      page.dress(set, const QvpDressSpec(style: 'test', labels: labels)),
      isNotNull,
    );
    page.undress();
    for (final spec in const [
      QvpDressSpec(style: 'nope', labels: labels),
      QvpDressSpec(ayahMark: 'nope', labels: labels),
      QvpDressSpec(lettering: 'nope', labels: labels),
      QvpDressSpec(ayahMark: -1, labels: labels),
    ]) {
      expect(page.dress(set, spec), isNull);
      expect(page.dressInfo(), isNull);
    }
    set.dispose();
  });

  // The page view of every platform starts the same: no margins, no width cap, clear paper.
  test('a view starts with no margins, no width cap and clear paper', () {
    final spec = const QvpViewLayout().toSpec(390, 844);
    expect(
      [spec.padTop, spec.padBottom, spec.padLeft, spec.padRight],
      [0, 0, 0, 0],
    );
    expect(spec.maxAspectSlack, 0);
    final view = QvpPageView(page: page);
    expect((view.paper, view.paperShadow), (null, false));
  });

  // When each callback of the page view fires is one rule on every platform (docs/API.md).
  testWidgets(
    'the view carries the zoom to the next page and tells of changes',
    (tester) async {
      final a = engine.loadPage(File(pagePath).readAsBytesSync());
      final b = engine.loadPage(
        File('$repo/dist/pages/001.qvp').readAsBytesSync(),
      );
      final zooms = <QvpZoom>[];
      final selections = <List<int>>[];
      Widget view(QvpPage p) => Directionality(
        textDirection: TextDirection.ltr,
        child: QvpPageView(
          page: p,
          onZoomChanged: zooms.add,
          onSelectionChanged: (w) => selections.add([...w]),
        ),
      );
      await tester.pumpWidget(view(a));
      final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));

      // a long press tells of the word at once, and again only when the words change
      final c = state.controller, w = a.wordBoundsView(20);
      final at = Offset(
        (w.x0 + w.x1) / 2 * c.scale + c.offsetX,
        (w.y0 + w.y1) / 2 * c.scale + c.offsetY,
      );
      final g = await tester.startGesture(at);
      await tester.pump(const Duration(seconds: 1));
      expect(selections, [
        [20],
      ]);
      await g.moveBy(const Offset(1, 0));
      await tester.pump();
      expect(selections.length, 1);
      await g.up();
      await tester.pump();
      expect(selections.length, 1);
      state.clearSelection();
      state.clearSelection();
      expect(selections.last, isEmpty);
      expect(selections.length, 2);

      state.zoomToStep(1);
      state.zoomToStep(1);
      await tester.pump();
      expect(zooms.length, 1);

      // the next page takes up the step, at its own size for it
      await tester.pumpWidget(view(b));
      final size = tester.getSize(find.byType(QvpPageView));
      final spec = const QvpViewLayout().toSpec(size.width, size.height);
      final carried = b.zoomCarried(spec, zooms.single);
      expect(state.zoom.zoom, carried.zoom);
      expect(zooms.length, 1);

      await tester.pumpWidget(const SizedBox());
      a.dispose();
      b.dispose();
    },
  );

  // The label a screen reader reads and the selection band are the engine's: the view passes
  // them on.
  testWidgets('the view passes on the page label and the selection band', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    const band = 0x11223344;
    Widget view(QvpLanguage language) => Directionality(
      textDirection: TextDirection.ltr,
      child: QvpPageView(page: p, labelLanguage: language, selectionBand: band),
    );
    for (final language in QvpLanguage.values) {
      await tester.pumpWidget(view(language));
      expect(find.bySemanticsLabel(p.pageLabel(language)), findsOneWidget);
    }
    expect(p.pageLabel(QvpLanguage.arabic), isNot(p.pageLabel()));

    final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
    final c = state.controller, w = p.wordBoundsView(20);
    expect(p.highlightBoxesView(), isEmpty);
    final g = await tester.startGesture(
      Offset(
        (w.x0 + w.x1) / 2 * c.scale + c.offsetX,
        (w.y0 + w.y1) / 2 * c.scale + c.offsetY,
      ),
    );
    await tester.pump(const Duration(seconds: 1));
    await g.up();
    await tester.pumpAndSettle();
    final first = p.highlightBoxesView();
    expect(first.map((b) => b.color).toSet(), {band});
    // a selection the app makes has the view's band too, and clearing takes it off
    p.select(0, 2);
    await tester.pumpAndSettle();
    expect(p.highlightBoxesView(), isNotEmpty);
    expect(p.highlightBoxesView().first.y0, isNot(first.first.y0));
    state.clearSelection();
    await tester.pumpAndSettle();
    expect(p.highlightBoxesView(), isEmpty);

    await tester.pumpWidget(const SizedBox());
    p.dispose();
    handle.dispose();
  });

  test('a passage is never drawn with a page missing', () {
    final passage = QvpPassage.load([page], 2, 255);
    final layout = passage.layout(
      const QvpPassageSpec(width: 300, scale: 0.5),
    )!;
    final recorder = ui.PictureRecorder();
    final canvas = Canvas(recorder);
    expect(
      () => paintPassage(
        Canvas(recorder),
        layout,
        const {},
        const Color(0xff000000),
      ),
      throwsArgumentError,
    );
    paintPassage(canvas, layout, {page.page: page}, const Color(0xff000000));
    recorder.endRecording().dispose();
    passage.dispose();
  });

  // The pixels of a view of page 042 in the plain shapes of the scenarios, on red paper: a
  // border and labels fit in the view, a drag cannot take them off it, and a repaint keeps the
  // reader's zoom.
  testWidgets('a view shows the whole border and refits only when it moved', (
    tester,
  ) async {
    final set = engine.loadOrnaments(
      fromHex(dressOrnaments.readAsStringSync()),
    );
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: Center(
          child: SizedBox(width: 400, height: 560, child: QvpPageView(page: p)),
        ),
      ),
    );
    final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
    final ctl = state.controller;
    final printed = p.currentLayout!;
    void fitted() {
      final l = p.currentLayout!;
      expect(ctl.scale, closeTo(l.fitScale, 1e-6));
      expect(ctl.offsetX, closeTo(l.fitX, 1e-3));
      expect(ctl.offsetY, closeTo(l.fitY, 1e-3));
      expect(l.contentW * ctl.scale, lessThanOrEqualTo(400.001));
      expect(l.contentH * ctl.scale, lessThanOrEqualTo(560.001));
    }

    fitted();
    final border = QvpDressSpec(
      pageFrame: 2,
      labels: QvpDressLabel.values.toSet(),
    );
    expect(p.dress(set, border), isNotNull);
    await tester.pump();
    final l = p.currentLayout!;
    expect(l.scale * l.fitScale, lessThan(printed.scale * printed.fitScale));
    fitted();
    // a drag far to the right is held at the page's own edge
    ctl.set(scale: ctl.scale, offsetX: 1e5, offsetY: 1e5);
    final held = engine.viewClamp(ctl.view, l.contentW, l.contentH, 400, 560);
    expect(held.offsetX, closeTo((400 - l.contentW * ctl.scale) / 2, 1e-3));

    // a new colour and a new ink move nothing, so the reader's zoom stays
    ctl.set(scale: l.fitScale * 2, offsetX: -40, offsetY: -60);
    final painted = QvpDressSpec(
      pageFrame: 2,
      labels: QvpDressLabel.values.toSet(),
      colors: const [(2, 1, 0xff0000ff)],
    );
    expect(p.dress(set, painted), isNotNull);
    p.setDefaultColor('#3b2a14');
    await tester.pump();
    expect(ctl.scale, closeTo(l.fitScale * 2, 1e-6));
    expect((ctl.offsetX, ctl.offsetY), (-40, -60));

    // the same spec again with other sizes fits the page again, and so does an undress
    expect(p.dress(set, const QvpDressSpec(pageFrame: 2, gap: 30)), isNotNull);
    await tester.pump();
    fitted();
    p.undress();
    await tester.pump();
    fitted();
    expect(p.currentLayout!.scale, printed.scale);
    await tester.pumpWidget(const SizedBox());
    p.dispose();
    set.dispose();
  });

  // A border holds several times the curves of the ink. Frames in motion draw an image of it,
  // and a page at rest draws the curves. The two must look the same, also where the view does
  // not start on a whole pixel of the screen.
  testWidgets('a dressed page draws its border from an image while it moves', (
    tester,
  ) async {
    final set = engine.loadOrnaments(
      fromHex(dressOrnaments.readAsStringSync()),
    );
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    final shotKey = GlobalKey();
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: RepaintBoundary(
          key: shotKey,
          child: Padding(
            padding: const EdgeInsets.fromLTRB(10.1, 7.4, 380, 20),
            child: QvpPageView(page: p, paperShadow: false),
          ),
        ),
      ),
    );
    final labels = QvpDressLabel.values.toSet();
    expect(p.dress(set, QvpDressSpec(pageFrame: 2, labels: labels)), isNotNull);
    await tester.pumpAndSettle();
    final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
    final ctl = state.controller, rest = ctl.view;
    final dpr = tester.view.devicePixelRatio;
    final size = shotKey.currentContext!.size! * dpr;
    Future<Uint8List> shot() => pixelsOf(tester, shotKey);

    // the largest difference of a channel in the pixels left of the text and above it
    final text = p.wordBoundsView(0), l = p.currentLayout!;
    int apart(Uint8List a, Uint8List b) {
      final right = (10 + rest.offsetX + (l.offsetX - 4) * rest.scale) * dpr;
      final below = (7 + rest.offsetY + (text.y0 - 4) * rest.scale) * dpr;
      var most = 0;
      for (var y = 0; y < size.height; y++) {
        for (var x = 0; x < (y < below ? size.width : right); x++) {
          final i = (y * size.width.toInt() + x) * 4;
          for (var c = 0; c < 4; c++) {
            most = math.max(most, (a[i + c] - b[i + c]).abs());
          }
        }
      }
      return most;
    }

    expect(state.drewOrnamentImage, isFalse);
    final still = await shot();
    // a fade: the page stays where it is
    p.highlight(
      '2:255',
      const QvpHighlightStyle(mode: 'ink', transitionMs: 300),
    );
    await tester.pump(const Duration(milliseconds: 16));
    await tester.pump(const Duration(milliseconds: 16));
    await tester.pump(const Duration(milliseconds: 16));
    expect(state.animating, isTrue);
    expect(state.drewOrnamentImage, isTrue);
    expect(apart(await shot(), still), lessThanOrEqualTo(3));
    await tester.pumpAndSettle();
    expect(state.drewOrnamentImage, isFalse, reason: 'the fade is over');

    // one jump draws the curves; a pan draws the image, and the frame after it the curves
    ctl.set(offsetY: rest.offsetY + 3);
    await tester.pump();
    expect(state.drewOrnamentImage, isFalse);
    for (var i = 0; i < 3; i++) {
      ctl.set(offsetY: rest.offsetY + 2 - i);
      await tester.pump();
      expect(state.drewOrnamentImage, isTrue);
    }
    expect(ctl.offsetY, rest.offsetY);
    expect(apart(await shot(), still), lessThanOrEqualTo(3));
    await tester.pump();
    expect(state.drewOrnamentImage, isFalse);
    expect(tester.binding.hasScheduledFrame, isFalse);

    // a pinch keeps one image while its size is near
    final made = state.ornamentImageCount;
    for (final (k, images) in [
      (1.05, 0),
      (1.1, 0),
      (1.4, 0),
      (1.6, 1),
      (2.5, 2),
    ]) {
      ctl.set(scale: rest.scale * k, offsetX: -k, offsetY: -k);
      await tester.pump();
      expect(state.drewOrnamentImage, k > 1.05, reason: '×$k');
      expect(state.ornamentImageCount - made, images, reason: '×$k');
    }
    // a page taken away in mid motion leaves no frame behind
    ctl.set(scale: rest.scale, offsetX: 0, offsetY: 1);
    await tester.pump();
    expect(state.drewOrnamentImage, isTrue);
    await tester.pumpWidget(const SizedBox());
    p.dispose();
    set.dispose();
  });

  // On a page larger than one image, the image is a window around the screen. It serves a pan
  // for many frames, or it is not made: each one takes longer than a frame of the curves.
  testWidgets('a pan of a large page takes few images of its border', (
    tester,
  ) async {
    addTearDown(tester.view.reset);
    final set = engine.loadOrnaments(
      fromHex(dressOrnaments.readAsStringSync()),
    );
    final labels = QvpDressLabel.values.toSet();
    for (final (screen, dpr) in [
      (const Size(393, 852), 3.0),
      (const Size(1024, 1366), 2.0),
    ]) {
      tester.view.devicePixelRatio = dpr;
      tester.view.physicalSize = screen * dpr;
      final p = engine.loadPage(File(pagePath).readAsBytesSync());
      final key = GlobalKey();
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: RepaintBoundary(
            key: key,
            child: QvpPageView(page: p, paperShadow: false),
          ),
        ),
      );
      p.dress(set, QvpDressSpec(pageFrame: 2, labels: labels));
      await tester.pumpAndSettle();
      final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
      final ctl = state.controller, rest = ctl.view;

      // 40 frames of 20 px each, from the corner of the page at [scale]: how many images they
      // take, or null when they draw the curves
      Future<int?> pan(double scale, Offset step) async {
        ctl.set(scale: scale, offsetX: 0, offsetY: 0);
        await tester.pumpAndSettle();
        final made = state.ornamentImageCount;
        var drawn = 0;
        for (var i = 1; i <= 40; i++) {
          ctl.set(offsetX: -step.dx * i, offsetY: -step.dy * i);
          await tester.pump();
          if (state.drewOrnamentImage) drawn++;
        }
        if (drawn > 0) {
          expect(drawn, greaterThan(38), reason: '$screen ×$scale');
          final moving = await pixelsOf(tester, key);
          await tester.pump();
          expect(state.drewOrnamentImage, isFalse);
          final still = await pixelsOf(tester, key);
          expect(
            pixelsApart(moving, still),
            lessThan(20),
            reason: '$screen ×$scale',
          );
        }
        return drawn == 0 ? null : state.ornamentImageCount - made;
      }

      final isPhone = screen.width < 600;
      const down = Offset(0, 20), across = Offset(20, 0);
      final magnified = rest.scale * 4;
      expect(await pan(magnified, down), isPhone ? lessThan(6) : isNull);
      expect(await pan(magnified, across), isPhone ? lessThan(9) : isNull);

      // the reader's own zoom breaks the rows again, so the page is tall and no wider
      state.zoomToStep(3);
      ctl.fit();
      await tester.pumpAndSettle();
      final l = p.currentLayout!;
      expect(l.contentH * ctl.scale, greaterThan(screen.height + 20 * 40));
      expect(await pan(ctl.scale, down), lessThan(6), reason: '$screen');

      await tester.pumpWidget(const SizedBox());
      p.dispose();
    }
    set.dispose();
  });

  testWidgets('the image of a border reaches every edge of the screen', (
    tester,
  ) async {
    const dpr = 3.0, scale = 5.0;
    tester.view.devicePixelRatio = dpr;
    tester.view.physicalSize = const Size(393, 852) * dpr;
    addTearDown(tester.view.reset);
    final set = engine.loadOrnaments(
      fromHex(dressOrnaments.readAsStringSync()),
    );
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    final key = GlobalKey();
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: RepaintBoundary(
          key: key,
          child: QvpPageView(page: p, paperShadow: false),
        ),
      ),
    );
    final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
    final ctl = state.controller;

    // Pans 1 px in each frame, until a second image is made or for [most] frames. Returns the
    // number of frames before that.
    Future<int> pan(Offset from, Offset step, int most) async {
      // a new dress has no image yet, and the view fits the page again
      p.dress(set, const QvpDressSpec(pageFrame: 2));
      await tester.pumpAndSettle();
      ctl.set(scale: scale, offsetX: from.dx, offsetY: from.dy);
      await tester.pumpAndSettle();
      final made = state.ornamentImageCount;
      for (var i = 1; i <= most; i++) {
        final at = from + step * i.toDouble();
        ctl.set(offsetX: at.dx, offsetY: at.dy);
        await tester.pump();
        if (state.ornamentImageCount > made + 1) return i - 1;
      }
      return most;
    }

    // along the top of the border, then along its left side, there and back
    for (final (from, step) in const [
      (Offset(-500, -60), Offset(-1, 0)),
      (Offset(-1000, -60), Offset(1, 0)),
      (Offset(-60, -900), Offset(0, -1)),
      (Offset(-60, -1800), Offset(0, 1)),
    ]) {
      final last = await pan(from, step, 1000);
      expect(last, inInclusiveRange(20, 999), reason: '$step');
      // the last frame that the first image serves
      await pan(from, step, last);
      expect(state.drewOrnamentImage, isTrue);
      final moving = await pixelsOf(tester, key);
      await tester.pump();
      expect(state.drewOrnamentImage, isFalse);
      final still = await pixelsOf(tester, key);
      expect(pixelsApart(moving, still), lessThan(20), reason: '$step');
    }

    await tester.pumpWidget(const SizedBox());
    p.dispose();
    set.dispose();
  });

  testWidgets(
    'a list that moves a dressed page moves the image of its border',
    (tester) async {
      final set = engine.loadOrnaments(
        fromHex(dressOrnaments.readAsStringSync()),
      );
      final pages = [
        for (var i = 0; i < 2; i++)
          engine.loadPage(File(pagePath).readAsBytesSync()),
      ];
      final turner = PageController();
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.rtl,
          child: PageView(
            controller: turner,
            children: [
              for (final p in pages)
                QvpPageView(key: ObjectKey(p), page: p, panZoomEnabled: false),
            ],
          ),
        ),
      );
      pages[0].dress(set, const QvpDressSpec(pageFrame: 2));
      await tester.pumpAndSettle();
      QvpPageViewState at(int i) =>
          tester.state<QvpPageViewState>(find.byKey(ObjectKey(pages[i])));
      expect(at(0).drewOrnamentImage, isFalse);
      turner.animateToPage(
        1,
        duration: const Duration(milliseconds: 300),
        curve: Curves.linear,
      );
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 100));
      expect(at(0).drewOrnamentImage, isTrue);
      // the page that comes in is dressed when it shows, as an app dresses it
      pages[1].dress(set, const QvpDressSpec(pageFrame: 2));
      await tester.pump(const Duration(milliseconds: 16));
      expect(at(1).drewOrnamentImage, isTrue);
      await tester.pumpAndSettle();
      expect(at(1).drewOrnamentImage, isFalse);
      await tester.pumpWidget(const SizedBox());
      turner.dispose();
      for (final p in pages) {
        p.dispose();
      }
      set.dispose();
    },
  );

  // What a frame of a dressed page needs is there after prepare, the ink without the printed
  // rings included: the first frame records nothing.
  testWidgets('a dressed page that was prepared draws with no recording', (
    tester,
  ) async {
    final set = engine.loadOrnaments(
      fromHex(dressOrnaments.readAsStringSync()),
    );
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    const view = QvpViewLayout(padTop: 11, padBottom: 13, padSide: 9);
    p.dress(set, const QvpDressSpec(ayahMark: 0, pageFrame: 2));
    p.layout(view.toSpec(800, 600));
    QvpPageView.prepare(p);
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: QvpPageView(page: p, layout: view),
      ),
    );
    final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
    expect(state.stats.baseMs, 0, reason: 'the ink was recorded again');
    expect(state.stats.basePaths, greaterThan(500));
    expect(state.stats.basePaths, lessThan(p.nPaths));
    await tester.pumpWidget(const SizedBox());
    p.dispose();
    set.dispose();
  });

  testWidgets('a tap hands over the word, the decoration and the hit', (
    tester,
  ) async {
    // Page 1 carries a surah heading as well as words, so one page reaches
    // both branches of the tap.
    final p = engine.loadPage(
      File('$repo/dist/pages/001.qvp').readAsBytesSync(),
    );
    QvpWordInfo? word;
    QvpHit? wordHit;
    QvpDecorationInfo? deco;
    QvpHit? decoHit;
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: QvpPageView(
          page: p,
          onWordTap: (w, h) {
            word = w;
            wordHit = h;
          },
          onDecorationTap: (d, h) {
            deco = d;
            decoHit = h;
          },
        ),
      ),
    );
    final c = tester
        .state<QvpPageViewState>(find.byType(QvpPageView))
        .controller;
    // The widget's local space: view units through the layout it set.
    Offset at(double x0, double y0, double x1, double y1) => Offset(
      (x0 + x1) / 2 * c.scale + c.offsetX,
      (y0 + y1) / 2 * c.scale + c.offsetY,
    );

    // The host is handed the word itself, not its index.
    final w = p.wordBoundsView(0);
    await tester.tapAt(at(w.x0, w.y0, w.x1, w.y1));
    // onDoubleTap puts a double-tap recognizer in the arena, so a single tap
    // resolves once its timeout has passed.
    await tester.pump(const Duration(milliseconds: 400));
    expect(word?.index, 0);
    expect(word?.text, p.words[0].text);
    expect(wordHit?.word, 0);

    // A decoration tap carries its hit, so a host reads the line, the distance
    // and isExact without hit-testing the point again.
    final h = p.surahHeadersView().first;
    await tester.tapAt(at(h.titleX0, h.titleY0, h.titleX1, h.titleY1));
    await tester.pump(const Duration(milliseconds: 400));
    expect(deco?.index, h.decoration);
    expect(decoHit?.decoration, h.decoration);
    expect(decoHit!.word, lessThan(0));

    await tester.pumpWidget(const SizedBox());
    p.dispose();
  });

  // The same three rules as every other wrapper (docs/API.md, conventions). `flutter test`
  // runs in debug mode, where the old handle was only an assert; the error is now the same
  // StateError in every mode.
  test(
    'a disposed page, atlas or passage throws a StateError that names it',
    () {
      final p = engine.loadPage(File(pagePath).readAsBytesSync());
      final passage = QvpPassage.load([p], 2, 255);
      final h = p.handle;
      p.dispose();
      expect(
        () => p.hitAreas(),
        throwsA(
          isA<StateError>().having(
            (e) => e.message,
            'message',
            'QvpPage is disposed',
          ),
        ),
      );
      // the backend refuses the freed handle itself, so the engine never sees a null
      expect(
        () => engine.backend.lineBands(h),
        throwsA(
          isA<StateError>().having(
            (e) => e.message,
            'message',
            'QvpPage is disposed',
          ),
        ),
      );
      passage.close();
      expect(
        () => passage.layout(const QvpPassageSpec(width: 360)),
        throwsA(
          isA<StateError>().having(
            (e) => e.message,
            'message',
            'QvpPassage is disposed',
          ),
        ),
      );
      if (!File(atlasPath).existsSync()) return;
      final atlas = engine.loadAtlas(File(atlasPath).readAsBytesSync());
      atlas.free();
      expect(
        () => atlas.pageOf(2, 255),
        throwsA(
          isA<StateError>().having(
            (e) => e.message,
            'message',
            'QvpAtlas is disposed',
          ),
        ),
      );
    },
  );

  test(
    'a call after engine.dispose throws a StateError, and a free still works',
    () {
      final own = QvpEngine.open(path: libPath);
      final p = own.loadPage(File(pagePath).readAsBytesSync());
      own.dispose();
      own.dispose();
      final disposed = throwsA(
        isA<StateError>().having(
          (e) => e.message,
          'message',
          'QvpEngine was disposed',
        ),
      );
      expect(() => p.hitAreas(), disposed);
      // calls that fill a struct before they reach the engine are refused first
      expect(
        () => p.hitTest(10, 10, const QvpHitOptions(maxDistance: 6)),
        disposed,
      );
      expect(
        () => p.layout(const QvpLayoutSpec(viewportW: 690, viewportH: 1100)),
        disposed,
      );
      expect(() => p.style(Sel.mark('shaddah'), 0xff0000ff), disposed);
      expect(() => p.text('2:255'), disposed);
      expect(() => p.theme(const QvpTheme()), disposed);
      expect(() => own.version, disposed);
      expect(() => own.name(QvpNames.mark, 1), disposed);
      expect(() => own.loadPage(File(pagePath).readAsBytesSync()), disposed);
      p.dispose();
      expect(p.isDisposed, isTrue);
    },
  );

  test('a second free, close or dispose does nothing', () {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    final passage = QvpPassage.load([p], 2, 255);
    final h = p.handle;
    p.free();
    p.free();
    p.dispose();
    p.dispose();
    engine.backend.pageFree(h);
    expect(p.isDisposed, isTrue);
    passage.close();
    passage.dispose();
    expect(passage.isDisposed, isTrue);
    if (!File(atlasPath).existsSync()) return;
    final atlas = engine.loadAtlas(File(atlasPath).readAsBytesSync());
    atlas.free();
    atlas.dispose();
    expect(atlas.isDisposed, isTrue);
  });

  // The engine's swipe rule: mostly sideways, and far enough or fast enough. A mushaf reads
  // right to left, so a flick to the right turns to the next page.
  test('viewSwipe and swipePages read a released drag', () {
    expect(engine.viewSwipe(100, 0), 1);
    expect(engine.viewSwipe(-100, 0), -1);
    expect(engine.viewSwipe(10, 0), 0, reason: 'too short and too slow');
    expect(engine.viewSwipe(10, 0, 900, 0), 1, reason: 'short but fast');
    expect(engine.viewSwipe(100, 100), 0, reason: 'not sideways');
    expect(engine.swipePages(100, 0), 1);
    expect(engine.swipePages(-100, 0, -900, 0), -1);
    expect(engine.swipePages(0, 200), 0);
  });

  test('viewAnchor holds a point of a word where it is on the screen', () {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    const spec = QvpLayoutSpec(viewportW: 690, viewportH: 1100);
    final l = p.layout(spec);
    final held = engine.viewClamp(
      const QvpView(scale: 2, offsetX: -300, offsetY: -400),
      l.contentW,
      l.contentH,
      spec.viewportW,
      spec.viewportH,
    );
    const word = 40;
    final b = p.wordBoundsView(word);
    // a point a quarter across the word and three quarters down, so a swapped pair of
    // arguments lands somewhere else
    final toX = held.offsetX + held.scale * (b.x0 + 0.25 * (b.x1 - b.x0));
    final toY = held.offsetY + held.scale * (b.y0 + 0.75 * (b.y1 - b.y0));
    final v = p.viewAnchor(
      held,
      word,
      0.25,
      0.75,
      toX,
      toY,
      spec.viewportW,
      spec.viewportH,
    );
    expect(v.scale, closeTo(held.scale, 1e-4));
    expect(v.offsetX, closeTo(held.offsetX, 1e-2));
    expect(v.offsetY, closeTo(held.offsetY, 1e-2));
    p.dispose();
  });

  // The viewport-px twins of ayahMarks, hitAreas and wordBands: the same records through the
  // current layout. On a printed layout each is the page-unit answer scaled and moved.
  test('ayahMarksView, hitAreasView and wordBandsView answer in viewport px', () {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    const spec = QvpLayoutSpec(viewportW: 690, viewportH: 1100);
    final l = p.layout(spec);
    final marks = p.ayahMarks(), marksView = p.ayahMarksView();
    expect(marksView.map((m) => m.ayah), marks.map((m) => m.ayah));
    expect(marksView, isNotEmpty);
    for (var i = 0; i < marks.length; i++) {
      expect(marksView[i].r, closeTo(marks[i].r * l.scale, 1e-2));
      expect(marksView[i].cy, inInclusiveRange(0, l.contentH));
    }
    final areasView = p.hitAreasView();
    expect(areasView.map((a) => a.word), p.hitAreas().map((a) => a.word));
    expect(areasView.length, 147);
    final ws = p.targetWords('2:255');
    final bands = p.wordBands(ws), bandsView = p.wordBandsView(ws);
    expect(bandsView.length, bands.length);
    for (var i = 0; i < bands.length; i++) {
      final (b, v) = (bands[i], bandsView[i]);
      expect(v.x1 - v.x0, closeTo((b.x1 - b.x0) * l.scale, 1e-2));
      expect(v.y0, inInclusiveRange(0, l.contentH));
    }
    // a reflowed page puts its words on other rows; the twins follow them there
    p.layout(spec.copyWith(reflow: const QvpReflowSpec(zoom: 1.6)));
    expect(p.hitAreasView().length, 147);
    expect(p.wordBandsView(ws), isNotEmpty);
    expect(p.ayahMarksView().length, marks.length);
    p.dispose();
  });

  test('an array larger than the scratch is read in full', () {
    // A 4 KB scratch holds 102 hit areas and 1,024 handles: page 42 has 147 words, and
    // 1,100 highlights have 1,100 handles. Both must come back whole.
    final small = QvpEngine.fromBackend(
      QvpNativeBackend(path: libPath, scratchBytes: 4096),
    );
    final p = small.loadPage(File(pagePath).readAsBytesSync());
    expect(
      p.hitAreas().map((a) => a.word).toList(),
      page.hitAreas().map((a) => a.word).toList(),
    );
    expect(p.hitAreas().length, 147);
    final added = [
      for (var i = 0; i < 1100; i++) p.highlight(T.word(i % p.nWords)),
    ];
    expect(p.highlightHandles(), added);
    p.dispose();
    small.dispose();
  });

  testWidgets('a host controller handed to a new view keeps working', (
    tester,
  ) async {
    final p = engine.loadPage(
      File('$repo/dist/pages/042.qvp').readAsBytesSync(),
    );
    final ctl = QvpViewController();
    Widget view(int key) => Directionality(
      textDirection: TextDirection.ltr,
      child: QvpPageView(key: ValueKey(key), page: p, controller: ctl),
    );
    await tester.pumpWidget(view(1));
    // The new view takes the controller in its initState, before the old view's dispose: the
    // old view must not let go of a controller that is no longer its own.
    await tester.pumpWidget(view(2));
    expect(() => ctl.toView(const Offset(10, 10)), returnsNormally);

    // zoomBy floors at the scale the page is fitted at, as a magnifying pinch does
    final fitted = ctl.scale;
    ctl.zoomBy(0.1);
    expect(ctl.scale, closeTo(fitted, 1e-6));
    ctl.zoomBy(2);
    expect(ctl.scale, closeTo(fitted * 2, 1e-4));

    // With no view, zoomBy and panBy keep the engine of the last one; toView needs a view.
    await tester.pumpWidget(const SizedBox());
    final x = ctl.offsetX;
    ctl.panBy(const Offset(5, 0));
    expect(ctl.offsetX, closeTo(x + 5, 1e-4));
    expect(() => ctl.toView(Offset.zero), throwsStateError);
    ctl.dispose();
    p.dispose();
  });

  /// The painter of the one view on screen, and the size it paints at.
  (CustomPainter, Size) painterOf(WidgetTester tester) {
    final box = tester.renderObject<RenderCustomPaint>(
      find
          .descendant(
            of: find.byType(QvpPageView),
            matching: find.byType(CustomPaint),
          )
          .first,
    );
    return (box.painter!, box.size);
  }

  testWidgets('a frame reads the engine again after a change, and only then', (
    tester,
  ) async {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: SizedBox(width: 400, height: 640, child: QvpPageView(page: p)),
      ),
    );
    final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
    expect(state.stats.bands, 0);
    expect(state.stats.overlayPaths, 0);

    // a highlight is a change: the next frame draws its bands and its ink
    final h = p.highlight('2:255', const QvpHighlightStyle(mode: 'both'));
    await tester.pump();
    expect(state.stats.bands, p.highlightBoxesView().length);
    expect(state.stats.bands, greaterThan(0));
    expect(state.stats.overlayPaths, p.styledPaths().length);
    expect(state.stats.overlayPaths, greaterThan(0));

    // a new layout moves the bands, though nothing on the page changed
    state.zoomToStep(1);
    await tester.pump();
    expect(state.stats.bands, p.highlightBoxesView().length);

    // and taking the highlight away takes its bands and its ink with it
    p.removeHighlight(h);
    await tester.pump(const Duration(milliseconds: 50));
    expect(state.stats.bands, 0);
    expect(state.stats.overlayPaths, 0);

    await tester.pumpWidget(const SizedBox());
    p.dispose();
  });

  test('the styled pass takes the draw list\'s styled entries, each at its own placement', () {
    const draws = [
      QvpDraw(0, 0),
      QvpDraw(1, 0),
      QvpDraw(2, 0),
      // path 1 again, under another placement: a line the layout repeats over two rows
      QvpDraw(1, 3),
      QvpDraw(4, 1),
    ];
    final styled = <QvpStyledPath>[
      (path: 1, color: 0xff0000ff),
      // hidden: neither pass draws it
      (path: 2, color: 0x00000000),
      // not in the draw list: culled, omitted, or a cut path drawn as its pieces
      (path: 7, color: 0x00ff00ff),
      (path: 4, color: 0x0000ffff),
    ];
    final got = styledDraws(draws, styled);
    expect(got, [
      (path: 1, placement: 0, color: 0xff0000ff),
      (path: 1, placement: 3, color: 0xff0000ff),
      (path: 4, placement: 1, color: 0x0000ffff),
    ]);
    // the base ink draws the entries whose path is not styled: between them the two passes
    // draw every entry once, and the hidden one not at all
    final styledSet = {for (final s in styled) s.path};
    final base = [
      for (final d in draws)
        if (!styledSet.contains(d.path)) d,
    ];
    expect(base.length + got.length, draws.length - 1);
    expect(styledDraws(draws, const []), isEmpty);
    // the base ink's key follows the list, placements included
    expect(drawListHash(draws), drawListHash(List.of(draws)));
    expect(
      drawListHash(draws),
      isNot(drawListHash([...draws.take(3), const QvpDraw(1, 2), draws[4]])),
    );
  });

  testWidgets('a styled path the layout draws twice is drawn twice', (
    tester,
  ) async {
    // a sajdah page reflowed draws one path twice: a line over two rows
    late QvpPage p;
    late QvpPageViewState state;
    int? repeated;
    for (final n in const [251, 334, 379, 416, 454, 480]) {
      p = engine.loadPage(File('$repo/dist/pages/$n.qvp').readAsBytesSync());
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: SizedBox(
            key: ValueKey(n),
            width: 400,
            height: 640,
            child: QvpPageView(page: p),
          ),
        ),
      );
      state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
      final steps = p.zoomSteps(
        const QvpLayoutSpec(viewportW: 400, viewportH: 640),
      );
      for (var step = 1; step <= steps.length && repeated == null; step++) {
        state.zoomToStep(step);
        await tester.pump();
        final seen = <int>{};
        for (final d in p.layoutDrawList()) {
          if (!seen.add(d.path)) repeated = d.path;
        }
      }
      if (repeated != null) break;
      await tester.pumpWidget(const SizedBox());
      p.dispose();
    }
    expect(repeated, isNotNull, reason: 'no sajdah page repeats a path');
    final draws = p.layoutDrawList();
    final times = draws.where((d) => d.path == repeated).length;
    expect(times, greaterThan(1));
    p.style(Sel.path(repeated!), '#c62828');
    await tester.pump();
    expect(p.styledPaths().map((s) => s.path), [repeated]);
    expect(state.stats.overlayPaths, times);
    expect(state.stats.basePaths, draws.length - times);

    await tester.pumpWidget(const SizedBox());
    p.dispose();
  });

  testWidgets(
    'a letter layer attached under a view draws its pieces as they change colour',
    (tester) async {
      String hex(String f) => File('$repo/conformance/$f').readAsStringSync();
      final p = engine.loadPage(fromHex(hex('qvp1-letters.hex')));
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: SizedBox(width: 200, height: 200, child: QvpPageView(page: p)),
        ),
      );
      final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
      expect(state.stats.basePaths, 8);
      expect(p.attachLetters(fromHex(hex('qvl1-letters.hex'))), isTrue);
      await tester.pump();
      // the pieces join the table, and the draw list holds the page's own paths until a letter
      // differs in colour
      expect(state.stats.basePaths, 8);
      expect(state.stats.overlayPaths, 0);

      // the lam's colour: the draw list swaps path 0 for its two pieces with no layout change,
      // so the view must follow the draw revision
      final lam = p.style(Sel.letter(0, 1), '#c62828');
      await tester.pump();
      expect(p.layoutDrawList().map((d) => d.path).take(2), [8, 9]);
      expect(state.stats.overlayPaths, 1);
      expect(state.stats.basePaths, 8);

      // the word's colour on top: every piece one colour, so the path draws whole again
      p.removeStyle(lam);
      p.style(Sel.word(0), '#c62828');
      await tester.pump();
      expect(p.layoutDrawList().map((d) => d.path).first, 0);
      expect(state.stats.overlayPaths, 3);
      expect(state.stats.basePaths, 5);

      await tester.pumpWidget(const SizedBox());
      p.dispose();
    },
  );

  group('QvpPageView.onSwipe', () {
    late QvpPage p;
    final turns = <int>[];
    final selected = <int>[];
    final view = find.byType(QvpPageView);

    Future<QvpPageViewState> show(
      WidgetTester tester, {
      bool panZoom = true,
    }) async {
      turns.clear();
      selected.clear();
      p = engine.loadPage(File(pagePath).readAsBytesSync());
      addTearDown(p.dispose);
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: Align(
            alignment: Alignment.topLeft,
            child: SizedBox(
              width: 400,
              height: 640,
              child: QvpPageView(
                page: p,
                panZoomEnabled: panZoom,
                onSwipe: turns.add,
                onSelectionChanged: selected.addAll,
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      return tester.state<QvpPageViewState>(view);
    }

    Future<void> fling(WidgetTester tester, Offset by) async {
      await tester.fling(view, by, 1000);
      await tester.pumpAndSettle();
    }

    Future<void> step(WidgetTester tester, TestGesture g, Offset by) async {
      for (var i = 0; i < 6; i++) {
        await g.moveBy(by);
        await tester.pump(const Duration(milliseconds: 16));
      }
    }

    /// Two fingers spread, and the first lifts. Gives the one still down.
    Future<TestGesture> pinchOneLeft(WidgetTester tester) async {
      final a = await tester.startGesture(const Offset(150, 300), pointer: 7);
      final b = await tester.startGesture(const Offset(250, 300), pointer: 8);
      for (var i = 0; i < 6; i++) {
        await step(tester, b, const Offset(4, 0));
      }
      await a.up();
      await tester.pump();
      return b;
    }

    testWidgets('a right flick is the next page, a left flick the one before', (
      tester,
    ) async {
      await show(tester);
      await fling(tester, const Offset(200, 0));
      expect(turns, [1]);
      await fling(tester, const Offset(-200, 0));
      expect(turns, [1, -1]);
    });

    testWidgets('a vertical or a mostly vertical drag turns nothing', (
      tester,
    ) async {
      await show(tester);
      await fling(tester, const Offset(0, 200));
      await fling(tester, const Offset(90, 300));
      expect(turns, isEmpty);
    });

    testWidgets('a slow drag counts from where the finger went down', (
      tester,
    ) async {
      await show(tester);
      await tester.timedDragFrom(
        const Offset(100, 300),
        const Offset(60, 0),
        const Duration(milliseconds: 300),
      );
      await tester.pumpAndSettle();
      expect(turns, [1]);
    });

    testWidgets('a second finger ends the swipe', (tester) async {
      await show(tester);
      final a = await tester.startGesture(const Offset(100, 300), pointer: 7);
      await step(tester, a, const Offset(20, 0));
      final b = await tester.startGesture(const Offset(300, 400), pointer: 8);
      await a.up();
      await step(tester, b, const Offset(20, 0));
      await b.up();
      await tester.pumpAndSettle();
      expect(turns, isEmpty);
    });

    testWidgets('the finger left after a pinch does not turn the page', (
      tester,
    ) async {
      final state = await show(tester);
      state.setZoomMode(QvpZoomMode.stepped);
      await tester.pumpAndSettle();
      final b = await pinchOneLeft(tester);
      await step(tester, b, const Offset(-30, 0));
      await b.up();
      await tester.pumpAndSettle();
      expect(turns, isEmpty);
      await fling(tester, const Offset(200, 0));
      expect(turns, [1], reason: 'the next touch is a swipe again');
    });

    testWidgets('a selection drag selects and does not turn the page', (
      tester,
    ) async {
      await show(tester);
      final w = p.hitAreasView().first;
      final g = await tester.startGesture(
        Offset((w.x0 + w.x1) / 2, (w.y0 + w.y1) / 2),
      );
      await tester.pump(const Duration(milliseconds: 600));
      await step(tester, g, const Offset(-20, 0));
      await g.up();
      await tester.pumpAndSettle();
      expect(selected, isNotEmpty);
      expect(turns, isEmpty);
    });

    testWidgets('magnify mode turns the page at rest and pans when magnified', (
      tester,
    ) async {
      final state = await show(tester);
      state.setZoomMode(QvpZoomMode.magnify);
      await tester.pumpAndSettle();
      await fling(tester, const Offset(200, 0));
      expect(turns, [1]);
      await (await pinchOneLeft(tester)).up();
      await tester.pumpAndSettle();
      turns.clear();
      await fling(tester, const Offset(200, 0));
      expect(turns, isEmpty);
    });

    testWidgets('a reflowed page turns', (tester) async {
      final state = await show(tester);
      state.setZoomMode(QvpZoomMode.stepped);
      state.zoomToStep(2);
      await tester.pumpAndSettle();
      expect(p.currentLayout!.reflowed, isTrue);
      await fling(tester, const Offset(200, 0));
      expect(turns, [1]);
    });

    testWidgets('a trackpad pan does not repeat the swipe before it', (
      tester,
    ) async {
      await show(tester);
      await fling(tester, const Offset(200, 0));
      expect(turns, [1]);
      final g = await tester.createGesture(kind: ui.PointerDeviceKind.trackpad);
      await g.panZoomStart(const Offset(200, 300));
      for (var i = 1; i <= 6; i++) {
        await g.panZoomUpdate(const Offset(200, 300), pan: Offset(0, 20.0 * i));
        await tester.pump(const Duration(milliseconds: 16));
      }
      await g.panZoomEnd();
      await tester.pumpAndSettle();
      expect(turns, [1]);
    });

    testWidgets('it fires with pan and zoom off', (tester) async {
      await show(tester, panZoom: false);
      await fling(tester, const Offset(200, 0));
      expect(turns, [1]);
    });
  });

  testWidgets('benchmark: 200 frames of a page where nothing moves', (
    tester,
  ) async {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: SizedBox(width: 400, height: 640, child: QvpPageView(page: p)),
      ),
    );
    double medianUs(int frames) {
      final (painter, size) = painterOf(tester);
      final times = <int>[];
      final sw = Stopwatch();
      for (var i = 0; i < frames; i++) {
        final rec = ui.PictureRecorder();
        final canvas = ui.Canvas(rec);
        sw
          ..reset()
          ..start();
        painter.paint(canvas, size);
        sw.stop();
        times.add(sw.elapsedMicroseconds);
        rec.endRecording().dispose();
      }
      times.sort();
      return times[times.length ~/ 2].toDouble();
    }

    medianUs(20); // warm up
    final plain = medianUs(200);
    // what a reader following a recitation sees between two steps
    p.highlight('2:255', const QvpHighlightStyle(mode: 'both'));
    p.mask(T.words([0, 1, 2]), 'block');
    await tester.pump();
    medianUs(20);
    final styled = medianUs(200);
    debugPrint(
      'QvpBenchmark {"page":42,"staticFrameMedianUs":$plain,'
      '"staticStyledFrameMedianUs":$styled}',
    );
    expect(plain.isFinite && styled.isFinite, isTrue);

    await tester.pumpWidget(const SizedBox());
    p.dispose();
  });

  // The small files of a mushaf join a set that pages already wear: page 42 in its border, page
  // 1 in the decorated frame, and page 42 again.
  testWidgets('a set takes a decorated frame while a view wears it', (
    tester,
  ) async {
    final files = [
      File('$repo/dist/pages/ornaments.qvo'),
      File('$repo/dist/pages/opening/opening-hafs-kfgqpc-1441.qvo'),
      File('$repo/dist/pages/001.qvp'),
    ];
    if (files.any((f) => !f.existsSync())) {
      markTestSkipped('needs ornaments.qvo, the opening frame and page 1');
      return;
    }
    final set = engine.loadOrnaments(files[0].readAsBytesSync());
    final turned = [engine.loadPage(File(pagePath).readAsBytesSync())];
    turned.add(engine.loadPage(files[2].readAsBytesSync()));
    final [many, first] = turned;
    const spec = QvpDressSpec(style: 'hafs-kfgqpc-1441');
    Future<int> shown(QvpPage p) async {
      expect(p.dress(set, spec), isNotNull);
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: Center(
            child: SizedBox(
              width: 400,
              height: 700,
              child: QvpPageView(page: p),
            ),
          ),
        ),
      );
      await tester.pump();
      expect(tester.takeException(), isNull);
      return p.dressDrawList().length;
    }

    final bordered = await shown(many);
    final ordinary = await shown(first);
    final count = set.count;
    set.add(files[1].readAsBytesSync());
    expect(set.count, count + 1);
    expect(set.list.last.kind, QvpOrnamentKind.openingFrame);
    final decorated = await shown(first);
    expect(decorated, isNot(ordinary));
    expect(await shown(many), bordered);
    set.add(files[1].readAsBytesSync());
    expect(set.count, count + 1);
    expect(() => set.add(Uint8List(8)), throwsFormatException);
    expect(set.count, count + 1);

    await tester.pumpWidget(const SizedBox());
    for (final p in turned) {
      p.dispose();
    }
    set.dispose();
  });

  // last: a view's clock is one for every view, and the cases above tick pages by hand
  testWidgets('a transition started before the view had the page still runs', (
    tester,
  ) async {
    final p = engine.loadPage(File(pagePath).readAsBytesSync());
    addTearDown(p.dispose);
    // as an app does: it styles the page it has just loaded, then hands it to the view
    p.style(Sel.path(0), '#1a73e8', transitionMs: 100);
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: QvpPageView(page: p),
      ),
    );
    await tester.pump();
    final state = tester.state<QvpPageViewState>(find.byType(QvpPageView));
    final until = DateTime.now().add(const Duration(seconds: 2));
    while (p.colorOf(0) != 0x1a73e8ff && DateTime.now().isBefore(until)) {
      await tester.runAsync(
        () => Future.delayed(const Duration(milliseconds: 20)),
      );
      await tester.pump(const Duration(milliseconds: 20));
    }
    expect(state.mounted, isTrue);
    expect(p.colorOf(0), 0x1a73e8ff);
    await tester.pumpWidget(const SizedBox());
  });
}
