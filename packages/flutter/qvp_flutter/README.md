# qvp_flutter: Quran mushaf pages for Flutter

Show the pages of the printed Madinah Mushaf (Hafs) in a Flutter app, on Android, iOS, macOS,
Windows, Linux and the web. The app knows which word or letter the reader touches.

## Install

```sh
flutter pub add qvp_flutter
```

## Show a page

Put `042.qvp` in `assets/` and declare it in `pubspec.yaml`. Flutter web starts the engine
differently: see [the guide](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/flutter.md#show-a-page).

<!-- snippet: flutter/page.dart#readme -->
```dart
final engine = QvpEngine.open();
final data = await rootBundle.load('assets/042.qvp');
final page = engine.loadPage(data.buffer.asUint8List());
// in build():
return QvpPageView(page: page);
```
<!-- /snippet -->

## Page data

The package holds code only. The page files are on the CDN, at
`https://cdn.quran.ws/qvp/v1.1.0/<mushaf>/NNN.qvp`, for the mushafs `hafs-kfgqpc-1441` and
`hafs-kfgqpc-1405`. See [the CDN](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/cdn.md) and [the page data](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/data.md).

## Documentation

- [Flutter guide](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/flutter.md)
- [API reference](https://github.com/quran-ws/quran-engine/blob/main/docs/reference/README.md)
- [Moving from 0.15 to 1.0](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/moving-to-1.0.md)

## Licence

The code is MIT. The page data has the terms of its source:
[licensing](https://github.com/quran-ws/docs/blob/main/content/en/licensing.md).
