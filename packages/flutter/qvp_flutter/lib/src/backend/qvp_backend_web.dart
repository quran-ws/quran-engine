// dart:js_interop implementation of QvpBackend for Flutter Web.
// crates/qvp-ffi/include/qvp.h documents every call and struct this file marshals, so its
// members carry no doc block of their own.
// ignore_for_file: public_member_api_docs
import 'dart:async';
import 'dart:convert';

import '../tajweed.dart';

import 'dart:js_interop';
import 'dart:js_interop_unsafe';
import 'dart:typed_data';
import 'dart:ui' show Rect;

import 'package:flutter/services.dart' show rootBundle;

import '../ornament_paint.dart';
import '../types.dart';
import 'qvp_backend.dart';
import 'spec_zoom.dart';

QvpWebBackend? _defaultWebBackend;
Future<QvpWebBackend>? _initWebFuture;

const _maskModeNames = ['hide', 'block', 'blur'];
const _divKindNames = {0: 'juz', 1: 'hizb', 2: 'nisf', 3: 'rubu_al_hizb'};
// the order of each is its enum's
const _ornamentKindNames = [
  'ayah_mark',
  'surah_header',
  'page_frame',
  'margin_frame',
  'lettering',
  'opening_frame',
];
const _lineageNames = ['scan', 'font', 'vector'];
const _dressLabelNames = [
  'surah_name',
  'surah_number',
  'juz',
  'page_number',
  'margin_mark',
];

/// Creates or returns the Web backend over dart:js_interop and WebAssembly.
QvpBackend createDefaultBackend({String? path, dynamic library}) {
  if (_defaultWebBackend != null) return _defaultWebBackend!;
  throw StateError(
    'On Flutter Web, call `await QvpEngine.initWeb()` before accessing QvpEngine, or ensure assets are bundled.',
  );
}

/// Initializes the Web backend on Flutter Web.
Future<QvpBackend> initWebBackend({
  List<int>? wasmBytes,
  String? wasmAssetPath,
  String? wasmUrl,
}) {
  if (_defaultWebBackend != null) return Future.value(_defaultWebBackend!);
  return _initWebFuture ??=
      QvpWebBackend.init(
        wasmBytes: wasmBytes,
        wasmAssetPath: wasmAssetPath,
        wasmUrl: wasmUrl,
      ).then((b) => _defaultWebBackend = b).catchError((
        Object e,
        StackTrace st,
      ) {
        _initWebFuture = null;
        Error.throwWithStackTrace(e, st);
      });
}

final class WebPageHandle implements PageHandle {
  WebPageHandle(this.js);
  JSObject js;
}

final class WebAtlasHandle implements AtlasHandle {
  WebAtlasHandle(this.js);
  JSObject js;
}

final class WebPassageHandle implements PassageHandle {
  WebPassageHandle(this.js);
  JSObject js;
}

final class WebOrnamentsHandle implements OrnamentsHandle {
  WebOrnamentsHandle(this.js);
  JSObject js;
}

final class WebTajweedHandle implements TajweedHandle {
  WebTajweedHandle(this.js);
  JSObject js;
}

// ── Extension types for direct zero-copy JS object access ──

extension type JSQvpWord(JSObject _) implements JSObject {
  external int get index;
  external int get surah;
  external int get ayah;
  external int get word;
  external int get line;
  external int get ayahIndex;
  external int get lineIndex;
  external double get x0;
  external double get y0;
  external double get x1;
  external double get y1;
  external String get text;
  external int get firstPath;
  external int get nPaths;
}

extension type JSQvpAyah(JSObject _) implements JSObject {
  external int get index;
  external int get surah;
  external int get ayah;
  external int get fragment;
  external int get fragments;
  external int get flags;
  external int get rubuAlHizb;
  external int get firstWord;
  external int get nWords;
  external int get ayahMarkDecoration;
  external double get x0;
  external double get y0;
  external double get x1;
  external double get y1;
}

extension type JSQvpLine(JSObject _) implements JSObject {
  external int get index;
  external int get lineNumber;
  external bool get isHeader;
  external int get firstWord;
  external int get nWords;
  external double get x0;
  external double get y0;
  external double get x1;
  external double get y1;
  external double get bandY0;
  external double get bandY1;
  external double get center;
}

extension type JSQvpDecoration(JSObject _) implements JSObject {
  external int get index;
  external int get decoration;
  external int get surah;
  external int get ayah;
  external int get line;
  external double get x0;
  external double get y0;
  external double get x1;
  external double get y1;
  external String get text;
  external int get firstPath;
  external int get nPaths;
}

extension type JSQvpBox(JSObject _) implements JSObject {
  external int get id;
  external int get line;
  external double get x0;
  external double get y0;
  external double get x1;
  external double get y1;
  external int get color;
  external double get radius;
}

/// Web backend implementation of [QvpBackend] using `dart:js_interop`.
class QvpWebBackend implements QvpBackend {
  QvpWebBackend(this.js);

  final JSObject js;

  static JSObject get _qvp {
    final qvp = globalContext['QVP'] as JSObject?;
    if (qvp == null) {
      throw StateError(
        'QVP JavaScript library is not loaded. Ensure qvp.js is included in web/index.html or available as an asset.',
      );
    }
    return qvp;
  }

  static Future<QvpWebBackend> init({
    List<int>? wasmBytes,
    String? wasmAssetPath,
    String? wasmUrl,
  }) async {
    await _ensureLoaded();
    final Uint8List bytes;
    if (wasmBytes != null) {
      bytes = Uint8List.fromList(wasmBytes);
    } else if (wasmAssetPath != null) {
      final data = await rootBundle.load(wasmAssetPath);
      bytes = data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);
    } else {
      bytes = await _loadDefaultWasm(wasmUrl);
    }

    final jsEngineClass = _qvp['QvpEngine'] as JSObject;
    final promise = jsEngineClass.callMethod<JSPromise>(
      'init'.toJS,
      bytes.toJS,
    );
    final jsInstance = (await promise.toDart) as JSObject;
    final backend = QvpWebBackend(jsInstance);
    _defaultWebBackend ??= backend;
    return backend;
  }

  static Future<void> _ensureLoaded() async {
    if (globalContext.has('QVP')) return;
    for (final path in const [
      'packages/qvp_flutter/assets/js/qvp.js',
      'assets/packages/qvp_flutter/assets/js/qvp.js',
      'assets/js/qvp.js',
    ]) {
      try {
        final jsText = await rootBundle.loadString(path);
        _injectScript(jsText);
        if (globalContext.has('QVP')) return;
      } catch (_) {}
    }
    for (final url in const [
      'assets/packages/qvp_flutter/assets/js/qvp.js',
      'packages/qvp_flutter/assets/js/qvp.js',
      'js/qvp.js',
      'qvp.js',
      'assets/qvp.js',
    ]) {
      try {
        final jsText = await _fetchString(url);
        _injectScript(jsText);
        if (globalContext.has('QVP')) return;
      } catch (_) {}
    }
  }

  static void _injectScript(String code) {
    final doc = globalContext['document'] as JSObject?;
    if (doc != null) {
      final script = doc.callMethod<JSObject>(
        'createElement'.toJS,
        'script'.toJS,
      );
      script['text'] = code.toJS;
      final head = (doc['head'] ?? doc['body']) as JSObject?;
      head?.callMethod('appendChild'.toJS, script);
    }
  }

  static Future<Uint8List> _loadDefaultWasm(String? wasmUrl) async {
    if (wasmUrl != null) return _fetchBytes(wasmUrl);
    for (final path in const [
      'packages/qvp_flutter/assets/wasm/qvp_ffi.wasm',
      'assets/packages/qvp_flutter/assets/wasm/qvp_ffi.wasm',
      'assets/wasm/qvp_ffi.wasm',
    ]) {
      try {
        final data = await rootBundle.load(path);
        return data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);
      } catch (_) {}
    }
    for (final url in const [
      'assets/packages/qvp_flutter/assets/wasm/qvp_ffi.wasm',
      'packages/qvp_flutter/assets/wasm/qvp_ffi.wasm',
      'qvp_ffi.wasm',
      'assets/qvp_ffi.wasm',
    ]) {
      try {
        return await _fetchBytes(url);
      } catch (_) {}
    }
    throw StateError('Could not load qvp_ffi.wasm from assets or network.');
  }

  static Future<Uint8List> _fetchBytes(String url) async {
    final responsePromise = globalContext.callMethod<JSPromise>(
      'fetch'.toJS,
      url.toJS,
    );
    final response = _answered(await responsePromise.toDart, url);
    final bufferPromise = response.callMethod<JSPromise>('arrayBuffer'.toJS);
    final arrayBuffer = (await bufferPromise.toDart) as JSArrayBuffer;
    return JSUint8Array(arrayBuffer).toDart;
  }

  static Future<String> _fetchString(String url) async {
    final responsePromise = globalContext.callMethod<JSPromise>(
      'fetch'.toJS,
      url.toJS,
    );
    final response = _answered(await responsePromise.toDart, url);
    final textPromise = response.callMethod<JSPromise>('text'.toJS);
    return ((await textPromise.toDart) as JSString).toDart;
  }

  /// A response that brought the file. The body of a refusal is no file: taken for one, it
  /// ends the search for the next address and fails later with a message that names no cause.
  static JSObject _answered(JSAny? response, String url) {
    final r = response as JSObject;
    if (!(r['ok'] as JSBoolean).toDart) {
      final status = (r['status'] as JSNumber).toDartInt;
      throw StateError('$url: $status');
    }
    return r;
  }

  static List<QvpBox> _readBoxes(JSArray arr) =>
      List<QvpBox>.generate(arr.length, (i) {
        final b = arr[i] as JSQvpBox;
        return QvpBox(
          id: b.id,
          line: b.line,
          x0: b.x0,
          y0: b.y0,
          x1: b.x1,
          y1: b.y1,
          color: b.color,
          radius: b.radius,
        );
      }, growable: false);

  static List<int> _readIntList(JSArray arr) => List<int>.generate(
    arr.length,
    (i) => (arr[i] as JSNumber).toDartInt,
    growable: false,
  );

  JSObject _page(PageHandle h) => (h as WebPageHandle).js;
  JSObject _atlas(AtlasHandle h) => (h as WebAtlasHandle).js;
  JSObject _passage(PassageHandle h) => (h as WebPassageHandle).js;
  JSObject _ornaments(OrnamentsHandle h) => (h as WebOrnamentsHandle).js;
  JSObject _tajweed(TajweedHandle h) => (h as WebTajweedHandle).js;

  JSObject _targetToJs(QvpTarget t) {
    final res = JSObject()
      ..['target'] = t.code.toJS
      ..['a'] = t.argA.toJS
      ..['b'] = t.argB.toJS
      ..['c'] = t.argC.toJS;
    if (t.words != null && t.words!.isNotEmpty) {
      res['words'] = Uint32List.fromList(t.words!).toJS;
    }
    // A '2:255:3' target names a word by key. qvp.js finds it on the page, and a key that is
    // not on the page names no word. The native backend does the same with qvp_find_word.
    // Without the key, qvp.js read word 0.
    if (t.wordKey != null) {
      res['wordKey'] = t.wordKey!.map((n) => n.toJS).toList().toJS;
    }
    return res;
  }

  JSObject _selToJs(QvpSelector s) => JSObject()
    ..['selector'] = s.code.toJS
    ..['a'] = s.argA.toJS
    ..['b'] = s.argB.toJS
    ..['c'] = s.argC.toJS;

  JSObject _hlToJs(QvpHighlightStyle st) => JSObject()
    ..['mode'] = st.mode.toJS
    ..['height'] = st.height.toJS
    ..['ink'] = st.inkRgba.toJS
    ..['band'] = st.bandRgba.toJS
    ..['padX'] = st.padX.toJS
    ..['padY'] = st.padY.toJS
    ..['radius'] = st.radius.toJS
    ..['seam'] = st.seam.toJS
    ..['transitionMs'] = st.transitionMs.toJS
    ..['layer'] = st.layer.toJS;

  JSObject _specToJs(QvpLayoutSpec spec) {
    final s = JSObject()
      ..['viewportW'] = spec.viewportW.toJS
      ..['viewportH'] = spec.viewportH.toJS
      ..['padTop'] = spec.padTop.toJS
      ..['padBottom'] = spec.padBottom.toJS
      ..['padLeft'] = spec.padLeft.toJS
      ..['padRight'] = spec.padRight.toJS
      ..['lineSpacing'] = spec.lineSpacing.toJS
      ..['fillHeight'] = spec.fillHeight.toJS
      ..['gridLines'] = spec.gridLines.toJS
      ..['cropLeft'] = spec.cropLeft.toJS
      ..['cropRight'] = spec.cropRight.toJS
      ..['maxAspectSlack'] = spec.maxAspectSlack.toJS
      ..['bannerZoom'] = spec.bannerZoom.toJS
      ..['surahHeaderFrames'] = spec.surahHeaderFrames.toJS
      ..['keepSurround'] = spec.keepSurround.toJS;
    final r = spec.reflow;
    if (r != null) {
      s['reflow'] = JSObject()
        ..['zoom'] = r.zoom.toJS
        ..['fill'] = r.fill.toJS
        ..['breaks'] = r.breaks.toJS
        ..['gaps'] = r.gaps.toJS
        ..['wordGap'] = r.wordGap.toJS
        ..['maxStretch'] = r.maxStretch.toJS
        ..['relax'] = r.relax.toJS;
    }
    return s;
  }

  JSObject _passageSpecToJs(QvpPassageSpec s) => JSObject()
    ..['width'] = s.width.toJS
    ..['scale'] = s.scale.toJS
    ..['lineSpacing'] = s.lineSpacing.toJS
    ..['padding'] = s.padding.toJS
    ..['align'] = s.align.name.toJS
    ..['maxRows'] = s.maxRows.toJS
    ..['keepAyahMark'] = s.keepAyahMark.toJS
    ..['omitAyahMarks'] = s.omitAyahMarks.toJS
    ..['ellipsisWidth'] = s.ellipsisWidth.toJS
    ..['maxStretch'] = s.maxStretch.toJS;

  QvpHit? _readHit(JSObject? res) {
    if (res == null) return null;
    final w = (res['word'] as JSNumber).toDartInt;
    return QvpHit(
      word: w == qvpNone ? -1 : w,
      path: (res['path'] as JSNumber).toDartInt,
      decoration: (res['decoration'] as JSNumber).toDartInt,
      line: (res['line'] as JSNumber).toDartInt,
      sign: (res['sign'] as JSNumber).toDartInt,
      distance: (res['distance'] as JSNumber).toDartDouble,
      isExact: (res['isExact'] as JSBoolean).toDart,
    );
  }

  JSObject _zoomToJs(QvpZoom z) => JSObject()
    ..['mode'] = z.mode.name.toJS
    ..['step'] = z.step.toJS
    ..['zoom'] = z.zoom.toJS;
  QvpZoom _jsToZoom(JSObject z) => QvpZoom(
    mode: QvpZoomMode.values.byName((z['mode'] as JSString).toDart),
    step: (z['step'] as JSNumber).toDartInt,
    zoom: (z['zoom'] as JSNumber).toDartDouble,
  );
  JSObject _viewToJs(QvpView v) => JSObject()
    ..['scale'] = v.scale.toJS
    ..['offsetX'] = v.offsetX.toJS
    ..['offsetY'] = v.offsetY.toJS;
  QvpView _jsToView(JSObject v) => QvpView(
    scale: (v['scale'] as JSNumber).toDartDouble,
    offsetX: (v['offsetX'] as JSNumber).toDartDouble,
    offsetY: (v['offsetY'] as JSNumber).toDartDouble,
  );
  QvpZoomChange _jsToZoomChange(JSObject c) => QvpZoomChange(
    zoom: _jsToZoom(c['zoom'] as JSObject),
    view: _jsToView(c['view'] as JSObject),
    relaid: (c['relaid'] as JSBoolean).toDart,
  );

  QvpLayout _readLayoutObject(JSObject res) {
    final lineDyJs = res['lineDy'] as JSFloat32Array?;
    final lineDy = lineDyJs != null ? lineDyJs.toDart : Float32List(0);
    final rowsNum = res['rows'] as JSNumber?;
    final rows = rowsNum != null ? rowsNum.toDartInt : 0;
    final slotsJs = res['slots'] as JSArray?;
    final slots = <(double, double)>[];
    if (slotsJs != null) {
      for (var i = 0; i < slotsJs.length; i++) {
        final s = slotsJs[i] as JSArray;
        slots.add((
          (s[0] as JSNumber).toDartDouble,
          (s[1] as JSNumber).toDartDouble,
        ));
      }
    }
    return QvpLayout(
      scale: (res['scale'] as JSNumber).toDartDouble,
      offsetX: (res['offsetX'] as JSNumber).toDartDouble,
      offsetY: (res['offsetY'] as JSNumber).toDartDouble,
      contentW: (res['contentW'] as JSNumber).toDartDouble,
      contentH: (res['contentH'] as JSNumber).toDartDouble,
      lineSpacing: (res['lineSpacing'] as JSNumber).toDartDouble,
      lineDy: lineDy,
      slots: slots,
      fitScale: (res['fitScale'] as JSNumber).toDartDouble,
      fitX: (res['fitX'] as JSNumber).toDartDouble,
      fitY: (res['fitY'] as JSNumber).toDartDouble,
      reflowed: (res['reflowed'] as JSBoolean).toDart,
      rows: rows,
    );
  }

  static JSAny? _ornamentSpecToJs(Object? v) {
    if (v == null) return null;
    // an index below zero is one no set holds: the dress is refused, as on every platform
    if (v is int) return (v < 0 ? 0xfffffffe : v).toJS;
    if (v is String) return v.toJS;
    if (v is QvpOrnament) return v.index.toJS;
    throw ArgumentError.value(
      v,
      'ornament',
      'Must be an ornament, its index or a style name',
    );
  }

  /// The value of [values] whose name, at the same index of [names], is [name].
  static E _named<E>(List<String> names, List<E> values, String name) {
    final i = names.indexOf(name);
    if (i < 0) throw ArgumentError.value(name, 'name', 'Unknown $E');
    return values[i];
  }

  // ── Engine Info ──

  @override
  String get version => (js.callMethod<JSString>('version'.toJS)).toDart;

  @override
  int get formatVersion =>
      (js.callMethod<JSNumber>('formatVersion'.toJS)).toDartInt;

  @override
  String get engineName => 'qvp';

  @override
  int nameCount(int table) =>
      (js.callMethod<JSNumber>('nameCount'.toJS, table.toJS)).toDartInt;

  @override
  String name(int table, int id) =>
      (js.callMethod<JSString>('name'.toJS, table.toJS, id.toJS)).toDart;

  @override
  int nameId(int table, String s) =>
      (js.callMethod<JSNumber>('nameId'.toJS, table.toJS, s.toJS)).toDartInt;

  @override
  String markName(int m) =>
      (js.callMethod<JSString>('markName'.toJS, m.toJS)).toDart;

  @override
  String familyName(int f) =>
      (js.callMethod<JSString>('familyName'.toJS, f.toJS)).toDart;

  @override
  String kindName(int k) =>
      (js.callMethod<JSString>('kindName'.toJS, k.toJS)).toDart;

  @override
  String categoryName(int c) =>
      (js.callMethod<JSString>('categoryName'.toJS, c.toJS)).toDart;

  @override
  int markCategory(int m) =>
      (js.callMethod<JSNumber>('markCategory'.toJS, m.toJS)).toDartInt;

  @override
  int markFromName(String s) =>
      (js.callMethod<JSNumber>('markFromName'.toJS, s.toJS)).toDartInt;

  @override
  ({int rgba, bool statesAlpha})? parseColor(String text) {
    final r = js.callMethod<JSObject?>('parseColor'.toJS, text.toJS);
    if (r == null) return null;
    return (
      rgba: r.getProperty<JSNumber>('rgba'.toJS).toDartDouble.toInt(),
      statesAlpha: r.getProperty<JSBoolean>('statesAlpha'.toJS).toDart,
    );
  }

  @override
  QvpTarget? parseTarget(String text) {
    final r = js.callMethod<JSObject?>('parseTarget'.toJS, text.toJS);
    if (r == null) return null;
    int number(JSNumber n) => n.toDartDouble.toInt();
    final target = number(r.getProperty<JSNumber>('target'.toJS));
    final key = r.getProperty<JSArray<JSNumber>?>('wordKey'.toJS);
    if (key != null) {
      return QvpTarget(target, wordKey: key.toDart.map(number).toList());
    }
    int field(String name) => number(r.getProperty<JSNumber>(name.toJS));
    return QvpTarget(target, a: field('a'), b: field('b'), c: field('c'));
  }

  @override
  String arabic(int op, String s) =>
      (js.callMethod<JSString>('_arabic'.toJS, op.toJS, s.toJS)).toDart;

  @override
  QvpView viewZoomAbout(
    QvpView view,
    double focalX,
    double focalY,
    double factor, {
    double min = 0,
    double max = 0,
  }) {
    final opt = JSObject()
      ..['min'] = min.toJS
      ..['max'] = max.toJS;
    return _jsToView(
      js.callMethodVarArgs<JSObject>('viewZoomAbout'.toJS, [
        _viewToJs(view),
        focalX.toJS,
        focalY.toJS,
        factor.toJS,
        opt,
      ]),
    );
  }

  @override
  QvpView viewPan(QvpView view, double dx, double dy) => _jsToView(
    js.callMethod<JSObject>('viewPan'.toJS, _viewToJs(view), dx.toJS, dy.toJS),
  );

  @override
  QvpView viewClamp(
    QvpView view,
    double contentW,
    double contentH,
    double viewportW,
    double viewportH,
  ) => _jsToView(
    js.callMethodVarArgs<JSObject>('viewClamp'.toJS, [
      _viewToJs(view),
      contentW.toJS,
      contentH.toJS,
      viewportW.toJS,
      viewportH.toJS,
    ]),
  );

  @override
  int viewSwipe(double dx, double dy, double vx, double vy) =>
      (js.callMethodVarArgs<JSNumber>('viewSwipe'.toJS, [
        dx.toJS,
        dy.toJS,
        vx.toJS,
        vy.toJS,
      ])).toDartInt;

  @override
  int swipePages(double dx, double dy, double vx, double vy) =>
      (js.callMethodVarArgs<JSNumber>('swipePages'.toJS, [
        dx.toJS,
        dy.toJS,
        vx.toJS,
        vy.toJS,
      ])).toDartInt;

  @override
  void dispose() {}

  // ── Page Lifecycle ──

  /// A failed load as the native backend reports it, with the engine's reason.
  FormatException _loadError(String call) {
    final why = js.callMethod<JSString>('lastError'.toJS).toDart;
    return FormatException(why.isEmpty ? '$call failed' : '$call failed: $why');
  }

  @override
  (PageHandle, QvpPageData) pageLoad(Uint8List bytes) {
    final JSObject jsPage;
    try {
      jsPage = js.callMethod<JSObject>('loadPage'.toJS, bytes.toJS);
    } catch (_) {
      throw _loadError('qvp_page_load');
    }
    return (
      WebPageHandle(jsPage),
      QvpPageData(
        width: (jsPage['width'] as JSNumber).toDartDouble,
        height: (jsPage['height'] as JSNumber).toDartDouble,
        lineSpacing: (jsPage['lineSpacing'] as JSNumber).toDartDouble,
        page: (jsPage['page'] as JSNumber).toDartInt,
        nLines: (jsPage['nLines'] as JSNumber).toDartInt,
        nAyahs: (jsPage['nAyahs'] as JSNumber).toDartInt,
        nWords: (jsPage['nWords'] as JSNumber).toDartInt,
        nPaths: (jsPage['nPaths'] as JSNumber).toDartInt,
        nDecorations: (jsPage['nDecorations'] as JSNumber).toDartInt,
        ops: (jsPage['ops'] as JSUint8Array).toDart,
        pts: (jsPage['pts'] as JSFloat32Array).toDart,
        table: (jsPage['table'] as JSUint32Array).toDart,
        words: _readWords(jsPage),
        ayahs: _readAyahs(jsPage),
        lines: _readLines(jsPage),
        decorations: _readDecorations(jsPage),
      ),
    );
  }

  @override
  void pageFree(PageHandle handle) => _page(handle).callMethod('free'.toJS);

  List<QvpWordInfo> _readWords(JSObject p) {
    final arr = p['words'] as JSArray;
    return List<QvpWordInfo>.generate(arr.length, (i) {
      final w = arr[i] as JSQvpWord;
      return QvpWordInfo(
        index: w.index,
        surah: w.surah,
        ayah: w.ayah,
        word: w.word,
        line: w.line,
        ayahIndex: w.ayahIndex,
        lineIndex: w.lineIndex,
        x0: w.x0,
        y0: w.y0,
        x1: w.x1,
        y1: w.y1,
        text: w.text,
        firstPath: w.firstPath,
        nPaths: w.nPaths,
      );
    }, growable: false);
  }

  List<QvpAyahInfo> _readAyahs(JSObject p) {
    final arr = p['ayahs'] as JSArray;
    return List<QvpAyahInfo>.generate(arr.length, (i) {
      final a = arr[i] as JSQvpAyah;
      return QvpAyahInfo(
        index: a.index,
        surah: a.surah,
        ayah: a.ayah,
        fragment: a.fragment,
        fragments: a.fragments,
        flags: a.flags,
        rubuAlHizb: a.rubuAlHizb,
        firstWord: a.firstWord,
        nWords: a.nWords,
        ayahMarkDecoration: a.ayahMarkDecoration,
        x0: a.x0,
        y0: a.y0,
        x1: a.x1,
        y1: a.y1,
      );
    }, growable: false);
  }

  List<QvpLineInfo> _readLines(JSObject p) {
    final arr = p['lines'] as JSArray;
    return List<QvpLineInfo>.generate(arr.length, (i) {
      final l = arr[i] as JSQvpLine;
      return QvpLineInfo(
        index: l.index,
        lineNumber: l.lineNumber,
        isHeader: l.isHeader,
        firstWord: l.firstWord,
        nWords: l.nWords,
        x0: l.x0,
        y0: l.y0,
        x1: l.x1,
        y1: l.y1,
        bandY0: l.bandY0,
        bandY1: l.bandY1,
        center: l.center,
      );
    }, growable: false);
  }

  List<QvpDecorationInfo> _readDecorations(JSObject p) {
    final arr = p['decorations'] as JSArray;
    return List<QvpDecorationInfo>.generate(arr.length, (i) {
      final d = arr[i] as JSQvpDecoration;
      return QvpDecorationInfo(
        index: d.index,
        decoration: d.decoration,
        surah: d.surah,
        ayah: d.ayah,
        line: d.line,
        x0: d.x0,
        y0: d.y0,
        x1: d.x1,
        y1: d.y1,
        text: d.text,
        firstPath: d.firstPath,
        nPaths: d.nPaths,
      );
    }, growable: false);
  }

  // ── Page text & query ──

  @override
  String wordTextStandard(PageHandle handle, int wordIndex) => (_page(
    handle,
  ).callMethod<JSString>('wordTextStandard'.toJS, wordIndex.toJS)).toDart;

  @override
  List<QvpSign> wordSigns(PageHandle handle, int wordIndex) {
    final arr = _page(handle)
        .callMethod<JSArray>('wordSigns'.toJS, wordIndex.toJS);
    return List<QvpSign>.generate(arr.length, (i) {
      final g = arr[i] as JSObject;
      return QvpSign(
        kind: QvpSignKind.values.byName((g['kind'] as JSString).toDart),
        side: QvpSignSide.values.byName((g['side'] as JSString).toDart),
        sign: (g['sign'] as JSString).toDart,
      );
    }, growable: false);
  }

  @override
  ({int word, int index})? pathSign(PageHandle handle, int path) {
    final r = _page(handle)
        .callMethod<JSObject?>('pathSign'.toJS, _index(path).toJS);
    if (r == null) return null;
    return (
      word: (r['word'] as JSNumber).toDartInt,
      index: (r['index'] as JSNumber).toDartInt,
    );
  }

  @override
  int findWord(PageHandle handle, int surah, int ayah, int word) =>
      (_page(handle).callMethod<JSNumber>(
        'findWord'.toJS,
        surah.toJS,
        ayah.toJS,
        word.toJS,
      )).toDartInt;

  @override
  List<int> targetWords(PageHandle handle, QvpTarget target) => _readIntList(
    _page(handle).callMethod<JSArray>('targetWords'.toJS, _targetToJs(target)),
  );

  @override
  List<QvpSurah> surahs(PageHandle handle) {
    final arr = _page(handle).callMethod<JSArray>('surahs'.toJS);
    return List<QvpSurah>.generate(arr.length, (i) {
      final s = arr[i] as JSObject;
      return QvpSurah(
        number: (s['number'] as JSNumber).toDartInt,
        ayahCount: (s['ayahCount'] as JSNumber).toDartInt,
        hasSurahHeader: (s['hasSurahHeader'] as JSBoolean).toDart,
        hasBasmalah: (s['hasBasmalah'] as JSBoolean).toDart,
        place: (s['place'] as JSString).toDart,
        surahHeaderDecoration:
            (s['surahHeaderDecoration'] as JSNumber).toDartInt,
        arabic: (s['arabic'] as JSString).toDart,
        latin: (s['latin'] as JSString).toDart,
        english: (s['english'] as JSString).toDart,
      );
    }, growable: false);
  }

  @override
  List<QvpDivision> divisions(PageHandle handle) {
    final arr = _page(handle).callMethod<JSArray>('divisions'.toJS);
    return List<QvpDivision>.generate(arr.length, (i) {
      final d = arr[i] as JSObject;
      return QvpDivision(
        division: (d['division'] as JSString).toDart,
        line: (d['line'] as JSNumber).toDartInt,
        number: (d['number'] as JSNumber).toDartInt,
        surah: (d['surah'] as JSNumber).toDartInt,
        ayah: (d['ayah'] as JSNumber).toDartInt,
        ayahIndex: (d['ayahIndex'] as JSNumber).toDartInt,
      );
    }, growable: false);
  }

  @override
  List<QvpSurahHeader> surahHeaders(PageHandle handle, {required bool view}) {
    final arr = _page(
      handle,
    ).callMethod<JSArray>(view ? 'surahHeadersView'.toJS : 'surahHeaders'.toJS);
    return List<QvpSurahHeader>.generate(arr.length, (i) {
      final h = arr[i] as JSObject;
      return QvpSurahHeader(
        decoration: (h['decoration'] as JSNumber).toDartInt,
        surah: (h['surah'] as JSNumber).toDartInt,
        line: (h['line'] as JSNumber).toDartInt,
        x0: (h['x0'] as JSNumber).toDartDouble,
        y0: (h['y0'] as JSNumber).toDartDouble,
        x1: (h['x1'] as JSNumber).toDartDouble,
        y1: (h['y1'] as JSNumber).toDartDouble,
        titleX0: (h['titleX0'] as JSNumber).toDartDouble,
        titleY0: (h['titleY0'] as JSNumber).toDartDouble,
        titleX1: (h['titleX1'] as JSNumber).toDartDouble,
        titleY1: (h['titleY1'] as JSNumber).toDartDouble,
      );
    }, growable: false);
  }

  @override
  List<QvpAyahMark> ayahMarks(PageHandle handle, {required bool view}) {
    final arr = _page(handle)
        .callMethod<JSArray>(view ? 'ayahMarksView'.toJS : 'ayahMarks'.toJS);
    return List<QvpAyahMark>.generate(arr.length, (i) {
      final m = arr[i] as JSObject;
      return QvpAyahMark(
        decoration: (m['decoration'] as JSNumber).toDartInt,
        surah: (m['surah'] as JSNumber).toDartInt,
        ayah: (m['ayah'] as JSNumber).toDartInt,
        line: (m['line'] as JSNumber).toDartInt,
        cx: (m['cx'] as JSNumber).toDartDouble,
        cy: (m['cy'] as JSNumber).toDartDouble,
        r: (m['r'] as JSNumber).toDartDouble,
        ornamentPath: (m['ornamentPath'] as JSNumber).toDartInt,
        ayahNumberPath: (m['ayahNumberPath'] as JSNumber).toDartInt,
      );
    }, growable: false);
  }

  @override
  List<QvpRosette> rosettes(PageHandle handle) {
    final arr = _page(handle).callMethod<JSArray>('rosettes'.toJS);
    return List<QvpRosette>.generate(arr.length, (i) {
      final r = arr[i] as JSObject;
      return QvpRosette(
        decoration: (r['decoration'] as JSNumber).toDartInt,
        surah: (r['surah'] as JSNumber).toDartInt,
        ayah: (r['ayah'] as JSNumber).toDartInt,
        juz: (r['juz'] as JSNumber).toDartInt,
        hizb: (r['hizb'] as JSNumber).toDartInt,
        nisf: (r['nisf'] as JSNumber).toDartInt,
        rubuAlHizb: (r['rubuAlHizb'] as JSNumber).toDartInt,
        rubuAlHizbInHizb: (r['rubuAlHizbInHizb'] as JSNumber).toDartInt,
      );
    }, growable: false);
  }

  @override
  List<QvpSajdah> sajdahs(PageHandle handle) {
    final arr = _page(handle).callMethod<JSArray>('sajdahs'.toJS);
    return List<QvpSajdah>.generate(arr.length, (i) {
      final s = arr[i] as JSObject;
      return QvpSajdah(
        decoration: (s['decoration'] as JSNumber).toDartInt,
        surah: (s['surah'] as JSNumber).toDartInt,
        ayah: (s['ayah'] as JSNumber).toDartInt,
        signPath: (s['signPath'] as JSNumber).toDartInt,
      );
    }, growable: false);
  }

  @override
  List<(int, int)> ayahKeys(PageHandle handle) {
    final arr = _page(handle).callMethod<JSArray>('ayahKeys'.toJS);
    return List<(int, int)>.generate(arr.length, (i) {
      final pair = arr[i] as JSArray;
      return ((pair[0] as JSNumber).toDartInt, (pair[1] as JSNumber).toDartInt);
    }, growable: false);
  }

  @override
  ({int count, bool isComplete}) ayahWordCount(
    PageHandle handle,
    int surah,
    int ayah,
  ) {
    final res = _page(handle)
        .callMethod<JSObject>('ayahWordCount'.toJS, surah.toJS, ayah.toJS);
    return (
      count: (res['count'] as JSNumber).toDartInt,
      isComplete: (res['isComplete'] as JSBoolean).toDart,
    );
  }

  @override
  List<int>? reciteMap(PageHandle handle, int surah, int ayah, int nSegments) {
    final arr = _page(handle).callMethod<JSArray?>(
      'reciteMap'.toJS,
      surah.toJS,
      ayah.toJS,
      nSegments.toJS,
    );
    return arr == null ? null : _readIntList(arr);
  }

  @override
  String wordLabel(PageHandle handle, int wordIndex) => (_page(
    handle,
  ).callMethod<JSString>('wordLabel'.toJS, wordIndex.toJS)).toDart;

  @override
  String ayahLabel(PageHandle handle, int ayahIndex) => (_page(
    handle,
  ).callMethod<JSString>('ayahLabel'.toJS, ayahIndex.toJS)).toDart;

  @override
  String text(
    PageHandle handle,
    QvpTarget target,
    bool standard,
    bool signs,
    String wordSep,
    String lineSep,
  ) {
    final opt = JSObject()
      ..['standard'] = standard.toJS
      ..['signs'] = signs.toJS
      ..['wordSep'] = wordSep.toJS
      ..['lineSep'] = lineSep.toJS;
    return (_page(
      handle,
    ).callMethod<JSString>('text'.toJS, _targetToJs(target), opt)).toDart;
  }

  @override
  List<QvpMatch> search(
    PageHandle handle,
    String query, {
    String mode = 'includes',
    bool normalize = true,
    bool looseMatch = true,
    int limit = 0,
  }) {
    final opt = JSObject()
      ..['mode'] = mode.toJS
      ..['normalize'] = normalize.toJS
      ..['looseMatch'] = looseMatch.toJS
      ..['limit'] = limit.toJS;
    final arr = _page(handle)
        .callMethod<JSArray>('search'.toJS, query.toJS, opt);
    return List<QvpMatch>.generate(arr.length, (i) {
      final m = arr[i] as JSObject;
      return QvpMatch(
        word: (m['word'] as JSNumber).toDartInt,
        index: (m['index'] as JSNumber).toDartInt,
        isLooseMatch: (m['isLooseMatch'] as JSBoolean).toDart,
        wordKey: (m['wordKey'] as JSString).toDart,
        text: (m['text'] as JSString).toDart,
      );
    }, growable: false);
  }

  @override
  String citation(PageHandle handle, List<int> words) =>
      (_page(handle).callMethod<JSString>(
        'citation'.toJS,
        Uint32List.fromList(words).toJS,
      )).toDart;

  // ── Letters ──
  // qvp.js answers -1 for QVP_NONE and gives a mark as its id and its name.

  /// -1 and every other negative index as `QVP_NONE`, as qvp.js reads it.
  static int _index(int v) => v < 0 ? qvpNone : v;

  @override
  bool attachLetters(PageHandle handle, List<int> bytes) =>
      (_page(handle).callMethod<JSBoolean>(
        'attachLetters'.toJS,
        Uint8List.fromList(bytes).toJS,
      )).toDart;

  @override
  QvpPageGeometry pageGeometry(PageHandle handle) {
    final p = _page(handle);
    return QvpPageGeometry(
      nPaths: (p['nPaths'] as JSNumber).toDartInt,
      ops: (p['ops'] as JSUint8Array).toDart,
      pts: (p['pts'] as JSFloat32Array).toDart,
      table: (p['table'] as JSUint32Array).toDart,
    );
  }

  @override
  bool hasLetters(PageHandle handle) =>
      (_page(handle).callMethod<JSBoolean>('hasLetters'.toJS)).toDart;

  @override
  int letterCount(PageHandle handle, int word) => (_page(
    handle,
  ).callMethod<JSNumber>('letterCount'.toJS, _index(word).toJS)).toDartInt;

  static List<QvpLetterMember> _readMembers(JSArray arr) =>
      List<QvpLetterMember>.generate(arr.length, (i) {
        final m = arr[i] as JSObject;
        return QvpLetterMember(
          path: (m['path'] as JSNumber).toDartInt,
          at: (m['at'] as JSNumber).toDartInt,
          mark: (m['mark'] as JSNumber).toDartInt,
          markName: (m['markName'] as JSString).toDart,
          isBody: (m['isBody'] as JSBoolean).toDart,
          isCut: (m['isCut'] as JSBoolean).toDart,
        );
      }, growable: false);

  @override
  QvpLetter? letterInfo(PageHandle handle, int word, int letter) {
    final l = _page(handle).callMethod<JSObject?>(
      'letter'.toJS,
      _index(word).toJS,
      _index(letter).toJS,
    );
    if (l == null) return null;
    final box = l['box'] as JSObject;
    int n(JSObject o, String k) => (o[k] as JSNumber).toDartInt;
    double f(String k) => (box[k] as JSNumber).toDartDouble;
    final members = _readMembers(l['members'] as JSArray);
    return QvpLetter(
      word: n(l, 'word'),
      index: n(l, 'index'),
      at: n(l, 'at'),
      codePoint: n(l, 'codePoint'),
      nMembers: n(l, 'nMembers'),
      nMarks: n(l, 'nMarks'),
      moreAt: n(l, 'moreAt'),
      nMoreAt: n(l, 'nMoreAt'),
      x0: f('x0'),
      y0: f('y0'),
      x1: f('x1'),
      y1: f('y1'),
      hasInk: (l['hasInk'] as JSBoolean).toDart,
      members: members,
    );
  }

  @override
  List<QvpLetterMember> letterMembers(
    PageHandle handle,
    int word,
    int letter,
  ) => _readMembers(
    _page(handle).callMethod<JSArray>(
      'letterMembers'.toJS,
      _index(word).toJS,
      _index(letter).toJS,
    ),
  );

  @override
  ({int letter, int at, int sign})? pathLetter(PageHandle handle, int path) {
    final r = _page(handle)
        .callMethod<JSObject?>('pathLetter'.toJS, _index(path).toJS);
    if (r == null) return null;
    return (
      letter: (r['letter'] as JSNumber).toDartInt,
      at: (r['at'] as JSNumber).toDartInt,
      sign: (r['sign'] as JSNumber).toDartInt,
    );
  }

  @override
  int? letterAtOffset(PageHandle handle, int word, int at) {
    final l = (_page(handle).callMethod<JSNumber>(
      'letterAtOffset'.toJS,
      _index(word).toJS,
      // qvp.js takes -1 for none
      (at < 0 ? -1 : at).toJS,
    )).toDartInt;
    return l < 0 ? null : l;
  }

  JSObject _letterQueryToJs(QvpLetterQuery q) => JSObject()
    ..['scope'] = _targetToJs(q.target)
    ..['text'] = q.codePoint.toJS
    ..['mark'] = q.markId.toJS
    ..['part'] = q.part.toJS;

  @override
  List<({int word, int letter})> findLetters(
    PageHandle handle,
    QvpLetterQuery query,
  ) {
    final arr = _page(handle)
        .callMethod<JSArray>('findLetters'.toJS, _letterQueryToJs(query));
    return List<({int word, int letter})>.generate(arr.length, (i) {
      final o = arr[i] as JSObject;
      return (
        word: (o['word'] as JSNumber).toDartInt,
        letter: (o['letter'] as JSNumber).toDartInt,
      );
    }, growable: false);
  }

  @override
  int styleLetters(
    PageHandle handle,
    QvpLetterQuery query,
    int color, {
    int transitionMs = 0,
    int layer = 0,
  }) {
    final opt = JSObject()
      ..['transitionMs'] = transitionMs.toJS
      ..['layer'] = layer.toJS;
    return (_page(handle).callMethod<JSNumber>(
      'styleLetters'.toJS,
      _letterQueryToJs(query),
      color.toJS,
      opt,
    )).toDartInt;
  }

  static JSObject? _hitOptionsToJs(QvpHitOptions? o) => o == null
      ? null
      : (JSObject()
          ..['maxDistance'] = o.maxDistance.toJS
          ..['gapBias'] = o.gapBias.toJS
          ..['preferExact'] = o.preferExact.toJS);

  static QvpLetterHit? _readLetterHit(JSObject? h) {
    if (h == null) return null;
    int n(String k) => (h[k] as JSNumber).toDartInt;
    return QvpLetterHit(
      word: n('word'),
      letter: n('letter'),
      path: n('path'),
      at: n('at'),
      line: n('line'),
      sign: n('sign'),
      distance: (h['distance'] as JSNumber).toDartDouble,
      mark: n('mark'),
      markName: (h['markName'] as JSString).toDart,
      isExact: (h['isExact'] as JSBoolean).toDart,
      isBody: (h['isBody'] as JSBoolean).toDart,
    );
  }

  @override
  QvpLetterHit? hitTestLetter(
    PageHandle handle,
    double x,
    double y,
    QvpHitOptions? options,
  ) => _readLetterHit(
    _page(handle).callMethod<JSObject?>(
      'hitTestLetter'.toJS,
      x.toJS,
      y.toJS,
      _hitOptionsToJs(options),
    ),
  );

  @override
  QvpLetterHit? hitTestLetterView(
    PageHandle handle,
    double viewX,
    double viewY,
    QvpHitOptions? options,
  ) => _readLetterHit(
    _page(handle).callMethod<JSObject?>(
      'hitTestLetterView'.toJS,
      viewX.toJS,
      viewY.toJS,
      _hitOptionsToJs(options),
    ),
  );

  // ── Hit Testing ──

  @override
  QvpHit? hitTestExact(PageHandle handle, double x, double y) => _readHit(
    _page(handle).callMethod<JSObject?>('hitTestExact'.toJS, x.toJS, y.toJS),
  );

  @override
  QvpHit? hitTestExactView(PageHandle handle, double viewX, double viewY) =>
      _readHit(
        _page(handle).callMethod<JSObject?>(
          'hitTestExactView'.toJS,
          viewX.toJS,
          viewY.toJS,
        ),
      );

  @override
  QvpHit? hitTest(
    PageHandle handle,
    double x,
    double y,
    QvpHitOptions options,
  ) {
    final opt = JSObject()
      ..['maxDistance'] = options.maxDistance.toJS
      ..['gapBias'] = options.gapBias.toJS
      ..['preferExact'] = options.preferExact.toJS;
    return _readHit(
      _page(handle).callMethod<JSObject?>('hitTest'.toJS, x.toJS, y.toJS, opt),
    );
  }

  @override
  QvpHit? hitTestView(
    PageHandle handle,
    double viewX,
    double viewY,
    QvpHitOptions options,
  ) {
    final opt = JSObject()
      ..['maxDistance'] = options.maxDistance.toJS
      ..['gapBias'] = options.gapBias.toJS
      ..['preferExact'] = options.preferExact.toJS;
    return _readHit(
      _page(
        handle,
      ).callMethod<JSObject?>('hitTestView'.toJS, viewX.toJS, viewY.toJS, opt),
    );
  }

  @override
  List<QvpLineBand> lineBands(PageHandle handle) {
    final arr = _page(handle).callMethod<JSArray>('lineBands'.toJS);
    return List<QvpLineBand>.generate(arr.length, (i) {
      final b = arr[i] as JSObject;
      return QvpLineBand(
        line: (b['line'] as JSNumber).toDartInt,
        lineNumber: (b['lineNumber'] as JSNumber).toDartInt,
        y0: (b['y0'] as JSNumber).toDartDouble,
        y1: (b['y1'] as JSNumber).toDartDouble,
        mid: (b['mid'] as JSNumber).toDartDouble,
        inkY0: (b['inkY0'] as JSNumber).toDartDouble,
        inkY1: (b['inkY1'] as JSNumber).toDartDouble,
      );
    }, growable: false);
  }

  @override
  List<QvpHitArea> hitAreas(
    PageHandle handle,
    double gapBias, {
    required bool view,
  }) {
    final arr = _page(handle).callMethod<JSArray>(
      view ? 'hitAreasView'.toJS : 'hitAreas'.toJS,
      gapBias.toJS,
    );
    return List<QvpHitArea>.generate(arr.length, (i) {
      final a = arr[i] as JSObject;
      return QvpHitArea(
        word: (a['word'] as JSNumber).toDartInt,
        line: (a['line'] as JSNumber).toDartInt,
        x0: (a['x0'] as JSNumber).toDartDouble,
        y0: (a['y0'] as JSNumber).toDartDouble,
        x1: (a['x1'] as JSNumber).toDartDouble,
        y1: (a['y1'] as JSNumber).toDartDouble,
        inkX0: (a['inkX0'] as JSNumber).toDartDouble,
        inkY0: (a['inkY0'] as JSNumber).toDartDouble,
        inkX1: (a['inkX1'] as JSNumber).toDartDouble,
        inkY1: (a['inkY1'] as JSNumber).toDartDouble,
      );
    }, growable: false);
  }

  // ── Layout & Zoom ──

  @override
  QvpLayout layout(PageHandle handle, QvpLayoutSpec spec) => _readLayoutObject(
    _page(handle).callMethod<JSObject>('layout'.toJS, _specToJs(spec)),
  );

  @override
  QvpZoomChange zoomPinch(
    PageHandle handle,
    QvpLayoutSpec spec,
    QvpZoom zoom,
    QvpView view,
    double factor,
    double focalX,
    double focalY,
  ) => _jsToZoomChange(
    _page(handle).callMethodVarArgs<JSObject>('zoomPinch'.toJS, [
      _specToJs(spec),
      _zoomToJs(zoom),
      _viewToJs(view),
      factor.toJS,
      focalX.toJS,
      focalY.toJS,
    ]),
  );

  @override
  QvpZoomChange zoomToStep(
    PageHandle handle,
    QvpLayoutSpec spec,
    QvpZoom zoom,
    int step,
    QvpView view,
  ) => _jsToZoomChange(
    _page(handle).callMethodVarArgs<JSObject>('zoomToStep'.toJS, [
      _specToJs(spec),
      _zoomToJs(zoom),
      step.toJS,
      _viewToJs(view),
    ]),
  );

  @override
  QvpZoom zoomMode(
    PageHandle handle,
    QvpLayoutSpec spec,
    QvpZoom zoom,
    QvpZoomMode mode,
  ) => _jsToZoom(
    _page(handle).callMethod<JSObject>(
      'zoomMode'.toJS,
      _specToJs(spec),
      _zoomToJs(zoom),
      mode.name.toJS,
    ),
  );

  @override
  QvpLayoutSpec zoomSpec(PageHandle handle, QvpLayoutSpec spec, QvpZoom zoom) {
    final s = _page(
      handle,
    ).callMethod<JSObject>('zoomSpec'.toJS, _specToJs(spec), _zoomToJs(zoom));
    final r = s['reflow'] as JSObject?;
    final z = r == null ? 0.0 : (r['zoom'] as JSNumber?)?.toDartDouble ?? 0.0;
    return withReflowZoom(spec, z);
  }

  @override
  QvpZoom zoomCarried(PageHandle handle, QvpLayoutSpec spec, QvpZoom zoom) =>
      _jsToZoom(
        _page(handle).callMethod<JSObject>(
          'zoomCarried'.toJS,
          _specToJs(spec),
          _zoomToJs(zoom),
        ),
      );

  @override
  double zoomAtStep(PageHandle handle, QvpLayoutSpec spec, int step) =>
      (_page(handle).callMethod<JSNumber>(
        'zoomAtStep'.toJS,
        _specToJs(spec),
        step.toJS,
      )).toDartDouble;

  @override
  Float32List zoomSteps(PageHandle handle, QvpLayoutSpec spec) {
    final arr = _page(handle)
        .callMethod<JSArray>('zoomSteps'.toJS, _specToJs(spec));
    final list = Float32List(arr.length);
    for (var i = 0; i < arr.length; i++) {
      list[i] = (arr[i] as JSNumber).toDartDouble;
    }
    return list;
  }

  @override
  double reflowMaxZoom(PageHandle handle, QvpLayoutSpec spec) => (_page(
    handle,
  ).callMethod<JSNumber>('reflowMaxZoom'.toJS, _specToJs(spec))).toDartDouble;

  @override
  bool isZoomed(QvpZoom zoom, QvpView view, double fitScale) =>
      (js.callMethod<JSBoolean>(
        'zoomIsZoomed'.toJS,
        _zoomToJs(zoom),
        _viewToJs(view),
        fitScale.toJS,
      )).toDart;

  @override
  QvpSideways sidewaysDrag(
    PageHandle handle,
    QvpZoom zoom,
    QvpView view,
    double fitScale,
  ) {
    final res = (_page(handle).callMethod<JSString>(
      'sidewaysDrag'.toJS,
      _zoomToJs(zoom),
      _viewToJs(view),
      fitScale.toJS,
    )).toDart;
    return res == 'turnPage' ? QvpSideways.turnPage : QvpSideways.pan;
  }

  @override
  int layoutDrawRevision(PageHandle handle) =>
      (_page(handle).callMethod<JSNumber>('layoutDrawRevision'.toJS)).toDartInt;

  @override
  List<QvpDraw> layoutDrawList(
    PageHandle handle, {
    double bandTop = 0,
    double bandBottom = 0,
  }) {
    final list = (_page(handle).callMethod<JSUint32Array>(
      'layoutDrawList'.toJS,
      bandTop.toJS,
      bandBottom.toJS,
    )).toDart;
    final n = list.length ~/ 2;
    return List<QvpDraw>.generate(
      n,
      (i) => QvpDraw(list[i * 2], list[i * 2 + 1]),
      growable: false,
    );
  }

  @override
  List<QvpPlacement> layoutPlacements(PageHandle handle) {
    final list = (_page(
      handle,
    ).callMethod<JSFloat32Array>('layoutPlacements'.toJS)).toDart;
    final n = list.length ~/ 4;
    return List<QvpPlacement>.generate(
      n,
      (i) => QvpPlacement(
        list[i * 4],
        list[i * 4 + 1],
        list[i * 4 + 2],
        list[i * 4 + 3],
      ),
      growable: false,
    );
  }

  @override
  QvpLayout? readLayout(PageHandle handle) {
    final cur = _page(handle)['currentLayout'] as JSObject?;
    return cur != null ? _readLayoutObject(cur) : null;
  }

  @override
  int? layoutWordRow(PageHandle handle, int word) => (_page(
    handle,
  ).callMethod<JSNumber?>('layoutWordRow'.toJS, word.toJS))?.toDartInt;

  @override
  Uint32List layoutRowWords(PageHandle handle, int row) => (_page(
    handle,
  ).callMethod<JSUint32Array>('layoutRowWords'.toJS, row.toJS)).toDart;

  @override
  ({int nLines, double lineSpacing}) pageGrid(PageHandle handle) {
    final g = _page(handle)['grid'] as JSObject;
    return (
      nLines: (g['nLines'] as JSNumber).toDartInt,
      lineSpacing: (g['lineSpacing'] as JSNumber).toDartDouble,
    );
  }

  @override
  double layoutWastedFraction(PageHandle handle, QvpLayoutSpec spec) =>
      (_page(handle).callMethod<JSNumber>(
        'layoutWastedFraction'.toJS,
        _specToJs(spec),
      )).toDartDouble;

  @override
  double layoutPrintedHeight(PageHandle handle, QvpLayoutSpec spec) =>
      (_page(handle).callMethod<JSNumber>(
        'layoutPrintedHeight'.toJS,
        _specToJs(spec),
      )).toDartDouble;

  @override
  double layoutLineSpacingToFill(
    PageHandle handle,
    QvpLayoutSpec spec,
    double max,
  ) => (_page(handle).callMethod<JSNumber>(
    'layoutLineSpacingToFill'.toJS,
    _specToJs(spec),
    max.toJS,
  )).toDartDouble;

  @override
  QvpView viewAnchor(
    PageHandle handle,
    QvpView view,
    int word,
    double nx,
    double ny,
    double toX,
    double toY,
    double viewportW,
    double viewportH,
  ) => _jsToView(
    _page(handle).callMethodVarArgs<JSObject>('viewAnchor'.toJS, [
      _viewToJs(view),
      word.toJS,
      nx.toJS,
      ny.toJS,
      toX.toJS,
      toY.toJS,
      viewportW.toJS,
      viewportH.toJS,
    ]),
  );

  @override
  QvpInkBand layoutInkBand(
    PageHandle handle,
    QvpView view,
    double viewportW,
    double viewportH,
    double maxHeight,
    double maxPixels,
  ) {
    final options = JSObject()
      ..['maxHeight'] = maxHeight.toJS
      ..['maxPixels'] = maxPixels.toJS;
    final res = _page(handle).callMethod<JSObject>(
      'layoutInkBand'.toJS,
      _viewToJs(view),
      viewportW.toJS,
      viewportH.toJS,
      options,
    );
    return QvpInkBand(
      top: (res['top'] as JSNumber).toDartDouble,
      height: (res['height'] as JSNumber).toDartDouble,
    );
  }

  @override
  ({double x, double y}) viewToLayout(
    PageHandle handle,
    QvpView view,
    double viewX,
    double viewY,
  ) {
    final res = _page(handle).callMethod<JSObject>(
      'viewToLayout'.toJS,
      _viewToJs(view),
      viewX.toJS,
      viewY.toJS,
    );
    return (
      x: (res['x'] as JSNumber).toDartDouble,
      y: (res['y'] as JSNumber).toDartDouble,
    );
  }

  @override
  ({double x0, double y0, double x1, double y1}) wordBoundsView(
    PageHandle handle,
    int wordIndex,
  ) {
    final res = _page(handle)
        .callMethod<JSObject>('wordBoundsView'.toJS, wordIndex.toJS);
    return (
      x0: (res['x0'] as JSNumber).toDartDouble,
      y0: (res['y0'] as JSNumber).toDartDouble,
      x1: (res['x1'] as JSNumber).toDartDouble,
      y1: (res['y1'] as JSNumber).toDartDouble,
    );
  }

  // ── Page Styling & Themes ──

  @override
  int style(
    PageHandle handle,
    QvpSelector sel,
    int color, {
    int transitionMs = 0,
    int layer = 0,
  }) {
    final opt = JSObject()
      ..['transitionMs'] = transitionMs.toJS
      ..['layer'] = layer.toJS;
    return (_page(handle).callMethod<JSNumber>(
      'style'.toJS,
      _selToJs(sel),
      color.toJS,
      opt,
    )).toDartInt;
  }

  @override
  int styleTarget(
    PageHandle handle,
    QvpTarget target,
    int color, {
    int transitionMs = 0,
    int layer = 0,
  }) {
    final opt = JSObject()
      ..['transitionMs'] = transitionMs.toJS
      ..['layer'] = layer.toJS;
    return (_page(handle).callMethod<JSNumber>(
      'styleTarget'.toJS,
      _targetToJs(target),
      color.toJS,
      opt,
    )).toDartInt;
  }

  @override
  int removeStyle(PageHandle handle, int styleHandle) => (_page(
    handle,
  ).callMethod<JSNumber>('removeStyle'.toJS, styleHandle.toJS)).toDartInt;

  @override
  int recolorStyle(
    PageHandle handle,
    int styleHandle,
    int color,
    int transitionMs,
  ) => (_page(handle).callMethod<JSNumber>(
    'recolorStyle'.toJS,
    styleHandle.toJS,
    color.toJS,
    transitionMs.toJS,
  )).toDartInt;

  @override
  int hide(PageHandle handle, QvpSelector sel) => (_page(
    handle,
  ).callMethod<JSNumber>('hide'.toJS, _selToJs(sel))).toDartInt;

  @override
  void clearStyles(PageHandle handle) =>
      _page(handle).callMethod('clearStyles'.toJS);

  @override
  void clearLayer(PageHandle handle, int layer) =>
      _page(handle).callMethod('clearLayer'.toJS, layer.toJS);

  @override
  void setDefaultColor(PageHandle handle, int color) =>
      _page(handle).callMethod('setDefaultColor'.toJS, color.toJS);

  @override
  int theme(PageHandle handle, QvpTheme t) {
    final marksObj = JSObject();
    for (final e in t.marks.entries) {
      marksObj[e.key.toString()] = rgba(e.value).toJS;
    }
    final obj = JSObject()
      ..['ink'] = (t.ink == null ? 0 : rgba(t.ink!)).toJS
      ..['diacritics'] = (t.diacritics == null ? 0 : rgba(t.diacritics!)).toJS
      ..['dots'] = (t.dots == null ? 0 : rgba(t.dots!)).toJS
      ..['waqf'] = (t.waqf == null ? 0 : rgba(t.waqf!)).toJS
      ..['sifr'] = (t.sifr == null ? 0 : rgba(t.sifr!)).toJS
      ..['ayahMark'] = (t.ayahMark == null ? 0 : rgba(t.ayahMark!)).toJS
      ..['ayahNumber'] = (t.ayahNumber == null ? 0 : rgba(t.ayahNumber!)).toJS
      ..['surahHeader'] =
          (t.surahHeader == null ? 0 : rgba(t.surahHeader!)).toJS
      ..['transitionMs'] = t.transitionMs.toJS
      ..['marks'] = marksObj;
    return (_page(handle).callMethod<JSNumber>('theme'.toJS, obj)).toDartInt;
  }

  @override
  List<int> styleHandles(PageHandle handle) =>
      _readIntList(_page(handle).callMethod<JSArray>('styleHandles'.toJS));

  // ── Clock & Display List ──

  @override
  bool tick(PageHandle handle, double nowMs) =>
      (_page(handle).callMethod<JSBoolean>('tick'.toJS, nowMs.toJS)).toDart;

  @override
  Uint32List colors(PageHandle handle, int nPaths) =>
      (_page(handle).callMethod<JSUint32Array>('colors'.toJS)).toDart;

  @override
  List<QvpStyledPath> styledPaths(PageHandle handle) {
    final arr = _page(handle).callMethod<JSArray>('styledPaths'.toJS);
    return List<QvpStyledPath>.generate(arr.length, (i) {
      final pair = arr[i] as JSArray;
      return (
        path: (pair[0] as JSNumber).toDartInt,
        color: (pair[1] as JSNumber).toDartInt,
      );
    }, growable: false);
  }

  @override
  int colorOf(PageHandle handle, int path) =>
      (_page(handle).callMethod<JSNumber>('colorOf'.toJS, path.toJS)).toDartInt;

  // ── Highlights ──

  @override
  int highlight(PageHandle handle, QvpTarget target, QvpHighlightStyle style) =>
      (_page(handle).callMethod<JSNumber>(
        'highlight'.toJS,
        _targetToJs(target),
        _hlToJs(style),
      )).toDartInt;

  @override
  bool moveHighlight(
    PageHandle handle,
    int highlightHandle,
    QvpTarget target,
  ) => (_page(handle).callMethod<JSBoolean>(
    'moveHighlight'.toJS,
    highlightHandle.toJS,
    _targetToJs(target),
  )).toDart;

  @override
  bool restyleHighlight(
    PageHandle handle,
    int highlightHandle,
    QvpHighlightStyle style,
  ) => (_page(handle).callMethod<JSBoolean>(
    'restyleHighlight'.toJS,
    highlightHandle.toJS,
    _hlToJs(style),
  )).toDart;

  @override
  bool removeHighlight(PageHandle handle, int highlightHandle) => (_page(
    handle,
  ).callMethod<JSBoolean>('removeHighlight'.toJS, highlightHandle.toJS)).toDart;

  @override
  void clearHighlights(PageHandle handle) =>
      _page(handle).callMethod('clearHighlights'.toJS);

  @override
  List<int> highlightHandles(PageHandle handle) =>
      _readIntList(_page(handle).callMethod<JSArray>('highlightHandles'.toJS));

  @override
  List<int> highlightWords(PageHandle handle, int highlightHandle) =>
      _readIntList(
        _page(handle)
            .callMethod<JSArray>('highlightWords'.toJS, highlightHandle.toJS),
      );

  @override
  List<QvpBox> highlightBoxesView(PageHandle handle) =>
      _readBoxes(_page(handle).callMethod<JSArray>('highlightBoxesView'.toJS));

  @override
  List<QvpBox> wordBands(
    PageHandle handle,
    List<int> ws, {
    required bool view,
    required bool inkHeight,
    required double padX,
    required double padY,
  }) {
    final opt = JSObject()
      ..['height'] = (inkHeight ? 'ink' : 'lineSpacing').toJS
      ..['padX'] = padX.toJS
      ..['padY'] = padY.toJS;
    return _readBoxes(
      _page(handle).callMethod<JSArray>(
        view ? 'wordBandsView'.toJS : 'wordBands'.toJS,
        Uint32List.fromList(ws).toJS,
        opt,
      ),
    );
  }

  // ── Selection ──

  @override
  void selectionBand(PageHandle handle, QvpHighlightStyle? style) => _page(
    handle,
  ).callMethod('selectionBand'.toJS, style == null ? null : _hlToJs(style));

  @override
  String pageLabel(PageHandle handle, int language, [AtlasHandle? atlas]) =>
      _page(handle)
          .callMethod<JSString>(
            'pageLabel'.toJS,
            (language == 1 ? 'ar' : 'en').toJS,
            atlas == null ? null : _atlas(atlas),
          )
          .toDart;

  @override
  QvpPlacement? decorationPlacement(PageHandle handle, int decoration) {
    final p = _page(handle).callMethod<JSObject?>(
      'decorationPlacement'.toJS,
      _index(decoration).toJS,
    );
    if (p == null) return null;
    double of(String k) => (p[k] as JSNumber).toDartDouble;
    return QvpPlacement(of('dx'), of('dy'), of('kx'), of('ky'));
  }

  @override
  void select(PageHandle handle, int anchor, int focus) =>
      _page(handle).callMethod('select'.toJS, anchor.toJS, focus.toJS);

  @override
  List<int> selection(PageHandle handle) =>
      _readIntList(_page(handle).callMethod<JSArray>('selection'.toJS));

  @override
  String selectionText(
    PageHandle handle,
    bool standard,
    bool signs,
    bool citation,
  ) {
    final opt = JSObject()
      ..['standard'] = standard.toJS
      ..['signs'] = signs.toJS
      ..['citation'] = citation.toJS;
    return (_page(
      handle,
    ).callMethod<JSString>('selectionText'.toJS, opt)).toDart;
  }

  // ── Masks & Memorisation ──

  @override
  void mask(PageHandle handle, QvpTarget target, int mode) => _page(handle)
      .callMethod(
        'mask'.toJS,
        _targetToJs(target),
        _maskModeNames[mode.clamp(0, 2)].toJS,
      );

  @override
  void maskFrom(PageHandle handle, int wordIndex, int mode) => _page(handle)
      .callMethod(
        'maskFrom'.toJS,
        wordIndex.toJS,
        _maskModeNames[mode.clamp(0, 2)].toJS,
      );

  @override
  void maskOptions(
    PageHandle handle,
    int blockColor,
    double padX,
    double padY,
    double radius,
    bool reverse,
  ) {
    final opt = JSObject()
      ..['blockColor'] = blockColor.toJS
      ..['padX'] = padX.toJS
      ..['padY'] = padY.toJS
      ..['radius'] = radius.toJS
      ..['reverse'] = reverse.toJS;
    _page(handle).callMethod('maskOptions'.toJS, opt);
  }

  @override
  void maskTransition(PageHandle handle, int transitionMs) =>
      _page(handle).callMethod('maskTransition'.toJS, transitionMs.toJS);

  @override
  int unmaskNext(PageHandle handle, int n) =>
      (_page(handle).callMethod<JSNumber>('unmaskNext'.toJS, n.toJS)).toDartInt;

  @override
  int maskBack(PageHandle handle, int n) =>
      (_page(handle).callMethod<JSNumber>('maskBack'.toJS, n.toJS)).toDartInt;

  @override
  bool unmaskWord(PageHandle handle, int wordIndex) => (_page(
    handle,
  ).callMethod<JSBoolean>('unmaskWord'.toJS, wordIndex.toJS)).toDart;

  @override
  bool maskWord(PageHandle handle, int wordIndex) => (_page(
    handle,
  ).callMethod<JSBoolean>('maskWord'.toJS, wordIndex.toJS)).toDart;

  @override
  void unmaskAll(PageHandle handle) =>
      _page(handle).callMethod('unmaskAll'.toJS);

  @override
  void maskAll(PageHandle handle) => _page(handle).callMethod('maskAll'.toJS);

  @override
  void removeMask(PageHandle handle) =>
      _page(handle).callMethod('removeMask'.toJS);

  @override
  List<int> maskHidden(PageHandle handle) =>
      _readIntList(_page(handle).callMethod<JSArray>('maskHidden'.toJS));

  @override
  List<int> maskWords(PageHandle handle) =>
      _readIntList(_page(handle).callMethod<JSArray>('maskWords'.toJS));

  @override
  List<QvpBox> maskBoxesView(PageHandle handle) =>
      _readBoxes(_page(handle).callMethod<JSArray>('maskBoxesView'.toJS));

  // ── Reveal ──

  @override
  int revealStart(
    PageHandle handle, {
    required int lit,
    required bool byAyah,
    required int grey,
    required int ink,
    required bool ayahMarks,
    required int transitionMs,
  }) {
    final opt = JSObject()
      ..['lit'] = lit.toJS
      ..['byAyah'] = byAyah.toJS
      ..['grey'] = grey.toJS
      ..['ink'] = ink.toJS
      ..['ayahMarks'] = ayahMarks.toJS
      ..['transitionMs'] = transitionMs.toJS;
    return (_page(
      handle,
    ).callMethod<JSNumber>('revealStart'.toJS, opt)).toDartInt;
  }

  @override
  bool revealGoto(PageHandle handle, int at) =>
      (_page(handle).callMethod<JSBoolean>('revealGoto'.toJS, at.toJS)).toDart;

  @override
  int? revealPosition(PageHandle handle) =>
      (_page(handle).callMethod<JSNumber?>('revealPosition'.toJS))?.toDartInt;

  @override
  int revealStepCount(PageHandle handle) =>
      (_page(handle).callMethod<JSNumber>('revealStepCount'.toJS)).toDartInt;

  @override
  int revealStepOf(PageHandle handle, int wordIndex) => (_page(
    handle,
  ).callMethod<JSNumber>('revealStepOf'.toJS, wordIndex.toJS)).toDartInt;

  @override
  void revealStop(PageHandle handle) =>
      _page(handle).callMethod('revealStop'.toJS);

  // ── Dress ──

  @override
  bool dress(PageHandle page, OrnamentsHandle set, QvpDressSpec spec) {
    final p = _page(page);
    final opt = _dressSpecToJs(spec);
    return p.callMethod<JSObject?>('dress'.toJS, _ornaments(set), opt) != null;
  }

  /// A dress spec as qvp.js takes it.
  JSObject _dressSpecToJs(QvpDressSpec spec) {
    final opt = JSObject()
      ..['labels'] = [
        for (final l in spec.labels) _dressLabelNames[l.index].toJS,
      ].toJS
      ..['gap'] = spec.gap.toJS
      ..['gapY'] = spec.gapY.toJS
      ..['bandGap'] = spec.bandGap.toJS
      ..['ayahMarkScale'] = spec.ayahMarkScale.toJS
      ..['pageFrameScale'] = spec.pageFrameScale.toJS
      ..['labelScale'] = spec.labelScale.toJS
      ..['atBinding'] = spec.atBinding.toJS
      ..['dark'] = spec.dark.toJS
      ..['lineArt'] = [
        for (final k in spec.lineArt)
          if (k != QvpOrnamentKind.lettering) _ornamentKindNames[k.index].toJS,
      ].toJS;
    if (spec.style != null) opt['style'] = spec.style!.toJS;
    final ayahVal = _ornamentSpecToJs(spec.ayahMark);
    if (ayahVal != null) opt['ayahMark'] = ayahVal;
    final headerVal = _ornamentSpecToJs(spec.surahHeader);
    if (headerVal != null) opt['surahHeader'] = headerVal;
    final frameVal = _ornamentSpecToJs(spec.pageFrame);
    if (frameVal != null) opt['pageFrame'] = frameVal;
    final marginVal = _ornamentSpecToJs(spec.marginFrame);
    if (marginVal != null) opt['marginFrame'] = marginVal;
    final letteringVal = _ornamentSpecToJs(spec.lettering);
    if (letteringVal != null) opt['lettering'] = letteringVal;
    if (spec.colors.isNotEmpty) {
      opt['colors'] = [
        for (final (o, part, col) in spec.colors)
          [_ornamentSpecToJs(o) ?? 0.toJS, part.toJS, rgba(col).toJS].toJS,
      ].toJS;
    }
    return opt;
  }

  @override
  void undress(PageHandle page) => _page(page).callMethod('undress'.toJS);

  @override
  QvpDressInfo? dressInfo(PageHandle page) {
    final info = _page(page).callMethod<JSObject?>('dressInfo'.toJS);
    if (info == null) return null;
    final vb = info['viewBox'] as JSArray;
    int? id(String k) => (info[k] as JSNumber?)?.toDartInt;
    int count(String k) => (info[k] as JSNumber).toDartInt;
    return QvpDressInfo(
      ayahMark: id('ayahMark'),
      surahHeader: id('surahHeader'),
      pageFrame: id('pageFrame'),
      marginFrame: id('marginFrame'),
      lettering: id('lettering'),
      ayahMarks: count('ayahMarks'),
      surahHeaders: count('surahHeaders'),
      frameRepeats: count('frameRepeats'),
      labels: count('labels'),
      draws: count('draws'),
      revision: count('revision'),
      viewBox: [for (var i = 0; i < 4; i++) (vb[i] as JSNumber).toDartDouble],
    );
  }

  @override
  List<QvpDressDraw> dressDrawList(PageHandle page, OrnamentPaths paths) =>
      _dressDraws(
        _page(page),
        'qvp_dress_draw_list',
        'qvp_dress_outline',
        paths,
      );

  /// The draws of the ornament display list that [list] writes for [owner], a page or a
  /// passage of qvp.js, with the outlines that [outline] writes. The records are copied before
  /// the first outline is asked for, which moves the engine's memory.
  List<QvpDressDraw> _dressDraws(
    JSObject owner,
    String list,
    String outline,
    OrnamentPaths paths,
  ) {
    final engine = owner['e'] as JSObject;
    final ex = engine['ex'] as JSObject;
    final out = engine['scratch'] as JSNumber, h = owner['h'];
    JSArrayBuffer memory() =>
        (engine['mem'] as JSObject)['buffer'] as JSArrayBuffer;
    // the four words of a QvpDressDraws or a QvpOutline: two arrays, each with its length
    Uint32List words() => JSUint32Array(memory(), out.toDartInt, 4).toDart;

    ex.callMethod(list.toJS, h, out);
    final [draws, nDraws, stops, nStops] = words();
    if (nDraws == 0) return const [];
    return ornamentDraws(
      Uint32List.fromList(JSUint32Array(memory(), draws, nDraws * 14).toDart),
      Uint32List.fromList(JSUint32Array(memory(), stops, nStops * 2).toDart),
      paths,
      (number) {
        final ok = ex.callMethod<JSNumber>(outline.toJS, h, number.toJS, out);
        if (ok.toDartInt == 0) {
          throw StateError('$outline refused outline $number');
        }
        final [ops, nOps, pts, nPts] = words();
        return (
          JSUint8Array(memory(), ops, nOps).toDart,
          JSFloat32Array(memory(), pts, nPts).toDart,
        );
      },
    );
  }

  @override
  List<QvpPageLabel> dressLabels(PageHandle page) {
    final list = _page(page).callMethod<JSArray>('dressLabels'.toJS);
    return List<QvpPageLabel>.generate(list.length, (i) {
      final l = list[i] as JSObject;
      double at(JSObject? o, String k) =>
          o == null ? 0 : (o[k] as JSNumber).toDartDouble;
      final label = _named(
        const [
          'surah_name',
          'surah_number',
          'juz',
          'hizb',
          'page_number',
          'margin_mark',
        ],
        QvpPageLabelKind.values,
        (l['label'] as JSString).toDart,
      );
      final mark = label != QvpPageLabelKind.marginMark
          ? null
          : _named(
              const [
                'rubu_al_hizb',
                'nisf_al_hizb',
                'thalathat_arba_al_hizb',
                'hizb',
                'juz',
                'sajdah',
                'saktah',
              ],
              QvpMarginMark.values,
              (l['number'] as JSString).toDart,
            );
      final ink = l['ink'] as JSObject?;
      return QvpPageLabel(
        label: label,
        number: mark?.index ?? (l['number'] as JSNumber).toDartInt,
        marginMark: mark,
        x0: at(l, 'x0'),
        y0: at(l, 'y0'),
        x1: at(l, 'x1'),
        y1: at(l, 'y1'),
        side: _named(
          const ['left', 'center', 'right'],
          QvpLabelSide.values,
          (l['side'] as JSString).toDart,
        ),
        isDrawn: (l['isDrawn'] as JSBoolean).toDart,
        inkX0: at(ink, 'x0'),
        inkY0: at(ink, 'y0'),
        inkX1: at(ink, 'x1'),
        inkY1: at(ink, 'y1'),
        baseline: at(l, 'baseline'),
      );
    }, growable: false);
  }

  // ── Crop ──

  @override
  QvpCropBounds? cropBounds(
    PageHandle handle,
    QvpTarget target, {
    required double pad,
    required bool keepAyahMarks,
  }) {
    final opt = JSObject()
      ..['pad'] = pad.toJS
      ..['keepAyahMarks'] = keepAyahMarks.toJS;
    final res = _page(handle)
        .callMethod<JSObject?>('cropBounds'.toJS, _targetToJs(target), opt);
    return res == null
        ? null
        : QvpCropBounds(
            x0: (res['x0'] as JSNumber).toDartDouble,
            y0: (res['y0'] as JSNumber).toDartDouble,
            x1: (res['x1'] as JSNumber).toDartDouble,
            y1: (res['y1'] as JSNumber).toDartDouble,
            nWords: (res['nWords'] as JSNumber).toDartInt,
            ayahMarkDecoration:
                (res['ayahMarkDecoration'] as JSNumber).toDartInt,
          );
  }

  @override
  String? cropSvg(
    PageHandle handle,
    QvpTarget target, {
    required double pad,
    required bool keepAyahMarks,
    int? background,
  }) {
    final opt = JSObject()
      ..['pad'] = pad.toJS
      ..['keepAyahMarks'] = keepAyahMarks.toJS;
    if (background != null) opt['background'] = background.toJS;
    return (_page(
      handle,
    ).callMethod<JSString?>('cropSvg'.toJS, _targetToJs(target), opt))?.toDart;
  }

  // ── Atlas ──

  @override
  (AtlasHandle, int pageCount) atlasLoad(Uint8List bytes) {
    final jsAtlas = js.callMethod<JSObject>('loadAtlas'.toJS, bytes.toJS);
    return (
      WebAtlasHandle(jsAtlas),
      (jsAtlas.callMethod<JSNumber>('pageCount'.toJS)).toDartInt,
    );
  }

  @override
  void atlasFree(AtlasHandle handle) => _atlas(handle).callMethod('free'.toJS);

  @override
  int? atlasPageOf(AtlasHandle handle, int surah, int ayah) {
    final res = _atlas(handle)
        .callMethod<JSNumber?>('pageOf'.toJS, surah.toJS, ayah.toJS);
    if (res == null) return null;
    final p = res.toDartInt;
    return p <= 0 ? null : p;
  }

  @override
  ({(int, int) first, (int, int) last})? atlasPageRange(
    AtlasHandle handle,
    int page,
  ) {
    final res = _atlas(handle)
        .callMethod<JSObject?>('pageRange'.toJS, page.toJS);
    if (res == null) return null;
    final first = res['first'] as JSArray;
    final last = res['last'] as JSArray;
    return (
      first: (
        (first[0] as JSNumber).toDartInt,
        (first[1] as JSNumber).toDartInt,
      ),
      last: ((last[0] as JSNumber).toDartInt, (last[1] as JSNumber).toDartInt),
    );
  }

  QvpAtlasSurah _readAtlasSurah(JSObject s) => QvpAtlasSurah(
    number: (s['number'] as JSNumber).toDartInt,
    page: (s['page'] as JSNumber).toDartInt,
    ayahCount: (s['ayahCount'] as JSNumber).toDartInt,
    place: (s['place'] as JSString).toDart,
    arabic: (s['arabic'] as JSString).toDart,
    latin: (s['latin'] as JSString).toDart,
    english: (s['english'] as JSString).toDart,
  );

  @override
  QvpAtlasSurah? atlasSurah(AtlasHandle handle, int n) {
    final res = _atlas(handle).callMethod<JSObject?>('surah'.toJS, n.toJS);
    return res != null ? _readAtlasSurah(res) : null;
  }

  @override
  List<QvpAtlasSurah> atlasSurahs(AtlasHandle handle) {
    final arr = _atlas(handle).callMethod<JSArray>('surahs'.toJS);
    return List<QvpAtlasSurah>.generate(
      arr.length,
      (i) => _readAtlasSurah(arr[i] as JSObject),
      growable: false,
    );
  }

  @override
  QvpAtlasRubuAlHizb? atlasDivision(AtlasHandle handle, int division, int n) {
    final res = _atlas(handle).callMethod<JSObject?>(
      'division'.toJS,
      (_divKindNames[division] ?? 'rubu_al_hizb').toJS,
      n.toJS,
    );
    return res == null
        ? null
        : QvpAtlasRubuAlHizb(
            rubuAlHizb: (res['rubuAlHizb'] as JSNumber).toDartInt,
            surah: (res['surah'] as JSNumber).toDartInt,
            ayah: (res['ayah'] as JSNumber).toDartInt,
            page: (res['page'] as JSNumber).toDartInt,
          );
  }

  @override
  int? atlasDivisionOf(AtlasHandle handle, int division, int surah, int ayah) =>
      (_atlas(handle).callMethod<JSNumber?>(
        'divisionOf'.toJS,
        (_divKindNames[division] ?? 'rubu_al_hizb').toJS,
        surah.toJS,
        ayah.toJS,
      ))?.toDartInt;

  @override
  List<int>? atlasPagesOfJuz(AtlasHandle handle, int n) {
    final arr = _atlas(handle).callMethod<JSArray?>('pagesOfJuz'.toJS, n.toJS);
    return arr == null
        ? null
        : [(arr[0] as JSNumber).toDartInt, (arr[1] as JSNumber).toDartInt];
  }

  @override
  List<int> atlasSearchSurahs(AtlasHandle handle, String text) {
    final arr = _atlas(handle)
        .callMethod<JSArray>('searchSurahs'.toJS, text.toJS);
    return List<int>.generate(
      arr.length,
      (i) => ((arr[i] as JSObject)['number'] as JSNumber).toDartInt,
      growable: false,
    );
  }

  @override
  String atlasJson(AtlasHandle handle) =>
      (_atlas(handle).callMethod<JSString>('json'.toJS)).toDart;

  // ── Passage ──

  (PassageHandle, List<QvpPassageText> ayahs, double lineSpacing) _readPassage(
    JSObject jsPassage,
  ) {
    final arr = jsPassage['ayahs'] as JSArray;
    final ayahs = List<QvpPassageText>.generate(arr.length, (i) {
      final a = arr[i] as JSObject;
      return QvpPassageText(
        surah: (a['surah'] as JSNumber).toDartInt,
        ayah: (a['ayah'] as JSNumber).toDartInt,
        text: (a['text'] as JSString).toDart,
      );
    }, growable: false);
    return (
      WebPassageHandle(jsPassage),
      ayahs,
      (jsPassage['lineSpacing'] as JSNumber).toDartDouble,
    );
  }

  @override
  (PassageHandle, List<QvpPassageText> ayahs, double lineSpacing) passageLoad(
    List<PageHandle> pages,
    int surah,
    int from,
    int to,
  ) => _readPassage(
    js.callMethod<JSObject>(
      'loadPassage'.toJS,
      [for (final p in pages) _page(p)].toJS,
      surah.toJS,
      from.toJS,
      to.toJS,
    ),
  );

  @override
  (PassageHandle, List<QvpPassageText> ayahs, double lineSpacing)
  passageLoadBasmalah(List<PageHandle> pages, int surah) => _readPassage(
    js.callMethod<JSObject>(
      'loadBasmalah'.toJS,
      [for (final p in pages) _page(p)].toJS,
      surah.toJS,
    ),
  );

  @override
  (PassageHandle, List<QvpPassageText> ayahs, double lineSpacing)
  passageLoadAyahMark(List<PageHandle> pages, int surah, int ayah) =>
      _readPassage(
        js.callMethod<JSObject>(
          'loadAyahMark'.toJS,
          [for (final p in pages) _page(p)].toJS,
          surah.toJS,
          ayah.toJS,
        ),
      );

  @override
  void passageFree(PassageHandle handle) =>
      _passage(handle).callMethod('free'.toJS);

  @override
  List<QvpPassageDraw> passageStyledDrawList(
    PassageHandle handle,
    List<PageHandle> pages,
  ) {
    final res = _passage(handle).callMethod<JSArray>(
      'styledDrawList'.toJS,
      [for (final p in pages) _page(p)].toJS,
    );
    return List<QvpPassageDraw>.generate(res.length, (i) {
      final d = res[i] as JSObject;
      return QvpPassageDraw(
        (d['page'] as JSNumber).toDartInt,
        (d['path'] as JSNumber).toDartInt,
        (d['placement'] as JSNumber).toDartInt,
      );
    }, growable: false);
  }

  @override
  QvpPassageLayout? passageLayout(
    PassageHandle handle,
    QvpPassageSpec spec,
    OrnamentPaths? paths,
  ) {
    final res = _passage(handle)
        .callMethod<JSObject?>('layout'.toJS, _passageSpecToJs(spec));
    if (res == null) return null;
    final rowsJs = res['rows'] as JSArray;
    final rows = List<QvpPassageRow>.generate(rowsJs.length, (i) {
      final r = rowsJs[i] as JSObject;
      return QvpPassageRow(
        x0: (r['x0'] as JSNumber).toDartDouble,
        y0: (r['y0'] as JSNumber).toDartDouble,
        x1: (r['x1'] as JSNumber).toDartDouble,
        y1: (r['y1'] as JSNumber).toDartDouble,
        baseline: (r['baseline'] as JSNumber).toDartDouble,
      );
    }, growable: false);

    final wordsJs = res['words'] as JSArray;
    final words = List<QvpPassageWord>.generate(wordsJs.length, (i) {
      final w = wordsJs[i] as JSObject;
      return QvpPassageWord(
        surah: (w['surah'] as JSNumber).toDartInt,
        ayah: (w['ayah'] as JSNumber).toDartInt,
        word: (w['word'] as JSNumber).toDartInt,
        page: (w['page'] as JSNumber).toDartInt,
        row: (w['row'] as JSNumber).toDartInt,
        x0: (w['x0'] as JSNumber).toDartDouble,
        y0: (w['y0'] as JSNumber).toDartDouble,
        x1: (w['x1'] as JSNumber).toDartDouble,
        y1: (w['y1'] as JSNumber).toDartDouble,
        wordX0: (w['wordX0'] as JSNumber).toDartDouble,
        wordY0: (w['wordY0'] as JSNumber).toDartDouble,
        wordX1: (w['wordX1'] as JSNumber).toDartDouble,
        wordY1: (w['wordY1'] as JSNumber).toDartDouble,
      );
    }, growable: false);

    final ayahsJs = res['ayahs'] as JSArray;
    final ayahs = List<QvpPassageAyah>.generate(ayahsJs.length, (i) {
      final a = ayahsJs[i] as JSObject;
      return QvpPassageAyah(
        surah: (a['surah'] as JSNumber).toDartInt,
        ayah: (a['ayah'] as JSNumber).toDartInt,
        x0: (a['x0'] as JSNumber).toDartDouble,
        y0: (a['y0'] as JSNumber).toDartDouble,
        x1: (a['x1'] as JSNumber).toDartDouble,
        y1: (a['y1'] as JSNumber).toDartDouble,
      );
    }, growable: false);

    final drawsJs = res['draws'] as JSArray;
    final draws = List<QvpPassageDraw>.generate(drawsJs.length, (i) {
      final d = drawsJs[i] as JSObject;
      return QvpPassageDraw(
        (d['page'] as JSNumber).toDartInt,
        (d['path'] as JSNumber).toDartInt,
        (d['placement'] as JSNumber).toDartInt,
      );
    }, growable: false);

    final placementsJs = res['placements'] as JSArray;
    final placements = List<QvpPlacement>.generate(placementsJs.length, (i) {
      final p = placementsJs[i] as JSObject;
      return QvpPlacement(
        (p['dx'] as JSNumber).toDartDouble,
        (p['dy'] as JSNumber).toDartDouble,
        (p['kx'] as JSNumber).toDartDouble,
        (p['ky'] as JSNumber).toDartDouble,
      );
    }, growable: false);

    final isTruncated = (res['isTruncated'] as JSBoolean).toDart;
    final ellObj = res['ellipsis'] as JSObject?;
    final ellipsis = ellObj != null
        ? Rect.fromLTRB(
            (ellObj['x0'] as JSNumber).toDartDouble,
            (ellObj['y0'] as JSNumber).toDartDouble,
            (ellObj['x1'] as JSNumber).toDartDouble,
            (ellObj['y1'] as JSNumber).toDartDouble,
          )
        : null;

    return QvpPassageLayout(
      width: (res['width'] as JSNumber).toDartDouble,
      height: (res['height'] as JSNumber).toDartDouble,
      scale: (res['scale'] as JSNumber).toDartDouble,
      lineSpacing: (res['lineSpacing'] as JSNumber).toDartDouble,
      rows: rows,
      words: words,
      ayahs: ayahs,
      draws: draws,
      placements: placements,
      isTruncated: isTruncated,
      ellipsis: ellipsis,
      ornaments: paths == null
          ? const []
          : _dressDraws(
              _passage(handle),
              'qvp_passage_dress_draw_list',
              'qvp_passage_dress_outline',
              paths,
            ),
    );
  }

  @override
  bool passageDress(
    PassageHandle handle,
    OrnamentsHandle set,
    QvpDressSpec spec,
  ) {
    final p = _passage(handle);
    final opt = _dressSpecToJs(spec);
    return p.callMethod<JSBoolean>('dress'.toJS, _ornaments(set), opt).toDart;
  }

  @override
  void passageUndress(PassageHandle handle) {
    _passage(handle).callMethod('undress'.toJS);
  }

  // ── Ornaments ──

  @override
  (OrnamentsHandle, List<QvpOrnament>) ornamentsLoad(Uint8List bytes) {
    final JSObject jsOrn;
    try {
      jsOrn = js.callMethod<JSObject>('loadOrnaments'.toJS, bytes.toJS);
    } catch (_) {
      // the native backend's error, so an app catches one type on both
      throw _loadError('qvp_ornaments_load');
    }
    return (WebOrnamentsHandle(jsOrn), _ornamentList(jsOrn));
  }

  @override
  List<QvpOrnament> ornamentsAdd(OrnamentsHandle handle, Uint8List bytes) {
    final jsOrn = _ornaments(handle);
    try {
      jsOrn.callMethod<JSAny?>('add'.toJS, bytes.toJS);
    } catch (_) {
      throw _loadError('qvp_ornaments_add');
    }
    return _ornamentList(jsOrn);
  }

  List<QvpOrnament> _ornamentList(JSObject jsOrn) {
    final count = (jsOrn['count'] as JSNumber).toDartInt;
    final listJs = jsOrn['list'] as JSArray;
    final list = List<QvpOrnament>.generate(count, (i) {
      final o = listJs[i] as JSObject;
      final partsJs = o['parts'] as JSArray;
      final parts = List<QvpOrnamentPart>.generate(partsJs.length, (k) {
        final p = partsJs[k] as JSObject;
        return QvpOrnamentPart(
          index: (p['index'] as JSNumber).toDartInt,
          color: (p['color'] as JSNumber).toDartInt,
          stroke: (p['stroke'] as JSBoolean).toDart,
          name: (p['name'] as JSString).toDart,
        );
      }, growable: false);
      final lic = o['licence'] as JSObject;
      final licence = QvpOrnamentLicence(
        id: (lic['id'] as JSString).toDart,
        status: (lic['status'] as JSString).toDart,
        redistributable: (lic['redistributable'] as JSBoolean).toDart,
        attribution: (lic['attribution'] as JSString).toDart,
      );
      return QvpOrnament(
        index: (o['index'] as JSNumber).toDartInt,
        kind: _named(
          _ornamentKindNames,
          QvpOrnamentKind.values,
          (o['kind'] as JSString).toDart,
        ),
        lineage: _named(
          _lineageNames,
          QvpLineage.values,
          (o['lineage'] as JSString).toDart,
        ),
        style: (o['style'] as JSString).toDart,
        riwayah: (o['riwayah'] as JSString).toDart,
        hasPlaques: (o['hasPlaques'] as JSBoolean).toDart,
        licence: licence,
        parts: parts,
      );
    }, growable: false);
    return list;
  }

  @override
  void ornamentsFree(OrnamentsHandle handle) =>
      _ornaments(handle).callMethod('free'.toJS);

  @override
  int ornamentFind(OrnamentsHandle handle, int kind, String style) {
    final res = _ornaments(handle).callMethod<JSObject?>(
      'find'.toJS,
      _ornamentKindNames[kind.clamp(0, _ornamentKindNames.length - 1)].toJS,
      style.toJS,
    );
    return res == null ? qvpNone : (res['index'] as JSNumber).toDartInt;
  }

  @override
  List<QvpStyleData> ornamentStyles(OrnamentsHandle handle) {
    final list = _ornaments(handle)
        .callMethod<JSArray<JSObject>>('styles'.toJS);
    return [
      for (final o in list.toDart)
        (
          style: (o['style'] as JSString).toDart,
          riwayah: (o['riwayah'] as JSString).toDart,
          lineage: _lineageNames.indexOf((o['lineage'] as JSString).toDart),
          ornaments: [
            for (final kind in const [
              'ayahMark',
              'surahHeader',
              'pageFrame',
              'marginFrame',
            ])
              (o[kind] as JSObject?) == null
                  ? qvpNone
                  : ((o[kind] as JSObject)['index'] as JSNumber).toDartInt,
          ],
        ),
    ];
  }

  // ── Tajweed ──
  // qvp.js holds the scheme: loadTajweed calls qvp_tajweed_load, its header and classColor call
  // qvp_tajweed_header and qvp_tajweed_class_color, styleTajweed calls qvp_style_add_tajweed
  // and tajweedClassAt calls qvp_tajweed_class_at.

  @override
  TajweedHandle tajweedLoad(Uint8List bytes) {
    try {
      return WebTajweedHandle(
        js.callMethod<JSObject>('loadTajweed'.toJS, bytes.toJS),
      );
    } catch (_) {
      // the native backend's error, so an app catches one type on both
      throw _loadError('qvp_tajweed_load');
    }
  }

  @override
  void tajweedFree(TajweedHandle handle) =>
      _tajweed(handle).callMethod('free'.toJS);

  @override
  String tajweedHeader(TajweedHandle handle) {
    final json = globalContext['JSON'] as JSObject;
    return json
        .callMethod<JSString>('stringify'.toJS, _tajweed(handle)['header'])
        .toDart;
  }

  @override
  QvpTajweedData tajweedInfo(TajweedHandle handle) {
    final t = _tajweed(handle);
    final header = (jsonDecode(tajweedHeader(handle)) as Map)
        .cast<String, Object?>();
    final json = globalContext['JSON'] as JSObject;
    Object? read(String key) =>
        jsonDecode(json.callMethod<JSString>('stringify'.toJS, t[key]).toDart);
    Map<String, String> texts(Object? v) =>
        Map.unmodifiable((v as Map).cast<String, String>());
    return (
      scheme: header['scheme'] as String? ?? '',
      riwayah: header['riwayah'] as String? ?? '',
      name: texts(read('name')),
      shortName: texts(read('shortName')),
      classes: List.unmodifiable([
        for (final c in read('classes') as List)
          QvpTajweedClass(
            index: ((c as Map)['index'] as num).toInt(),
            id: c['id'] as String,
            label: texts(c['label']),
            color: (c['color'] as num).toInt(),
            priority: (c['priority'] as num).toInt(),
          ),
      ]),
      legend: List.unmodifiable([
        for (final e in read('legend') as List)
          QvpTajweedLegendEntry(
            label: texts((e as Map)['label']),
            color: (e['color'] as num).toInt(),
            classes: List.unmodifiable([
              for (final c in e['classes'] as List) (c as num).toInt(),
            ]),
          ),
      ]),
    );
  }

  @override
  int tajweedClassCount(TajweedHandle handle) =>
      (_tajweed(handle)['classCount'] as JSNumber).toDartInt;

  @override
  int tajweedClassColor(TajweedHandle handle, int classIndex) => (_tajweed(
    handle,
  ).callMethod<JSNumber>('classColor'.toJS, _index(classIndex).toJS)).toDartInt;

  @override
  int? tajweedClassAt(
    PageHandle page,
    TajweedHandle tajweed,
    int word,
    int at,
  ) {
    final c = _page(page).callMethod<JSNumber?>(
      'tajweedClassAt'.toJS,
      _tajweed(tajweed),
      _index(word).toJS,
      _index(at).toJS,
    );
    return c?.toDartInt;
  }

  @override
  int styleTajweed(
    PageHandle page,
    TajweedHandle tajweed, {
    int? classIndex,
    int color = 0,
    int transitionMs = 0,
    int layer = 0,
  }) {
    final opt = JSObject()
      ..['transitionMs'] = transitionMs.toJS
      ..['layer'] = layer.toJS;
    if (classIndex != null) opt['classIndex'] = _index(classIndex).toJS;
    // qvp.js reads a null colour as each class's own; a number is used as 0xRRGGBBAA
    if (color != 0) opt['color'] = color.toJS;
    return (_page(page).callMethod<JSNumber>(
      'styleTajweed'.toJS,
      _tajweed(tajweed),
      opt,
    )).toDartInt;
  }
}
