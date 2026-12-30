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
