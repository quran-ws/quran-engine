# @quran.ws/qvp-react-native: Quran mushaf pages for React Native

Show the pages of the printed Madinah Mushaf (Hafs) in a React Native app, on Android and iOS.
The app knows which word or letter the reader touches. It can colour the tajweed, highlight the
recitation, select text, and hide ayahs for memorisation.

## Install

```sh
npm install @quran.ws/qvp-react-native
cd ios && pod install
```

## Show a page

Put `042.qvp` in the app: in `android/app/src/main/assets/pages/` for Android, and in a folder
named `pages`, added to the Xcode project as a folder reference, for iOS.

<!-- snippet: react-native/Page.tsx#readme -->
```tsx
import { QvpPageView } from '@quran.ws/qvp-react-native';

export const MushafPage = () => (
  <QvpPageView style={{ flex: 1 }} pageUri="asset://pages/042.qvp"
    onWordTap={({ word }) => console.log(word.wordKey)} />
);
```
<!-- /snippet -->

## Which package do I need?

| You want to | Package |
|---|---|
| show mushaf pages in React Native | [`@quran.ws/qvp-react-native`](https://www.npmjs.com/package/@quran.ws/qvp-react-native) |
| show mushaf pages in a web app | [`@quran.ws/engine`](https://www.npmjs.com/package/@quran.ws/engine) |
| get the Quran text, or a JSON file of it, in seven riwayahs | [`@quran.ws/text`](https://www.npmjs.com/package/@quran.ws/text) |
| show ayahs with coloured tajweed in React | [`@quran.ws/tajweed-react`](https://www.npmjs.com/package/@quran.ws/tajweed-react) |
| play recitations, with the time of each ayah and word | [`@mp3quran/sdk`](https://www.npmjs.com/package/@mp3quran/sdk) |
| read translations, tafsir and other content from an API | [`@quranpedia/api`](https://www.npmjs.com/package/@quranpedia/api) |

## Page data

The package holds code only. The page files are on the CDN, at
`https://cdn.quran.ws/qvp/v1.2.0/<mushaf>/NNN.qvp`, for the mushafs `hafs-kfgqpc-1441` and
`hafs-kfgqpc-1405`. See [the CDN](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/cdn.md) and [the page data](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/data.md).

## Documentation

- [React Native guide](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/react-native.md)
- [API reference](https://github.com/quran-ws/quran-engine/blob/main/docs/reference/README.md)
- [Moving from 0.15 to 1.0](https://github.com/quran-ws/quran-engine/blob/main/docs/guides/moving-to-1.0.md)

## Licence

The code is MIT. The page data has the terms of its source:
[licensing](https://github.com/quran-ws/docs/blob/main/content/en/licensing.md).
