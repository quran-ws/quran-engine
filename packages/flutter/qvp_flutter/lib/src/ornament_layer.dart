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
/// curves of the page's ink. So a frame in motion draws an image of what the screen shows and
/// some of the layer around it, which serves until the reader leaves it. A frame at rest draws
/// the curves, which stay sharp when something outside the view scales it or captures it.
final class OrnamentLayer {
  Picture? _curves;
  int _revision = -1;

  /// Whether the picture holds the border and the labels: during a fade they are drawn on their
  /// own.
  bool _withSurround = true;

  /// The [_part] of the layer, in layout px, at [_scale] device px for each of those. Its corner
  /// is [_phase] inside the first pixel, which is where it was on the screen's own pixels.
  Image? _image;
  Rect _part = Rect.zero;
  double _scale = 0;
  Offset _phase = Offset.zero;

  QvpView? _last;
  bool _wasMoving = false, _drewImage = false;

  static final Paint _imagePaint = Paint()..filterQuality = FilterQuality.low;

  /// True when the last frame drew the image.
  bool get drewImage => _drewImage;

  /// How many images this layer has made.
  int imageCount = 0;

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
    bool withSurround = true,
  }) {
    // The revision counts up on a new dress, on a layout that differs from the one before it
    // and on a new page ink, which is all the picture depends on. It starts again with each
    // page, so the layer belongs to one page of one view.
    if (_curves == null ||
        _revision != info.revision ||
        _withSurround != withSurround) {
      _drop();
      _curves = _record(page, withSurround);
      _revision = info.revision;
      _withSurround = withSurround;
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

  /// The border and the labels of [page] alone, in layout px, or null when it has none.
  static Picture? surroundOf(QvpPage page) {
    final draws = [
      for (final d in page.dressDrawList())
        if (d.placement == null) d,
    ];
    if (draws.isEmpty) return null;
    final recorder = PictureRecorder();
    final canvas = Canvas(recorder);
    final painter = OrnamentPainter();
    placeInLayout(canvas, page.currentLayout, QvpPlacement.identity);
    for (final d in draws) {
      painter.draw(canvas, d);
    }
    return recorder.endRecording();
  }

  static Picture _record(QvpPage page, bool withSurround) {
    final recorder = PictureRecorder();
    final canvas = Canvas(recorder);
    final painter = OrnamentPainter();
    final l = page.currentLayout, places = page.layoutPlacements();
    // Each draw carries the placement its ink is drawn under, so it moves with its word or its
    // title under any layout. The border, the labels and their frames carry none.
    int? cur = -1;
    for (final d in page.dressDrawList()) {
      final at = d.placement;
      if (at == null && !withSurround) continue;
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
  /// view that keeps its scale. False when no image is worth making.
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
    if (l == null || !(view.scale > 0)) return false;
    // what the view shows of the layer, in layout px
    final seen = Rect.fromLTWH(
      -view.offsetX / view.scale,
      -view.offsetY / view.scale,
      size.width / view.scale,
      size.height / view.scale,
    ).intersect(Rect.fromLTWH(0, 0, l.contentW, l.contentH));
    if (seen.isEmpty) return false;
    final scale = view.scale * dpr, ratio = scale / _scale;
    final fits = isSteady ? ratio == 1 : ratio > 2 / 3 && ratio < 3 / 2;
    // half a pixel of the screen for the rounding in the engine's numbers
    final slack = 0.5 / scale;
    if (_image == null ||
        !fits ||
        seen.left < _part.left - slack ||
        seen.right > _part.right + slack ||
        seen.top < _part.top - slack ||
        seen.bottom > _part.bottom + slack) {
      if (!_makeImage(page, l, view, seen, size, dpr, origin)) return false;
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
      (origin +
          Offset(view.offsetX, view.offsetY) +
          _part.topLeft * view.scale) *
      dpr;

  /// Makes the image: the rows of the engine's band, and the whole width of the page or, on a
  /// page magnified past that, a window around what is [seen].
  bool _makeImage(
    QvpPage page,
    QvpLayout l,
    QvpView view,
    Rect seen,
    Size size,
    double dpr,
    Offset origin,
  ) {
    _dropImage();
    // Every device takes a texture of 4096 px and one as large as its screen. 8 million px,
    // or one screen when that is more, is the most the image may hold.
    final screen = size * dpr, area = screen.width * screen.height;
    final side = math.max(4096.0, screen.longestSide + 8);
    final pixels = math.max(8e6, (screen.width + 8) * (screen.height + 8));
    final scale = view.scale * dpr, whole = l.contentW * scale;
    final window = math.min(screen.width * math.sqrt(pixels / area), side - 2);
    final width = math.min(whole, window);
    // The engine counts the band as wide as the view. A side that starts and ends inside a
    // pixel is up to two pixels longer in whole ones.
    final band = page.layoutInkBand(
      view,
      size.width,
      size.height,
      maxHeight: side / dpr - 1,
      maxPixels: (pixels / (width + 2) - 2) / dpr * size.width,
    );
    // Making an image takes longer than drawing the curves. With less than a quarter of a
    // screen to spare, a pan would leave it after a few frames.
    if (width < whole && width < screen.width * 1.25 ||
        band.height < l.contentH &&
            band.height * scale < screen.height * 1.25) {
      return false;
    }
    // whole pixels from the edge of the page, so an edge in the image falls as on the screen
    final left = clampDouble(
      (seen.center.dx * scale - width / 2).floorToDouble(),
      0,
      (whole - width).ceilToDouble(),
    );
    _part = Rect.fromLTWH(left / scale, band.top, width / scale, band.height);
    _scale = scale;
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
      ..translate(-_part.left, -_part.top)
      ..drawPicture(_curves!);
    final picture = recorder.endRecording();
    _image = picture.toImageSync(w, h);
    imageCount++;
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
