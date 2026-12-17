// QvpTajweed — a loaded tajweed colour scheme: a printed mushaf's colours, by word and letter.
import 'dart:convert';

import 'engine.dart';

/// One class of a tajweed scheme: a rule the printed mushaf colours, such as a necessary madd.
class QvpTajweedClass {
  /// Makes a class. [QvpTajweed] makes these from the scheme's header.
  const QvpTajweedClass({
    required this.index,
    required this.id,
    required this.label,
    required this.color,
    required this.priority,
  });

  /// The class's index in [QvpTajweed.classes]: the `classIndex` of
  /// [QvpPage.styleTajweed] and the value of [QvpPage.tajweedClassAt].
  final int index;

  /// The class's id, such as `madd-lazim`.
  final String id;

  /// The class's name by language code: `ar`, and `en` and others when the scheme has them.
  final Map<String, String> label;

  /// The class's colour, 0xRRGGBBAA, as the engine reads it.
  final int color;

  /// The class's priority in the scheme.
  final int priority;
}

/// One entry of a scheme's legend: a colour as the printed mushaf explains it, and the classes
/// it covers.
class QvpTajweedLegendEntry {
  /// Makes an entry. [QvpTajweed] makes these from the scheme's header.
  const QvpTajweedLegendEntry({
    required this.label,
    required this.color,
    required this.classes,
  });

  /// The entry's text by language code: `ar`, and `en` and others when the scheme has them.
  final Map<String, String> label;

  /// The entry's colour, 0xRRGGBBAA.
  final int color;

  /// The indices of the classes the entry covers, in [QvpTajweed.classes].
  final List<int> classes;
}

/// A tajweed colour scheme (`<scheme>.qtd` of `@quran.ws/tajweed-schemes`), loaded by
/// [QvpEngine.loadTajweed]. One scheme serves every page. [QvpPage.styleTajweed] colours a
/// page that has its letter layer.
class QvpTajweed {
  /// Wraps a scheme the backend has loaded. Apps call [QvpEngine.loadTajweed] instead.
  QvpTajweed.fromHandle(this.engine, this._backend, TajweedHandle handle)
    : _handle = handle,
      headerJson = _backend.tajweedHeader(handle),
      classCount = _backend.tajweedClassCount(handle) {
    header = (jsonDecode(headerJson) as Map).cast<String, Object?>();
    final cls = (header['classes'] as List?) ?? const [];
    classes = List.unmodifiable([
      for (var i = 0; i < classCount; i++)
        QvpTajweedClass(
          index: i,
          id: i < cls.length ? ((cls[i] as Map)['id'] as String? ?? '') : '',
          label: i < cls.length ? _label((cls[i] as Map)['label']) : const {},
          color: _backend.tajweedClassColor(handle, i),
          priority: i < cls.length
              ? (((cls[i] as Map)['priority'] as num?)?.toInt() ?? 0)
              : 0,
        ),
    ]);
    legend = List.unmodifiable([
      for (final e in (header['legend'] as List?) ?? const [])
        QvpTajweedLegendEntry(
          label: _label((e as Map)['label']),
          color: e['color'] is String ? rgba(e['color'] as String) : 0,
          classes: List.unmodifiable([
            for (final c in (e['classes'] as List?) ?? const [])
              (c as num).toInt(),
          ]),
        ),
    ]);
  }

  static Map<String, String> _label(Object? v) => v is Map
      ? Map.unmodifiable({
          for (final MapEntry(:key, :value) in v.entries)
            if (value is String) key as String: value,
        })
      : const {};

  /// The engine that loaded the scheme.
  final QvpEngine engine;
  final QvpBackend _backend;
  TajweedHandle? _handle;

  /// The scheme's header as the engine writes it: `{format, scheme, name: {ar, en},
  /// shortName: {ar, en} (schemes 0.3 and later),
  /// riwayah, corpusVersion, printed, edition: {id, sha256}, classes: [{id, label, color,
  /// priority}], legend: [{label, color, classes}], missing: [{class, label, reason}]}`.
  final String headerJson;

  /// [headerJson], decoded.
  late final Map<String, Object?> header;

  /// How many classes the scheme has.
  final int classCount;

  /// Every class of the scheme, in index order.
  late final List<QvpTajweedClass> classes;

  /// The scheme's legend, in the order the printed mushaf gives it.
  late final List<QvpTajweedLegendEntry> legend;

  /// The scheme's id, such as `dar-al-maarifa`.
  String get scheme => header['scheme'] as String? ?? '';

  /// Throws a [StateError] once the scheme is disposed, in every build mode.
  TajweedHandle get handle =>
      _handle ?? (throw StateError('QvpTajweed is disposed'));

  /// True after [free] or [dispose].
  bool get isDisposed => _handle == null;

  /// The colour of class [index], 0xRRGGBBAA, or 0 when the scheme has no such class.
  int classColor(int index) => _backend.tajweedClassColor(handle, index);

  /// Frees backend scheme memory. A second call does nothing. A page coloured from the scheme
  /// keeps its colours.
  void free() {
    final h = _handle;
    if (h != null) {
      _handle = null;
      _backend.tajweedFree(h);
    }
  }

  /// The same as [free].
  void dispose() => free();
}
