// QvpOrnaments — a loaded ornament set, and the paths its outlines are drawn with.
import 'dart:typed_data';

import 'engine.dart';
import 'ornament_paint.dart';

/// The ornaments of other mushafs and fonts, from `ornaments.qvo`: medallions, bands, borders,
/// margin frames and the letterings of the labels.
class QvpOrnaments {
  /// Wraps a set the backend has loaded. Apps call [QvpEngine.loadOrnaments] instead.
  QvpOrnaments.fromHandle(this.engine, this._backend, this._handle, this._list);

  /// The engine that loaded the set.
  final QvpEngine engine;
  final QvpBackend _backend;
  OrnamentsHandle? _handle;

  /// The paths of the set's outlines, shared by every page and passage that wears it.
  final OrnamentPaths _paths = OrnamentPaths();

  List<QvpOrnament> _list;

  /// How many ornaments the set holds.
  int get count => _list.length;

  /// Every ornament of the set, in order.
  List<QvpOrnament> get list => _list;

  /// Adds the ornaments of another file, at any time: the small files of a mushaf, one kind each,
  /// or a style's `opening-<style>.qvo`, the decorated frame of its pages 1 and 2. An ornament the
  /// set has already is left as it is, and no index changes. A page that wears the set keeps its
  /// look until it is dressed again. Call it from the isolate that loaded the set. Throws a
  /// [FormatException] when the bytes are refused; the set then stays as it was.
  void add(Uint8List bytes) => _list = _backend.ornamentsAdd(handle, bytes);

  /// Throws a [StateError] once the set is disposed, in every build mode.
  OrnamentsHandle get handle =>
      _handle ?? (throw StateError('QvpOrnaments is disposed'));

  /// True after [free] or [dispose].
  bool get isDisposed => _handle == null;

  /// Frees backend set memory. A second call does nothing. A page or a passage dressed from
  /// the set keeps its dress.
  void free() {
    final h = _handle;
    if (h != null) {
      _handle = null;
      _backend.ornamentsFree(h);
    }
  }

  /// The same as [free].
  void dispose() => free();

  /// The ornament of [kind] in [style], or null.
  QvpOrnament? find(QvpOrnamentKind kind, String style) {
    final i = _backend.ornamentFind(handle, kind.index, style);
    return i < 0 || i >= list.length ? null : list[i];
  }

  /// The ornaments of one kind.
  List<QvpOrnament> ofKind(QvpOrnamentKind kind) => [
    for (final o in list)
      if (o.kind == kind) o,
  ];

  /// Every style in the set, with the ornament it has of each kind. The letterings are no part
  /// of a style: [ofKind] lists them.
  List<QvpOrnamentStyle> styles() {
    QvpOrnament? of(int i) => i == qvpNone ? null : list[i];
    return [
      for (final s in _backend.ornamentStyles(handle))
        QvpOrnamentStyle(
          style: s.style,
          riwayah: s.riwayah,
          lineage: QvpLineage.values[s.lineage],
          ayahMark: of(s.ornaments[0]),
          surahHeader: of(s.ornaments[1]),
          pageFrame: of(s.ornaments[2]),
          marginFrame: of(s.ornaments[3]),
        ),
    ];
  }
}

/// The paths of [set]: what a page keeps while it wears the set, also after the set is freed.
/// The package does not export this.
OrnamentPaths ornamentPathsOf(QvpOrnaments set) => set._paths;
