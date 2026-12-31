# Tajweed (a printed mushaf's colours)

A tajweed scheme colours the letters of a page as one printed tajweed mushaf does: Dar
al-Maʿrifa, Lafz-e-Noor or Quran.com, for example. `quran-ws/quran-tajweed` publishes one
file for each scheme in the npm package `@quran.ws/tajweed-schemes`, as
`draws/<scheme>.qtd` (QTD1, [file formats](../internals/format.md)). The same files are on the CDN, with a
manifest that names each scheme: `https://cdn.quran.ws/tajweed/<version>/<mushaf>/<scheme>.qtd`
(from schemes 0.6.0; `tajweed/<version>/<scheme>.qtd` is the `hafs-kfgqpc-1441` file), and
`https://cdn.quran.ws/tajweed/latest.json` names the current version ([CDN](cdn.md)). Each release of that
package carries the fixes of its rules and schemes. A file says which characters of which
word of an ayah take which class of the scheme. It holds no Quranic text.

| Scheme | Short name | The print |
| --- | --- | --- |
| `dar-al-maarifa` | Dar al-Maʿrifa | Dar al-Maʿrifa, Damascus: the default in the examples |
| `dar-al-maarifa-tahfeez` | Dar al-Maʿrifa: Tajweed and Memorisation | its memorisation edition, which also colours the heavy letters |
| `lafz-e-noor` | Lafz-e-Noor, 13 lines | a 13-line Indo-Pak print |
| `tajweed-quran-16-line` | 16 Line Tajweed Quran | a 16-line Indo-Pak print |
| `qurancom` | Quran.com | the tajweed classes of Quran.com |

Before schemes 0.3, `lafz-e-noor` was `indo-pak` and `tajweed-quran-16-line` was
`indo-pak-16-line`. Show `header.shortName` in a list or on a button, and `header.name` as the
title. Every class on each print's legend is coloured: `header.missing` is empty in 0.3.

`classes` and `legend` are what the engine reads from the file, the same on every platform:
`color` is 0xRRGGBBAA. `header` and `headerJson` keep the file's own header, with its colour
strings.

The scheme is optional. An app that does not colour tajweed loads no file, and an app that
offers one scheme ships one file of 140 to 340 KiB. The colours take single letters, so the
page needs its letter layer ([Letters](../reference/letters.md)). With no layer, the rules select nothing
until one is attached.

```js
const tajweed = engine.loadTajweed(await fetchBytes('https://cdn.quran.ws/tajweed/v0.3.0/dar-al-maarifa.qtd'));
tajweed.name.ar                 // the mushaf's name
tajweed.shortName.en            // its short name, for a button or a list (schemes 0.3 and later)
tajweed.classes                 // [{index, id, label: {ar, en}, color, priority}]
tajweed.legend                  // [{label, color, classes}]: the printed legend
page.attachLetters(await fetchBytes('letters/042.qvl'));
const all = page.styleTajweed(tajweed);                     // every class in its own colour
page.removeStyle(all);
const one = page.styleTajweed(tajweed, {classIndex: 3});    // one class: a legend that turns classes on and off
page.styleTajweed(tajweed, {classIndex: 3, color: '#7fd1ff'});   // the same class in a dark theme's colour
const hit = page.hitTestLetterView(x, y);
if (hit) page.tajweedClassAt(tajweed, hit.word, hit.at);    // the class of the letter under a finger, or null
```

- `styleTajweed` adds the rules on `LAYER.THEME` by default, under one handle.
  `removeStyle(handle)` takes them back. `recolorStyle(handle, colour)` gives them one
  colour.
- A record covers whole letters with their marks, or marks alone. Marks alone, such as the
  dagger alif of ذَٰلِكَ, leave the letter that carries them in its own colour. A mark
  that the page draws in one outline with its letter cannot be coloured alone, and keeps
  the ink.
- Waqf and sajdah signs keep the ink, as the printed mushafs do.
- A word finds its colours by its surah, ayah and word number. The file counts the words
  of the KFGQPC text that `quran-svg-elements` draws, and its header names that text by
  its digest. Use it with the pages of this repository.
- Free a scheme with `tajweed.free()`. One scheme serves every page.
- In the «الله» ligature, the letter layer does not yet give the two tall strokes to their
  lāms, so a scheme that colours the lām of Allah (`dar-al-maarifa-tahfeez`,
  `tajweed-quran-16-line`) colours its lower part and marks only
  ([quran-svg-elements#49](https://github.com/quran-ws/quran-svg-elements/issues/49)).

## On each platform

### Web

<!-- snippet: web/snippets.mjs#tajweed -->
```js
// `url` is the scheme's file for the mushaf whose pages you show, such as
// https://cdn.quran.ws/tajweed/<version>/hafs-kfgqpc-1405/dar-al-maarifa.qtd
const scheme = engine.loadTajweed(await bytes(url))
page.styleTajweed(scheme)
```
<!-- /snippet -->

### React Native

<!-- snippet: react-native/Page.tsx#tajweed -->
```tsx
import { QvpTajweed } from '@quran.ws/qvp-react-native';

export function TajweedPage() {
  const [scheme, setScheme] = useState<QvpTajweed | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let loaded: QvpTajweed | null = null;
    // the scheme of the mushaf whose pages you show
    QvpTajweed.load('asset://pages/dar-al-maarifa.qtd')
      .then(t => setScheme((loaded = t)))
      .catch(e => setError(e.message));
    return () => { loaded?.free(); };
  }, []);
  if (error) return <Text>{error}</Text>;
  return (
    <QvpPageView
      style={{ flex: 1 }}
      pageUri="asset://pages/042.qvp"
      lettersUri="asset://pages/042.qvl"
      styles={scheme ? [{ id: 'tajweed', tajweed: scheme }] : []}
      onError={e => setError(e.message)}
    />
  );
}
```
<!-- /snippet -->

### Flutter

<!-- snippet: flutter/page.dart#tajweed -->
```dart
/// Colour [page] by tajweed. [letters] are the bytes of the page's `042.qvl`, and [scheme]
/// those of `<scheme>.qtd` for the same mushaf.
void colourTajweed(
  QvpEngine engine,
  QvpPage page,
  Uint8List letters,
  Uint8List scheme,
) {
  page.attachLetters(letters);
  page.styleTajweed(engine.loadTajweed(scheme));
}
```
<!-- /snippet -->

### Android

<!-- snippet: android/PageActivity.kt#tajweed -->
```kotlin
/** Colour [page] by tajweed. [letters] are the bytes of the page's `042.qvl`, and [scheme] those
 * of `<scheme>.qtd` for the same mushaf. Call it before the view gets the page. */
fun colourTajweed(page: QvpPage, letters: ByteArray, scheme: ByteArray) {
    page.attachLetters(letters)
    page.styleTajweed(QvpTajweed(scheme))
}
```
<!-- /snippet -->

### iOS

<!-- snippet: ios/PageViewController.swift#tajweed -->
```swift
/// Colour `page` by tajweed. `letters` are the bytes of the page's `042.qvl`, and `scheme` those
/// of `<scheme>.qtd` for the same mushaf. Call it before the view gets the page.
func colourTajweed(_ page: QvpPage, letters: Data, scheme: Data) throws {
    page.attachLetters(letters)
    page.styleTajweed(try QvpTajweed(bytes: scheme))
}
```
<!-- /snippet -->
