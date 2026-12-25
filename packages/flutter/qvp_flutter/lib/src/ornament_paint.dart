// The paths of an ornament set's outlines, and how one entry of an ornament display list is
// painted. The package does not export this file.
import 'dart:typed_data';
import 'dart:ui';

import 'types.dart';

/// The paths of a set's outlines, each built the first time a draw names it. A number is one
/// outline for as long as the set is loaded, so a page turn builds no path.
final class OrnamentPaths {
  /// The most points the paths may hold together. A border has other outlines at other counts
  /// of repeats, so past the limit every path is dropped and the ones in use are built again.
  static const int limit = 1000000;

  final Map<int, Path> _paths = {};
  int _points = 0;

  /// How many paths are kept.
  int get length => _paths.length;

  /// The path of outline [number] under a fill rule. [outline] reads its ops and points, as
  /// `qvp_dress_outline` lists them, and is called only when the path is not kept.
  Path path(
    int number, {
    required bool evenOdd,
    required (Uint8List, Float32List) Function() outline,
  }) {
    // one outline can be filled under both rules, and a Path holds its rule
    final key = number * 2 + (evenOdd ? 1 : 0);
    final kept = _paths[key];
    if (kept != null) return kept;
    final (ops, pts) = outline();
    final path = Path()
      ..fillType = evenOdd ? PathFillType.evenOdd : PathFillType.nonZero;
    decodeQvpPath(path, ops, 0, ops.length, pts, 0);
    if (_points + pts.length ~/ 2 > limit) {
      _paths.clear();
      _points = 0;
    }
    _points += pts.length ~/ 2;
    return _paths[key] = path;
  }
}

/// The draws of an ornament display list, from the engine's records: [draws] holds 14 numbers
/// for each (`QvpOrnamentDraw`) and [stops] 2 (`QvpGradientStop`), copied out of the engine's
/// memory, and [outline] reads the outline a number names.
List<QvpDressDraw> ornamentDraws(
  Uint32List draws,
  Uint32List stops,
  OrnamentPaths paths,
  (Uint8List, Float32List) Function(int number) outline,
) {
  final f = draws.buffer.asFloat32List(draws.offsetInBytes, draws.length);
  final sf = stops.buffer.asFloat32List(stops.offsetInBytes, stops.length);
  // the flowers of a border share their stops
  final gradients = <(int, int, bool), QvpOrnamentGradient>{};
  return List<QvpDressDraw>.generate(draws.length ~/ 14, (i) {
    final o = i * 14;
    final flags = draws[o + 2], first = draws[o + 6], count = draws[o + 7];
    final evenOdd = flags & 0x100 != 0, radial = flags & 0x1000 != 0;
    final placement = draws[o + 5];
    return QvpDressDraw(
      path: paths.path(
        draws[o],
        evenOdd: evenOdd,
        outline: () => outline(draws[o]),
      ),
      transform: Float64List(16)
        ..[0] = f[o + 8]
        ..[1] = f[o + 9]
        ..[4] = f[o + 10]
        ..[5] = f[o + 11]
        ..[10] = 1
        ..[12] = f[o + 12]
        ..[13] = f[o + 13]
        ..[15] = 1,
      color: draws[o + 1],
      gradient: count == 0
          ? null
          : gradients.putIfAbsent(
              (first, count, radial),
              () => QvpOrnamentGradient(
                radial: radial,
                stops: [
                  for (var k = first; k < first + count; k++)
                    (offset: sf[k * 2], color: stops[k * 2 + 1]),
                ],
              ),
            ),
      kind: QvpOrnamentKind
          .values[(flags & 0xff).clamp(0, QvpOrnamentKind.values.length - 1)],
      evenOdd: evenOdd,
      stroke: flags & 0x200 != 0,
      strokeWidth: f[o + 3],
      mitre: flags & 0x400 != 0,
      part: draws[o + 4],
      placement: placement == 0xffffffff ? null : placement,
    );
  }, growable: false);
}

/// Paints the entries of an ornament display list. One painter serves a whole list, so the
/// draws that share a gradient share its shader.
final class OrnamentPainter {
  final Paint _paint = Paint()..isAntiAlias = true;
  final Map<QvpOrnamentGradient, Shader> _shaders = {};

  /// Draws [d] on [canvas], which is already under the draw's placement: its units are the
  /// page's.
  void draw(Canvas canvas, QvpDressDraw d) {
    final gradient = d.gradient;
    _paint
      ..style = d.stroke ? PaintingStyle.stroke : PaintingStyle.fill
      ..shader = gradient == null
          ? null
          : _shaders.putIfAbsent(gradient, gradient.toShader)
      ..color = gradient == null
          ? QvpColor.toColor(d.color)
          : const Color(0xff000000);
    if (d.stroke) {
      _paint
        ..strokeWidth = d.strokeWidth
        ..strokeCap = StrokeCap.round
        ..strokeJoin = d.mitre ? StrokeJoin.miter : StrokeJoin.round
        ..strokeMiterLimit = 8;
    }
    canvas
      ..save()
      ..transform(d.transform)
      ..drawPath(d.path, _paint)
      ..restore();
  }
}
