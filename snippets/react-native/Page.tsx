// The React Native samples. The type check of the example app includes this file.
// snippet:page
import React, { useEffect, useRef, useState } from 'react';
import { Text } from 'react-native';
// snippet:readme
import { QvpPageView } from '@quran.ws/qvp-react-native';
// end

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
// end

// snippet:readme
export const MushafPage = () => (
  <QvpPageView style={{ flex: 1 }} pageUri="asset://pages/042.qvp"
    onWordTap={({ word }) => console.log(word.wordKey)} />
);
// end

// snippet:tajweed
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
// end

// snippet:alone
// snippet:search
// snippet:hide-selector
// snippet:highlight
import { Sel, T, type QvpPageViewHandle } from '@quran.ws/qvp-react-native';
// end
// end
// end

// One line or one word as an SVG document, to show with an SVG component or to share.
export function useAlone() {
  const view = useRef<QvpPageViewHandle>(null);
  const line = () => view.current?.cropSvg(T.line(3));
  const word = () => view.current?.cropSvg(T.word(0));
  return { view, line, word };
}

// One letter alone, where it stands on the page: all other ink is transparent.
export const LetterAlone = () => (
  <QvpPageView
    style={{ flex: 1 }}
    pageUri="asset://pages/042.qvp"
    lettersUri="asset://pages/042.qvl"
    defaultInk="#00000000"
    styles={[{ id: 'letter', selector: Sel.letter(0, 0), color: '#231f20' }]}
  />
);
// end

// snippet:search
import { useQvp, type Match } from '@quran.ws/qvp-react-native';

// The words of the page in view that match, highlighted.
export function SearchPage() {
  const qvp = useQvp();
  const [found, setFound] = useState<Match[]>([]);
  return (
    <QvpPageView
      ref={qvp.ref}
      style={{ flex: 1 }}
      pageUri="asset://pages/042.qvp"
      onPageLoad={async () => setFound(await qvp.search('الله'))}
      highlights={found.map(match => ({ id: `found-${match.word}`, target: T.word(match.word) }))}
    />
  );
}
// end

// snippet:copy
import { Share } from 'react-native';

// A long press and drag selects words. `selectionText` gives them in standard Unicode, with the
// citation: share it, or give it to your clipboard library.
export function CopyPage() {
  const qvp = useQvp();
  return (
    <QvpPageView
      ref={qvp.ref}
      style={{ flex: 1 }}
      pageUri="asset://pages/042.qvp"
      onSelectionChanged={async ({ words }) => {
        if (words.length) await Share.share({ message: await qvp.selectionText({ citation: true }) });
      }}
    />
  );
}
// end

// snippet:undress
// The `dress` prop puts ornaments and labels on the page. Null takes them off: the printed ayah
// marks and bands come back.
export const UndressedPage = () => <QvpPageView style={{ flex: 1 }} pageUri="asset://pages/042.qvp" dress={null} />;
// end

// snippet:hide-selector
export function ReadingPage({ marksHidden }: { marksHidden: boolean }) {
  return (
    <QvpPageView
      style={{ flex: 1 }}
      pageUri="asset://pages/042.qvp"
      // a reading view without vowel marks; take the rule out to show them again
      styles={marksHidden ? [{ id: 'no-marks', selector: Sel.kind('mark'), hide: true }] : []}
    />
  );
}
// end

// snippet:colours
export const ColouredPage = () => (
  <QvpPageView style={{ flex: 1 }} pageUri="asset://pages/042.qvp"
    paperColor="#fbf5e6" defaultInk="#3b2f1e" />
);
// end

// snippet:highlight
export function HighlightedPage({ ayah }: { ayah: number }) {
  return (
    <QvpPageView
      style={{ flex: 1 }}
      pageUri="asset://pages/042.qvp"
      // the same id with a new target moves the band
      highlights={[{ id: 'ayah', target: T.ayah(2, ayah), style: { mode: 'band', band: '#d6a3264d', transitionMs: 200 } }]}
    />
  );
}
// end

// snippet:passage
import { QvpPassageView } from '@quran.ws/qvp-react-native';

// 2:255 as a card: the words of the ayah on rows of the card's width, with its medallion
export const AyahCard = () => (
  <QvpPassageView pageUris={['asset://pages/042.qvp']} surah={2} from={255}
    lineHeight={44} ink="#3b2f1e" paperColor="#fbf5e6" />
);
// end

// snippet:export
// One ayah as an SVG document, from a page view that shows it.
export function useAyahSvg() {
  const view = useRef<QvpPageViewHandle>(null);
  const svg = () => view.current?.cropSvg(T.ayah(2, 255));
  return { view, svg };
}
// end
