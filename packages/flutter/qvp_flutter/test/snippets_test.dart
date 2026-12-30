// Compiles the Flutter samples the documents print, and shows the shortest page.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../snippets/flutter/page.dart';

void main() {
  testWidgets('the shortest page sample says why it shows no page', (tester) async {
    await tester.runAsync(() async {
      await tester.pumpWidget(const MaterialApp(home: MushafPage(asset: 'missing.qvp')));
      await Future<void>.delayed(const Duration(milliseconds: 100));
    });
    await tester.pump();
    expect(find.byType(CircularProgressIndicator), findsNothing);
    expect(find.byType(Text), findsOneWidget);
  });
}
