// The React Native samples. The type check of the example app includes this file.
// snippet:page
import React, { useState } from 'react';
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
