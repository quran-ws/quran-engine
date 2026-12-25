# iOS example

A SwiftUI reader built on `QvpKit`. It implements `docs/EXAMPLE-APP.md`.

```sh
scripts/build-engine-ios.sh          # QvpEngine.xcframework
cd packages/ios/example
./sync-pages.sh                      # bundles the page data (also a pre-build step)
xcodegen generate && open Demo.xcodeproj
```

`sync-pages.sh` also copies the letter layers (`NNN.qvl`) from `$QVP_LETTERS`, else from
`dist/letters`, else from the page source, when they are there. A layer attaches only to the
page file it was built with. Without a layer that attaches, the letter controls in Settings
are disabled.

It copies one tajweed scheme too, `dist/tajweed/dar-al-maarifa.qtd`
(`scripts/sync-tajweed.sh`), when it is there. An app ships only the scheme it offers. With
the scheme, the page opens in its colours; Settings turns them off, or one legend entry at a
time, and a long press on a letter names its rule. Without the scheme, the Tajweed control is
disabled.

The seal button opens the Dress sheet (`docs/EXAMPLE-APP.md`, feature 13): the medallion, the
band and the border of another mushaf, and the labels around the text. It reads
`ornaments.qvo`, which `sync-pages.sh` copies with the pages. Without the set the controls are
disabled.

The three calls the app is built on, in `Sources/DemoModel.swift`:

```swift
let page = try QvpPage(bytes: data)                 // load
canvas.page = page                                  // render: QvpPageCanvas draws it
let hit = page.hitTestView(x, y)                  // tap: the word under the finger
```
