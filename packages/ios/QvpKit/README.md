# QvpKit: Quran mushaf pages for iOS and macOS

Show the pages of the printed Madinah Mushaf (Hafs) in a Swift app. The app knows which word or
letter the reader touches.

## Install

In Xcode, choose **File > Add Package Dependencies**, or add the package in `Package.swift`,
then add the product `QvpKit` to the app target:

```swift
.package(url: "https://github.com/quran-ws/quran-engine.git", from: "1.1.0")
```

## Show a page

Add `042.qvp` to the app. In a `UIViewController`:

<!-- snippet: ios/PageViewController.swift#readme -->
```swift
let url = Bundle.main.url(forResource: "042", withExtension: "qvp")!
let pageView = QvpPageView()
pageView.page = try QvpPage(bytes: Data(contentsOf: url))
pageView.frame = view.bounds
view.addSubview(pageView)
```
<!-- /snippet -->

## Page data

The package holds code only. The page files are on the CDN, at
`https://cdn.quran.ws/qvp/v1.1.0/<mushaf>/NNN.qvp`, for the mushafs `hafs-kfgqpc-1441` and
`hafs-kfgqpc-1405`. See [the CDN](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/cdn.md) and [the page data](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/data.md).

## Documentation

- [iOS and macOS guide](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/ios.md)
- [API reference](https://github.com/quran-ws/quran-engine/blob/main/docs/reference/README.md)
- [Moving from 0.15 to 1.0](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/moving-to-1.0.md)

## Licence

The code is MIT. The page data has the terms of its source:
[licensing](https://github.com/quran-ws/docs/blob/main/content/en/licensing.md).
