// The example's UI smoke test (docs/standards/TESTING.md): open a bundled page, tap a word,
// and check that the app highlights it. It runs on the host with the engine built for it.
//
// Library: $QVP_LIB, else <repo>/target/release/libqvp_ffi.so (cargo build -p qvp-ffi --release).
// Data: assets/qvp and assets/tajweed, from scripts/sync-example-data.sh flutter.
// Run in this directory: QVP_LIB=<repo>/target/release/libqvp_ffi.so flutter test
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:qvp_flutter/qvp_flutter.dart';
import 'package:qvp_flutter_example/main.dart';

/// Opens the app wide enough for the side panel, which lists every section, and returns the
/// first bundled page once the view shows it.
Future<QvpPage> openApp(WidgetTester tester) async {
  tester.view.physicalSize = const Size(1280, 900);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  // flutter_test draws every glyph as a square of the font size, which is wider than a
  // real font, so some rows of the side panel overflow in this test. The test ignores
  // those overflows and fails on every other error.
  final onError = FlutterError.onError;
  FlutterError.onError = (details) {
    if (!details.exceptionAsString().contains('A RenderFlex overflowed')) {
      onError?.call(details);
    }
  };
  addTearDown(() => FlutterError.onError = onError);

  // The bundle keeps the strings it loaded, as futures of the test that loaded them, and
  // such a future does not complete in a later test.
  rootBundle.clear();
  await tester.pumpWidget(const MushafApp());
  // The engine and the first bundled page load from the asset bundle, outside the fake clock.
  QvpPage? page;
  for (var i = 0; i < 250 && page == null; i++) {
    await tester.runAsync(
      () => Future.delayed(const Duration(milliseconds: 20)),
    );
    await tester.pump();
    final views = find.byType(QvpPageView);
    if (views.evaluate().isNotEmpty) {
      page = tester.widget<QvpPageView>(views).page;
    }
  }
  expect(page, isNotNull, reason: 'the example did not open a page');
  return page!;
}

/// The middle of the box of word [w], in global coordinates.
Offset wordCentre(WidgetTester tester, QvpPage p, int w) {
  final c = tester.state<QvpPageViewState>(find.byType(QvpPageView)).controller;
  final b = p.wordBoundsView(w);
  return tester.getTopLeft(find.byType(QvpPageView)) +
      Offset(
        (b.x0 + b.x1) / 2 * c.scale + c.offsetX,
        (b.y0 + b.y1) / 2 * c.scale + c.offsetY,
      );
}

void main() {
  testWidgets('open page 1, tap a word, and the app highlights it', (
    tester,
  ) async {
    final p = await openApp(tester);
    expect(p.highlightHandles(), isEmpty);

    // Tap the middle of a word in the middle of the page.
    final w = p.words.length ~/ 2;
    final at = wordCentre(tester, p, w);
    await tester.tapAt(at);
    // A single tap resolves once the double-tap timeout has passed; then the fade runs.
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pump(const Duration(milliseconds: 400));

    // One highlight, on the tapped word, with boxes to draw.
    final handles = p.highlightHandles();
    expect(handles, hasLength(1), reason: 'the tap made no highlight');
    expect(p.highlightWords(handles.single), [w]);
    expect(p.highlightBoxesView(), isNotEmpty);
    // The selection panel shows the word's key.
    expect(find.text(p.wordKey(w)), findsOneWidget);

    // A second tap on the same word clears the highlight, as on every platform.
    await tester.tapAt(at);
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pump(const Duration(milliseconds: 400));
    expect(find.text(p.wordKey(w)), findsNothing);
    expect(p.highlightHandles(), isEmpty);

    // Dispose the app, and with it the engine, inside the test.
    await tester.pumpWidget(const SizedBox());
  });

  // With a letter layer, a tap in letter mode adds one letter rule and "clear letters" takes
  // it away. Without one, the controls are disabled. The bundled data decides which case runs.
  testWidgets('the letter controls follow the letter layer', (tester) async {
    final p = await openApp(tester);
    final letters = find.byKey(const ValueKey('letters'));
    await tester.scrollUntilVisible(
      letters,
      300,
      // the side panel's list, which builds each section as it scrolls in
      scrollable: find
          .descendant(
            of: find.byKey(const ValueKey('panel')),
            matching: find.byType(Scrollable),
          )
          .first,
    );
    final target = find.byType(SegmentedButton<String>);
    if (!p.hasLetters()) {
      expect(find.text('no letter layer for this page'), findsOneWidget);
      expect(
        tester.widget<SegmentedButton<String>>(target).onSelectionChanged,
        isNull,
      );
    } else {
      expect(find.text('no letter layer for this page'), findsNothing);
      await tester.tap(find.text('letter'));
      await tester.pump();
      final before = p.styleHandles().length;
      await tester.tapAt(wordCentre(tester, p, p.words.length ~/ 2));
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pump(const Duration(milliseconds: 400));
      expect(p.styleHandles(), hasLength(before + 1));
      expect(
        p.highlightHandles(),
        isEmpty,
        reason: 'a letter tap is no word tap',
      );
      await tester.tap(find.text('clear letters'));
      await tester.pump(const Duration(milliseconds: 400));
      expect(p.styleHandles(), hasLength(before));
    }
    await tester.pumpWidget(const SizedBox());
  });

  // With the scheme bundled and a letter layer, the page opens coloured by tajweed under one
  // handle, and turning a legend entry off swaps it for one handle per class still on. Without
  // either, the panel says so. The bundled data decides which case runs.
  testWidgets('the tajweed panel follows the scheme and the letter layer', (
    tester,
  ) async {
    final p = await openApp(tester);
    final section = find.byKey(const ValueKey('tajweed'));
    await tester.scrollUntilVisible(
      section,
      300,
      scrollable: find
          .descendant(
            of: find.byKey(const ValueKey('panel')),
            matching: find.byType(Scrollable),
          )
          .first,
    );
    final toggle = find.descendant(
      of: section,
      matching: find.byType(FilterChip),
    );
    if (toggle.evaluate().isEmpty) {
      expect(
        find.textContaining('no tajweed scheme ('),
        findsOneWidget,
      );
    } else if (!p.hasLetters()) {
      expect(
        find.text('tajweed needs the letter layer, and this page has none'),
        findsOneWidget,
      );
    } else {
      final before = p.styleHandles().length;
      expect(before, greaterThan(0), reason: 'tajweed is on by default');
      final entry = toggle;
      // the first chip is the toggle; the second is the legend's first entry
      await tester.ensureVisible(entry.at(1));
      await tester.pump();
      await tester.tap(entry.at(1));
      await tester.pump(const Duration(milliseconds: 400));
      expect(p.styleHandles().length, isNot(before));
      await tester.ensureVisible(entry.at(0));
      await tester.pump();
      await tester.tap(entry.at(0));
      await tester.pump(const Duration(milliseconds: 400));
      expect(p.styleHandles(), hasLength(before - 1));
    }
    await tester.pumpWidget(const SizedBox());
  });

  // Features 0 and 14: each mushaf opens, and page 2 wears a page frame. A mushaf whose files
  // were not synced shows the sentence of the error instead of an empty page.
  testWidgets('both mushafs open, and page 2 is dressed', (tester) async {
    await openApp(tester);
    final state = tester.state(find.byType(ReaderPage)) as dynamic;
    for (final m in kMushafs) {
      await tester.runAsync(() => state.useMushaf(m) as Future<void>);
      await tester.runAsync(() => state.loadPage(2) as Future<void>);
      await tester.pump(const Duration(milliseconds: 400));
      if (state.pageError != null) {
        expect(find.byKey(const ValueKey('pageError')), findsOneWidget);
        expect(state.pageError as String, contains('002.qvp'));
        continue;
      }
      final page = tester.widget<QvpPageView>(find.byType(QvpPageView)).page;
      expect(state.n, 2);
      if (state.ornaments != null) {
        expect(page.dressInfo()?.pageFrame, isNotNull, reason: m);
      }
    }
    await tester.pumpWidget(const SizedBox());
  });
}
