<div align="center">

<img src=".github/banner.svg" alt="Quran Engine" width="820">

### Mushaf pages that an app can read, colour and touch, down to one letter.

Quran Engine is an open-source library for Quran apps. It draws the 604 pages of the printed
Madinah Mushaf (Hafs) as vectors, with the platform's own graphics. The page looks as it does
in print, and the app can act on every word, letter and mark.

<a href="https://engine.quran.ws/?lang=en"><img alt="Open the live demo" src="https://img.shields.io/badge/Open_the_live_demo_%E2%86%92-D4A94E?style=for-the-badge&labelColor=102F29" height="54"></a>

<a href="https://engine.quran.ws/?lang=en"><img src=".github/showcase.png" alt="The live demo: a mushaf page with tajweed colours on each letter" width="820"></a>

[العرض بالعربية](https://engine.quran.ws/) · [npm](https://www.npmjs.com/package/@quran.ws/engine)

</div>

> **محرّك عرض صفحات المصحف.** يرسم Quran Engine صفحة المصحف كما طُبعت، ويتيح للتطبيق التعامل مع كل كلمة وحرف وعلامة فيها. [افتح العرض التفاعلي](https://engine.quran.ws/).

## What an app can do with it

| | |
|---|---|
| **Tajweed colours** | Colour each ruling on its own letter. |
| **Recitation** | Highlight the word, or the letter, that the reciter says. |
| **Memorisation** | Hide ayahs and show them word by word, by touch or by voice. |
| **Reading** | Zoom, reflow the lines for a small screen, and change paper and ink. |
| **Touch and search** | Know the word or letter under a finger. Search the text and select a range. |

Each of these runs in the [live demo](https://engine.quran.ws/?lang=en).

## Why use it

- **Sharp at every size.** The pages are lossless vectors of the printed mushaf.
- **Small.** The whole mushaf is 26 MB as one bundle, and the web engine is about 0.6 MB.
- **The same on every platform.** One Rust core computes the layout. Each platform draws it natively.

The demo compares it with page images, SVG files and fonts, and measures each on your device.

## Install

| platform | package | guide |
|---|---|---|
| Web | `npm install @quran.ws/engine` | [the API](docs/API.md) |
| Flutter | `flutter pub add qvp_flutter` | [`qvp_flutter`](packages/flutter/qvp_flutter/README.md) |
| React Native | `npm install @quran.ws/qvp-react-native` | [`qvp-react-native`](packages/react-native/qvp-react-native/README.md) |
| Android | `ws.quran:qvp-android` on Maven Central | [`qvp`](packages/android/qvp/README.md) |
| iOS and macOS | `https://github.com/quran-ws/quran-engine.git`, product `QvpKit` | [`QvpKit`](packages/ios/QvpKit/README.md) |

The packages hold code only. The app loads the page data from the
[CDN](docs/CDN.md) or from its own files.

## Which package do I need?

| You want to | Package |
|---|---|
| show mushaf pages in a web app | [`@quran.ws/engine`](https://www.npmjs.com/package/@quran.ws/engine) |
| show mushaf pages in React Native | [`@quran.ws/qvp-react-native`](https://www.npmjs.com/package/@quran.ws/qvp-react-native) |
| get the Quran text, or a JSON file of it, in seven riwayahs | [`@quran.ws/text`](https://www.npmjs.com/package/@quran.ws/text) |
| show ayahs with coloured tajweed in React | [`@quran.ws/tajweed-react`](https://www.npmjs.com/package/@quran.ws/tajweed-react) |
| play recitations, with the time of each ayah and word | [`@mp3quran/sdk`](https://www.npmjs.com/package/@mp3quran/sdk) |
| read translations, tafsir and other content from an API | [`@quranpedia/api`](https://www.npmjs.com/package/@quranpedia/api) |

## Show a page on the web

This code draws page 42 and highlights the ayah that the reader taps. It needs a
`<canvas id="page">` that has a width and a height in CSS.

```js
import { QvpEngine, CanvasRenderer, wasmUrl } from '@quran.ws/engine'

const bytes = async url => new Uint8Array(await (await fetch(url)).arrayBuffer())
const engine = await QvpEngine.init(await bytes(wasmUrl))
const page = engine.loadPage(await bytes('https://cdn.quran.ws/qvp/v0.9.0/042.qvp'))

const canvas = document.getElementById('page')
const { width, height } = canvas.getBoundingClientRect()
const dpr = window.devicePixelRatio || 1
canvas.width = Math.round(width * dpr)
canvas.height = Math.round(height * dpr)

const layout = page.layout({ viewportW: width, viewportH: height })
const view = { scale: layout.fitScale, offsetX: layout.fitX, offsetY: layout.fitY }
const renderer = new CanvasRenderer(canvas)

function draw(now) {
  const moving = page.tick(now)
  renderer.draw(page, view, dpr)
  if (moving) requestAnimationFrame(draw)
}
requestAnimationFrame(draw)

let highlight = null
canvas.addEventListener('click', event => {
  const { x, y } = page.viewToLayout(view, event.offsetX, event.offsetY)
  const hit = page.hitTestView(x, y)
  if (!hit || hit.word < 0) return
  if (highlight !== null) page.removeHighlight(highlight)
  highlight = page.highlight(hit.ayahKey, { mode: 'band', ms: 200 })
  requestAnimationFrame(draw)
})
```

To follow a recitation, move the highlight from word to word with `page.moveHighlight`. See
[Recitation](docs/API.md#recitation).

## Documentation

| | |
|---|---|
| **How the engine works** | [`docs/HOW-IT-WORKS.md`](docs/HOW-IT-WORKS.md) |
| **The API** | [`docs/API.md`](docs/API.md) |
| **Page data and the CDN** | [`docs/DATA.md`](docs/DATA.md) · [`docs/CDN.md`](docs/CDN.md) |
| **The demo's source** | [`web/demo/`](web/demo/README.md) |

## Contribute

Issues and pull requests are welcome. [`CONTRIBUTING.md`](CONTRIBUTING.md) has the rules.

## Licence

The code is MIT. The page data has the terms of its source bundle:
[licensing in full](https://github.com/quran-ws/docs/blob/main/content/en/licensing.md).
