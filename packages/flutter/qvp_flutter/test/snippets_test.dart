// Compiles the Flutter samples the documents print, and shows the shortest page.
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:qvp_flutter/qvp_flutter.dart';

import '../../../../snippets/flutter/page.dart';

void main() {
  testWidgets('the shortest page sample says why it shows no page', (
    tester,
  ) async {
    await tester.runAsync(() async {
      await tester.pumpWidget(
        const MaterialApp(home: MushafPage(asset: 'missing.qvp')),
      );
      await Future<void>.delayed(const Duration(milliseconds: 100));
    });
    await tester.pump();
    expect(find.byType(CircularProgressIndicator), findsNothing);
    expect(find.byType(Text), findsOneWidget);
  });

  final root = Platform.environment['QVP_REPO'] ?? '../../..';
  final file = File('$root/dist/pages/042.qvp');
  final library =
      Platform.environment['QVP_LIB'] ??
      '$root/target/release/${Platform.isMacOS ? 'libqvp_ffi.dylib' : 'libqvp_ffi.so'}';

  testWidgets('the search, copy, undress, hide, colour and highlight samples', (
    tester,
  ) async {
    String? copied;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (call) async {
        if (call.method == 'Clipboard.setData') {
          copied = (call.arguments as Map)['text'] as String;
        }
        return null;
      },
    );
    final page = QvpEngine.open(path: library).loadPage(file.readAsBytesSync());
    addTearDown(page.free);

    final marks = searchPage(page);
    expect(marks, isNotEmpty);
    final word = page.search('الله').first.word;
    final text = await copyAyah(page, word, word);
    expect(copied, text);
    expect(text, contains('2:2'));
    undressPage(page);
    hideSelector(page);
    highlightAyah(page);
    await tester.pumpWidget(MaterialApp(home: colouredPage(page)));
    expect(find.byType(QvpPageView), findsOneWidget);
    await tester.pumpWidget(const SizedBox());
    await tester.runAsync(() async {
      final card = await passageCard(page);
      expect(card.height, greaterThan(0));
      final (png, svg) = await exportAyah(page, card);
      expect(png!.lengthInBytes, greaterThan(0));
      expect(svg, startsWith('<svg'));
    });
  }, skip: !file.existsSync());
}
