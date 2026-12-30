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
    return () => loaded?.free();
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
import { Sel, T, type QvpPageViewHandle } from '@quran.ws/qvp-react-native';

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
