<div align="center">

# Quran Engine

**Mushaf pages that an app can read, colour and touch, down to one letter.**

<a href="https://engine.quran.ws/?lang=en"><img src="https://raw.githubusercontent.com/quran-ws/quran-engine/main/.github/showcase.png" alt="The live demo: a mushaf page with tajweed colours on each letter" width="820"></a>

[Live demo](https://engine.quran.ws/?lang=en) · [العرض بالعربية](https://engine.quran.ws/) · [Documentation](https://github.com/quran-ws/quran-engine/blob/main/docs/README.md)

</div>

Quran Engine is an open-source library for Quran apps. It draws the pages of a printed mushaf as vectors with the platform's own graphics. An app can act on each word, letter and mark.

An app can:

- Know the word or the letter that the reader touches.
- Colour each tajweed ruling on its own letter.
- Follow a recitation, on the word or the letter that the reciter says.
- Hide ayahs for memorisation, and show them word by word.
- Show larger text, with lines that reflow to fit the screen.
- Dress a page in the ornaments of a mushaf.

## Mushafs

| mushaf | print of the King Fahd Complex | riwayah | pages |
|---|---|---|---|
| `hafs-kfgqpc-1441` | the Madinah mushaf of 1441 AH | Ḥafṣ, from ʿĀṣim al-Kūfī | 604 |
| `hafs-kfgqpc-1405` | the Madinah mushaf of 1405 AH | Ḥafṣ, from ʿĀṣim al-Kūfī | 604 |

## Platforms

The packages hold code only. An app gets the page files from the CDN: `https://cdn.quran.ws/qvp/v1.1.0/<mushaf>/042.qvp`. Each example shows page 42 of `hafs-kfgqpc-1441`. Outside the web, put `042.qvp` in the app's files first.

### Web

`npm install @quran.ws/engine`. The page needs `<canvas id="page">` with a CSS width and height.

<!-- snippet: web/page.mjs#readme -->
```js
import { QvpEngine, CanvasRenderer, wasmUrl } from '@quran.ws/engine'

const bytes = async url => new Uint8Array(await (await fetch(url)).arrayBuffer())
const engine = await QvpEngine.init(await bytes(wasmUrl))
const page = engine.loadPage(await bytes('https://cdn.quran.ws/qvp/v1.1.0/hafs-kfgqpc-1441/042.qvp'))

new CanvasRenderer(document.getElementById('page')).draw(page)
```
<!-- /snippet -->

### React Native

`npm install @quran.ws/qvp-react-native`, then `cd ios && pod install`.

<!-- snippet: react-native/Page.tsx#readme -->
```tsx
import { QvpPageView } from '@quran.ws/qvp-react-native';

export const MushafPage = () => (
  <QvpPageView style={{ flex: 1 }} pageUri="asset://pages/042.qvp"
    onWordTap={({ word }) => console.log(word.wordKey)} />
);
```
<!-- /snippet -->

### Flutter

`flutter pub add qvp_flutter`. Declare `assets/042.qvp` in `pubspec.yaml`. Flutter web starts the engine differently: see the guide.

<!-- snippet: flutter/page.dart#readme -->
```dart
final engine = QvpEngine.open();
final data = await rootBundle.load('assets/042.qvp');
final page = engine.loadPage(data.buffer.asUint8List());
// in build():
return QvpPageView(page: page);
```
<!-- /snippet -->

### Android

`implementation("ws.quran:qvp-android:1.1.0")`.

<!-- snippet: android/PageActivity.kt#readme -->
```kotlin
val page = QvpPage(assets.open("042.qvp").use { it.readBytes() })
setContentView(QvpPageView(this).apply { this.page = page })
```
<!-- /snippet -->

### iOS and macOS

Add the package `https://github.com/quran-ws/quran-engine.git`, product `QvpKit`. This example is for a `UIViewController`. The iOS guide has SwiftUI and macOS.

<!-- snippet: ios/PageViewController.swift#readme -->
```swift
let url = Bundle.main.url(forResource: "042", withExtension: "qvp")!
let pageView = QvpPageView()
pageView.page = try QvpPage(bytes: Data(contentsOf: url))
pageView.frame = view.bounds
view.addSubview(pageView)
```
<!-- /snippet -->

## Documentation

- [Quick start](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/quickstart.md)
- Guides: [web](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/web.md), [React Native](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/react-native.md), [Flutter](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/flutter.md), [Android](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/android.md), [iOS and macOS](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/ios.md)
- [Page data](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/data.md) · [CDN](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/cdn.md) · [Tajweed](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/tajweed.md) · [Ornaments](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/ornaments.md)
- [API reference](https://github.com/quran-ws/quran-engine/blob/main/docs/reference/README.md)
- [Moving from 0.15 to 1.0](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/moving-to-1.0.md)
- [For contributors](https://github.com/quran-ws/quran-engine/blob/main/docs/internals/README.md) · [CONTRIBUTING.md](https://github.com/quran-ws/quran-engine/blob/main/CONTRIBUTING.md)

Other packages: [`@quran.ws/text`](https://www.npmjs.com/package/@quran.ws/text) (Quran text), [`@quran.ws/tajweed-react`](https://www.npmjs.com/package/@quran.ws/tajweed-react) (tajweed in React), [`@mp3quran/sdk`](https://www.npmjs.com/package/@mp3quran/sdk) (recitations), [`@quranpedia/api`](https://www.npmjs.com/package/@quranpedia/api) (translations and tafsir).

## Licence

The code is MIT. The page data has the terms of its source: [licensing](https://github.com/quran-ws/docs/blob/main/content/en/licensing.md).
