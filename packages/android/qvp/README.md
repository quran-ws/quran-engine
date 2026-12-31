# qvp-android: Quran mushaf pages for Android

Show the pages of the printed Madinah Mushaf (Hafs) in a Kotlin app. The app knows which word
or letter the reader touches. The minimum Android API is 24.

## Install

```kotlin
dependencies {
    implementation("ws.quran:qvp-android:1.0.0")
}
```

## Show a page

Put `042.qvp` in the app's assets. In an `Activity`:

<!-- snippet: android/PageActivity.kt#readme -->
```kotlin
val page = QvpPage(assets.open("042.qvp").use { it.readBytes() })
setContentView(QvpPageView(this).apply { this.page = page })
```
<!-- /snippet -->

## Page data

The package holds code only. The page files are on the CDN, at
`https://cdn.quran.ws/qvp/v1.1.0/<mushaf>/NNN.qvp`, for the mushafs `hafs-kfgqpc-1441` and
`hafs-kfgqpc-1405`. See [the CDN](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/cdn.md) and [the page data](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/data.md).

## Documentation

- [Android guide](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/android.md)
- [API reference](https://github.com/quran-ws/quran-engine/blob/main/docs/reference/README.md)
- [Moving from 0.15 to 1.0](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/moving-to-1.0.md)

## Licence

The code is MIT. The page data has the terms of its source:
[licensing](https://github.com/quran-ws/docs/blob/main/content/en/licensing.md).
