# Android example

A Kotlin reader built on the `qvp` module. It implements `docs/EXAMPLE-APP.md`.

```sh
scripts/build-engine-android.sh            # native libraries
scripts/sync-example-data.sh android       # the 29-page set into src/main/assets/pages
cd packages/android && ./gradlew :example:installDebug
```

The three calls the app is built on, in `src/main/kotlin/ws/quran/qvp/demo/MainActivity.kt`:

```kotlin
val page = QvpPage(bytes)                          // load
view.page = page                                   // render: QvpPageView draws it
val hit = page.hitTestView(x, y)                 // tap: the word under the finger
```

The Letters section colours one letter or one mark per tap. It needs the page's letter
layer, `NNN.qvl`, which the sync script copies when `dist/letters/` has it. A layer attaches
only to its own page file. Without a layer, the app disables the controls.

The Tajweed section colours the page as the Dar al-Maʿrifa tajweed mushaf does. The scheme,
`dar-al-maarifa.qtd`, goes in `src/main/assets/pages` beside the pages, from `dist/tajweed/`
(`scripts/sync-tajweed.sh`). The example ships this one scheme. Without it, the section says
so and the app works as before. The colours need the page's letter layer. Each legend entry
turns its classes on and off, and a tap on a letter shows its class.

The Dress section puts another mushaf's ornaments and labels on the page
(`docs/EXAMPLE-APP.md`, feature 13). It reads `ornaments.qvo` from the pages folder, which the
sync script copies when the release has one. Without it, the section says so. The app can start
on a dressed page:

```sh
adb shell am start -n ws.quran.qvp.demo/.MainActivity --ei page 440 \
  --es dress qalun-kfgqpc-1441 --es labels surah_name,juz,page_number --es theme dark
```
