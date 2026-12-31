/**
 * Runs the React Native samples the documents print (snippets/react-native): each one renders,
 * against the stand-in for the native module, so a sample that type-checks but throws fails here.
 */
import React from 'react';
import ReactTestRenderer from 'react-test-renderer';
import * as Samples from '../../../../snippets/react-native/Page';

const M = require('react-native').NativeModules.QvpModule;

const samples: [string, () => React.ReactElement][] = [
  ['MushafScreen', () => <Samples.MushafScreen />],
  ['MushafPage', () => <Samples.MushafPage />],
  ['TajweedPage', () => <Samples.TajweedPage />],
  ['LetterAlone', () => <Samples.LetterAlone />],
  ['SearchPage', () => <Samples.SearchPage />],
  ['CopyPage', () => <Samples.CopyPage />],
  ['UndressedPage', () => <Samples.UndressedPage />],
  ['ReadingPage', () => <Samples.ReadingPage marksHidden />],
  ['ColouredPage', () => <Samples.ColouredPage />],
  ['HighlightedPage', () => <Samples.HighlightedPage ayah={255} />],
];

// what the native module answers when the tajweed sample loads its scheme
beforeAll(() => {
  M.__answer('loadTajweed', 1);
  M.__answer('tajweedHeader', '{}');
  M.__answer('tajweedInfo', { classes: [], legend: [] });
});

test.each(samples)('%s renders a page view', async (_, sample) => {
  let root!: ReactTestRenderer.ReactTestRenderer;
  await ReactTestRenderer.act(async () => {
    root = ReactTestRenderer.create(sample());
  });
  root.root.find(n => (n.type as unknown) === 'QvpPageView');
  await ReactTestRenderer.act(async () => root.unmount());
});

test('AyahCard renders a passage view', async () => {
  let root!: ReactTestRenderer.ReactTestRenderer;
  await ReactTestRenderer.act(async () => {
    root = ReactTestRenderer.create(<Samples.AyahCard />);
  });
  root.root.find(n => (n.type as unknown) === 'QvpPassageView');
  await ReactTestRenderer.act(async () => root.unmount());
});
