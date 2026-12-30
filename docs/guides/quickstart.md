# Quick start

Each sample shows page 42 of `hafs-kfgqpc-1441` and states the reason when it cannot. The
packages hold code only. The page files are on the [CDN](cdn.md):
`https://cdn.quran.ws/qvp/v1.0.0/<mushaf>/042.qvp`.

## Web

```sh
npm install @quran.ws/engine
```

Call `showPage` with a `<canvas>` that has a CSS width and height.

<!-- snippet: web/page.mjs#page -->
```js
import { QvpEngine, CanvasRenderer, wasmUrl } from '@quran.ws/engine'

export async function showPage(canvas, base = 'https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441') {
  const bytes = async url => {
    const response = await fetch(url)
    if (!response.ok) throw new Error(`${url}: ${response.status}`)
    return new Uint8Array(await response.arrayBuffer())
  }
  const engine = await QvpEngine.init(await bytes(wasmUrl))
  const page = engine.loadPage(await bytes(`${base}/042.qvp`))

  new CanvasRenderer(canvas).draw(page)
  return page
}
```
<!-- /snippet -->

Next: the [Web guide](web.md).

## React Native

```sh
npm install @quran.ws/qvp-react-native
cd ios && pod install
```

Put `042.qvp` in the app's assets, in a folder named `pages`.

<!-- snippet: react-native/Page.tsx#page -->
```tsx
import React, { useEffect, useRef, useState } from 'react';
import { Text } from 'react-native';
import { QvpPageView } from '@quran.ws/qvp-react-native';

export function MushafScreen() {
  const [error, setError] = useState<string | null>(null);
  // show the reason: an empty screen tells the reader nothing
  if (error) return <Text>{error}</Text>;
  return (
    <QvpPageView
      style={{ flex: 1 }}
      // a file of the app's assets; the package ships no page data
      pageUri="asset://pages/042.qvp"
      onError={e => setError(e.message)}
    />
  );
}
```
<!-- /snippet -->

Next: the [React Native guide](react-native.md).

## Flutter

```sh
flutter pub add qvp_flutter
```

Put `042.qvp` in `assets/` and declare it in `pubspec.yaml`.

<!-- snippet: flutter/page.dart#page -->
```dart
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:qvp_flutter/qvp_flutter.dart';

class MushafPage extends StatelessWidget {
  const MushafPage({super.key, this.asset = 'assets/042.qvp'});
  final String asset;

  Future<QvpPage> _load() async {
    final engine = kIsWeb ? await QvpEngine.initWeb() : QvpEngine.open();
    final data = await rootBundle.load(asset);
    return engine.loadPage(data.buffer.asUint8List());
  }

  @override
  Widget build(BuildContext context) => FutureBuilder<QvpPage>(
        future: _load(),
        builder: (context, loaded) {
          if (loaded.hasData) return QvpPageView(page: loaded.data!);
          // show the reason: an empty screen tells the reader nothing
          if (loaded.hasError) return Center(child: Text('${loaded.error}'));
          return const Center(child: CircularProgressIndicator());
        },
      );
}
```
<!-- /snippet -->

Next: the [Flutter guide](flutter.md).

## Android

```kotlin
implementation("ws.quran:qvp-android:1.0.0")
```

The app needs the `INTERNET` permission.

<!-- snippet: android/PageActivity.kt#page -->
```kotlin
import android.app.Activity
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.os.Bundle
import android.view.View
import android.widget.TextView
import java.net.URL
import kotlin.concurrent.thread
import ws.quran.qvp.QvpPage
import ws.quran.qvp.QvpPageView
import ws.quran.qvp.QvpTajweed
import ws.quran.qvp.Target

class PageActivity : Activity() {
    // where one mushaf's files are
    private val base = "https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441"

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val view = QvpPageView(this)
        setContentView(view)
        thread {
            val loaded = runCatching { QvpPage(URL("$base/042.qvp").readBytes()) }
            runOnUiThread {
                loaded.onSuccess { view.page = it }
                    // show the reason: an empty screen tells the reader nothing
                    .onFailure { setContentView(TextView(this).apply { text = it.message }) }
            }
        }
    }
}
```
<!-- /snippet -->

Next: the [Android guide](android.md).

## iOS

```swift
.package(url: "https://github.com/quran-ws/quran-engine.git", from: "1.0.0")
```

Add the product `QvpKit` to the app target.

<!-- snippet: ios/PageViewController.swift#page -->
```swift
import QvpKit
import UIKit

final class PageViewController: UIViewController {
    // where one mushaf's files are
    private let base = URL(string: "https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441")!
    private let pageView = QvpPageView()

    override func loadView() { view = pageView }

    override func viewDidLoad() {
        super.viewDidLoad()
        Task {
            do {
                let (data, _) = try await URLSession.shared.data(from: base.appendingPathComponent("042.qvp"))
                pageView.page = try QvpPage(bytes: data)
            } catch {
                // show the reason: an empty screen tells the reader nothing
                let label = UILabel()
                label.numberOfLines = 0
                label.text = "\(error) \(QvpError.lastReason)"
                view = label
            }
        }
    }
}
```
<!-- /snippet -->

Next: the [iOS guide](ios.md).

## Touch a word

On the web, give the view that the page was drawn with, and ask for the word under the touch:

<!-- snippet: web/snippets.mjs#hit -->
```js
// x and y are CSS px from the canvas's top left corner, such as a pointer event's offsetX
// and offsetY. `view` is the zoom and scroll the page was drawn with: undo it first.
const at = page.viewToLayout(view, x, y)
const found = page.hitTestView(at.x, at.y, { maxDistance: 6 })
if (found) page.select(found.word)
```
<!-- /snippet -->

The page views of Android, iOS, Flutter and React Native call `onWordTap` with the word.
