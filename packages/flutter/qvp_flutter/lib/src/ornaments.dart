// QvpOrnaments — a loaded ornament set, and the paths its outlines are drawn with.
import 'engine.dart';
import 'ornament_paint.dart';

/// The ornaments of other mushafs and fonts, from `ornaments.qvo`: medallions, bands, borders,
/// margin frames and the letterings of the labels.
class QvpOrnaments {
  /// Wraps a set the backend has loaded. Apps call [QvpEngine.loadOrnaments] instead.
  QvpOrnaments.fromHandle(this.engine, this._backend, this._handle, this.list)
    : count = list.length;

  /// The engine that loaded the set.
  final QvpEngine engine;
  final QvpBackend _backend;
  OrnamentsHandle? _handle;

  /// The paths of the set's outlines, shared by every page and passage that wears it.
  final OrnamentPaths _paths = OrnamentPaths();

  /// How many ornaments the set holds.
  final int count;

  /// Every ornament of the set, in order.
  final List<QvpOrnament> list;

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
    final order = <String>[];
    final byStyle = <String, Map<QvpOrnamentKind, QvpOrnament>>{};
    final first = <String, QvpOrnament>{};
    for (final o in list) {
      if (o.kind == QvpOrnamentKind.lettering) continue;
      if (!byStyle.containsKey(o.style)) {
        order.add(o.style);
        byStyle[o.style] = {};
        first[o.style] = o;
      }
      byStyle[o.style]![o.kind] = o;
    }
    return [
      for (final s in order)
        QvpOrnamentStyle(
          style: s,
          riwayah: first[s]!.riwayah,
          lineage: first[s]!.lineage,
          ayahMark: byStyle[s]![QvpOrnamentKind.ayahMark],
          surahHeader: byStyle[s]![QvpOrnamentKind.surahHeader],
          pageFrame: byStyle[s]![QvpOrnamentKind.pageFrame],
          marginFrame: byStyle[s]![QvpOrnamentKind.marginFrame],
        ),
    ];
  }
}

/// The paths of [set]: what a page keeps while it wears the set, also after the set is freed.
/// The package does not export this.
OrnamentPaths ornamentPathsOf(QvpOrnaments set) => set._paths;
