// The ornament layer of a page view: the medallions, the bands, the border and the labels of a
// dressed page, behind its ink. The package does not export this file.
import 'dart:math' as math;
import 'dart:ui';

import 'engine.dart';
import 'ornament_paint.dart';

/// Puts [canvas] under placement [q] of layout [l] with no pan or zoom: page units in, layout
/// px out.
void placeInLayout(Canvas canvas, QvpLayout? l, QvpPlacement q) {
  final s = l?.scale ?? 1;
  canvas
    ..translate((l?.offsetX ?? 0) + q.dx * s, (l?.offsetY ?? 0) + q.dy * s)
    ..scale(s * q.kx, s * q.ky);
}

/// The ornament layer of one page view.
///
/// The layer is recorded once per dress revision, as a picture in layout px. The renderer goes
/// through every curve of a picture again in each frame, and a border holds several times the
/// curves of the page's ink. So a frame in motion draws an image of the layer, which is made
/// once for the scale. A frame at rest draws the curves, which stay sharp when something
/// outside the view scales it or captures it.
final class OrnamentLayer {
  Picture? _curves;
  int _revision = -1;

  /// The band of the layer that starts at [_top] in layout px, [_height] tall, at [_scale]
  /// device px for each layout px. Its corner is [_phase] inside the first pixel, which is
  /// where it was on the screen's own pixels.
  Image? _image;
  double _scale = 0, _top = 0, _height = 0;
  Offset _phase = Offset.zero;

  QvpView? _last;
  bool _wasMoving = false, _drewImage = false;

  static final Paint _imagePaint = Paint()..filterQuality = FilterQuality.low;

  /// True when the last frame drew the image.
  bool get drewImage => _drewImage;

  /// Draws the layer of [page] under [view], in a page view of [size]. [origin] is the corner of
  /// the page view on the screen in logical px, and [dpr] the device px for each of those.
  /// [isAnimating] says that more frames follow this one. [isScrolling] says that a list moves
  /// the page view, which makes no frame of its own.
  void draw(
    Canvas canvas,
    QvpPage page,
    QvpDressInfo info, {
    required QvpView view,
    required Size size,
    required double dpr,
    required Offset origin,
    required bool isAnimating,
    required bool isScrolling,
  }) {
    // The revision counts up on a new dress, on a layout that differs from the one before it
    // and on a new page ink, which is all the picture depends on. It starts again with each
    // page, so the layer belongs to one page of one view.
    if (_curves == null || _revision != info.revision) {
      _drop();
      _curves = _record(page);
      _revision = info.revision;
    }
    final last = _last;
    final isSteady = last == null || last.scale == view.scale;
    final isMoving =
        isAnimating ||
        !isSteady ||
        last != null &&
            (last.offsetX != view.offsetX || last.offsetY != view.offsetY);
    // a single jump draws the curves once, which costs less than an image of them
    final wantsImage = isScrolling || isMoving && _wasMoving;
    _last = view;
    _wasMoving = isMoving;
    _drewImage =
        wantsImage &&
        _drawImage(canvas, page, view, size, dpr, origin, isSteady);
    if (_drewImage) return;
    canvas
      ..save()
      ..translate(view.offsetX, view.offsetY)
      ..scale(view.scale)
      ..drawPicture(_curves!)
      ..restore();
  }

  static Picture _record(QvpPage page) {
    final recorder = PictureRecorder();
    final canvas = Canvas(recorder);
    final painter = OrnamentPainter();
    final l = page.currentLayout, places = page.layoutPlacements();
    // Each draw carries the placement its ink is drawn under, so it moves with its word or its
    // title under any layout. The border, the labels and their frames carry none.
    int? cur = -1;
    for (final d in page.dressDrawList()) {
      final at = d.placement;
      if (at != cur) {
        if (cur != -1) canvas.restore();
        canvas.save();
        final isPlaced = at != null && at < places.length;
        placeInLayout(canvas, l, isPlaced ? places[at] : QvpPlacement.identity);
        cur = at;
      }
      painter.draw(canvas, d);
    }
    if (cur != -1) canvas.restore();
    return recorder.endRecording();
  }

  /// Draws the image, made again when it does not show the screen or is the wrong size for a
  /// view that keeps its scale. False when the image would be larger than a texture should be.
  bool _drawImage(
    Canvas canvas,
    QvpPage page,
    QvpView view,
    Size size,
    double dpr,
    Offset origin,
    bool isSteady,
  ) {
    final l = page.currentLayout;
    if (l == null) return false;
    final scale = view.scale * dpr;
    final top = math.max(0.0, -view.offsetY / view.scale);
    final bottom = math.min(
      l.contentH,
      (size.height - view.offsetY) / view.scale,
    );
    final ratio = scale / _scale;
    final fits = isSteady ? ratio == 1 : ratio > 2 / 3 && ratio < 3 / 2;
    if (_image == null ||
        !fits ||
        top < _top - 0.5 ||
        bottom > _top + _height + 0.5) {
      if (!_makeImage(page, l, view, size, dpr, origin)) return false;
    }
    final k = scale / _scale;
    var at = _onScreen(view, dpr, origin) - _phase * k;
    // on the screen's own pixels, so the image is not resampled
    if (k == 1) at = Offset(at.dx.roundToDouble(), at.dy.roundToDouble());
    at -= origin * dpr;
    canvas
      ..save()
      ..scale(1 / dpr)
      ..translate(at.dx, at.dy)
      ..scale(k)
      ..drawImage(_image!, Offset.zero, _imagePaint)
      ..restore();
    return true;
  }

  /// Where the corner of the image is on the screen, in device px.
  Offset _onScreen(QvpView view, double dpr, Offset origin) =>
      (origin + Offset(view.offsetX, view.offsetY + _top * view.scale)) * dpr;

  bool _makeImage(
    QvpPage page,
    QvpLayout l,
    QvpView view,
    Size size,
    double dpr,
    Offset origin,
  ) {
    // Every device takes a texture of 4096 px and one as large as its screen. 8 million px,
    // or one screen when that is more, is the most the image may hold.
    final side = math.max(4096.0, size.longestSide * dpr + 8);
    final pixels = math.max(
      8e6,
      (size.width + 8) * (size.height + 8) * dpr * dpr,
    );
    final scale = view.scale * dpr, width = l.contentW * scale;
    // the engine counts the band as wide as the view, and the image is as wide as the page
    final band = page.layoutInkBand(
      view,
      size.width,
      size.height,
      maxHeight: side / dpr - 1,
      maxPixels: pixels / width * size.width / dpr,
    );
    _dropImage();
    _scale = scale;
    _top = band.top;
    _height = band.height;
    final at = _onScreen(view, dpr, origin);
    _phase = Offset(
      at.dx - at.dx.floorToDouble(),
      at.dy - at.dy.floorToDouble(),
    );
    final w = (width + _phase.dx).ceil();
    final h = (band.height * scale + _phase.dy).ceil();
    if (w < 1 || h < 1 || w > side || h > side || w * h > pixels) return false;
    final recorder = PictureRecorder();
    Canvas(recorder)
      ..translate(_phase.dx, _phase.dy)
      ..scale(scale)
      ..translate(0, -_top)
      ..drawPicture(_curves!);
    final picture = recorder.endRecording();
    _image = picture.toImageSync(w, h);
    picture.dispose();
    return true;
  }

  void _dropImage() {
    _image?.dispose();
    _image = null;
  }

  void _drop() {
    _dropImage();
    _curves?.dispose();
    _curves = null;
  }

  /// Lets the picture and the image go. The next [draw] starts afresh.
  void clear() {
    _drop();
    _last = null;
    _wasMoving = _drewImage = false;
  }
}
