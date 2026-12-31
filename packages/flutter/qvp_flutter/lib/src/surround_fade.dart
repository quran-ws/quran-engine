// The fade of what stands around the text of a dressed page. The package does not export this
// file.
import 'dart:ui' show Size;

import 'types.dart';

/// One frame of a [SurroundFade]: the surround's [alpha], the size of the text against its new
/// size ([grown]), the alpha of its [ink], and the size the surround is drawn at against the
/// size it had when the fade began. [comes] is true when the surround comes back; [began] on the
/// first frame.
typedef SurroundFrame = ({
  double alpha,
  double grown,
  double ink,
  double surroundScale,
  bool comes,
  bool began,
});

/// The fade of the border and the labels of a dressed page when the reader enlarges it past the
/// printed size or comes back to it. The surround goes, or comes back, while the text grows from
/// the size it had to its new one. It is interruptible: a turn back starts from where the fade
/// has got to. A view asks it once a frame.
final class SurroundFade {
  ({Object page, Size size, bool shown, bool reflowed, double unit})? _seen;
  double? _start;
  double _from = 0, _to = 0, _grow = 1;

  /// True while a fade begun is not over at [nowMs].
  bool running(double nowMs) =>
      _start != null && nowMs - _start! < QvpDefaults.surroundFadeMs;

  /// What this frame draws, or null when nothing fades. [shown]: the page has a surround in the
  /// layout in hand. [reflowed]: its text is enlarged. [unit]: the logical px of one page unit
  /// on the screen. [still]: the reader asked for reduced motion.
  SurroundFrame? frame({
    required Object page,
    required Size size,
    required bool shown,
    required bool reflowed,
    required double unit,
    required double nowMs,
    required bool still,
  }) {
    var began = false;
    final last = _seen;
    _seen = (
      page: page,
      size: size,
      shown: shown,
      reflowed: reflowed,
      unit: unit,
    );
    if (still ||
        last == null ||
        !identical(last.page, page) ||
        last.size != size) {
      _start = null;
    } else if (last.shown != shown && last.reflowed != reflowed) {
      final at = running(nowMs) ? _at(nowMs, false) : null;
      _from = at?.alpha ?? (last.shown ? 1 : 0);
      _to = shown ? 1 : 0;
      _grow = last.unit * (at?.grown ?? 1) / unit;
      _start = nowMs;
      began = true;
    }
    if (!running(nowMs)) {
      _start = null;
      return null;
    }
    return _at(nowMs, began);
  }

  SurroundFrame _at(double nowMs, bool began) {
    final t = ((nowMs - _start!) / QvpDefaults.surroundFadeMs)
        .clamp(0, 1)
        .toDouble();
    final p = 1 - (1 - t) * (1 - t);
    final grown = _grow + (1 - _grow) * p;
    return (
      alpha: _from + (_to - _from) * p,
      grown: grown,
      ink: QvpDefaults.surroundFadeInk + (1 - QvpDefaults.surroundFadeInk) * p,
      surroundScale: _to > 0.5 ? grown : grown / _grow,
      comes: _to > 0.5,
      began: began,
    );
  }
}
