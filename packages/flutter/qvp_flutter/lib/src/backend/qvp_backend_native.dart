// dart:ffi implementation of QvpBackend.
// crates/qvp-ffi/include/qvp.h documents every call and struct this file marshals, so its
// members carry no doc block of their own.
// ignore_for_file: public_member_api_docs
import 'dart:convert';
import 'dart:ffi' as ffi;
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' show Rect;

import 'package:ffi/ffi.dart' as pffi;
import 'package:flutter/foundation.dart';

import '../bindings.dart';
import '../ornament_paint.dart';
import '../tajweed.dart';
import '../types.dart';
import 'qvp_backend.dart';
import 'spec_zoom.dart';

/// Creates the default native backend over dart:ffi.
QvpBackend createDefaultBackend({String? path, dynamic library}) =>
    QvpNativeBackend(
      library: library is ffi.DynamicLibrary ? library : null,
      path: path,
    );

/// Throws UnsupportedError on native platforms.
Future<QvpBackend> initWebBackend({
  List<int>? wasmBytes,
  String? wasmAssetPath,
  String? wasmUrl,
}) async => throw UnsupportedError(
  'initWebBackend is only supported on Web platforms.',
);

/// Native page handle wrapping a C pointer.
final class NativePageHandle implements PageHandle {
  NativePageHandle(this.pointer);
  ffi.Pointer<QvpPageC> pointer;
}

/// Native atlas handle wrapping a C pointer.
final class NativeAtlasHandle implements AtlasHandle {
  NativeAtlasHandle(this.pointer);
  ffi.Pointer<QvpAtlasC> pointer;
}

/// Native passage handle wrapping a C pointer.
final class NativePassageHandle implements PassageHandle {
  NativePassageHandle(this.pointer);
  ffi.Pointer<QvpPassageC> pointer;
}

/// Native ornaments handle wrapping a C pointer.
final class NativeOrnamentsHandle implements OrnamentsHandle {
  NativeOrnamentsHandle(this.pointer);
  ffi.Pointer<QvpOrnamentsC> pointer;
}

/// Native tajweed scheme handle wrapping a C pointer.
final class NativeTajweedHandle implements TajweedHandle {
  NativeTajweedHandle(this.pointer);
  ffi.Pointer<QvpTajweedC> pointer;
}

/// Native backend implementation of [QvpBackend] over `dart:ffi`.
class QvpNativeBackend implements QvpBackend {
  /// [scratchBytes] sizes the buffer every array result is read into first. A result
  /// larger than it is read again into a block of its own size, so the default suits every
  /// page; a test makes it small to take that path.
  QvpNativeBackend({
    ffi.DynamicLibrary? library,
    String? path,
    @visibleForTesting int scratchBytes = 1 << 18, // 256 KB
  }) : b = QvpBindings(library ?? resolveLibrary(path: path)),
       _scratchBytes = scratchBytes < _minScratchBytes
           ? _minScratchBytes
           : scratchBytes {
    _scratch = pffi.calloc<ffi.Uint8>(_scratchBytes);
    _scratchIn = pffi.calloc<ffi.Uint8>(_scratchBytes);
    _str = pffi.calloc<QvpStrC>();
    _target = pffi.calloc<QvpTargetC>();
    _sel = pffi.calloc<QvpSelectorC>();
    _hl = pffi.calloc<QvpHighlightStyleC>();
    _theme = pffi.calloc<QvpThemeC>();
    _spec = pffi.calloc<QvpLayoutSpecC>();
    _layout = pffi.calloc<QvpLayoutC>();
    _hitOpt = pffi.calloc<QvpHitOptionsC>();
    _hit = pffi.calloc<QvpHitC>();
    _crop = pffi.calloc<QvpCropBoundsC>();
    _pageInfo = pffi.calloc<QvpPageInfoC>();
    _geom = pffi.calloc<QvpGeometryC>();
    _wordInfo = pffi.calloc<QvpWordInfoC>();
    _ayahInfo = pffi.calloc<QvpAyahInfoC>();
    _lineInfo = pffi.calloc<QvpLineInfoC>();
    _decoInfo = pffi.calloc<QvpDecorationInfoC>();
    _zoom = pffi.calloc<QvpZoomC>();
    _zoomOut = pffi.calloc<QvpZoomC>();
    _view = pffi.calloc<QvpViewC>();
    _viewOut = pffi.calloc<QvpViewC>();
    _zoomChange = pffi.calloc<QvpZoomChangeC>();
    _dressSpec = pffi.calloc<QvpDressSpecC>();
    _passageSpec = pffi.calloc<QvpPassageSpecC>();
    _passageLayout = pffi.calloc<QvpPassageLayoutC>();
    _ornament = pffi.calloc<QvpOrnamentC>();
    _letterInfo = pffi.calloc<QvpLetterInfoC>();
    _letterHit = pffi.calloc<QvpLetterHitC>();
    _letterQuery = pffi.calloc<QvpLetterQueryC>();
    _outU32 = pffi.calloc<ffi.Uint32>(3);
  }

  static ffi.DynamicLibrary resolveLibrary({String? path}) {
    if (kIsWeb) {
      throw UnsupportedError('QvpNativeBackend runs on native platforms.');
    }
    if (path != null) return ffi.DynamicLibrary.open(path);
    if (Platform.isAndroid) return ffi.DynamicLibrary.open('libqvp_ffi.so');
    if (Platform.isIOS || Platform.isMacOS) {
      final lib = ffi.DynamicLibrary.process();
      try {
        lib.lookup<ffi.NativeFunction<ffi.IntPtr Function()>>(
          'qvp_flutter_dummy_symbol_to_enforce_linking',
        );
      } catch (_) {}
      return lib;
    }
    final env = Platform.environment['QVP_LIB'];
    if (env != null && env.isNotEmpty) return ffi.DynamicLibrary.open(env);
    if (Platform.isWindows) {
      for (final p in [
        'qvp_ffi.dll',
        '${File(Platform.resolvedExecutable).parent.path}\\qvp_ffi.dll',
      ]) {
        if (File(p).existsSync()) {
          return ffi.DynamicLibrary.open(File(p).absolute.path);
        }
      }
      return ffi.DynamicLibrary.open('qvp_ffi.dll');
    }
    if (Platform.isLinux) {
      for (final p in [
        'libqvp_ffi.so',
        '${File(Platform.resolvedExecutable).parent.path}/lib/libqvp_ffi.so',
      ]) {
        if (File(p).existsSync()) {
          return ffi.DynamicLibrary.open(File(p).absolute.path);
        }
      }
      return ffi.DynamicLibrary.open('libqvp_ffi.so');
    }
    return ffi.DynamicLibrary.open('libqvp_ffi.so');
  }

  /// The smallest scratch: it must still hold the largest single record a call writes.
  static const int _minScratchBytes = 4096;
  final int _scratchBytes;

  final QvpBindings b;
  late final ffi.Pointer<ffi.Uint8> _scratch, _scratchIn;
  late final ffi.Pointer<QvpStrC> _str;
  late final ffi.Pointer<QvpTargetC> _target;
  late final ffi.Pointer<QvpSelectorC> _sel;
  late final ffi.Pointer<QvpHighlightStyleC> _hl;
  late final ffi.Pointer<QvpThemeC> _theme;
  late final ffi.Pointer<QvpLayoutSpecC> _spec;
  late final ffi.Pointer<QvpLayoutC> _layout;
  late final ffi.Pointer<QvpHitOptionsC> _hitOpt;
  late final ffi.Pointer<QvpHitC> _hit;
  late final ffi.Pointer<QvpCropBoundsC> _crop;
  late final ffi.Pointer<QvpPageInfoC> _pageInfo;
  late final ffi.Pointer<QvpGeometryC> _geom;
  late final ffi.Pointer<QvpWordInfoC> _wordInfo;
  late final ffi.Pointer<QvpAyahInfoC> _ayahInfo;
  late final ffi.Pointer<QvpLineInfoC> _lineInfo;
  late final ffi.Pointer<QvpDecorationInfoC> _decoInfo;
  late final ffi.Pointer<QvpZoomC> _zoom, _zoomOut;
  late final ffi.Pointer<QvpViewC> _view, _viewOut;
  late final ffi.Pointer<QvpZoomChangeC> _zoomChange;
  late final ffi.Pointer<QvpDressSpecC> _dressSpec;
  late final ffi.Pointer<QvpPassageSpecC> _passageSpec;
  late final ffi.Pointer<QvpPassageLayoutC> _passageLayout;
  late final ffi.Pointer<QvpOrnamentC> _ornament;
  late final ffi.Pointer<QvpLetterInfoC> _letterInfo;
  late final ffi.Pointer<QvpLetterHitC> _letterHit;
  late final ffi.Pointer<QvpLetterQueryC> _letterQuery;
  late final ffi.Pointer<ffi.Uint32> _outU32;
  bool _disposed = false;

  /// Throws once [dispose] has run. [dispose] frees the scratch buffers and the out structs
  /// that every call reads and writes, so a call after it would reach freed memory.
  void _live() {
    if (_disposed) throw StateError('QvpEngine was disposed');
  }

  // A freed handle holds a null pointer. The engine must never see one, so each accessor
  // throws instead, naming the object, in every build mode. Each accessor also checks that
  // the engine is open, which covers every call that takes a handle.
  ffi.Pointer<QvpPageC> _page(PageHandle h) {
    _live();
    return _open((h as NativePageHandle).pointer, 'QvpPage');
  }

  ffi.Pointer<QvpAtlasC> _atlas(AtlasHandle h) {
    _live();
    return _open((h as NativeAtlasHandle).pointer, 'QvpAtlas');
  }

  ffi.Pointer<QvpPassageC> _passage(PassageHandle h) {
    _live();
    return _open((h as NativePassageHandle).pointer, 'QvpPassage');
  }

  ffi.Pointer<QvpOrnamentsC> _ornaments(OrnamentsHandle h) {
    _live();
    return _open((h as NativeOrnamentsHandle).pointer, 'QvpOrnaments');
  }

  ffi.Pointer<QvpTajweedC> _tajweed(TajweedHandle h) {
    _live();
    return _open((h as NativeTajweedHandle).pointer, 'QvpTajweed');
  }

  static ffi.Pointer<N> _open<N extends ffi.NativeType>(
    ffi.Pointer<N> p,
    String what,
  ) => p == ffi.nullptr ? throw StateError('$what is disposed') : p;

  static String str(QvpStrC s) => s.len == 0 || s.ptr == ffi.nullptr
      ? ''
      : utf8.decode(s.ptr.asTypedList(s.len));
  String _s() => str(_str.ref);

  /// A failed load, with the engine's reason.
  FormatException _loadError(String call) {
    b.lastError(_str);
    final why = _s();
    return FormatException(why.isEmpty ? '$call failed' : '$call failed: $why');
  }

  /// How much of the input scratch the calls above us on the stack are using. A nested
  /// marshalling call that wrote from offset 0 would overwrite its caller's bytes while the
  /// caller still holds the pointer, so each one takes a slice of its own and gives it back.
  int _inUsed = 0;

  /// Runs [f] over [bytes] bytes of the input scratch, or over a fresh allocation when the
  /// scratch is full. Offsets stay 8-byte aligned, so a [ffi.Uint32] view of a slice is valid.
  R _reserve<R>(int bytes, R Function(ffi.Pointer<ffi.Uint8> p) f) {
    _live();
    final saved = _inUsed;
    final base = (saved + 7) & ~7;
    if (base + bytes > _scratchBytes) {
      final p = pffi.malloc<ffi.Uint8>(bytes == 0 ? 1 : bytes);
      try {
        return f(p);
      } finally {
        pffi.malloc.free(p);
      }
    }
    _inUsed = base + bytes;
    try {
      return f(_scratchIn + base);
    } finally {
      _inUsed = saved;
    }
  }

  R _withBytes<R>(
    List<int> bytes,
    R Function(ffi.Pointer<ffi.Uint8> p, int len) f,
  ) {
    final n = bytes.length;
    return _reserve(n, (p) {
      if (n > 0) p.asTypedList(n).setAll(0, bytes);
      return f(p, n);
    });
  }

  R _withString<R>(String s, R Function(ffi.Pointer<ffi.Uint8> p, int len) f) =>
      _withBytes(utf8.encode(s), f);

  R _withU32<R>(List<int> v, R Function(ffi.Pointer<ffi.Uint32> p, int n) f) =>
      _reserve(v.length * 4, (p) {
        final q = p.cast<ffi.Uint32>();
        if (v.isNotEmpty) q.asTypedList(v.length).setAll(0, v);
        return f(q, v.length);
      });

  /// Calls an `(out, cap) → total` getter into the scratch, and once more into a block of
  /// the total's size when the scratch was too small, so no array is ever cut short.
  /// [recordBytes] is the size of one record; [decode] reads `n` records at `p`, and must
  /// copy what it keeps, as the block is freed after it returns.
  R _collect<R>(
    int recordBytes,
    int Function(ffi.Pointer<ffi.Uint8> out, int cap) fn,
    R Function(ffi.Pointer<ffi.Uint8> p, int n) decode,
  ) {
    final cap = _scratchBytes ~/ recordBytes;
    final n = fn(_scratch, cap);
    if (n <= cap) return decode(_scratch, n < 0 ? 0 : n);
    final block = pffi.malloc<ffi.Uint8>(n * recordBytes);
    try {
      final got = fn(block, n);
      return decode(block, got < n ? got : n);
    } finally {
      pffi.malloc.free(block);
    }
  }

  List<R> _readArray<C extends ffi.Struct, R>(
    int elemSize,
    int Function(ffi.Pointer<C> out, int cap) fn,
    R Function(ffi.Pointer<C> ptr, int index) decode,
  ) => _collect(elemSize, (out, cap) => fn(out.cast<C>(), cap), (p, n) {
    final q = p.cast<C>();
    return List<R>.generate(n, (i) => decode(q, i), growable: false);
  });

  Uint32List _readU32(int Function(ffi.Pointer<ffi.Uint32> p, int cap) fn) =>
      _collect(
        4,
        (out, cap) => fn(out.cast<ffi.Uint32>(), cap),
        (p, n) => Uint32List.fromList(p.cast<ffi.Uint32>().asTypedList(n)),
      );

  /// [_readU32] for a getter whose records are [perRecord] values each.
  List<R> _readU32Records<R>(
    int perRecord,
    int Function(ffi.Pointer<ffi.Uint32> p, int cap) fn,
    R Function(ffi.Pointer<ffi.Uint32> p, int index) decode,
  ) {
    List<R> read(ffi.Pointer<ffi.Uint8> p, int n) {
      final q = p.cast<ffi.Uint32>();
      return List<R>.generate(n, (i) => decode(q, i), growable: false);
    }

    return _collect(4 * perRecord, (o, cap) => fn(o.cast(), cap), read);
  }

  /// [_readU32Records] over floats.
  List<R> _readF32Records<R>(
    int perRecord,
    int Function(ffi.Pointer<ffi.Float> p, int cap) fn,
    R Function(ffi.Pointer<ffi.Float> p, int index) decode,
  ) {
    List<R> read(ffi.Pointer<ffi.Uint8> p, int n) {
      final q = p.cast<ffi.Float>();
      return List<R>.generate(n, (i) => decode(q, i), growable: false);
    }

    return _collect(4 * perRecord, (o, cap) => fn(o.cast(), cap), read);
  }

  List<QvpBox> _readBoxes(int Function(ffi.Pointer<QvpBoxC> out, int cap) fn) =>
      _readArray<QvpBoxC, QvpBox>(ffi.sizeOf<QvpBoxC>(), fn, (ptr, i) {
        final b = ptr[i];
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
      });

  R _withTarget<R>(
    PageHandle handle,
    QvpTarget target,
    R Function(ffi.Pointer<QvpTargetC> t) f,
  ) {
    _writeTarget(_target, target, handle);
    try {
      return f(_target);
    } finally {
      _freeTarget(_target);
    }
  }

  R _withTheme<R>(QvpTheme t, R Function(ffi.Pointer<QvpThemeC> th) f) {
    _writeTheme(_theme, t);
    try {
      return f(_theme);
    } finally {
      _freeTheme(_theme);
    }
  }

  String _name(void Function(int, ffi.Pointer<QvpStrC>) fn, int v) {
    _live();
    fn(v, _str);
    return _s();
  }

  @override
  String get version {
    _live();
    b.version(_str);
    return _s();
  }

  @override
  int get formatVersion {
    _live();
    return b.formatVersion();
  }

  @override
  String get engineName {
    _live();
    return b.engineName().cast<pffi.Utf8>().toDartString();
  }

  @override
  int nameCount(int table) {
    _live();
    return b.nameCount(table);
  }

  @override
  String name(int table, int id) =>
      _name((v, out) => b.name(table, v, out), id);

  @override
  int nameId(int table, String s) =>
      _withString(s, (p, n) => b.nameId(table, p, n));

  @override
  String markName(int m) => _name(b.markName, m);

  @override
  String familyName(int f) => _name(b.familyName, f);

  @override
  String kindName(int k) => _name(b.kindName, k);

  @override
  String categoryName(int c) => _name(b.categoryName, c);

  @override
  int markCategory(int m) {
    _live();
    return b.markCategory(m);
  }

  @override
  int markFromName(String s) => _withString(s, (p, n) => b.markFromName(p, n));

  // A string needs no page and no engine state, so these two go on working after the engine is
  // disposed: `rgba` and `QvpTarget.parse` belong to no engine.
  R _reading<R>(String text, R Function(ffi.Pointer<ffi.Uint8> p, int n) use) {
    final bytes = utf8.encode(text);
    final p = pffi.malloc<ffi.Uint8>(bytes.isEmpty ? 1 : bytes.length);
    try {
      p.asTypedList(bytes.length).setAll(0, bytes);
      return use(p, bytes.length);
    } finally {
      pffi.malloc.free(p);
    }
  }

  @override
  ({int rgba, bool statesAlpha})? parseColor(String text) =>
      _reading(text, (p, n) {
        final out = pffi.calloc<ffi.Uint32>();
        try {
          final found = b.colorParse(p, n, out);
          return found == 0 ? null : (rgba: out.value, statesAlpha: found == 1);
        } finally {
          pffi.calloc.free(out);
        }
      });

  @override
  QvpTarget? parseTarget(String text) => _reading(text, (p, n) {
    final out = pffi.calloc<QvpTargetC>();
    try {
      final found = b.targetParse(p, n, out);
      if (found == 0) return null;
      final t = out.ref;
      return found == 2
          ? QvpTarget(t.target, wordKey: [t.a, t.b, t.c])
          : QvpTarget(t.target, a: t.a, b: t.b, c: t.c);
    } finally {
      pffi.calloc.free(out);
    }
  });

  @override
  String arabic(int op, String s) => _withString(s, (p, n) {
    b.arabic(op, p, n, _str);
    return _s();
  });

  @override
  QvpView viewZoomAbout(
    QvpView view,
    double focalX,
    double focalY,
    double factor, {
    double min = 0,
    double max = 0,
  }) {
    _live();
    _writeView(_view, view);
    b.viewZoomAbout(_view, focalX, focalY, factor, min, max, _viewOut);
    return _readView(_viewOut.ref);
  }

  @override
  QvpView viewPan(QvpView view, double dx, double dy) {
    _writeView(_view, view);
    b.viewPan(_view, dx, dy, _viewOut);
    return _readView(_viewOut.ref);
  }

  @override
  QvpView viewClamp(
    QvpView view,
    double contentW,
    double contentH,
    double viewportW,
    double viewportH,
  ) {
    _writeView(_view, view);
    b.viewClamp(_view, contentW, contentH, viewportW, viewportH, _viewOut);
    return _readView(_viewOut.ref);
  }

  @override
  int viewSwipe(double dx, double dy, double vx, double vy) {
    _live();
    return b.viewSwipe(dx, dy, vx, vy);
  }

  @override
  int swipePages(double dx, double dy, double vx, double vy) {
    _live();
    return b.swipePages(dx, dy, vx, vy);
  }

  @override
  void dispose() {
    if (_disposed) return;
    _disposed = true;
    _freeTarget(_target);
    _freeTarget(_letterQuery.cast<QvpTargetC>());
    _freeTheme(_theme);
    for (final p in <ffi.Pointer>[
      _scratch,
      _scratchIn,
      _str,
      _target,
      _sel,
      _hl,
      _theme,
      _spec,
      _layout,
      _hitOpt,
      _hit,
      _crop,
      _pageInfo,
      _geom,
      _wordInfo,
      _ayahInfo,
      _lineInfo,
      _decoInfo,
      _zoom,
      _zoomOut,
      _view,
      _viewOut,
      _zoomChange,
      _dressSpec,
      _passageSpec,
      _passageLayout,
      _ornament,
      _letterInfo,
      _letterHit,
      _letterQuery,
      _outU32,
    ]) {
      pffi.calloc.free(p);
    }
  }

  // ── Page lifecycle ──

  @override
  (PageHandle, QvpPageData) pageLoad(Uint8List bytes) {
    final h = _withBytes(bytes, (p, n) => b.pageLoad(p, n));
    if (h == ffi.nullptr) throw _loadError('qvp_page_load');
    b.pageInfo(h, _pageInfo);
    final i = _pageInfo.ref;
    final g = _readGeometry(h);
    return (
      NativePageHandle(h),
      QvpPageData(
        width: i.width,
        height: i.height,
        lineSpacing: b.pageLineSpacing(h),
        page: i.page,
        nLines: i.nLines,
        nAyahs: i.nAyahs,
        nWords: i.nWords,
        nPaths: g.nPaths,
        nDecorations: i.nDecorations,
        ops: g.ops,
        pts: g.pts,
        table: g.table,
        words: List.generate(i.nWords, (w) => _readWord(h, w), growable: false),
        ayahs: List.generate(i.nAyahs, (a) => _readAyah(h, a), growable: false),
        lines: List.generate(i.nLines, (l) => _readLine(h, l), growable: false),
        decorations: List.generate(
          i.nDecorations,
          (d) => _readDeco(h, d),
          growable: false,
        ),
      ),
    );
  }

  /// Copies the path count and the geometry out of the engine. The count comes from
  /// `qvp_page_info`, which counts a letter layer's pieces, as the geometry does.
  QvpPageGeometry _readGeometry(ffi.Pointer<QvpPageC> h) {
    b.pageInfo(h, _pageInfo);
    final n = _pageInfo.ref.nPaths;
    b.geometry(h, _geom);
    final g = _geom.ref;
    return QvpPageGeometry(
      nPaths: n,
      ops: Uint8List.fromList(g.ops.asTypedList(g.opsLen)),
      pts: Float32List.fromList(g.pts.asTypedList(g.ptsLen)),
      table: Uint32List.fromList(g.table.asTypedList(g.nPaths * 8)),
    );
  }

  @override
  QvpPageGeometry pageGeometry(PageHandle handle) =>
      _readGeometry(_page(handle));

  @override
  void pageFree(PageHandle handle) {
    // the raw pointer, not _page(): a second free finds null and does nothing
    final h = handle as NativePageHandle;
    if (h.pointer != ffi.nullptr) {
      b.pageFree(h.pointer);
      h.pointer = ffi.nullptr;
    }
  }

  QvpWordInfo _readWord(ffi.Pointer<QvpPageC> h, int i) {
    if (b.wordInfo(h, i, _wordInfo) == 0) {
      throw StateError('qvp_word_info($i) failed');
    }
    final w = _wordInfo.ref;
    return QvpWordInfo(
      index: i,
      surah: w.surah,
      ayah: w.ayah,
      word: w.word,
      line: w.lineNumber,
      ayahIndex: w.ayahIndex,
      lineIndex: w.lineIndex,
      x0: w.x0,
      y0: w.y0,
      x1: w.x1,
      y1: w.y1,
      text: str(w.text),
      firstPath: w.firstPath,
      nPaths: w.nPaths,
    );
  }

  QvpAyahInfo _readAyah(ffi.Pointer<QvpPageC> h, int i) {
    if (b.ayahInfo(h, i, _ayahInfo) == 0) {
      throw StateError('qvp_ayah_info($i) failed');
    }
    final a = _ayahInfo.ref;
    return QvpAyahInfo(
      index: i,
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
  }

  QvpLineInfo _readLine(ffi.Pointer<QvpPageC> h, int i) {
    if (b.lineInfo(h, i, _lineInfo) == 0) {
      throw StateError('qvp_line_info($i) failed');
    }
    final l = _lineInfo.ref;
    return QvpLineInfo(
      index: i,
      lineNumber: l.lineNumber,
      isHeader: l.isHeader != 0,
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
  }

  QvpDecorationInfo _readDeco(ffi.Pointer<QvpPageC> h, int i) {
    if (b.decorationInfo(h, i, _decoInfo) == 0) {
      throw StateError('qvp_decoration_info($i) failed');
    }
    final d = _decoInfo.ref;
    return QvpDecorationInfo(
      index: i,
      decoration: d.decoration,
      surah: d.surah,
      ayah: d.ayah,
      line: d.line,
      x0: d.x0,
      y0: d.y0,
      x1: d.x1,
      y1: d.y1,
      text: str(d.text),
      firstPath: d.firstPath,
      nPaths: d.nPaths,
    );
  }

  // ── Page text & query ──

  @override
  String wordTextStandard(PageHandle handle, int wordIndex) =>
      b.wordTextStandard(_page(handle), _index(wordIndex), _str) != 0
      ? _s()
      : '';

  @override
  List<QvpSign> wordSigns(PageHandle handle, int wordIndex) =>
      _readArray<QvpSignC, QvpSign>(
        ffi.sizeOf<QvpSignC>(),
        (out, cap) => b.wordSigns(_page(handle), _index(wordIndex), out, cap),
        (p, i) => QvpSign(
          kind: QvpSignKind.values[p[i].kind],
          side: QvpSignSide.values[p[i].side],
          sign: String.fromCharCode(p[i].sign),
        ),
      );

  @override
  ({int word, int index})? pathSign(PageHandle handle, int path) {
    final h = _page(handle);
    if (b.pathSign(h, _index(path), _outU32, _outU32 + 1) == 0) return null;
    return (word: _outU32[0], index: _outU32[1]);
  }

  @override
  int findWord(PageHandle handle, int surah, int ayah, int word) =>
      b.findWord(_page(handle), surah, ayah, word);

  @override
  List<int> targetWords(PageHandle handle, QvpTarget target) => _withTarget(
    handle,
    target,
    (t) => _readU32((p, cap) => b.targetWords(_page(handle), t, p, cap)),
  );

  @override
  List<QvpSurah> surahs(PageHandle handle) {
    final h = _page(handle);
    final n = b.surahCount(h);
    final p = _scratch.cast<QvpSurahC>();
    final places = QvpNames.of(QvpNames.place);
    return List<QvpSurah>.generate(n, (i) {
      b.surahAt(h, i, p);
      final s = p.ref;
      return QvpSurah(
        number: s.number,
        ayahCount: s.ayahCount,
        hasSurahHeader: s.hasSurahHeader != 0,
        hasBasmalah: s.hasBasmalah != 0,
        place: s.place < places.length ? places[s.place] : '',
        surahHeaderDecoration: s.surahHeaderDecoration,
        arabic: str(s.arabic),
        latin: str(s.latin),
        english: str(s.english),
      );
    }, growable: false);
  }

  @override
  List<QvpDivision> divisions(PageHandle handle) =>
      _readArray<QvpDivisionC, QvpDivision>(
        ffi.sizeOf<QvpDivisionC>(),
        (out, cap) => b.divisions(_page(handle), out, cap),
        (ptr, i) {
          final d = ptr[i];
          final divNames = QvpDiv.names;
          return QvpDivision(
            division: d.division < divNames.length ? divNames[d.division] : '',
            line: d.line,
            number: d.number,
            surah: d.surah,
            ayah: d.ayah,
            ayahIndex: d.ayahIndex,
          );
        },
      );

  @override
  List<QvpSurahHeader> surahHeaders(PageHandle handle, {required bool view}) =>
      _readArray<QvpSurahHeaderC, QvpSurahHeader>(
        ffi.sizeOf<QvpSurahHeaderC>(),
        (out, cap) => view
            ? b.surahHeadersView(_page(handle), out, cap)
            : b.surahHeaders(_page(handle), out, cap),
        (ptr, i) {
          final h = ptr[i];
          return QvpSurahHeader(
            decoration: h.decoration,
            surah: h.surah,
            line: h.line,
            x0: h.x0,
            y0: h.y0,
            x1: h.x1,
            y1: h.y1,
            titleX0: h.titleX0,
            titleY0: h.titleY0,
            titleX1: h.titleX1,
            titleY1: h.titleY1,
          );
        },
      );

  @override
  List<QvpAyahMark> ayahMarks(PageHandle handle, {required bool view}) =>
      _readArray<QvpAyahMarkC, QvpAyahMark>(
        ffi.sizeOf<QvpAyahMarkC>(),
        (out, cap) => view
            ? b.ayahMarksView(_page(handle), out, cap)
            : b.ayahMarks(_page(handle), out, cap),
        (ptr, i) {
          final m = ptr[i];
          return QvpAyahMark(
            decoration: m.decoration,
            surah: m.surah,
            ayah: m.ayah,
            line: m.line,
            cx: m.cx,
            cy: m.cy,
            r: m.r,
            ornamentPath: m.ornamentPath,
            ayahNumberPath: m.ayahNumberPath,
          );
        },
      );

  @override
  List<QvpRosette> rosettes(PageHandle handle) =>
      _readArray<QvpRosetteC, QvpRosette>(
        ffi.sizeOf<QvpRosetteC>(),
        (out, cap) => b.rosettes(_page(handle), out, cap),
        (ptr, i) {
          final r = ptr[i];
          return QvpRosette(
            decoration: r.decoration,
            surah: r.surah,
            ayah: r.ayah,
            juz: r.juz,
            hizb: r.hizb,
            nisf: r.nisf,
            rubuAlHizb: r.rubuAlHizb,
            rubuAlHizbInHizb: r.rubuAlHizbInHizb,
          );
        },
      );

  @override
  List<QvpSajdah> sajdahs(PageHandle handle) =>
      _readArray<QvpSajdahC, QvpSajdah>(
        ffi.sizeOf<QvpSajdahC>(),
        (out, cap) => b.sajdahs(_page(handle), out, cap),
        (ptr, i) => QvpSajdah(
          decoration: ptr[i].decoration,
          surah: ptr[i].surah,
          ayah: ptr[i].ayah,
          signPath: ptr[i].signPath,
        ),
      );

  @override
  List<(int, int)> ayahKeys(PageHandle handle) {
    final keys = _readU32((p, cap) => b.ayahKeys(_page(handle), p, cap));
    return [for (final k in keys) (k >> 16, k & 0xffff)];
  }

  @override
  ({int count, bool isComplete}) ayahWordCount(
    PageHandle handle,
    int surah,
    int ayah,
  ) {
    final completePtr = _scratch.cast<ffi.Uint8>();
    final count = b.ayahWordCount(_page(handle), surah, ayah, completePtr);
    return (count: count, isComplete: completePtr.value != 0);
  }

  @override
  List<int>? reciteMap(PageHandle handle, int surah, int ayah, int nSegments) {
    final h = _page(handle);
    // -1 is a mismatch; any other answer is the total, read in full
    if (b.reciteMap(h, surah, ayah, nSegments, ffi.nullptr, 0) < 0) return null;
    return _readU32((p, cap) => b.reciteMap(h, surah, ayah, nSegments, p, cap));
  }

  @override
  String wordLabel(PageHandle handle, int wordIndex) {
    b.wordLabel(_page(handle), wordIndex, _str);
    return _s();
  }

  @override
  String ayahLabel(PageHandle handle, int ayahIndex) {
    b.ayahLabel(_page(handle), ayahIndex, _str);
    return _s();
  }

  @override
  String text(
    PageHandle handle,
    QvpTarget target,
    bool standard,
    bool signs,
    String wordSep,
    String lineSep,
  ) => _withTarget(
    handle,
    target,
    (t) => _withString(
      wordSep,
      (wPtr, wLen) => _withString(lineSep, (lPtr, lLen) {
        b.text(
          _page(handle),
          t,
          standard ? 1 : 0,
          signs ? 1 : 0,
          wPtr,
          wLen,
          lPtr,
          lLen,
          _str,
        );
        return _s();
      }),
    ),
  );

  @override
  List<QvpMatch> search(
    PageHandle handle,
    String query, {
    String mode = 'includes',
    bool normalize = true,
    bool looseMatch = true,
    int limit = 0,
  }) {
    final modeCode = switch (mode) {
      'exact' => 1,
      'prefix' => 2,
      _ => 0,
    };
    return _withString(
      query,
      (qPtr, qLen) => _readArray<QvpMatchC, QvpMatch>(
        ffi.sizeOf<QvpMatchC>(),
        (out, cap) => b.search(
          _page(handle),
          qPtr,
          qLen,
          modeCode,
          normalize ? 1 : 0,
          looseMatch ? 1 : 0,
          limit,
          out,
          cap,
        ),
        (p, i) => QvpMatch(
          word: p[i].word,
          index: p[i].index,
          isLooseMatch: p[i].isLooseMatch != 0,
        ),
      ),
    );
  }

  @override
  String citation(PageHandle handle, List<int> words) =>
      _withU32(words, (p, n) {
        b.citation(_page(handle), p, n, _str);
        return _s();
      });

  // ── Letters ──

  static int _none(int v) => v == qvpNone ? -1 : v;

  /// -1 and every other negative index as `QVP_NONE`.
  static int _index(int v) => v < 0 ? qvpNone : v;

  @override
  bool attachLetters(PageHandle handle, List<int> bytes) =>
      _withBytes(bytes, (p, n) => b.attachLetters(_page(handle), p, n)) == 0;

  @override
  bool hasLetters(PageHandle handle) => b.hasLetters(_page(handle)) != 0;

  @override
  int letterCount(PageHandle handle, int word) =>
      b.letterCount(_page(handle), _index(word));

  @override
  QvpLetter? letterInfo(PageHandle handle, int word, int letter) {
    final h = _page(handle);
    if (b.letterInfo(h, _index(word), _index(letter), _letterInfo) == 0) {
      return null;
    }
    final i = _letterInfo.ref;
    // copy every field before the members call
    final at = _none(i.at),
        codePoint = i.text,
        nMembers = i.nMembers,
        nMarks = i.nMarks,
        moreAt = _none(i.moreAt),
        nMoreAt = i.nMoreAt,
        x0 = i.x0,
        y0 = i.y0,
        x1 = i.x1,
        y1 = i.y1,
        hasInk = i.hasInk != 0,
        w = i.word,
        index = i.index;
    return QvpLetter(
      word: w,
      index: index,
      at: at,
      codePoint: codePoint,
      nMembers: nMembers,
      nMarks: nMarks,
      moreAt: moreAt,
      nMoreAt: nMoreAt,
      x0: x0,
      y0: y0,
      x1: x1,
      y1: y1,
      hasInk: hasInk,
      members: letterMembers(handle, word, letter),
    );
  }

  @override
  List<QvpLetterMember> letterMembers(
    PageHandle handle,
    int word,
    int letter,
  ) => _readArray<QvpLetterMemberC, QvpLetterMember>(
    ffi.sizeOf<QvpLetterMemberC>(),
    (out, cap) =>
        b.letterMembers(_page(handle), _index(word), _index(letter), out, cap),
    (ptr, i) {
      final m = ptr[i];
      return QvpLetterMember(
        path: m.path,
        at: _none(m.at),
        mark: m.mark,
        markName: markName(m.mark),
        isBody: m.isBody != 0,
        isCut: m.isCut != 0,
      );
    },
  );

  @override
  ({int letter, int at, int sign})? pathLetter(PageHandle handle, int path) {
    final h = _page(handle);
    if (b.pathLetter(h, _index(path), _outU32, _outU32 + 1, _outU32 + 2) == 0) {
      return null;
    }
    return (
      letter: _none(_outU32[0]),
      at: _none(_outU32[1]),
      sign: _none(_outU32[2]),
    );
  }

  @override
  int? letterAtOffset(PageHandle handle, int word, int at) {
    final h = _page(handle);
    if (b.letterAtOffset(h, _index(word), _index(at), _outU32) == 0) {
      return null;
    }
    return _outU32[0];
  }

  /// Runs [f] with the letter query written, its scope's word list valid for the call.
  R _withLetterQuery<R>(
    PageHandle handle,
    QvpLetterQuery q,
    R Function(ffi.Pointer<QvpLetterQueryC> p) f,
  ) {
    // the scope is the struct's first field
    final scope = _letterQuery.cast<QvpTargetC>();
    final text = q.codePoint, mark = q.markId;
    _writeTarget(scope, q.target, handle);
    try {
      final r = _letterQuery.ref;
      r.text = text;
      r.mark = mark;
      r.part = q.part;
      r.pad[0] = 0;
      r.pad[1] = 0;
      return f(_letterQuery);
    } finally {
      _freeTarget(scope);
    }
  }

  @override
  List<({int word, int letter})> findLetters(
    PageHandle handle,
    QvpLetterQuery query,
  ) => _withLetterQuery(
    handle,
    query,
    (q) => _readU32Records(
      2,
      (p, cap) => b.findLetters(_page(handle), q, p, cap),
      (p, i) => (word: p[i * 2], letter: p[i * 2 + 1]),
    ),
  );

  @override
  int styleLetters(
    PageHandle handle,
    QvpLetterQuery query,
    int color, {
    int transitionMs = 0,
    int layer = 0,
  }) => _withLetterQuery(
    handle,
    query,
    (q) => b.styleAddLetters(_page(handle), layer, q, color, transitionMs),
  );

  QvpLetterHit _readLetterHit(QvpLetterHitC h) => QvpLetterHit(
    word: _none(h.word),
    letter: _none(h.letter),
    path: _none(h.path),
    at: _none(h.at),
    line: _none(h.line),
    sign: _none(h.sign),
    distance: h.distance,
    mark: h.mark,
    markName: markName(h.mark),
    isExact: h.isExact != 0,
    isBody: h.isBody != 0,
  );

  ffi.Pointer<QvpHitOptionsC> _letterHitOptions(QvpHitOptions? o) {
    if (o == null) return ffi.nullptr;
    _writeHitOptions(_hitOpt, o);
    return _hitOpt;
  }

  @override
  QvpLetterHit? hitTestLetter(
    PageHandle handle,
    double x,
    double y,
    QvpHitOptions? options,
  ) {
    final h = _page(handle);
    final opt = _letterHitOptions(options);
    return b.hitTestLetter(h, x, y, opt, _letterHit) == 0
        ? null
        : _readLetterHit(_letterHit.ref);
  }

  @override
  QvpLetterHit? hitTestLetterView(
    PageHandle handle,
    double viewX,
    double viewY,
    QvpHitOptions? options,
  ) {
    final h = _page(handle);
    final opt = _letterHitOptions(options);
    return b.hitTestLetterView(h, viewX, viewY, opt, _letterHit) == 0
        ? null
        : _readLetterHit(_letterHit.ref);
  }

  // ── Hit testing ──

  @override
  QvpHit? hitTestExact(PageHandle handle, double x, double y) =>
      b.hitTestExact(_page(handle), x, y, _hit) == 0
      ? null
      : _readHit(_hit.ref);

  @override
  QvpHit? hitTestExactView(PageHandle handle, double viewX, double viewY) =>
      b.hitTestExactView(_page(handle), viewX, viewY, _hit) == 0
      ? null
      : _readHit(_hit.ref);

  @override
  QvpHit? hitTest(
    PageHandle handle,
    double x,
    double y,
    QvpHitOptions options,
  ) {
    _writeHitOptions(_hitOpt, options);
    return b.hitTest(_page(handle), x, y, _hitOpt, _hit) == 0
        ? null
        : _readHit(_hit.ref);
  }

  @override
  QvpHit? hitTestView(
    PageHandle handle,
    double viewX,
    double viewY,
    QvpHitOptions options,
  ) {
    _writeHitOptions(_hitOpt, options);
    return b.hitTestView(_page(handle), viewX, viewY, _hitOpt, _hit) == 0
        ? null
        : _readHit(_hit.ref);
  }

  @override
  List<QvpLineBand> lineBands(PageHandle handle) =>
      _readArray<QvpLineBandC, QvpLineBand>(
        ffi.sizeOf<QvpLineBandC>(),
        (out, cap) => b.lineBands(_page(handle), out, cap),
        (ptr, i) {
          final lb = ptr[i];
          return QvpLineBand(
            line: lb.line,
            lineNumber: lb.lineNumber,
            y0: lb.y0,
            y1: lb.y1,
            mid: lb.mid,
            inkY0: lb.inkY0,
            inkY1: lb.inkY1,
          );
        },
      );

  @override
  List<QvpHitArea> hitAreas(
    PageHandle handle,
    double gapBias, {
    required bool view,
  }) => _readArray<QvpHitAreaC, QvpHitArea>(
    ffi.sizeOf<QvpHitAreaC>(),
    (out, cap) => view
        ? b.hitAreasView(_page(handle), gapBias, out, cap)
        : b.hitAreas(_page(handle), gapBias, out, cap),
    (ptr, i) {
      final ha = ptr[i];
      return QvpHitArea(
        word: ha.word,
        line: ha.line,
        x0: ha.x0,
        y0: ha.y0,
        x1: ha.x1,
        y1: ha.y1,
        inkX0: ha.inkX0,
        inkY0: ha.inkY0,
        inkX1: ha.inkX1,
        inkY1: ha.inkY1,
      );
    },
  );

  // ── Layout & zoom ──

  @override
  QvpLayout layout(PageHandle handle, QvpLayoutSpec spec) {
    _writeSpec(_spec, spec);
    b.layout(_page(handle), _spec, _layout);
    return _readLayout(_layout.ref);
  }

  QvpZoomChange _readZoomChange(QvpZoomChangeC c) => QvpZoomChange(
    zoom: _readZoom(c.zoom),
    view: _readView(c.view),
    relaid: c.relaid != 0,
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
  ) {
    _writeSpec(_spec, spec);
    _writeZoom(_zoom, zoom);
    _writeView(_view, view);
    b.zoomPinch(
      _page(handle),
      _spec,
      _zoom,
      _view,
      factor,
      focalX,
      focalY,
      _zoomChange,
    );
    return _readZoomChange(_zoomChange.ref);
  }

  @override
  QvpZoomChange zoomToStep(
    PageHandle handle,
    QvpLayoutSpec spec,
    QvpZoom zoom,
    int step,
    QvpView view,
  ) {
    _writeSpec(_spec, spec);
    _writeZoom(_zoom, zoom);
    _writeView(_view, view);
    b.zoomToStep(_page(handle), _spec, _zoom, step, _view, _zoomChange);
    return _readZoomChange(_zoomChange.ref);
  }

  @override
  QvpZoom zoomMode(
    PageHandle handle,
    QvpLayoutSpec spec,
    QvpZoom zoom,
    QvpZoomMode mode,
  ) {
    _writeSpec(_spec, spec);
    _writeZoom(_zoom, zoom);
    b.zoomMode(_page(handle), _spec, _zoom, mode.index, _zoomOut);
    return _readZoom(_zoomOut.ref);
  }

  @override
  QvpLayoutSpec zoomSpec(PageHandle handle, QvpLayoutSpec spec, QvpZoom zoom) {
    _writeSpec(_spec, spec);
    _writeZoom(_zoom, zoom);
    final p = _scratch.cast<QvpLayoutSpecC>();
    p.ref.structSize = ffi.sizeOf<QvpLayoutSpecC>();
    b.zoomSpec(_page(handle), _spec, _zoom, p);
    return withReflowZoom(spec, p.ref.reflowZoom);
  }

  @override
  QvpZoom zoomCarried(PageHandle handle, QvpLayoutSpec spec, QvpZoom zoom) {
    _writeSpec(_spec, spec);
    _writeZoom(_zoom, zoom);
    b.zoomCarried(_page(handle), _spec, _zoom, _zoomOut);
    return _readZoom(_zoomOut.ref);
  }

  @override
  double zoomAtStep(PageHandle handle, QvpLayoutSpec spec, int step) {
    _writeSpec(_spec, spec);
    return b.zoomAtStep(_page(handle), _spec, step);
  }

  @override
  Float32List zoomSteps(PageHandle handle, QvpLayoutSpec spec) {
    _writeSpec(_spec, spec);
    final p = _scratch.cast<ffi.Float>();
    final cap = _scratchBytes ~/ 4;
    final n = b.zoomSteps(_page(handle), _spec, p, cap).clamp(0, cap);
    return Float32List.fromList(p.asTypedList(n));
  }

  @override
  double reflowMaxZoom(PageHandle handle, QvpLayoutSpec spec) {
    _writeSpec(_spec, spec);
    return b.reflowMaxZoom(_page(handle), _spec);
  }

  @override
  bool isZoomed(QvpZoom zoom, QvpView view, double fitScale) {
    _live();
    _writeZoom(_zoom, zoom);
    _writeView(_view, view);
    return b.zoomIsZoomed(_zoom, _view, fitScale) != 0;
  }

  @override
  QvpSideways sidewaysDrag(
    PageHandle handle,
    QvpZoom zoom,
    QvpView view,
    double fitScale,
  ) {
    _writeZoom(_zoom, zoom);
    _writeView(_view, view);
    return b.sidewaysDrag(_page(handle), _zoom, _view, fitScale) == 1
        ? QvpSideways.turnPage
        : QvpSideways.pan;
  }

  @override
  List<QvpDraw> layoutDrawList(
    PageHandle handle, {
    double bandTop = 0,
    double bandBottom = 0,
  }) {
    return _readU32Records(
      2,
      (p, cap) => b.layoutDrawList(_page(handle), bandTop, bandBottom, p, cap),
      (p, i) => QvpDraw(p[i * 2], p[i * 2 + 1]),
    );
  }

  @override
  int layoutDrawRevision(PageHandle handle) =>
      b.layoutDrawRevision(_page(handle));

  @override
  List<QvpPlacement> layoutPlacements(PageHandle handle) {
    return _readF32Records(
      4,
      (p, cap) => b.layoutPlacements(_page(handle), p, cap),
      (p, i) =>
          QvpPlacement(p[i * 4], p[i * 4 + 1], p[i * 4 + 2], p[i * 4 + 3]),
    );
  }

  @override
  QvpLayout? readLayout(PageHandle handle) =>
      b.layoutCurrent(_page(handle), _layout) == 0
      ? null
      : _readLayout(_layout.ref);

  @override
  int? layoutWordRow(PageHandle handle, int word) {
    final r = b.layoutWordRow(_page(handle), word);
    return r == qvpNone ? null : r;
  }

  @override
  Uint32List layoutRowWords(PageHandle handle, int row) {
    return _readU32((p, cap) => b.layoutRowWords(_page(handle), row, p, cap));
  }

  @override
  ({int nLines, double lineSpacing}) pageGrid(PageHandle handle) {
    final p = _scratch.cast<QvpGridC>();
    b.pageGrid(_page(handle), p);
    return (nLines: p.ref.nLines, lineSpacing: p.ref.lineSpacing);
  }

  @override
  double layoutWastedFraction(PageHandle handle, QvpLayoutSpec spec) {
    _writeSpec(_spec, spec);
    return b.layoutWastedFraction(_page(handle), _spec);
  }

  @override
  double layoutPrintedHeight(PageHandle handle, QvpLayoutSpec spec) {
    _writeSpec(_spec, spec);
    return b.layoutPrintedHeight(_page(handle), _spec);
  }

  @override
  double layoutLineSpacingToFill(
    PageHandle handle,
    QvpLayoutSpec spec,
    double max,
  ) {
    _writeSpec(_spec, spec);
    return b.layoutLineSpacingToFill(_page(handle), _spec, max);
  }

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
  ) {
    final page = _page(handle);
    _writeView(_view, view);
    b.viewAnchor(
      page,
      _view,
      word,
      nx,
      ny,
      toX,
      toY,
      viewportW,
      viewportH,
      _viewOut,
    );
    return _readView(_viewOut.ref);
  }

  @override
  QvpInkBand layoutInkBand(
    PageHandle handle,
    QvpView view,
    double viewportW,
    double viewportH,
    double maxHeight,
    double maxPixels,
  ) {
    _writeView(_view, view);
    final p = _scratch.cast<QvpInkBandC>();
    b.layoutInkBand(
      _page(handle),
      _view,
      viewportW,
      viewportH,
      maxHeight,
      maxPixels,
      p,
    );
    return QvpInkBand(top: p.ref.top, height: p.ref.height);
  }

  @override
  ({double x, double y}) viewToLayout(
    PageHandle handle,
    QvpView view,
    double viewX,
    double viewY,
  ) {
    _writeView(_view, view);
    final p = _scratch.cast<ffi.Float>();
    b.viewToLayout(_page(handle), _view, viewX, viewY, p);
    return (x: p[0], y: p[1]);
  }

  @override
  ({double x0, double y0, double x1, double y1}) wordBoundsView(
    PageHandle handle,
    int wordIndex,
  ) {
    final p = _scratch.cast<ffi.Float>();
    b.wordBoundsView(_page(handle), wordIndex, p);
    return (x0: p[0], y0: p[1], x1: p[2], y1: p[3]);
  }

  // ── Styling & themes ──

  @override
  int style(
    PageHandle handle,
    QvpSelector sel,
    int color, {
    int transitionMs = 0,
    int layer = 0,
  }) {
    _writeSelector(_sel, sel);
    return b.styleAdd(_page(handle), layer, _sel, color, transitionMs);
  }

  @override
  int styleTarget(
    PageHandle handle,
    QvpTarget target,
    int color, {
    int transitionMs = 0,
    int layer = 0,
  }) => _withTarget(
    handle,
    target,
    (t) => b.styleAddTarget(_page(handle), layer, t, color, transitionMs),
  );

  @override
  int removeStyle(PageHandle handle, int styleHandle) =>
      b.styleRemove(_page(handle), styleHandle);

  @override
  int recolorStyle(
    PageHandle handle,
    int styleHandle,
    int color,
    int transitionMs,
  ) => b.styleRecolor(_page(handle), styleHandle, color, transitionMs);

  @override
  int hide(PageHandle handle, QvpSelector sel) {
    _writeSelector(_sel, sel);
    return b.styleHide(_page(handle), _sel);
  }

  @override
  void clearStyles(PageHandle handle) => b.styleClear(_page(handle));

  @override
  void clearLayer(PageHandle handle, int layer) =>
      b.styleClearLayer(_page(handle), layer);

  @override
  void setDefaultColor(PageHandle handle, int color) =>
      b.styleDefaultColor(_page(handle), color);

  @override
  int theme(PageHandle handle, QvpTheme t) =>
      _withTheme(t, (th) => b.theme(_page(handle), th));

  @override
  List<int> styleHandles(PageHandle handle) =>
      _readU32((p, cap) => b.styleHandles(_page(handle), p, cap));

  // ── Animation & display ──

  @override
  bool tick(PageHandle handle, double nowMs) =>
      b.tick(_page(handle), nowMs) != 0;

  @override
  Uint32List colors(PageHandle handle, int nPaths) =>
      Uint32List.fromList(b.colors(_page(handle)).asTypedList(nPaths));

  @override
  List<QvpStyledPath> styledPaths(PageHandle handle) {
    return _readU32Records(
      2,
      (p, cap) => b.styledPaths(_page(handle), p, cap),
      (p, i) => (path: p[i * 2], color: p[i * 2 + 1]),
    );
  }

  @override
  int colorOf(PageHandle handle, int path) => b.colorOf(_page(handle), path);

  // ── Highlights ──

  @override
  int highlight(PageHandle handle, QvpTarget target, QvpHighlightStyle style) =>
      _withTarget(handle, target, (t) {
        _writeHighlight(_hl, style);
        return b.highlightAdd(_page(handle), t, _hl);
      });

  @override
  bool moveHighlight(
    PageHandle handle,
    int highlightHandle,
    QvpTarget target,
  ) => _withTarget(
    handle,
    target,
    (t) => b.highlightMove(_page(handle), highlightHandle, t) != 0,
  );

  @override
  bool restyleHighlight(
    PageHandle handle,
    int highlightHandle,
    QvpHighlightStyle style,
  ) {
    _writeHighlight(_hl, style);
    return b.highlightRestyle(_page(handle), highlightHandle, _hl) != 0;
  }

  @override
  bool removeHighlight(PageHandle handle, int highlightHandle) =>
      b.highlightRemove(_page(handle), highlightHandle) != 0;

  @override
  void clearHighlights(PageHandle handle) => b.highlightClear(_page(handle));

  @override
  List<int> highlightHandles(PageHandle handle) =>
      _readU32((p, cap) => b.highlightHandles(_page(handle), p, cap));

  @override
  List<int> highlightWords(PageHandle handle, int highlightHandle) => _readU32(
    (p, cap) => b.highlightWords(_page(handle), highlightHandle, p, cap),
  );

  @override
  List<QvpBox> highlightBoxesView(PageHandle handle) =>
      _readBoxes((out, cap) => b.highlightBoxesView(_page(handle), out, cap));

  @override
  List<QvpBox> wordBands(
    PageHandle handle,
    List<int> ws, {
    required bool view,
    required bool inkHeight,
    required double padX,
    required double padY,
  }) => _withU32(
    ws,
    (wPtr, n) => _readBoxes(
      (out, cap) => view
          ? b.wordBandsView(
              _page(handle),
              wPtr,
              n,
              inkHeight ? 1 : 0,
              padX,
              padY,
              out,
              cap,
            )
          : b.wordBands(
              _page(handle),
              wPtr,
              n,
              inkHeight ? 1 : 0,
              padX,
              padY,
              out,
              cap,
            ),
    ),
  );

  // ── Selection ──

  @override
  void selectionBand(PageHandle handle, QvpHighlightStyle? style) {
    if (style == null) {
      b.selectionBand(_page(handle), ffi.nullptr);
    } else {
      _writeHighlight(_hl, style);
      b.selectionBand(_page(handle), _hl);
    }
  }

  @override
  String pageLabel(PageHandle handle, int language, [AtlasHandle? atlas]) {
    b.pageLabelWithAtlas(
      _page(handle),
      atlas == null ? ffi.nullptr : _atlas(atlas),
      language,
      _str,
    );
    return _s();
  }

  @override
  QvpPlacement? decorationPlacement(PageHandle handle, int decoration) {
    final h = _page(handle);
    final out = pffi.calloc<ffi.Float>(4);
    try {
      if (b.decorationPlacement(h, _index(decoration), out) == 0) return null;
      return QvpPlacement(out[0], out[1], out[2], out[3]);
    } finally {
      pffi.calloc.free(out);
    }
  }

  @override
  List<QvpStyleData> ornamentStyles(OrnamentsHandle handle) {
    final h = _ornaments(handle);
    final out = pffi.calloc<QvpOrnamentStyleC>();
    try {
      return List<QvpStyleData>.generate(b.ornamentStyleCount(h), (i) {
        b.ornamentStyle(h, i, out);
        final s = out.ref;
        return (
          style: str(s.style),
          riwayah: str(s.riwayah),
          lineage: s.lineage,
          ornaments: [s.ayahMark, s.surahHeader, s.pageFrame, s.marginFrame],
        );
      });
    } finally {
      pffi.calloc.free(out);
    }
  }

  @override
  QvpTajweedData tajweedInfo(TajweedHandle handle) {
    final t = _tajweed(handle);
    final info = pffi.calloc<QvpTajweedInfoC>();
    final cls = pffi.calloc<QvpTajweedClassC>();
    final entry = pffi.calloc<QvpTajweedLegendC>();
    final language = pffi.calloc<QvpStrC>();
    Map<String, String> texts(int of, int index) {
      final n = b.tajweedText(t, of, index, 0, language, _str);
      final out = <String, String>{};
      for (var k = 0; k < n; k++) {
        b.tajweedText(t, of, index, k, language, _str);
        out[str(language.ref)] = _s();
      }
      return Map.unmodifiable(out);
    }

    try {
      b.tajweedInfo(t, info);
      final scheme = str(info.ref.scheme), riwayah = str(info.ref.riwayah);
      final classes = List<QvpTajweedClass>.generate(info.ref.nClasses, (i) {
        b.tajweedClass(t, i, cls);
        final id = str(cls.ref.id);
        final color = cls.ref.color, priority = cls.ref.priority;
        return QvpTajweedClass(
          index: i,
          id: id,
          label: texts(2, i),
          color: color,
          priority: priority,
        );
      }, growable: false);
      final legend = List<QvpTajweedLegendEntry>.generate(info.ref.nLegend, (
        i,
      ) {
        b.tajweedLegend(t, i, entry);
        final color = entry.ref.color;
        final members = _readU32(
          (p, cap) => b.tajweedLegendClasses(t, i, p, cap),
        );
        return QvpTajweedLegendEntry(
          label: texts(3, i),
          color: color,
          classes: List.unmodifiable(members),
        );
      }, growable: false);
      return (
        scheme: scheme,
        riwayah: riwayah,
        name: texts(0, 0),
        shortName: texts(1, 0),
        classes: List.unmodifiable(classes),
        legend: List.unmodifiable(legend),
      );
    } finally {
      pffi.calloc.free(info);
      pffi.calloc.free(cls);
      pffi.calloc.free(entry);
      pffi.calloc.free(language);
    }
  }

  @override
  void select(PageHandle handle, int anchor, int focus) =>
      b.select(_page(handle), anchor, focus);

  @override
  List<int> selection(PageHandle handle) =>
      _readU32((p, cap) => b.selection(_page(handle), p, cap));

  @override
  String selectionText(
    PageHandle handle,
    bool standard,
    bool signs,
    bool citation,
  ) {
    b.selectionText(
      _page(handle),
      standard ? 1 : 0,
      signs ? 1 : 0,
      citation ? 1 : 0,
      _str,
    );
    return _s();
  }

  // ── Masks & memorisation ──

  @override
  void mask(PageHandle handle, QvpTarget target, int mode) =>
      _withTarget(handle, target, (t) => b.mask(_page(handle), t, mode));

  @override
  void maskFrom(PageHandle handle, int wordIndex, int mode) =>
      b.maskFrom(_page(handle), wordIndex, mode);

  @override
  void maskOptions(
    PageHandle handle,
    int blockColor,
    double padX,
    double padY,
    double radius,
    bool reverse,
  ) => b.maskOptions(
    _page(handle),
    blockColor,
    padX,
    padY,
    radius,
    reverse ? 1 : 0,
  );

  @override
  void maskTransition(PageHandle handle, int transitionMs) =>
      b.maskTransition(_page(handle), transitionMs);

  @override
  int unmaskNext(PageHandle handle, int n) => b.unmaskNext(_page(handle), n);

  @override
  int maskBack(PageHandle handle, int n) => b.maskBack(_page(handle), n);

  @override
  bool unmaskWord(PageHandle handle, int wordIndex) =>
      b.unmaskWord(_page(handle), wordIndex) != 0;

  @override
  bool maskWord(PageHandle handle, int wordIndex) =>
      b.maskWord(_page(handle), wordIndex) != 0;

  @override
  void unmaskAll(PageHandle handle) => b.unmaskAll(_page(handle));

  @override
  void maskAll(PageHandle handle) => b.maskAll(_page(handle));

  @override
  void removeMask(PageHandle handle) => b.maskRemove(_page(handle));

  @override
  List<int> maskHidden(PageHandle handle) =>
      _readU32((p, cap) => b.maskHidden(_page(handle), p, cap));

  @override
  List<int> maskWords(PageHandle handle) =>
      _readU32((p, cap) => b.maskWords(_page(handle), p, cap));

  @override
  List<QvpBox> maskBoxesView(PageHandle handle) =>
      _readBoxes((out, cap) => b.maskBoxesView(_page(handle), out, cap));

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
  }) => b.revealStart(
    _page(handle),
    lit,
    byAyah ? 1 : 0,
    grey,
    ink,
    ayahMarks ? 1 : 0,
    transitionMs,
  );

  @override
  bool revealGoto(PageHandle handle, int at) =>
      b.revealGoto(_page(handle), at) != 0;

  @override
  int? revealPosition(PageHandle handle) {
    final r = b.revealPosition(_page(handle));
    return r == -2 ? null : r;
  }

  @override
  int revealStepCount(PageHandle handle) => b.revealStepCount(_page(handle));

  @override
  int revealStepOf(PageHandle handle, int wordIndex) =>
      b.revealStepOf(_page(handle), wordIndex);

  @override
  void revealStop(PageHandle handle) => b.revealStop(_page(handle));

  // ── Dress ──

  @override
  bool dress(PageHandle page, OrnamentsHandle set, QvpDressSpec spec) =>
      _withDressSpec(
        spec,
        set,
        (p) => b.dress(_page(page), _ornaments(set), p) != 0,
      );

  @override
  void undress(PageHandle page) => b.undress(_page(page));

  @override
  QvpDressInfo? dressInfo(PageHandle page) {
    final p = _scratch.cast<QvpDressInfoC>();
    if (b.dressInfo(_page(page), p) == 0) return null;
    final di = p.ref;
    int? id(int v) => v == qvpNone ? null : v;
    return QvpDressInfo(
      ayahMark: id(di.ayahMark),
      surahHeader: id(di.surahHeader),
      pageFrame: id(di.pageFrame),
      marginFrame: id(di.marginFrame),
      lettering: id(di.lettering),
      ayahMarks: di.nAyahMarks,
      surahHeaders: di.nSurahHeaders,
      frameRepeats: di.nFrameRepeats,
      labels: di.nLabels,
      draws: di.nDraws,
      revision: di.revision,
      viewBox: List<double>.generate(4, (i) => di.viewBox[i], growable: false),
    );
  }

  @override
  List<QvpDressDraw> dressDrawList(PageHandle page, OrnamentPaths paths) {
    final p = _page(page);
    return _dressDraws(
      paths,
      (out) => b.dressDrawList(p, out),
      (number, out) => b.dressOutline(p, number, out),
    );
  }

  /// The draws of an ornament display list. The records are copied before the first outline is
  /// asked for, which moves the engine's buffers.
  List<QvpDressDraw> _dressDraws(
    OrnamentPaths paths,
    void Function(ffi.Pointer<QvpDressDrawsC> out) list,
    int Function(int number, ffi.Pointer<QvpOutlineC> out) outline,
  ) {
    final out = _scratch.cast<QvpDressDrawsC>();
    list(out);
    final n = out.ref.nDraws, nStops = out.ref.nStops;
    if (n == 0) return const [];
    final draws = Uint32List.fromList(
      out.ref.draws.cast<ffi.Uint32>().asTypedList(n * 14),
    );
    final stops = nStops == 0
        ? Uint32List(0)
        : Uint32List.fromList(
            out.ref.stops.cast<ffi.Uint32>().asTypedList(nStops * 2),
          );
    final o = _scratch.cast<QvpOutlineC>();
    return ornamentDraws(draws, stops, paths, (number) {
      if (outline(number, o) == 0) {
        throw StateError('qvp_dress_outline refused outline $number');
      }
      final r = o.ref;
      return (r.ops.asTypedList(r.opsLen), r.pts.asTypedList(r.ptsLen));
    });
  }

  @override
  List<QvpPageLabel> dressLabels(PageHandle page) {
    final p = _page(page);
    return _readArray<QvpPageLabelC, QvpPageLabel>(
      ffi.sizeOf<QvpPageLabelC>(),
      (out, cap) => b.dressLabels(p, out, cap),
      (ptr, i) {
        final l = ptr[i];
        final label = QvpPageLabelKind.values[l.label];
        return QvpPageLabel(
          label: label,
          number: l.number,
          marginMark: label == QvpPageLabelKind.marginMark
              ? QvpMarginMark.values[l.number]
              : null,
          x0: l.x0,
          y0: l.y0,
          x1: l.x1,
          y1: l.y1,
          side: QvpLabelSide.values[l.side],
          isDrawn: l.isDrawn != 0,
          inkX0: l.inkX0,
          inkY0: l.inkY0,
          inkX1: l.inkX1,
          inkY1: l.inkY1,
          baseline: l.baseline,
        );
      },
    );
  }

  // ── Crop ──

  @override
  QvpCropBounds? cropBounds(
    PageHandle handle,
    QvpTarget target, {
    required double pad,
    required bool keepAyahMarks,
  }) => _withTarget(handle, target, (t) {
    if (b.cropBounds(_page(handle), t, pad, keepAyahMarks ? 1 : 0, _crop) ==
        0) {
      return null;
    }
    final c = _crop.ref;
    return QvpCropBounds(
      x0: c.x0,
      y0: c.y0,
      x1: c.x1,
      y1: c.y1,
      nWords: c.nWords,
      ayahMarkDecoration: c.ayahMarkDecoration,
    );
  });

  @override
  String? cropSvg(
    PageHandle handle,
    QvpTarget target, {
    required double pad,
    required bool keepAyahMarks,
    int? background,
  }) => _withTarget(handle, target, (t) {
    if (b.cropSvg(
          _page(handle),
          t,
          pad,
          keepAyahMarks ? 1 : 0,
          background ?? 0,
          _str,
        ) ==
        0) {
      return null;
    }
    return _s();
  });

  // ── Atlas ──

  @override
  (AtlasHandle, int) atlasLoad(Uint8List bytes) {
    final h = _withBytes(bytes, (p, n) => b.atlasLoad(p, n));
    if (h == ffi.nullptr) throw _loadError('qvp_atlas_load');
    return (NativeAtlasHandle(h), b.atlasPageCount(h));
  }

  @override
  void atlasFree(AtlasHandle handle) {
    // the raw pointer, not _atlas(): a second free finds null and does nothing
    final h = handle as NativeAtlasHandle;
    if (h.pointer != ffi.nullptr) {
      b.atlasFree(h.pointer);
      h.pointer = ffi.nullptr;
    }
  }

  @override
  int? atlasPageOf(AtlasHandle handle, int surah, int ayah) {
    final p = b.atlasPageOf(_atlas(handle), surah, ayah);
    return p == qvpNone ? null : p;
  }

  @override
  ({(int, int) first, (int, int) last})? atlasPageRange(
    AtlasHandle handle,
    int page,
  ) {
    final p = _scratch.cast<ffi.Uint16>();
    if (b.atlasPageRange(_atlas(handle), page, p) == 0) return null;
    return (first: (p[0], p[1]), last: (p[2], p[3]));
  }

  @override
  QvpAtlasSurah? atlasSurah(AtlasHandle handle, int n) {
    final p = _scratch.cast<QvpAtlasSurahC>();
    if (b.atlasSurah(_atlas(handle), n, p) == 0) return null;
    final s = p.ref;
    final places = QvpNames.of(QvpNames.place);
    return QvpAtlasSurah(
      number: s.number,
      page: s.firstPage,
      ayahCount: s.ayahCount,
      place: s.place < places.length ? places[s.place] : '',
      arabic: str(s.arabic),
      latin: str(s.latin),
      english: str(s.english),
    );
  }

  @override
  List<QvpAtlasSurah> atlasSurahs(AtlasHandle handle) {
    final a = _atlas(handle);
    final n = b.atlasSurahCount(a);
    final p = _scratch.cast<QvpAtlasSurahC>();
    final places = QvpNames.of(QvpNames.place);
    return List<QvpAtlasSurah>.generate(n, (i) {
      b.atlasSurah(a, i + 1, p);
      final s = p.ref;
      return QvpAtlasSurah(
        number: s.number,
        page: s.firstPage,
        ayahCount: s.ayahCount,
        place: s.place < places.length ? places[s.place] : '',
        arabic: str(s.arabic),
        latin: str(s.latin),
        english: str(s.english),
      );
    }, growable: false);
  }

  @override
  QvpAtlasRubuAlHizb? atlasDivision(AtlasHandle handle, int division, int n) {
    final p = _scratch.cast<QvpAtlasRubuAlHizbC>();
    if (b.atlasDivision(_atlas(handle), division, n, p) == 0) return null;
    final d = p.ref;
    return QvpAtlasRubuAlHizb(
      rubuAlHizb: d.rubuAlHizb,
      page: d.page,
      surah: d.surah,
      ayah: d.ayah,
    );
  }

  @override
  int? atlasDivisionOf(AtlasHandle handle, int division, int surah, int ayah) {
    final d = b.atlasDivisionOf(_atlas(handle), division, surah, ayah);
    return d == qvpNone ? null : d;
  }

  @override
  List<int>? atlasPagesOfJuz(AtlasHandle handle, int n) {
    final p = _scratch.cast<ffi.Uint16>();
    return b.atlasPagesOfJuz(_atlas(handle), n, p) == 0 ? null : [p[0], p[1]];
  }

  @override
  List<int> atlasSearchSurahs(AtlasHandle handle, String text) => _withString(
    text,
    (tPtr, len) => _collect(
      2,
      (out, cap) => b.atlasSearchSurahs(
        _atlas(handle),
        tPtr,
        len,
        out.cast<ffi.Uint16>(),
        cap,
      ),
      (p, n) => Uint16List.fromList(p.cast<ffi.Uint16>().asTypedList(n)),
    ),
  );

  @override
  String atlasJson(AtlasHandle handle) {
    b.atlasJson(_atlas(handle), _str);
    return _s();
  }

  // ── Passage ──

  @override
  (PassageHandle, List<QvpPassageText>, double) passageLoad(
    List<PageHandle> pages,
    int surah,
    int from,
    int to,
  ) {
    final pList = pffi.malloc<ffi.Pointer<QvpPageC>>(pages.length);
    for (var i = 0; i < pages.length; i++) {
      pList[i] = _page(pages[i]);
    }
    final p = b.passageLoad(pList, pages.length, surah, from, to);
    pffi.malloc.free(pList);
    if (p == ffi.nullptr) {
      throw _loadError('qvp_passage_load');
    }

    final n = b.passageAyahCount(p);
    final ayahs = List<QvpPassageText>.generate(n, (i) {
      b.passageAyahText(p, i, _str);
      return QvpPassageText(surah: surah, ayah: from + i, text: _s());
    }, growable: false);

    return (NativePassageHandle(p), ayahs, b.passageLineSpacing(p));
  }

  @override
  (PassageHandle, List<QvpPassageText>, double) passageLoadBasmalah(
    List<PageHandle> pages,
    int surah,
  ) {
    final pList = pffi.malloc<ffi.Pointer<QvpPageC>>(pages.length);
    for (var i = 0; i < pages.length; i++) {
      pList[i] = _page(pages[i]);
    }
    final p = b.passageLoadBasmalah(pList, pages.length, surah);
    pffi.malloc.free(pList);
    if (p == ffi.nullptr) {
      throw _loadError('qvp_passage_load_basmalah');
    }
    return (NativePassageHandle(p), const [], b.passageLineSpacing(p));
  }

  @override
  (PassageHandle, List<QvpPassageText>, double) passageLoadAyahMark(
    List<PageHandle> pages,
    int surah,
    int ayah,
  ) {
    final pList = pffi.malloc<ffi.Pointer<QvpPageC>>(pages.length);
    for (var i = 0; i < pages.length; i++) {
      pList[i] = _page(pages[i]);
    }
    final p = b.passageLoadAyahMark(pList, pages.length, surah, ayah);
    pffi.malloc.free(pList);
    if (p == ffi.nullptr) {
      throw _loadError('qvp_passage_load_ayah_mark');
    }
    return (NativePassageHandle(p), const [], b.passageLineSpacing(p));
  }

  @override
  List<QvpPassageDraw> passageStyledDrawList(
    PassageHandle handle,
    List<PageHandle> pages,
  ) {
    final p = _passage(handle);
    final pList = pffi.malloc<ffi.Pointer<QvpPageC>>(
      pages.isEmpty ? 1 : pages.length,
    );
    try {
      for (var i = 0; i < pages.length; i++) {
        pList[i] = _page(pages[i]);
      }
      return _readU32Records(
        3,
        (out, cap) => b.passageStyledDrawList(p, pList, pages.length, out, cap),
        (q, i) => QvpPassageDraw(q[i * 3], q[i * 3 + 1], q[i * 3 + 2]),
      );
    } finally {
      pffi.malloc.free(pList);
    }
  }

  @override
  void passageFree(PassageHandle handle) {
    // the raw pointer, not _passage(): a second free finds null and does nothing
    final h = handle as NativePassageHandle;
    if (h.pointer != ffi.nullptr) {
      b.passageFree(h.pointer);
      h.pointer = ffi.nullptr;
    }
  }

  @override
  QvpPassageLayout? passageLayout(
    PassageHandle handle,
    QvpPassageSpec spec,
    OrnamentPaths? paths,
  ) {
    _writePassageSpec(_passageSpec, spec);
    if (b.passageLayout(_passage(handle), _passageSpec, _passageLayout) == 0) {
      return null;
    }
    final l = _passageLayout.ref;
    final p = _passage(handle);

    final rows = _readArray<QvpPassageRowC, QvpPassageRow>(
      ffi.sizeOf<QvpPassageRowC>(),
      (out, cap) => b.passageRows(p, out, cap),
      (ptr, i) => QvpPassageRow(
        x0: ptr[i].x0,
        y0: ptr[i].y0,
        x1: ptr[i].x1,
        y1: ptr[i].y1,
        baseline: ptr[i].baseline,
      ),
    );

    final words = _readArray<QvpPassageWordC, QvpPassageWord>(
      ffi.sizeOf<QvpPassageWordC>(),
      (out, cap) => b.passageWords(p, out, cap),
      (ptr, i) {
        final w = ptr[i];
        return QvpPassageWord(
          surah: w.surah,
          ayah: w.ayah,
          word: w.word,
          page: w.page,
          row: w.row,
          x0: w.x0,
          y0: w.y0,
          x1: w.x1,
          y1: w.y1,
          wordX0: w.wordX0,
          wordY0: w.wordY0,
          wordX1: w.wordX1,
          wordY1: w.wordY1,
        );
      },
    );

    final ayahs = _readArray<QvpPassageAyahC, QvpPassageAyah>(
      ffi.sizeOf<QvpPassageAyahC>(),
      (out, cap) => b.passageAyahs(p, out, cap),
      (ptr, i) => QvpPassageAyah(
        surah: ptr[i].surah,
        ayah: ptr[i].ayah,
        x0: ptr[i].x0,
        y0: ptr[i].y0,
        x1: ptr[i].x1,
        y1: ptr[i].y1,
      ),
    );

    final draws = _readU32Records(
      3,
      (out, cap) => b.passageDrawList(p, out, cap),
      (q, i) => QvpPassageDraw(q[i * 3], q[i * 3 + 1], q[i * 3 + 2]),
    );
    final places = _readF32Records(
      4,
      (out, cap) => b.passagePlacements(p, out, cap),
      (q, i) =>
          QvpPlacement(q[i * 4], q[i * 4 + 1], q[i * 4 + 2], q[i * 4 + 3]),
    );

    return QvpPassageLayout(
      width: l.width,
      height: l.height,
      scale: l.scale,
      lineSpacing: l.lineSpacing,
      isTruncated: l.isTruncated != 0,
      ellipsis: l.isTruncated != 0
          ? Rect.fromLTRB(
              l.ellipsisX0,
              l.ellipsisY0,
              l.ellipsisX1,
              l.ellipsisY1,
            )
          : null,
      rows: rows,
      words: words,
      ayahs: ayahs,
      draws: draws,
      placements: places,
      ornaments: paths == null
          ? const []
          : _dressDraws(
              paths,
              (out) => b.passageDressDrawList(p, out),
              (number, out) => b.passageDressOutline(p, number, out),
            ),
    );
  }

  @override
  bool passageDress(
    PassageHandle handle,
    OrnamentsHandle set,
    QvpDressSpec spec,
  ) => _withDressSpec(
    spec,
    set,
    (p) => b.passageDress(_passage(handle), _ornaments(set), p) != 0,
  );

  @override
  void passageUndress(PassageHandle handle) =>
      b.passageUndress(_passage(handle));

  // ── Ornaments ──

  @override
  (OrnamentsHandle, List<QvpOrnament>) ornamentsLoad(Uint8List bytes) {
    final h = _withBytes(bytes, (p, n) => b.ornamentsLoad(p, n));
    if (h == ffi.nullptr) {
      throw _loadError('qvp_ornaments_load');
    }

    return (NativeOrnamentsHandle(h), _ornamentList(h));
  }

  @override
  List<QvpOrnament> ornamentsAdd(OrnamentsHandle handle, Uint8List bytes) {
    final h = (handle as NativeOrnamentsHandle).pointer;
    if (_withBytes(bytes, (p, n) => b.ornamentsAdd(h, p, n)) == 0) {
      throw _loadError('qvp_ornaments_add');
    }
    return _ornamentList(h);
  }

  List<QvpOrnament> _ornamentList(ffi.Pointer<QvpOrnamentsC> h) {
    final n = b.ornamentCount(h);
    final pPart = _scratch.cast<QvpOrnamentPartC>();
    final list = List<QvpOrnament>.generate(n, (i) {
      b.ornamentInfo(h, i, _ornament);
      final o = _ornament.ref;
      final parts = List<QvpOrnamentPart>.generate(o.nParts, (pi) {
        b.ornamentPart(h, i, pi, pPart);
        final pt = pPart.ref;
        return QvpOrnamentPart(
          index: pi,
          name: str(pt.name),
          color: pt.color,
          stroke: pt.stroke != 0,
        );
      }, growable: false);

      return QvpOrnament(
        index: i,
        kind: QvpOrnamentKind
            .values[o.kind.clamp(0, QvpOrnamentKind.values.length - 1)],
        lineage: QvpLineage.values[o.lineage.clamp(0, 2)],
        style: str(o.style),
        riwayah: str(o.riwayah),
        hasPlaques: o.hasPlaques != 0,
        licence: QvpOrnamentLicence(
          id: str(o.licenseId),
          status: str(o.licenseStatus),
          redistributable: o.redistributable != 0,
          attribution: str(o.attribution),
        ),
        parts: parts,
      );
    }, growable: false);

    return list;
  }

  @override
  void ornamentsFree(OrnamentsHandle handle) {
    // the raw pointer, not _ornaments(): a second free finds null and does nothing
    final h = handle as NativeOrnamentsHandle;
    if (h.pointer != ffi.nullptr) {
      b.ornamentsFree(h.pointer);
      h.pointer = ffi.nullptr;
    }
  }

  @override
  int ornamentFind(OrnamentsHandle handle, int kind, String style) =>
      _withString(
        style,
        (p, n) => b.ornamentFind(_ornaments(handle), kind, p, n),
      );

  // ── Tajweed ──

  @override
  TajweedHandle tajweedLoad(Uint8List bytes) {
    _live();
    final h = _withBytes(bytes, (p, n) => b.tajweedLoad(p, n));
    if (h == ffi.nullptr) {
      throw _loadError('qvp_tajweed_load');
    }
    return NativeTajweedHandle(h);
  }

  @override
  void tajweedFree(TajweedHandle handle) {
    // the raw pointer, not _tajweed(): a second free finds null and does nothing
    final h = handle as NativeTajweedHandle;
    if (h.pointer != ffi.nullptr) {
      b.tajweedFree(h.pointer);
      h.pointer = ffi.nullptr;
    }
  }

  @override
  String tajweedHeader(TajweedHandle handle) {
    b.tajweedHeader(_tajweed(handle), _str);
    return _s();
  }

  @override
  int tajweedClassCount(TajweedHandle handle) =>
      b.tajweedClassCount(_tajweed(handle));

  @override
  int tajweedClassColor(TajweedHandle handle, int classIndex) =>
      b.tajweedClassColor(_tajweed(handle), _index(classIndex));

  @override
  int? tajweedClassAt(
    PageHandle page,
    TajweedHandle tajweed,
    int word,
    int at,
  ) {
    final c = b.tajweedClassAt(
      _page(page),
      _tajweed(tajweed),
      _index(word),
      _index(at),
    );
    return c == qvpNone ? null : c;
  }

  @override
  int styleTajweed(
    PageHandle page,
    TajweedHandle tajweed, {
    int? classIndex,
    int color = 0,
    int transitionMs = 0,
    int layer = 0,
  }) => b.styleAddTajweed(
    _page(page),
    layer,
    _tajweed(tajweed),
    classIndex == null ? qvpNone : _index(classIndex),
    color,
    transitionMs,
  );

  // ── Struct encoders & decoders ──

  void _writeTarget(
    ffi.Pointer<QvpTargetC> p,
    QvpTarget t, [
    PageHandle? handle,
  ]) {
    _live();
    final r = p.ref;
    r.target = t.code;
    if (t.wordKey != null && handle != null) {
      final wk = t.wordKey!;
      final w = b.findWord(_page(handle), wk[0], wk[1], wk[2]);
      if (w < 0) {
        // A word key that is not on this page names no word, as in qvp.js: an empty words
        // target. It used to name word 0.
        r.target = T.words(const []).code;
        r.a = 0;
        r.b = 0;
        r.c = 0;
        r.words = ffi.nullptr;
        r.nWords = 0;
        return;
      }
      r.a = w;
    } else {
      r.a = t.argA;
    }
    r.b = t.argB;
    r.c = t.argC;
    if (t.words != null && t.words!.isNotEmpty) {
      final ws = t.words!;
      final ptr = pffi.malloc<ffi.Uint32>(ws.length);
      ptr.asTypedList(ws.length).setAll(0, ws);
      r.words = ptr;
      r.nWords = ws.length;
    } else {
      r.words = ffi.nullptr;
      r.nWords = 0;
    }
  }

  void _freeTarget(ffi.Pointer<QvpTargetC> p) {
    if (p.ref.words != ffi.nullptr) {
      pffi.malloc.free(p.ref.words);
      p.ref.words = ffi.nullptr;
      p.ref.nWords = 0;
    }
  }

  void _writeSelector(ffi.Pointer<QvpSelectorC> p, QvpSelector s) {
    _live();
    final r = p.ref;
    r.selector = s.code;
    r.a = s.argA;
    r.b = s.argB;
    r.c = s.argC;
  }

  void _writeHighlight(ffi.Pointer<QvpHighlightStyleC> p, QvpHighlightStyle s) {
    _live();
    final r = p.ref;
    r.structSize = ffi.sizeOf<QvpHighlightStyleC>();
    r.mode = s.modeCode;
    r.height = s.heightCode;
    r.ink = s.inkRgba;
    r.band = s.bandRgba;
    r.padX = s.padX;
    r.padY = s.padY;
    r.radius = s.radius;
    r.seam = s.seam;
    r.transitionMs = s.transitionMs;
    r.layer = s.layer;
  }

  void _writeTheme(ffi.Pointer<QvpThemeC> p, QvpTheme t) {
    _live();
    final r = p.ref;
    r.structSize = ffi.sizeOf<QvpThemeC>();
    r.ink = t.ink != null ? rgba(t.ink!) : 0;
    r.diacritics = t.diacritics != null ? rgba(t.diacritics!) : 0;
    r.dots = t.dots != null ? rgba(t.dots!) : 0;
    r.waqf = t.waqf != null ? rgba(t.waqf!) : 0;
    r.sifr = t.sifr != null ? rgba(t.sifr!) : 0;
    r.ayahMark = t.ayahMark != null ? rgba(t.ayahMark!) : 0;
    r.ayahNumber = t.ayahNumber != null ? rgba(t.ayahNumber!) : 0;
    r.surahHeader = t.surahHeader != null ? rgba(t.surahHeader!) : 0;
    r.transitionMs = t.transitionMs;
    final marks = t.marks;
    if (marks.isNotEmpty) {
      final entries = marks.entries.toList();
      final pMarks = pffi.malloc<ffi.Uint32>(entries.length * 2);
      for (var i = 0; i < entries.length; i++) {
        pMarks[i * 2] = QvpMark.id(entries[i].key);
        pMarks[i * 2 + 1] = rgba(entries[i].value);
      }
      r.marks = pMarks;
      r.nMarks = entries.length;
    } else {
      r.marks = ffi.nullptr;
      r.nMarks = 0;
    }
  }

  void _freeTheme(ffi.Pointer<QvpThemeC> p) {
    if (p.ref.marks != ffi.nullptr) {
      pffi.malloc.free(p.ref.marks);
      p.ref.marks = ffi.nullptr;
      p.ref.nMarks = 0;
    }
  }

  void _writeSpec(ffi.Pointer<QvpLayoutSpecC> p, QvpLayoutSpec s) {
    _live();
    final r = p.ref;
    r.structSize = ffi.sizeOf<QvpLayoutSpecC>();
    r.viewportW = s.viewportW;
    r.viewportH = s.viewportH;
    r.padTop = s.padTop;
    r.padBottom = s.padBottom;
    r.padLeft = s.padLeft;
    r.padRight = s.padRight;
    r.lineSpacing = s.lineSpacing;
    r.fillHeight = s.fillHeight ? 1 : 0;
    r.gridLines = s.gridLines;
    r.cropLeft = s.cropLeft;
    r.cropRight = s.cropRight;
    r.maxAspectSlack = s.maxAspectSlack;
    r.bannerZoom = s.bannerZoom;
    r.surahHeaderFrames = s.surahHeaderFrames ? 1 : 0;
    r.keepSurround = s.keepSurround ? 1 : 0;
    r.reflowZoom = s.reflowZoomValue;
    r.reflowFill = s.reflowFillCode;
    r.reflowBreaks = s.reflowBreaksCode;
    r.reflowGaps = s.reflowGapsCode;
    r.reflowWordGap = s.reflowWordGapValue;
    r.reflowMaxStretch = s.reflowMaxStretchValue;
    r.reflowRelax = s.reflowRelaxValue;
  }

  void _writeHitOptions(ffi.Pointer<QvpHitOptionsC> p, QvpHitOptions opt) {
    _live();
    p.ref.structSize = ffi.sizeOf<QvpHitOptionsC>();
    p.ref.maxDistance = opt.maxDistance;
    p.ref.gapBias = opt.gapBias;
    p.ref.preferExact = opt.preferExact ? 1 : 0;
  }

  void _writeView(ffi.Pointer<QvpViewC> p, QvpView v) {
    _live();
    p.ref.scale = v.scale;
    p.ref.offsetX = v.offsetX;
    p.ref.offsetY = v.offsetY;
  }

  void _writeZoom(ffi.Pointer<QvpZoomC> p, QvpZoom z) {
    _live();
    p.ref.step = z.step;
    p.ref.zoom = z.zoom;
    p.ref.mode = z.mode.index;
  }

  /// Runs [f] with [s] written out. The colours are in a block of their own for the call,
  /// which is when the engine reads them.
  R _withDressSpec<R>(
    QvpDressSpec s,
    OrnamentsHandle set,
    R Function(ffi.Pointer<QvpDressSpecC> p) f,
  ) {
    _live();
    // An index no set holds: the engine refuses the whole dress, as it does for a wrong
    // number. So does a name the set lacks. A style that lacks one kind leaves that kind off.
    const wrong = qvpNone - 1;
    int resolve(Object? own, int kind, [String? whole]) {
      final ref = own ?? whole;
      return switch (ref) {
        final int i => i < 0 ? wrong : i,
        final QvpOrnament o => o.index,
        // not found is below zero
        final String style => switch (ornamentFind(set, kind, style)) {
          < 0 => own != null ? wrong : qvpNone,
          final found => found,
        },
        _ => qvpNone,
      };
    }

    final style = s.style;
    final known =
        style == null ||
        List.generate(
          4,
          (kind) => ornamentFind(set, kind, style),
        ).any((found) => found >= 0);

    final r = _dressSpec.ref
      ..structSize = ffi.sizeOf<QvpDressSpecC>()
      ..ayahMark = known ? resolve(s.ayahMark, 0, style) : wrong
      ..surahHeader = resolve(s.surahHeader, 1, style)
      ..pageFrame = resolve(s.pageFrame, 2, style)
      ..marginFrame = resolve(s.marginFrame, 3, style)
      ..lettering = resolve(s.lettering, 4)
      ..labels = s.labelBits
      ..gap = s.gap
      ..gapY = s.gapY
      ..bandGap = s.bandGap
      ..ayahMarkScale = s.ayahMarkScale
      ..pageFrameScale = s.pageFrameScale
      ..labelScale = s.labelScale
      ..lineArt = s.lineArtBits
      ..dark = s.dark ? 1 : 0
      ..atBinding = s.atBinding ? 1 : 0;
    return _withU32(
      [
        for (final (o, part, color) in s.colors) ...[
          o is QvpOrnament ? o.index : o as int,
          part,
          rgba(color),
        ],
      ],
      (p, n) {
        r
          ..colors = n == 0 ? ffi.nullptr : p
          ..nColors = n ~/ 3;
        return f(_dressSpec);
      },
    );
  }

  void _writePassageSpec(ffi.Pointer<QvpPassageSpecC> p, QvpPassageSpec s) {
    _live();
    final r = p.ref;
    r.structSize = ffi.sizeOf<QvpPassageSpecC>();
    r.width = s.width;
    r.scale = s.scale;
    r.lineSpacing = s.lineSpacing;
    r.padding = s.padding;
    r.align = s.alignCode;
    r.maxRows = s.maxRows;
    r.keepAyahMark = s.keepAyahMark ? 1 : 0;
    r.omitAyahMarks = s.omitAyahMarks ? 1 : 0;
    r.ellipsisWidth = s.ellipsisWidth;
    r.maxStretch = s.maxStretch;
  }

  QvpHit _readHit(QvpHitC h) => QvpHit(
    word: h.word == qvpNone ? -1 : h.word,
    path: h.path == qvpNone ? -1 : h.path,
    decoration: h.decoration == qvpNone ? -1 : h.decoration,
    line: h.line == qvpNone ? -1 : h.line,
    sign: h.sign == qvpNone ? -1 : h.sign,
    distance: h.distance,
    isExact: h.isExact != 0,
  );

  QvpView _readView(QvpViewC v) =>
      QvpView(scale: v.scale, offsetX: v.offsetX, offsetY: v.offsetY);

  QvpZoom _readZoom(QvpZoomC z) => QvpZoom(
    step: z.step,
    zoom: z.zoom,
    mode: QvpZoomMode.values[z.mode.clamp(0, 2)],
  );

  QvpLayout _readLayout(QvpLayoutC l) {
    final n = l.nLines;
    final dy = Float32List(n);
    final slots = <(double, double)>[];
    if (l.lines != ffi.nullptr && n > 0) {
      final p = l.lines.asTypedList(n * 3);
      for (var i = 0; i < n; i++) {
        dy[i] = p[i * 3];
        slots.add((p[i * 3 + 1].toDouble(), p[i * 3 + 2].toDouble()));
      }
    }
    return QvpLayout(
      scale: l.scale,
      offsetX: l.offsetX,
      offsetY: l.offsetY,
      contentW: l.contentW,
      contentH: l.contentH,
      lineSpacing: l.lineSpacing,
      lineDy: dy,
      slots: slots,
      fitScale: l.fitScale,
      fitX: l.fitX,
      fitY: l.fitY,
      reflowed: l.reflowed != 0,
      rows: l.nRows,
    );
  }
}
