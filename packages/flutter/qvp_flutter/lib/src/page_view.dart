// QvpPageView — the Flutter host renderer for a QvpPage.
//
// Draw order per frame (same as web/qvp.js CanvasRenderer):
//   ornament layer (ornament_layer.dart) → highlight bands → cached base ink → styled paths →
//   mask boxes
// The engine decides everything (layout, hit-testing, colours, boxes); this
// widget only converts geometry into ui.Path objects once, caches the
// unstyled ink as a recorded ui.Picture in layout units, and forwards gestures
// to the engine's hit test / selection.
import 'dart:collection';
import 'dart:math' as math;
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/foundation.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import 'engine.dart';
import 'ornament_layer.dart';
import 'ornament_paint.dart';
import 'surround_fade.dart';
import 'page.dart' show pageClock, pageHasLetters;
import 'styled_draws.dart';

/// Layout parameters of [QvpPageView] (viewport size is taken from the widget's constraints).
/// Spacing only opens up: `lineSpacing` < 1 is clamped by the engine.
@immutable
class QvpViewLayout {
  /// The defaults are those of every platform's view: no margins, no width cap and the printed
  /// line spacing.
  const QvpViewLayout({
    this.padTop = 0,
    this.padBottom = 0,
    this.padSide = 0,
    this.maxAspectSlack = 0,
    this.lineSpacing = 1,
    this.fillHeight = false,
    this.gridLines = 0,
    this.surahHeaderFrames = true,
    this.keepSurround = false,
  });

  /// [padTop], [padBottom] and [padSide] are the space around the page in viewport px;
  /// [padSide] goes on the left and on the right. [lineSpacing] multiplies the printed spacing.
  final double padTop, padBottom, padSide, lineSpacing;

  /// How much wider than the printed page's shape the content may be, as a factor;
  /// [QvpDefaults.aspectSlack] is the usual cap and 0 is none.
  final double maxAspectSlack;

  /// [fillHeight] opens the line spacing until the page fills the padded height.
  /// [surahHeaderFrames] draws the print's own frames around surah names; a reflowed page has none.
  final bool fillHeight, surahHeaderFrames;

  /// Keep a dressed page's border and labels when the reader enlarges it. By default an enlarged
  /// page leaves them out, fading as the text grows, and the text takes the whole width.
  final bool keepSurround;

  /// The grid to lay the page out inside, in lines; 0 is the page's own ([QvpPage.grid]).
  final int gridLines;

  /// This layout with the given fields changed.
  QvpViewLayout copyWith({
    double? padTop,
    double? padBottom,
    double? padSide,
    double? lineSpacing,
    bool? fillHeight,
    int? gridLines,
    bool? surahHeaderFrames,
    double? maxAspectSlack,
    bool? keepSurround,
  }) => QvpViewLayout(
    padTop: padTop ?? this.padTop,
    padBottom: padBottom ?? this.padBottom,
    padSide: padSide ?? this.padSide,
    lineSpacing: lineSpacing ?? this.lineSpacing,
    fillHeight: fillHeight ?? this.fillHeight,
    gridLines: gridLines ?? this.gridLines,
    surahHeaderFrames: surahHeaderFrames ?? this.surahHeaderFrames,
    maxAspectSlack: maxAspectSlack ?? this.maxAspectSlack,
    keepSurround: keepSurround ?? this.keepSurround,
  );

  /// The engine spec for a viewport of [viewportW] by [viewportH] px.
  QvpLayoutSpec toSpec(double viewportW, double viewportH) => QvpLayoutSpec(
    viewportW: viewportW,
    viewportH: viewportH,
    padTop: padTop,
    padBottom: padBottom,
    padLeft: padSide,
    padRight: padSide,
    lineSpacing: lineSpacing,
    fillHeight: fillHeight,
    gridLines: gridLines,
    maxAspectSlack: maxAspectSlack,
    surahHeaderFrames: surahHeaderFrames,
    keepSurround: keepSurround,
  );

  @override
  bool operator ==(Object other) =>
      other is QvpViewLayout &&
      other.padTop == padTop &&
      other.padBottom == padBottom &&
      other.padSide == padSide &&
      other.lineSpacing == lineSpacing &&
      other.fillHeight == fillHeight &&
      other.gridLines == gridLines &&
      other.surahHeaderFrames == surahHeaderFrames &&
      other.maxAspectSlack == maxAspectSlack &&
      other.keepSurround == keepSurround;

  @override
  int get hashCode => Object.hash(
    padTop,
    padBottom,
    padSide,
    lineSpacing,
    fillHeight,
    gridLines,
    surahHeaderFrames,
    maxAspectSlack,
    keepSurround,
  );
}

/// Pan / zoom on top of the engine layout. `view px = offsetX + layout px * scale`. The
/// arithmetic is the engine's: [zoomBy], [panBy] and [toView] call it through the view that
/// holds the controller. [zoomBy] and [panBy] keep working with the engine of the last view
/// after that view is gone. [toView] needs a view that holds the controller now, and throws a
/// [StateError] without one. Before any [QvpPageView] has taken the controller, all three throw.
class QvpViewController extends ChangeNotifier {
  /// The reader's zoom and pan: a layout point `p` draws at `offset + scale · p`. Set them
  /// with [set], which notifies the view.
  double scale = 1, offsetX = 0, offsetY = 0;
  bool _fitRequested = true;

  /// Size of the last laid-out viewport (logical px).
  Size viewport = Size.zero;

  /// The view that holds this controller now. A host may hand one controller to a new view
  /// before the old one is disposed, so only the view that holds it can let it go.
  QvpPageViewState? _holder;

  /// The engine of the last view that held this controller. It outlives the view, so
  /// [zoomBy] and [panBy] keep working after the view is gone.
  QvpEngine? _engine;

  void _attach(QvpPageViewState view) {
    _holder = view;
    _engine = view.page.engine;
  }

  void _detach(QvpPageViewState view) {
    if (identical(_holder, view)) _holder = null;
  }

  QvpEngine get _attachedEngine =>
      _engine ??
      (throw StateError(
        'QvpViewController: give it to a QvpPageView before zooming or panning',
      ));

  /// The reader's pan and zoom as the engine has it.
  QvpView get view => QvpView(scale: scale, offsetX: offsetX, offsetY: offsetY);

  /// Sets the fields given and notifies the views that use this controller.
  void set({double? scale, double? offsetX, double? offsetY}) {
    this.scale = scale ?? this.scale;
    this.offsetX = offsetX ?? this.offsetX;
    this.offsetY = offsetY ?? this.offsetY;
    notifyListeners();
  }

  void _setView(QvpView v) =>
      set(scale: v.scale, offsetX: v.offsetX, offsetY: v.offsetY);

  /// Repaints views using this controller.
  void refresh() => notifyListeners();

  /// Fits the page into the viewport on the next frame.
  void fit() {
    _fitRequested = true;
    notifyListeners();
  }

  /// Zooms by [factor] around a point in widget coordinates (default: center), with the scale
  /// held between [min] and [max]. The engine computes the view. [min] defaults to the scale
  /// the page is fitted at and [max] to [QvpPageView.maxZoom], as a magnifying pinch has them.
  /// Without a view that holds the controller, both default to 0, the engine's own limits.
  void zoomBy(double factor, {Offset? around, double? min, double? max}) {
    final c = around ?? Offset(viewport.width / 2, viewport.height / 2);
    final holder = _holder;
    _setView(
      _attachedEngine.viewZoomAbout(
        view,
        c.dx,
        c.dy,
        factor,
        min: min ?? holder?._fitScale ?? 0,
        max: max ?? holder?.widget.maxZoom ?? 0,
      ),
    );
  }

  /// Pans the view by [delta] in widget coordinates.
  void panBy(Offset delta) =>
      _setView(_attachedEngine.viewPan(view, delta.dx, delta.dy));

  /// Resets scale and offset to identity and requests fit.
  void reset() {
    scale = 1.0;
    offsetX = 0;
    offsetY = 0;
    fit();
  }

  /// Widget coordinates → layout viewport px (what the engine's `*View` calls take). Throws a
  /// [StateError] when no view holds the controller.
  Offset toView(Offset local) {
    final page = _holder?.page;
    if (page == null || page.isDisposed) {
      throw StateError(
        'QvpViewController: toView needs a QvpPageView that holds the controller',
      );
    }
    final q = page.viewToLayout(view, local.dx, local.dy);
    return Offset(q.x, q.y);
  }
}

/// A tap on a word: the word itself, as on Android and iOS, and the gap-aware
/// hit that found it. The index is `word.index`.
typedef QvpWordTapCallback = void Function(QvpWordInfo word, QvpHit hit);

/// A tap on a decoration (ayah mark, surah banner, …) that is not a word, and
/// the hit that found it: line / distance / isExact, as for a word.
typedef QvpDecorationTapCallback = void Function(
  QvpDecorationInfo decoration,
  QvpHit hit,
);

/// Renders a [QvpPage] with the engine's layout, animated highlights, masks,
/// styled paths, tap / long-press selection and pinch / pan.
class QvpPageView extends StatefulWidget {
  /// Shows [page]. Every other argument has a default.
  const QvpPageView({
    super.key,
    required this.page,
    this.layout = const QvpViewLayout(),
    this.paper,
    this.defaultInk,
    this.controller,
    this.onWordTap,
    this.onDecorationTap,
    this.onEmptyTap,
    this.onSelectionChanged,
    this.onSwipe,
    this.hitMaxDistance = QvpDefaults.tapDistance,
    this.selectionEnabled = true,
    this.panZoomEnabled = true,
    this.selectionBand = QvpDefaults.selectionBand,
    this.paperShadow = false,
    this.maxZoom = QvpDefaults.maxZoom,
    this.onZoomChanged,
    this.labelLanguage = QvpLanguage.english,
  });

  /// The page to draw. The view lays it out, ticks it and draws it; it does not free it.
  final QvpPage page;

  /// The padding, spacing and grid the view lays the page out with.
  final QvpViewLayout layout;

  /// The size the reader is at changed: a pinch committed, or a step was asked for. The page
  /// reflows as they zoom, so this is where a host redraws its own furniture.
  final void Function(QvpZoom)? onZoomChanged;

  /// The language of the label a screen reader reads for the page.
  final QvpLanguage labelLanguage;

  /// Paper colour behind the ink (null = transparent).
  final Color? paper;

  /// Default ink; applied to the page with `setDefaultColor` when it changes. Anything [rgba] accepts.
  final Object? defaultInk;

  /// The pan and zoom to share with the host. Null gives the view a controller of its own.
  final QvpViewController? controller;

  /// Tap on a word (gap-aware), with the word and its hit.
  final QvpWordTapCallback? onWordTap;

  /// Tap on a decoration that is not a word, with the decoration and its hit.
  final QvpDecorationTapCallback? onDecorationTap;

  /// Tap that hits neither a word nor a decoration.
  final VoidCallback? onEmptyTap;

  /// Whole-word selection changed through long-press-drag (empty list = cleared).
  final void Function(List<int> words)? onSelectionChanged;

  /// A sideways swipe with one finger, in pages: +1 the page after this one, -1 the page
  /// before it. The muṣḥaf's own order, so a host adds it to the page it is on. A magnified
  /// page pans instead. It also fires when [panZoomEnabled] is false.
  final void Function(int pages)? onSwipe;

  /// Max distance (page units) for the gap-aware tap.
  final double hitMaxDistance;

  /// [selectionEnabled] turns on long-press-drag selection, [panZoomEnabled] the pinch, pan
  /// and double-tap fit, and [paperShadow] a shadow under the paper.
  final bool selectionEnabled, panZoomEnabled, paperShadow;

  /// Band colour of the drag selection (0xRRGGBBAA), drawn in [QvpLayer.selection].
  final int selectionBand;

  /// How far the magnifying glass may go: the ceiling the pinch is clamped to under
  /// [QvpZoomMode.magnify], [QvpDefaults.maxZoom] unless the host lowers it. A host that draws
  /// its own furniture beside the ink and scales it with the glass says here what that
  /// furniture can survive. A ceiling under the fitted page is the fitted page, since a pinch
  /// never shrinks the page inside the screen. 0 or below is the engine's own ceiling.
  final double maxZoom;

  /// Pre-records base ink into the global picture cache so page turns are instant. Lay out and
  /// dress the page first: a dressed page reads what its ornament layer draws too.
  static void prepare(
    QvpPage page, {
    double scale = 1.0,
    double dpr = 1.0,
    Color? inkColor,
    bool surahHeaderFrames = true,
  }) {
    _InkCache.prepare(
      page,
      inkColor: inkColor,
      surahHeaderFrames: surahHeaderFrames,
    );
  }

  @override
  State<QvpPageView> createState() => QvpPageViewState();
}

/// The state of a [QvpPageView]. Reach it with a `GlobalKey` to read the zoom, the render
/// [QvpPageViewStats.stats] or the clock the view ticks the page with.
class QvpPageViewState extends State<QvpPageView>
    with SingleTickerProviderStateMixin {
  late QvpViewController _ctl;
  late final Ticker _ticker;
  // One clock for every view: a page stamps a transition with the time of its last tick, and it
  // can be shown again in another view.
  static final Stopwatch _clock = Stopwatch()..start();
  final ValueNotifier<int> _frame = ValueNotifier(0);
  final _InkCache _cache = _InkCache();
  Size _size = Size.zero;
  QvpViewLayout? _laidOut;

  /// The fade of the surround of an enlarged page: the one shown last and the one the fade in
  /// hand draws, each with the view it stood in. [_still] is the reader's reduced motion.
  final SurroundFade _fade = SurroundFade();
  ({ui.Picture? picture, QvpView view}) _surround = (
    picture: null,
    view: const QvpView(),
  );
  ({ui.Picture? picture, QvpView view}) _fading = (
    picture: null,
    view: const QvpView(),
  );
  int _surroundRevision = -1;
  bool _still = false;

  /// What this frame of a fade draws, or null when nothing fades.
  SurroundFrame? _surroundFrame(Size size, QvpDressInfo? info) {
    final l = page.currentLayout;
    if (l == null) return null;
    var picture = _surround.picture;
    if (info == null) {
      picture = null;
      _surroundRevision = -1;
    } else if (info.revision != _surroundRevision || picture == null) {
      // the fade in hand may still draw the one before, so it is not disposed here
      picture = OrnamentLayer.surroundOf(page);
      _surroundRevision = info.revision;
    }
    final now = (picture: picture, view: _ctl.view);
    final frame = _fade.frame(
      page: page,
      size: size,
      shown: picture != null,
      reflowed: l.reflowed,
      unit: _ctl.scale * l.scale,
      nowMs:
          SchedulerBinding.instance.currentSystemFrameTimeStamp.inMicroseconds /
          1000,
      still: _still,
    );
    if (frame != null && frame.began) {
      _fading = frame.comes ? now : _surround;
    }
    _surround = now;
    return frame;
  }

  int _selAnchor = -1;

  /// The band colour the page in hand was given, or null before the first selection on it.
  int? _bandColor;

  /// The words [QvpPageView.onSelectionChanged] was last told of.
  List<int> _told = const [];
  bool _selecting = false;

  /// The layout the view was last fitted to, or went on with after a zoom.
  QvpLayout? _fitted;

  /// The view the engine works from in a pinch, and where the fingers went down. The view is
  /// the one the pinch began on, and under the reflowing controls the one the last frame
  /// returned, before the drift.
  QvpView _gView = const QvpView();
  Offset _gFocal = Offset.zero;

  /// Where the reader's zoom control stands, and where it stood when a pinch began.
  QvpZoom _zoom = const QvpZoom();
  QvpZoom _gZoom = const QvpZoom();

  /// The scale the page was last fitted at: the floor of a magnifying pinch.
  double _fitScale = 1;

  /// The controller in use: the widget's own, or the one the view made.
  QvpViewController get controller => _ctl;

  /// The page the widget shows.
  QvpPage get page => widget.page;

  /// How far the glass is over the fitted page: the view scale over the fitted scale, 1 at rest
  /// and in every mode but [QvpZoomMode.magnify]. A host overlay divides this out of the view
  /// transform to draw its furniture once and let the glass scale that one raster.
  double get peekScale => _fitScale > 0 ? _ctl.scale / _fitScale : 1;

  /// True while the engine is animating.
  bool get animating => _ticker.isActive;

  @override
  void initState() {
    super.initState();
    _ctl = widget.controller ?? QvpViewController();
    _ticker = createTicker(_onTick);
    _attachPage();
    _applyInk();
  }

  void _attachPage() {
    widget.page.addListener(_onPageChanged);
    _ctl._attach(this);
    _cache.attach(widget.page);
    _bandColor = null;
    _selAnchor = -1;
    _told = const [];
    _laidOut = null;
    _fitted = null;
    _ctl._fitRequested = true;
    // A page styled or highlighted before the view had it has told nobody of the transition
    // that is still to run, so the view looks for one itself once it shows the page.
    final attached = widget.page;
    SchedulerBinding.instance.addPostFrameCallback((_) {
      if (mounted && identical(widget.page, attached)) _ensureTicking();
    });
  }

  /// Whether [a] and [b] put the page in the same place at the same size.
  static bool _isSamePlace(QvpLayout? a, QvpLayout? b) =>
      identical(a, b) ||
      a != null &&
          b != null &&
          a.scale == b.scale &&
          a.offsetX == b.offsetX &&
          a.offsetY == b.offsetY &&
          a.contentW == b.contentW &&
          a.contentH == b.contentH &&
          a.fitScale == b.fitScale;

  void _applyInk() {
    final ink = widget.defaultInk;
    if (ink != null && rgba(ink) != widget.page.defaultInk) {
      widget.page.setDefaultColor(ink);
    }
  }

  /// The scroll position of the list around the view, if any.
  ScrollPosition? _scroll;

  /// True while the list around the view moves it.
  bool get _isScrolling => _scroll?.isScrollingNotifier.value ?? false;

  /// A dressed page is drawn again when a scroll starts and when it ends: the ornament layer
  /// draws its image in between.
  void _onScroll() {
    if (_cache.dress != null) _frame.value++;
  }

  int? _settleFrame;

  /// Asks for the frame after one in motion. When nothing moves in it, the ornament layer
  /// draws its curves again.
  void _settle() {
    _settleFrame ??= SchedulerBinding.instance.scheduleFrameCallback((_) {
      _settleFrame = null;
      _frame.value++;
    });
  }

  /// The corner of the view on the screen, in logical px.
  Offset _origin() {
    final box = context.findRenderObject();
    if (box is! RenderBox) return Offset.zero;
    final at = box.localToGlobal(Offset.zero);
    return at.isFinite ? at : Offset.zero;
  }

  /// True when the last frame drew the ornament layer from its image, as a frame in motion
  /// does.
  @visibleForTesting
  bool get drewOrnamentImage => _cache.ornaments.drewImage;

  /// How many images of the ornament layer this view has made.
  @visibleForTesting
  int get ornamentImageCount => _cache.ornaments.imageCount;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final scroll = Scrollable.maybeOf(context)?.position;
    if (identical(scroll, _scroll)) return;
    _scroll?.isScrollingNotifier.removeListener(_onScroll);
    _scroll = scroll?..isScrollingNotifier.addListener(_onScroll);
  }

  @override
  void didUpdateWidget(QvpPageView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller) {
      _ctl._detach(this);
      _ctl =
          widget.controller ??
          (oldWidget.controller == null ? _ctl : QvpViewController());
      _ctl._attach(this);
    }
    if (oldWidget.page != widget.page) {
      oldWidget.page.removeListener(_onPageChanged);
      _attachPage();
      // what the reader was reading at goes with them to the next page
      if (_size != Size.zero) {
        _zoom = widget.page.zoomCarried(
          widget.layout.toSpec(_size.width, _size.height),
          _zoom,
        );
      }
    }
    if (oldWidget.defaultInk != widget.defaultInk) _applyInk();
    if (oldWidget.layout != widget.layout) _ctl._fitRequested = true;
  }

  @override
  void dispose() {
    widget.page.removeListener(_onPageChanged);
    _scroll?.isScrollingNotifier.removeListener(_onScroll);
    final settle = _settleFrame;
    if (settle != null) {
      SchedulerBinding.instance.cancelFrameCallbackWithId(settle);
    }
    _ticker.dispose();
    _cache.dispose();
    _frame.dispose();
    // A host may have handed the controller to a new view already: let it go only if it is
    // still this view's.
    _ctl._detach(this);
    if (widget.controller == null) _ctl.dispose();
    super.dispose();
  }

  bool _isRelayouting = false;

  void _onPageChanged() {
    if (_isRelayouting) return;
    // the app cleared the selection behind our back → drop our band
    // The border and the labels are part of the layout, so a dress or an undress lays the page
    // out again. Fit it only when that moved the page: a new colour keeps the reader's zoom.
    if (!page.isDisposed &&
        mounted &&
        _fitted != null &&
        !_isSamePlace(page.currentLayout, _fitted)) {
      _fitted = page.currentLayout;
      _ctl._fitRequested = true;
      // A dress made while the tree builds waits for the frame to end.
      if (SchedulerBinding.instance.schedulerPhase ==
          SchedulerPhase.persistentCallbacks) {
        SchedulerBinding.instance.addPostFrameCallback((_) {
          if (mounted) setState(() {});
        });
      } else {
        setState(() {});
      }
    }
    _ensureTicking();
  }

  void _ensureTicking() {
    if (!_ticker.isActive && mounted && !page.isDisposed) {
      final more = page.tick(nowMs);
      if (more) _ticker.start();
    }
  }

  /// The time the view passes to [QvpPage.tick], in milliseconds, on one clock for every view.
  double get nowMs => _clock.elapsedMicroseconds / 1000;

  void _onTick(Duration _) {
    if (page.isDisposed) {
      _ticker.stop();
      return;
    }
    final more = page.tick(nowMs);
    _frame.value++;
    if (!more) _ticker.stop();
  }

  // ── layout & fit (engine layout, then pan/zoom on top) ──
  /// The spec the page is laid out under: the reader's layout, with the size their zoom control
  /// asks for written onto it. The engine decides what that is.
  QvpLayoutSpec _spec(Size size) {
    final base = widget.layout.toSpec(size.width, size.height);
    return page.zoomSpec(base, _zoom);
  }

  void _relayout(Size size) {
    if (page.isDisposed) return;
    _isRelayouting = true;
    try {
      _fitted = page.layout(_spec(size));
      _cache._drawList = null;
      _cache._dropPicture();
      _laidOut = widget.layout;
      _size = size;
      _ctl.viewport = size;
    } finally {
      _isRelayouting = false;
    }
  }

  void _fit(Size size) {
    if (page.isDisposed) return;
    final l = page.currentLayout;
    if (l == null) return;
    _ctl._fitRequested = false;
    _fitted = l;
    // The engine fits the content, which holds the border and the labels. A reflowed page is
    // taller than the screen because the reader asked for it: the engine shows its top.
    _ctl.scale = l.fitScale;
    _fitScale = l.fitScale;
    _ctl.offsetX = l.fitX;
    _ctl.offsetY = l.fitY;
  }

  /// Re-runs the engine layout and fits the page.
  void fit() {
    if (_size == Size.zero) return;
    _relayout(_size);
    _fit(_size);
    _ctl.refresh();
  }

  // ── gestures ──
  QvpHit? _hitAt(Offset local, {double? maxDistance}) {
    final v = _ctl.toView(local);
    return page.hitTestView(
      v.dx,
      v.dy,
      QvpHitOptions(maxDistance: maxDistance ?? 0),
    );
  }

  void _onTapUp(TapUpDetails d) {
    final h = _hitAt(d.localPosition, maxDistance: widget.hitMaxDistance);
    if (h != null && h.word >= 0) {
      widget.onWordTap?.call(page.words[h.word], h);
    } else if (h != null && h.decoration >= 0) {
      widget.onDecorationTap?.call(page.decorations[h.decoration], h);
    } else {
      widget.onEmptyTap?.call();
    }
  }

  /// The fingers on the page, where the first of them went down and where it is now. The
  /// scale gesture cannot give these: it drops the travel before it wins the arena, and it
  /// starts again each time the number of fingers changes.
  final Set<int> _fingers = {};
  Offset _swipeFrom = Offset.zero;
  Offset _swipeTo = Offset.zero;

  /// True once a second finger joined: the rest of the touch is not a swipe, even after the
  /// other finger lifts.
  bool _multiTouch = false;

  void _onPointerDown(PointerDownEvent e) {
    if (_fingers.isEmpty) {
      _swipeFrom = _swipeTo = e.localPosition;
      _multiTouch = false;
    } else {
      _multiTouch = true;
    }
    _fingers.add(e.pointer);
  }

  void _onPointerMove(PointerMoveEvent e) {
    if (!_multiTouch) _swipeTo = e.localPosition;
  }

  void _onPointerUp(PointerUpEvent e) {
    if (!_multiTouch) _swipeTo = e.localPosition;
    _fingers.remove(e.pointer);
  }

  /// The fingers went down, or their number changed: Flutter starts the scale gesture again
  /// then, with `scale` back at 1, so this is where every pinch is measured from.
  void _onScaleStart(ScaleStartDetails d) {
    // a trackpad pan puts no finger on the page: it has no travel of its own here, only what
    // the last touch left
    if (_fingers.isEmpty) _swipeFrom = _swipeTo;
    _gView = _ctl.view;
    _gFocal = d.localFocalPoint;
    // where the control stood when the fingers went down: the engine measures them against this,
    // so a slow pinch walks the steps one at a time instead of running away through them
    _gZoom = _zoom;
  }

  /// The view the engine handed back, held against the viewport.
  void _hold(QvpView v) {
    final l = page.currentLayout;
    if (l == null) return;
    final h = page.engine.viewClamp(
      v,
      l.contentW,
      l.contentH,
      _size.width,
      _size.height,
    );
    _ctl.set(scale: h.scale, offsetX: h.offsetX, offsetY: h.offsetY);
  }

  void _onScaleUpdate(ScaleUpdateDetails d) {
    if (!widget.panZoomEnabled || _size == Size.zero) return;
    if (d.pointerCount < 2) {
      // One finger: a drag. A page with no sideways travel to spend scrolls up and down only;
      // the engine says which, and holds the page against the viewport either way.
      final sideways =
          page.sidewaysDrag(_zoom, _ctl.view, _fitScale) == QvpSideways.pan;
      _hold(
        page.engine.viewPan(
          _ctl.view,
          sideways ? d.focalPointDelta.dx : 0,
          d.focalPointDelta.dy,
        ),
      );
      return;
    }
    // the fingers' drift since the pinch began: it pans the page, so two fingers drag it
    final drift = d.localFocalPoint - _gFocal;
    if (_gZoom.mode == QvpZoomMode.magnify) {
      // The printed page under a magnifying glass: the rows never move. The engine zooms the
      // view the pinch began on about the point it began at, by the whole gesture, with the
      // settled page as the floor and the host's ceiling above, then pans it by the drift: a
      // pinch magnifies the print, it does not shrink the page inside the screen, not even for
      // a ceiling set under it.
      final zoomed = page.engine.viewZoomAbout(
        _gView,
        _gFocal.dx,
        _gFocal.dy,
        d.scale,
        min: _fitScale,
        max: widget.maxZoom,
      );
      _hold(page.engine.viewPan(zoomed, drift.dx, drift.dy));
      return;
    }
    // The engine owns the whole pinch: which step it lands on, when it commits, and what holds
    // the reader's place when the page reflows under the fingers. The control and the focal
    // point stay where the gesture began. The view is the one the last frame returned, before
    // the drift: a step committed earlier in this gesture moved the page, and the engine finds
    // the word under the fingers on the layout it has now.
    final c = page.zoomPinch(
      widget.layout.toSpec(_size.width, _size.height),
      _gZoom,
      _gView,
      d.scale,
      _gFocal.dx,
      _gFocal.dy,
    );
    _gView = c.view;
    if (c.relaid) _fitted = page.readLayout();
    _takeZoom(c.zoom);
    _hold(page.engine.viewPan(c.view, drift.dx, drift.dy));
  }

  /// The number of fingers changed, or the last one lifted. The engine says whether the drag
  /// turns the page. A long press that wins the arena keeps the scale gesture from starting,
  /// so a selection never reaches here.
  void _onScaleEnd(ScaleEndDetails d) {
    final turn = widget.onSwipe;
    if (turn == null || _multiTouch || d.pointerCount != 0) return;
    if (page.sidewaysDrag(_zoom, _ctl.view, _fitScale) !=
        QvpSideways.turnPage) {
      return;
    }
    final by = _swipeTo - _swipeFrom;
    final v = d.velocity.pixelsPerSecond;
    final pages = page.engine.swipePages(by.dx, by.dy, v.dx, v.dy);
    if (pages != 0) turn(pages);
  }

  /// Move the control to one of the page's steps: 0 is the printed page.
  void zoomToStep(int step) {
    if (_size == Size.zero) return;
    final c = page.zoomToStep(
      widget.layout.toSpec(_size.width, _size.height),
      _zoom,
      step,
      QvpView(scale: _ctl.scale, offsetX: _ctl.offsetX, offsetY: _ctl.offsetY),
    );
    _fitted = page.readLayout();
    _ctl.set(
      scale: c.view.scale,
      offsetX: c.view.offsetX,
      offsetY: c.view.offsetY,
    );
    _takeZoom(c.zoom);
  }

  /// Keeps the zoom the engine answered and tells the host when it changed: the mode, the step
  /// or the size.
  void _takeZoom(QvpZoom z) {
    final changed =
        z.mode != _zoom.mode || z.step != _zoom.step || z.zoom != _zoom.zoom;
    setState(() => _zoom = z);
    if (changed) widget.onZoomChanged?.call(z);
  }

  /// Where the reader's zoom control stands.
  QvpZoom get zoom => _zoom;

  /// What a pinch does to the page. Stepped is what a reader gets: the pinch lands on one of
  /// the page's own zoom steps and the page breaks its rows again at that size. Magnify scales
  /// the printed page as it is, up to [QvpPageView.maxZoom]. The page is laid out and fitted
  /// again under the new policy, at the size the reader is already at.
  void setZoomMode(QvpZoomMode mode) {
    if (_zoom.mode == mode || _size == Size.zero) return;
    setState(
      () => _zoom = page.zoomMode(
        widget.layout.toSpec(_size.width, _size.height),
        _zoom,
        mode,
      ),
    );
    fit();
    widget.onZoomChanged?.call(_zoom);
  }

  void _onLongPressStart(LongPressStartDetails d) {
    if (!widget.selectionEnabled) return;
    final h = _hitAt(d.localPosition, maxDistance: widget.hitMaxDistance);
    if (h == null || h.word < 0) return;
    _selecting = true;
    _selAnchor = h.word;
    HapticFeedback.selectionClick();
    _updateSelection(h.word);
  }

  void _onLongPressMove(LongPressMoveUpdateDetails d) {
    if (!_selecting) return;
    final h = _hitAt(d.localPosition);
    if (h != null && h.word >= 0) _updateSelection(h.word);
  }

  void _updateSelection(int focus) {
    // the engine keeps the band on the selection; give it the view's colour once
    if (_bandColor != widget.selectionBand) {
      _bandColor = widget.selectionBand;
      page.selectionBand(
        QvpHighlightStyle(
          mode: 'band',
          band: widget.selectionBand,
          padX: QvpDefaults.selectionPadX,
          transitionMs: 0,
          layer: QvpLayer.selection,
        ),
      );
    }
    page.select(_selAnchor, focus);
    final ws = page.selection();
    _tellSelection(ws);
  }

  void _onLongPressEnd(LongPressEndDetails d) {
    _selecting = false;
  }

  /// Tells the host of the selected words when they are not the ones it was last told of.
  void _tellSelection(List<int> words) {
    if (listEquals(words, _told)) return;
    _told = words;
    widget.onSelectionChanged?.call(words);
  }

  /// Clears the drag selection and its band.
  void clearSelection() {
    page.clearSelection();
    _tellSelection(const []);
  }

  @override
  Widget build(BuildContext context) {
    final dpr = MediaQuery.devicePixelRatioOf(context);
    _still = MediaQuery.maybeDisableAnimationsOf(context) ?? false;
    return LayoutBuilder(
      builder: (context, c) {
        if (page.isDisposed) return const SizedBox.shrink();
        final size = Size(
          c.maxWidth.isFinite ? c.maxWidth : 400,
          c.maxHeight.isFinite ? c.maxHeight : 600,
        );
        if (size != _size ||
            _laidOut != widget.layout ||
            page.currentLayout == null) {
          _relayout(size);
          _ctl._fitRequested = true;
        }
        if (_ctl._fitRequested) _fit(size);
        final scaleEnabled = widget.panZoomEnabled || widget.onSwipe != null;
        return ClipRect(
          child: Semantics(
            label: page.pageLabel(widget.labelLanguage),
            textDirection: widget.labelLanguage == QvpLanguage.arabic
                ? TextDirection.rtl
                : TextDirection.ltr,
            child: Listener(
              onPointerDown: _onPointerDown,
              onPointerMove: _onPointerMove,
              onPointerUp: _onPointerUp,
              onPointerCancel: (e) => _fingers.remove(e.pointer),
              child: GestureDetector(
                behavior: HitTestBehavior.opaque,
                onTapUp: _onTapUp,
                onDoubleTap: widget.panZoomEnabled ? fit : null,
                onScaleStart: scaleEnabled ? _onScaleStart : null,
                onScaleUpdate: scaleEnabled ? _onScaleUpdate : null,
                onScaleEnd: scaleEnabled ? _onScaleEnd : null,
                onLongPressStart: widget.selectionEnabled
                    ? _onLongPressStart
                    : null,
                onLongPressMoveUpdate: widget.selectionEnabled
                    ? _onLongPressMove
                    : null,
                onLongPressEnd: widget.selectionEnabled
                    ? _onLongPressEnd
                    : null,
                child: RepaintBoundary(
                  child: CustomPaint(
                    size: size,
                    isComplex: true,
                    willChange: false,
                    painter: _QvpPainter(
                      host: this,
                      page: page,
                      view: _ctl,
                      frame: _frame,
                      cache: _cache,
                      dpr: dpr,
                      paper: widget.paper,
                      paperShadow: widget.paperShadow,
                      surahHeaderFrames: widget.layout.surahHeaderFrames,
                    ),
                  ),
                ),
              ),
            ),
          ),
        );
      },
    );
  }
}

/// What a recording of the base ink was made for. A frame compares its own values with
/// [matches] first and builds a key only when they differ, so a frame that keeps its ink
/// allocates nothing for the key.
@immutable
class _InkKey {
  const _InkKey(
    this.page,
    this.ink,
    this.scale,
    this.offsetX,
    this.offsetY,
    this.top,
    this.bandH,
    this.styled,
    this.surahHeaderFrames,
    this.draws,
  );

  /// [styled] is [_InkCache.styledKey] and [draws] the [_DrawList.hash] of what the recording
  /// drew, or 0 on a page with no letter layer, whose list follows its layout alone.
  final int page, ink, bandH, styled, draws;
  final double? scale, offsetX, offsetY;
  final double top;
  final bool surahHeaderFrames;

  bool matches(
    int page,
    int ink,
    double? scale,
    double? offsetX,
    double? offsetY,
    double top,
    int bandH,
    int styled,
    bool surahHeaderFrames,
    int draws,
  ) =>
      page == this.page &&
      ink == this.ink &&
      scale == this.scale &&
      offsetX == this.offsetX &&
      offsetY == this.offsetY &&
      top == this.top &&
      bandH == this.bandH &&
      styled == this.styled &&
      surahHeaderFrames == this.surahHeaderFrames &&
      draws == this.draws;

  @override
  bool operator ==(Object other) =>
      other is _InkKey &&
      other.matches(
        page,
        ink,
        scale,
        offsetX,
        offsetY,
        top,
        bandH,
        styled,
        surahHeaderFrames,
        draws,
      );

  @override
  int get hashCode => Object.hash(
    page,
    ink,
    scale,
    offsetX,
    offsetY,
    top,
    bandH,
    styled,
    surahHeaderFrames,
    draws,
  );
}

class _PictureCacheEntry {
  final _InkKey key;
  final ui.Picture picture;
  _PictureCacheEntry(this.key, this.picture, this.paths);

  /// How many engine paths the recording draws. A replay draws all of them, so the stats of
  /// the last frame need this on a cache hit as much as on a fresh recording.
  final int paths;

  /// True once the cache has let the picture go. A view that holds the entry records again.
  bool disposed = false;

  void dispose() {
    disposed = true;
    try {
      picture.dispose();
    } on Object catch (_) {}
  }
}

class _LruCache {
  /// How many page pictures to keep. A picture holds every glyph outline on its page, so
  /// this is the memory ceiling of the cache. Raise it against a measurement, not a guess.
  static const int maxEntries = 32;
  final LinkedHashMap<_InkKey, _PictureCacheEntry> _entries = LinkedHashMap();

  _PictureCacheEntry? get(_InkKey key) {
    final entry = _entries.remove(key);
    if (entry != null) {
      _entries[key] = entry;
      return entry;
    }
    return null;
  }

  _PictureCacheEntry put(_InkKey key, ui.Picture pic, int paths) {
    final old = _entries.remove(key);
    if (old != null && old.picture != pic) {
      old.dispose();
    }
    final entry = _entries[key] = _PictureCacheEntry(key, pic, paths);
    while (_entries.length > maxEntries) {
      final firstKey = _entries.keys.first;
      _entries.remove(firstKey)?.dispose();
    }
    return entry;
  }

  bool containsPicture(ui.Picture p) {
    for (final e in _entries.values) {
      if (e.picture == p) return true;
    }
    return false;
  }
}

class _DrawList {
  _DrawList({
    required this.draws,
    required this.places,
    required this.page,
    required this.revision,
    required this.top,
    required this.bandH,
    required this.contentH,
    required this.scale,
    required this.offsetX,
    required this.offsetY,
  }) : hash = drawListHash(draws);

  final List<QvpDraw> draws;
  final List<QvpPlacement> places;

  /// [drawListHash] of [draws].
  final int hash;

  /// What the list was read for: the page, its draw revision, the band and the layout's place.
  final int page, revision;
  final double top, bandH, contentH;
  final double? scale, offsetX, offsetY;

  bool matches(
    int page,
    int revision,
    double top,
    double bandH,
    double contentH,
    QvpLayout? l,
  ) =>
      page == this.page &&
      revision == this.revision &&
      top == this.top &&
      bandH == this.bandH &&
      contentH == this.contentH &&
      l?.scale == scale &&
      l?.offsetX == offsetX &&
      l?.offsetY == offsetY;
}

/// Boxes the engine placed in viewport px, highlight bands or mask blocks, as one nonzero path
/// for each run of boxes that share a highlight and a colour. The layer builds the paths when
/// the boxes change, and every frame after that draws them as they are.
class _BoxLayer {
  final List<ui.Path> _paths = [];
  final List<Color> _colors = [];
  int _groups = 0;

  /// How many boxes the paths hold.
  int boxes = 0;

  void set(List<QvpBox> list) {
    _groups = 0;
    boxes = list.length;
    var id = -1, col = 0;
    ui.Path? path;
    for (var i = 0; i < list.length; i++) {
      final b = list[i];
      if (path == null || b.id != id || b.color != col) {
        path = _take(_groups, b.color);
        _groups++;
        id = b.id;
        col = b.color;
      }
      final r = Rect.fromLTRB(b.x0, b.y0, b.x1, b.y1);
      if (b.radius > 0) {
        path.addRRect(RRect.fromRectAndRadius(r, Radius.circular(b.radius)));
      } else {
        path.addRect(r);
      }
    }
  }

  ui.Path _take(int i, int color) {
    if (i == _paths.length) {
      _paths.add(ui.Path());
      _colors.add(QvpColor.toColor(color));
    } else {
      _paths[i].reset();
      _colors[i] = QvpColor.toColor(color);
    }
    return _paths[i];
  }

  void draw(ui.Canvas c, ui.Paint paint, QvpViewController view) {
    if (_groups == 0) return;
    c.save();
    c.translate(view.offsetX, view.offsetY);
    c.scale(view.scale);
    for (var i = 0; i < _groups; i++) {
      paint.color = _colors[i];
      c.drawPath(_paths[i], paint);
    }
    c.restore();
  }
}

/// Per-page render cache: base ink picture and layout draws.
class _InkCache {
  static final _LruCache _globalInkCache = _LruCache();

  static _PictureCacheEntry? getGlobalInk(_InkKey key) =>
      _globalInkCache.get(key);
  static _PictureCacheEntry keepGlobalInk(
    _InkKey key,
    ui.Picture pic,
    int paths,
  ) => _globalInkCache.put(key, pic, paths);

  static void prepare(
    QvpPage page, {
    Color? inkColor,
    bool surahHeaderFrames = true,
  }) {
    if (page.isDisposed) return;
    final l = page.currentLayout;
    if (l == null) return;
    final ink = inkColor != null ? rgba(inkColor) : page.defaultInk;
    // the paths a frame leaves out of the ink, such as the printed rings of a dressed page
    final styled = page.styledPaths();
    // builds the paths of the ornaments and keeps the list for the first frame
    page.dressDrawList();
    // With a letter layer the draw list is in the key, since it can change while the layout
    // stays, and one list serves the key and the recording. With none the list follows the
    // layout alone, so the key holds 0, as a frame's does, and a page the cache holds reads no
    // list.
    var draws = pageHasLetters(page) ? page.layoutDrawList() : null;
    final key = _InkKey(
      page.page,
      ink,
      l.scale,
      l.offsetX,
      l.offsetY,
      0.0,
      math.max(l.contentH, 1.0).toInt(),
      styledPathsHash(styled),
      surahHeaderFrames,
      // the recording below draws every path of the list, so it is keyed as a frame is
      draws == null ? 0 : drawListHash(draws),
    );
    if (getGlobalInk(key) != null) return;

    final (pic, paths) = recordInk(
      page,
      draws ?? page.layoutDrawList(),
      page.layoutPlacements(),
      styled,
      ink,
      0,
    );
    keepGlobalInk(key, pic, paths);
  }

  /// Records the base ink in layout px, from [top] down: every entry of [draws] but the
  /// [styled] paths, in [ink]. The number is how many paths the picture draws.
  static (ui.Picture, int) recordInk(
    QvpPage page,
    List<QvpDraw> draws,
    List<QvpPlacement> places,
    List<QvpStyledPath> styled,
    int ink,
    double top,
  ) {
    final rec = ui.PictureRecorder();
    final c = ui.Canvas(rec);
    if (top != 0.0) c.translate(0, -top);
    final paint = ui.Paint()
      ..color = QvpColor.toColor(ink)
      ..isAntiAlias = true;
    final omitted = styled.isEmpty
        ? null
        : {for (var i = 0; i < styled.length; i++) styled[i].path};
    var cur = -1, n = 0, open = false;
    final fill = _InkFiller(c, paint);
    for (final d in draws) {
      if (omitted != null && omitted.contains(d.path)) continue;
      if (d.placement != cur) {
        fill.flush();
        if (open) c.restore();
        c.save();
        placeInLayout(
          c,
          page.currentLayout,
          d.placement < places.length
              ? places[d.placement]
              : QvpPlacement.identity,
        );
        open = true;
        cur = d.placement;
      }
      fill.add(page, page.path(d.path), d.path, paint.color);
      n++;
    }
    fill.flush();
    if (open) c.restore();
    return (rec.endRecording(), n);
  }

  QvpPage? page;
  ui.Picture? picture;

  /// The global cache's entry for [picture], or null when this cache recorded nothing yet.
  _PictureCacheEntry? entry;

  final OrnamentLayer ornaments = OrnamentLayer();

  _DrawList? _drawList;

  _DrawList getDrawList(
    QvpPage page,
    QvpLayout? l,
    double top,
    double bandH,
    double contentH,
  ) {
    final kept = _drawList;
    final revision = drawRevision;
    if (kept != null &&
        kept.matches(page.page, revision, top, bandH, contentH, l)) {
      return kept;
    }
    final draws = top == 0.0 && bandH >= contentH
        ? page.layoutDrawList()
        : page.layoutDrawList(bandTop: top, bandBottom: top + bandH);
    final places = page.layoutPlacements();
    return _drawList = _DrawList(
      draws: draws,
      places: places,
      page: page.page,
      revision: revision,
      top: top,
      bandH: bandH,
      contentH: contentH,
      scale: l?.scale,
      offsetX: l?.offsetX,
      offsetY: l?.offsetY,
    );
  }

  // What the last frame read from the engine, kept until the page or the clock moves.
  QvpPage? _readPage;
  QvpLayout? _readLayout;
  int _readRevision = 0, _readClock = 0;

  /// Paths off the default ink, their colours, and a hash of which paths they are: the
  /// base ink leaves them out, so the key of its recording holds the hash.
  List<QvpStyledPath> styled = const [];
  int styledKey = 1;

  /// The page's draw revision, read after the styled paths, as the header orders it. It stays
  /// 0 on a page with no letter layer, which the engine answers there too, so such a page makes
  /// no call for it.
  int drawRevision = 0;

  /// The styled draws of the last frame, and the draw list and styled paths they were made
  /// from.
  List<StyledDraw> styledDrawList = const [];
  List<Color> styledDrawColors = const [];
  List<QvpDraw>? _styledDrawsOf;
  List<QvpStyledPath>? _styledDrawsFor;

  /// The entries of [list] that the styled pass draws over the base ink, for the styled paths
  /// of the last [read]. Made again only when the list or the styled paths change.
  List<StyledDraw> styledDrawsFor(_DrawList list) {
    if (!identical(list.draws, _styledDrawsOf) ||
        !identical(styled, _styledDrawsFor)) {
      styledDrawList = styledDraws(list.draws, styled);
      styledDrawColors = [
        for (final d in styledDrawList) QvpColor.toColor(d.color),
      ];
      _styledDrawsOf = list.draws;
      _styledDrawsFor = styled;
    }
    return styledDrawList;
  }

  QvpDressInfo? dress;
  final _BoxLayer bands = _BoxLayer(), masks = _BoxLayer();

  /// Asks the engine again for what is drawn over and under the base ink, if any of it can
  /// have changed: a call on the page moves its revision, a zoom lays it out again, and a
  /// tick from any caller moves [pageClock]. The styled paths and the bands follow the clock as well. The
  /// masks and the dress follow the page alone. A frame where nothing changed asks for nothing.
  void read(QvpPage page) {
    final l = page.currentLayout;
    final changed =
        !identical(page, _readPage) ||
        page.revision != _readRevision ||
        !identical(l, _readLayout);
    final clock = pageClock(page);
    if (changed || clock != _readClock) {
      styled = page.styledPaths();
      styledKey = styledPathsHash(styled);
      // the header's order: the styled paths, then the draw revision, then the draw list
      drawRevision = pageHasLetters(page) ? page.layoutDrawRevision() : 0;
      bands.set(page.highlightBoxesView());
    }
    if (changed) {
      masks.set(page.maskBoxesView());
      dress = page.dressInfo();
    }
    _readPage = page;
    _readLayout = l;
    _readRevision = page.revision;
    _readClock = clock;
  }

  /// The paper of the last frame, kept while the view leaves it where it is.
  Rect paper = Rect.zero;

  /// Times the overlay of each frame.
  final Stopwatch overlayClock = Stopwatch();

  /// Stats of the last frame (for HUDs).
  int basePaths = 0, overlayPaths = 0, bandCount = 0;
  double baseMs = 0, overlayMs = 0;

  void attach(QvpPage p) {
    if (page == p) return;
    page = p;
    _dropPicture();
    ornaments.clear();
    _drawList = null;
    _readPage = null;
  }

  void _dropPicture() {
    entry = null;
    if (picture != null) {
      if (!_globalInkCache.containsPicture(picture!)) {
        try {
          picture!.dispose();
        } on Object catch (_) {}
      }
      picture = null;
    }
  }

  void dispose() {
    _dropPicture();
    ornaments.clear();
    page = null;
    _drawList = null;
    _readPage = null;
    _readLayout = null;
  }
}

/// Draws a laid-out passage on [canvas], in the layout's own px from the canvas origin: every
/// path of [layout], from its page in [pages] (by page number), in [ink]. Translate the canvas
/// to where the passage goes first. [paths] optionally caches or provides pre-built paths.
/// Without it, paths are lazily resolved via [page.path] without building whole-page lists.
/// [draws] replaces the layout's own list: pass [QvpPassage.styledDrawList] with [pageColors]
/// true to fill each path in its page's colour, so the letters the pages colour show here too.
/// A dressed passage's medallions ([QvpPassageLayout.ornaments]) are painted first, behind the
/// ink, in their own colours.
void paintPassage(
  ui.Canvas canvas,
  QvpPassageLayout layout,
  Map<int, QvpPage> pages,
  Color ink, {
  Map<int, List<ui.Path>>? paths,
  List<QvpPassageDraw>? draws,
  bool pageColors = false,
}) {
  final places = layout.placements;
  final s = layout.scale;
  final paint = ui.Paint()
    ..color = ink
    ..isAntiAlias = true;
  final colors = <int, Uint32List>{};
  // The same placement loop as the page painter: a point (x, y) draws at
  // scale · (kx · x + dx), scale · (ky · y + dy), and runs under one placement share a save.
  var cur = -1, open = false;
  void place(int placement) {
    if (placement == cur) return;
    if (open) canvas.restore();
    canvas.save();
    final q = placement < places.length
        ? places[placement]
        : QvpPlacement.identity;
    canvas.translate(s * q.dx, s * q.dy);
    canvas.scale(s * q.kx, s * q.ky);
    open = true;
    cur = placement;
  }

  // an excerpt is never shown with words left out: every page is there before anything is drawn
  for (final d in draws ?? layout.draws) {
    final page = pages[d.page];
    if (page == null || page.isDisposed) {
      throw ArgumentError(
        'page ${d.page} of the passage is missing or disposed',
      );
    }
  }

  final painter = OrnamentPainter();
  for (final o in layout.ornaments) {
    final placement = o.placement;
    if (placement == null) continue;
    place(placement);
    painter.draw(canvas, o);
  }
  final fill = _InkFiller(canvas, paint);
  int? drawn, placed;
  for (final d in draws ?? layout.draws) {
    final page = pages[d.page]!;
    // a fill ends with its page and its placement
    if (d.page != drawn || d.placement != placed) fill.flush();
    drawn = d.page;
    placed = d.placement;
    if (pageColors) {
      final c = colors.putIfAbsent(d.page, page.colors);
      paint.color = d.path < c.length ? QvpColor.toColor(c[d.path]) : ink;
    }
    final path = (paths != null && paths[d.page] != null)
        ? paths[d.page]![d.path]
        : page.path(d.path);
    place(d.placement);
    fill.add(page, path, d.path, paint.color);
  }
  fill.flush();
  if (open) canvas.restore();
}

class _QvpPainter extends CustomPainter {
  _QvpPainter({
    required this.host,
    required this.page,
    required this.view,
    required ValueListenable<int> frame,
    required this.cache,
    required this.dpr,
    required this.paper,
    required this.paperShadow,
    this.surahHeaderFrames = true,
  }) : super(repaint: Listenable.merge([page, view, frame]));

  final QvpPageViewState host;
  final QvpPage page;
  final QvpViewController view;
  final _InkCache cache;
  final double dpr;
  final Color? paper;
  final bool paperShadow;
  final bool surahHeaderFrames;

  final ui.Paint _boxPaint = ui.Paint()..isAntiAlias = true;
  final ui.Path _boxPath = ui.Path();
  final ui.Paint _styledPaint = ui.Paint()
    ..isAntiAlias = true
    ..blendMode = ui.BlendMode.srcOver;

  /// Put the canvas under one placement of the draw list: page units in, logical px out. A
  /// reflowed page moves words between rows, so a path is placed by the group the engine put it
  /// in and not by the line it was printed on.
  void _placeAt(ui.Canvas c, QvpLayout? l, QvpPlacement q) {
    final ls = l?.scale ?? 1;
    final s = view.scale * ls;
    c.translate(
      view.offsetX + view.scale * ((l?.offsetX ?? 0) + q.dx * ls),
      view.offsetY + view.scale * ((l?.offsetY ?? 0) + q.dy * ls),
    );
    c.scale(s * q.kx, s * q.ky);
  }

  /// The ornament layer, behind everything else.
  void _drawOrnaments(
    ui.Canvas canvas,
    Size size,
    QvpDressInfo? info,
    bool withSurround,
  ) {
    final layer = cache.ornaments;
    if (info == null) return layer.clear();
    final isAnimating = host.animating, isScrolling = host._isScrolling;
    layer.draw(
      canvas,
      page,
      info,
      view: view.view,
      size: size,
      dpr: dpr,
      origin: host._origin(),
      isAnimating: isAnimating,
      isScrolling: isScrolling,
      withSurround: withSurround,
    );
    // the ticker and the list both make a frame when they end
    if (layer.drewImage && !isAnimating && !isScrolling) host._settle();
  }

  @override
  void paint(ui.Canvas canvas, Size size) {
    if (page.isDisposed) return;
    final l = page.currentLayout;
    // what the engine draws over and under the ink, read again only when something changed
    cache.read(page);
    final styled = cache.styled;
    final ink = page.defaultInk;

    // paper
    final paperColor = paper;
    if (paperColor != null) {
      final left = view.offsetX, top = view.offsetY;
      final right = left + (l?.contentW ?? page.width) * view.scale;
      final bottom = top + (l?.contentH ?? page.height) * view.scale;
      var rect = cache.paper;
      if (rect.left != left ||
          rect.top != top ||
          rect.right != right ||
          rect.bottom != bottom) {
        rect = cache.paper = Rect.fromLTRB(left, top, right, bottom);
      }
      if (paperShadow) {
        _boxPath.reset();
        _boxPath.addRect(rect);
        canvas.drawShadow(_boxPath, const Color(0x66000000), 6, false);
        _boxPath.reset();
      }
      _boxPaint.color = paperColor;
      canvas.drawRect(rect, _boxPaint);
    }

    // The band of the page to record, in layout px. The engine picks it: the whole page when
    // it fits under the engine's ceiling, otherwise two screens around the reader, with a top
    // that moves in steps, so a pan reuses the picture until it crosses a step.
    final contentH = (l?.contentH ?? page.height);
    final band = page.layoutInkBand(view.view, size.width, size.height);
    final top = band.top, bandH = math.max(band.height, 1.0);

    // Base ink cache. The picture is recorded in layout px, so the reader's pan and zoom never
    // invalidate it. The engine layout's own offsets do, and they are in the key: a relayout
    // moves them and must redraw. A frame whose key matches the picture in hand keeps it
    // without asking the global cache.
    final styledKey = cache.styledKey;
    final q = cache.getDrawList(page, l, top, bandH, contentH);
    // the list is in the key only with a letter layer, as in [_InkCache.prepare]
    final drawsKey = pageHasLetters(page) ? q.hash : 0;
    final held = cache.entry;
    if (held != null &&
        !held.disposed &&
        held.key.matches(
          page.page,
          ink,
          l?.scale,
          l?.offsetX,
          l?.offsetY,
          top,
          bandH.toInt(),
          styledKey,
          surahHeaderFrames,
          drawsKey,
        )) {
      cache.basePaths = held.paths;
    } else {
      final key = _InkKey(
        page.page,
        ink,
        l?.scale,
        l?.offsetX,
        l?.offsetY,
        top,
        bandH.toInt(),
        styledKey,
        surahHeaderFrames,
        drawsKey,
      );
      final kept = _InkCache.getGlobalInk(key);
      if (kept != null) {
        cache.picture = kept.picture;
        cache.entry = kept;
        // the replay draws every path the recording holds, so the HUD reads the real number
        cache.basePaths = kept.paths;
      } else {
        final sw = Stopwatch()..start();
        final (pic, n) = _InkCache.recordInk(
          page,
          q.draws,
          q.places,
          styled,
          ink,
          top,
        );
        cache._dropPicture();
        cache.picture = pic;
        cache.basePaths = n;
        cache.baseMs = sw.elapsedMicroseconds / 1000;
        cache.entry = _InkCache.keepGlobalInk(key, pic, n);
      }
    }

    final sw = cache.overlayClock
      ..reset()
      ..start();
    // 0. the ornament layer of a dressed page, behind everything else
    // During a fade the surround goes behind, on its own, and everything of the text over it
    // as one layer, grown about the middle of the view.
    final fade = host._surroundFrame(size, cache.dress);
    if (fade != null) {
      final center = size.center(Offset.zero);
      void about(double k) => canvas
        ..translate(center.dx, center.dy)
        ..scale(k)
        ..translate(-center.dx, -center.dy);
      final held = host._fading;
      if (held.picture != null) {
        canvas.saveLayer(null, _alpha(fade.alpha));
        about(fade.surroundScale);
        canvas
          ..translate(held.view.offsetX, held.view.offsetY)
          ..scale(held.view.scale)
          ..drawPicture(held.picture!)
          ..restore();
      }
      canvas.saveLayer(null, _alpha(fade.ink));
      about(fade.grown);
      host._settle();
    }
    _drawOrnaments(canvas, size, cache.dress, fade == null);

    // 1. highlight bands (behind the ink)
    cache.bands.draw(canvas, _boxPaint, view);

    // 2. base ink: direct vector picture playback
    if (cache.picture != null) {
      canvas.save();
      canvas.translate(view.offsetX, view.offsetY);
      canvas.scale(view.scale);
      if (top != 0.0) canvas.translate(0, top);
      canvas.drawPicture(cache.picture!);
      canvas.restore();
    }

    // 3. styled paths: each draw-list entry of a styled path, in the list's order, under its own
    // placement, as the base ink leaves it out. A path the layout draws twice is drawn twice,
    // and a path the list does not hold is not drawn.
    var overlayPaths = 0;
    if (styled.isNotEmpty) {
      final styledDraws = cache.styledDrawsFor(q);
      final colors = cache.styledDrawColors;
      overlayPaths = styledDraws.length;
      var cur = -1, open = false;
      final fill = _InkFiller(canvas, _styledPaint);
      for (var i = 0; i < styledDraws.length; i++) {
        final s = styledDraws[i];
        final pi = s.placement;
        if (pi != cur) {
          fill.flush();
          if (open) canvas.restore();
          canvas.save();
          _placeAt(
            canvas,
            l,
            pi < q.places.length ? q.places[pi] : QvpPlacement.identity,
          );
          open = true;
          cur = pi;
        }
        fill.add(page, page.path(s.path), s.path, colors[i]);
      }
      fill.flush();
      if (open) canvas.restore();
    }

    // 4. mask boxes (block / blur) on top
    cache.masks.draw(canvas, _boxPaint, view);
    if (fade != null) canvas.restore();
    sw.stop();
    cache.overlayMs = sw.elapsedMicroseconds / 1000;
    cache.overlayPaths = overlayPaths;
    cache.bandCount = cache.bands.boxes;
  }

  static ui.Paint _alpha(double a) =>
      ui.Paint()..color = Color.fromRGBO(0, 0, 0, a.clamp(0, 1).toDouble());

  @override
  bool shouldRepaint(_QvpPainter old) =>
      old.page != page ||
      old.view != view ||
      old.dpr != dpr ||
      old.paper != paper ||
      old.paperShadow != paperShadow ||
      old.cache != cache ||
      old.surahHeaderFrames != surahHeaderFrames;
}

/// Render statistics of a [QvpPageView] (base / overlay timings of the last frame).
extension QvpPageViewStats on QvpPageViewState {
  /// What the last frame drew. `basePaths` and `baseMs` are the cached base ink's paths and
  /// milliseconds, `overlayPaths` and `overlayMs` the styled overlay's. `bands` counts the
  /// highlight bands.
  ({
    int basePaths,
    double baseMs,
    int overlayPaths,
    double overlayMs,
    int bands,
  })
  get stats => (
    basePaths: _cache.basePaths,
    baseMs: _cache.baseMs,
    overlayPaths: _cache.overlayPaths,
    overlayMs: _cache.overlayMs,
    bands: _cache.bandCount,
  );
}

/// Fills the paths of a draw list, each in its colour. The pieces of one cut outline that have
/// one colour go into one fill: filled one by one, two pieces would leave a faint light line
/// along the cut between them. Call [add] for the entries to draw, in the list's order, and
/// [flush] before the transform changes and at the end.
class _InkFiller {
  _InkFiller(this.canvas, this.paint);

  final ui.Canvas canvas;
  final ui.Paint paint;
  // one entry per colour of the outline at hand; `_owned` marks a path this object made
  final List<Color> _colors = [];
  final List<ui.Path> _paths = [];
  final List<bool> _owned = [];
  int _last = -1;

  void add(QvpPage page, ui.Path path, int i, Color color) {
    if (!_joins(page, i)) flush();
    _last = i;
    final at = _colors.indexOf(color);
    if (at < 0) {
      _colors.add(color);
      _paths.add(path);
      _owned.add(false);
      return;
    }
    if (!_owned[at]) {
      _paths[at] = ui.Path()
        ..fillType = _paths[at].fillType
        ..addPath(_paths[at], Offset.zero);
      _owned[at] = true;
    }
    _paths[at].addPath(path, Offset.zero);
  }

  /// Whether path [i] is a later piece of the outline the last path was cut from.
  bool _joins(QvpPage page, int i) {
    if (_last < 0 || i <= _last) return false;
    for (var k = i; k > _last; k--) {
      if (!page.pathContinues(k)) return false;
    }
    return true;
  }

  void flush() {
    for (var i = 0; i < _colors.length; i++) {
      paint.color = _colors[i];
      canvas.drawPath(_paths[i], paint);
    }
    _colors.clear();
    _paths.clear();
    _owned.clear();
  }
}
