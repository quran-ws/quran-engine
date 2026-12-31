/**
 * The tajweed surface of @quran.ws/qvp-react-native: the scheme (loadTajweed, tajweedHeader,
 * tajweedClassCount, tajweedClassColor, freeTajweed), the page (tajweedClassAt) and a `styles`
 * rule with `tajweed`, then the example's Tajweed panel. The native module is the stand-in in
 * jest/qvpModule.js, so this checks what the JavaScript side sends and reads back. The engine's own
 * answers are checked by crates/qvp-core's tajweed tests and the native wrappers' tests.
 */
import React from 'react';
import { NativeModules, Text } from 'react-native';
import ReactTestRenderer from 'react-test-renderer';
import { LAYER, Qvp, QvpPageView, QvpTajweed, type Hit, type LetterHit, type PageInfo, type Word } from '@quran.ws/qvp-react-native';
import App from '../App';

const M = NativeModules.QvpModule as any;

jest.mock('react-native-safe-area-context', () => require('react-native-safe-area-context/jest/mock').default);

const HEADER = {
  format: 'QTD1', scheme: 'dar-al-maarifa', name: { ar: 'دار المعرفة', en: 'Dar al-Maarifa' }, riwayah: 'hafs', corpusVersion: '1',
  printed: ['ar'], edition: { id: 'test', sha256: '' }, missing: [],
  classes: [
    { id: 'ghunnah', label: { ar: 'غنة', en: 'Ghunnah' }, color: '#169200', priority: 1 },
    { id: 'ikhfa', label: { ar: 'إخفاء', en: 'Ikhfa' }, color: '#169200', priority: 2 },
    { id: 'qalqalah', label: { ar: 'قلقلة', en: 'Qalqalah' }, color: '#dd0008', priority: 3 },
  ],
  legend: [
    { label: { ar: 'غنة وإخفاء', en: 'Ghunnah and ikhfa' }, color: '#169200', classes: [0, 1] },
    { label: { ar: 'قلقلة', en: 'Qalqalah' }, color: '#dd0008', classes: [2] },
  ],
};
const COLORS = [0x169200ff, 0x169200ff, 0xdd0008ff];

const callsOf = (name: string) => M.__calls.filter((c: [string, unknown[]]) => c[0] === name).map((c: [string, unknown[]]) => c[1]);
const last = (name: string) => callsOf(name).at(-1);

beforeEach(() => {
  M.__calls.length = 0;
  M.__answer('loadTajweed', 5);
  M.__answer('tajweedHeader', JSON.stringify(HEADER));
  M.__answer('tajweedClassCount', COLORS.length);
  // the classes and the legend as the engine reads them: each colour a number
  M.__answer('tajweedInfo', {
    classes: HEADER.classes.map((c, index) => ({ ...c, index, color: COLORS[index] })),
    legend: HEADER.legend.map(e => ({ ...e, color: COLORS[e.classes[0]!] })),
  });
  M.__answer('tajweedClassColor', (_: number, i: number) => COLORS[i] ?? 0);
  M.__answer('tajweedClassAt', (_: number, __: number, word: number, at: number) => (word === 3 && at === 2 ? 2 : null));
});

test('a scheme loads, reads its header and colours, and frees once', async () => {
  const t = await QvpTajweed.load('asset://pages/dar-al-maarifa.qtd');
  expect(last('loadTajweed')).toEqual(['asset://pages/dar-al-maarifa.qtd']);
  expect(t.id).toBe(5);
  expect(t.scheme).toBe('dar-al-maarifa');
  expect(t.headerJson).toBe(JSON.stringify(HEADER));
  expect(t.header.name.en).toBe('Dar al-Maarifa');
  expect(t.classCount).toBe(3);
  // each class with its index and the colour the engine reads
  expect(t.classes.map(c => [c.index, c.id, c.color])).toEqual([[0, 'ghunnah', 0x169200ff], [1, 'ikhfa', 0x169200ff], [2, 'qalqalah', 0xdd0008ff]]);
  // one call reads them all, and no call asks for a colour a class at a time
  expect(callsOf('tajweedInfo')).toEqual([[5]]);
  expect(callsOf('tajweedClassColor')).toEqual([]);
  expect(t.legend.map(e => e.classes)).toEqual([[0, 1], [2]]);
  expect(await t.classColor(9)).toBe(0);
  expect(await Qvp.tajweedClassCount(t.id)).toBe(3);
  await t.free();
  await t.free();
  expect(callsOf('freeTajweed')).toEqual([[5]]);
  await expect(t.classColor(0)).rejects.toThrow('QvpTajweed was freed');
  // what was read stays readable
  expect(t.classes[2].label.en).toBe('Qalqalah');
});

test('a scheme whose header does not parse is freed and the load rejects', async () => {
  M.__answer('tajweedHeader', 'not json');
  await expect(QvpTajweed.load('asset://pages/broken.qtd')).rejects.toThrow();
  expect(callsOf('freeTajweed')).toEqual([[5]]);
});

test('tajweedClassAt sends the page, the scheme id, the word and the offset', async () => {
  const t = await QvpTajweed.load('asset://pages/dar-al-maarifa.qtd');
  expect(await Qvp.tajweedClassAt(42, t, 3, 2)).toBe(2);
  expect(last('tajweedClassAt')).toEqual([42, 5, 3, 2]);
  expect(await Qvp.tajweedClassAt(42, 5, 3, 0)).toBeNull();
  expect(last('tajweedClassAt')).toEqual([42, 5, 3, 0]);
});

test('a styles rule with tajweed reaches the native view with the scheme id', async () => {
  const t = await QvpTajweed.load('asset://pages/dar-al-maarifa.qtd');
  let tree!: ReactTestRenderer.ReactTestRenderer;
  await ReactTestRenderer.act(() => {
    tree = ReactTestRenderer.create(<QvpPageView pageUri="asset://pages/604.qvp" styles={[
      { id: 'all', tajweed: t },
      { id: 'one', tajweed: t, classIndex: 2, color: '#fff', transitionMs: 200, layer: LAYER.TOP },
    ]} />);
  });
  const native = tree.root.find(n => (n.type as unknown) === 'QvpPageView');
  // no colour: each class keeps its own; a colour is normalised as every rule's is
  expect(native.props.styles).toEqual([
    { id: 'all', tajweed: 5 },
    { id: 'one', tajweed: 5, classIndex: 2, color: '#ffffffff', transitionMs: 200, layer: LAYER.TOP },
  ]);
  await ReactTestRenderer.act(() => tree.unmount());
});

// ── the example's Tajweed panel ──
const INFO: PageInfo = {
  page: 1, width: 345, height: 550, nLines: 8, nAyahs: 7, nWords: 33, nPaths: 200, nDecorations: 9,
  lineSpacing: 60, loadMs: 1, bytes: 30000,
};
const WORD: Word = {
  index: 3, surah: 1, ayah: 1, word: 4, line: 2, lineIndex: 1, ayahIndex: 0,
  x0: 10, y0: 60, x1: 60, y1: 100, text: 'ٱلرَّحِيمِ', firstPath: 20, nPaths: 6,
  wordKey: '1:1:4', ayahKey: '1:1', textStandard: '', signs: [], label: '', paths: [],
};
const HIT: Hit = { word: 3, path: 21, decoration: -1, line: 1, sign: -1, distance: 0, isExact: true, wordKey: '1:1:4', ayahKey: '1:1' };
const LETTER_HIT: LetterHit = { word: 3, letter: 2, path: 22, at: 2, line: 1, sign: -1, distance: 0, mark: 0, markName: '', isExact: true, isBody: true };

async function openApp(withLayer: boolean) {
  M.__answer('surahs', []);
  M.__answer('divisions', []);
  M.__answer('ayahKeys', []);
  M.__answer('hasLetters', withLayer);
  M.__answer('hitTestLetterView', LETTER_HIT);
  let root!: ReactTestRenderer.ReactTestRenderer;
  await ReactTestRenderer.act(async () => {
    root = ReactTestRenderer.create(<App />);
  });
  const view = () => root.root.find(n => (n.type as unknown) === 'QvpPageView');
  const fire = async (event: string, nativeEvent: unknown) => {
    await ReactTestRenderer.act(async () => {
      view().props[event]({ nativeEvent });
    });
  };
  const press = async (props: object) => {
    await ReactTestRenderer.act(async () => {
      root.root.findByProps(props).props.onPress();
    });
  };
  const pressLabel = async (label: string) => {
    let n: ReactTestRenderer.ReactTestInstance | null = root.root.findAllByType(Text).find(t => t.props.children === label) ?? null;
    while (n && !n.props.onPress) n = n.parent;
    if (!n) throw new Error(`no button ${label}`);
    await ReactTestRenderer.act(async () => n!.props.onPress());
  };
  const shown = () => root.root.findAllByType(Text).map(t => [t.props.children].flat().join('')).join('\n');
  const tajweedStyles = () => (view().props.styles as { id: string; tajweed?: number; classIndex?: number }[]).filter(r => r.id.startsWith('tajweed:'));
  await fire('onPageLoad', INFO);
  return { root, fire, press, pressLabel, shown, tajweedStyles };
}

test('the example colours tajweed by default, one rule a class, and the legend toggles its classes', async () => {
  const { root, press, pressLabel, shown, tajweedStyles } = await openApp(true);
  expect(last('loadTajweed')).toEqual(['asset://tajweed/v0.6.0/hafs-kfgqpc-1441/dar-al-maarifa.qtd']);
  expect(tajweedStyles()).toEqual([
    { id: 'tajweed:0', tajweed: 5, classIndex: 0, transitionMs: 260 },
    { id: 'tajweed:1', tajweed: 5, classIndex: 1, transitionMs: 260 },
    { id: 'tajweed:2', tajweed: 5, classIndex: 2, transitionMs: 260 },
  ]);
  expect(shown()).toContain('Dar al-Maarifa');
  // the first legend entry stands for classes 0 and 1: both go, and come back
  await press({ accessibilityLabel: 'Tajweed legend Ghunnah and ikhfa' });
  expect(tajweedStyles().map(r => r.classIndex)).toEqual([2]);
  await press({ accessibilityLabel: 'Tajweed legend Ghunnah and ikhfa' });
  expect(tajweedStyles().map(r => r.classIndex)).toEqual([0, 1, 2]);
  // the toggle takes every tajweed rule off and puts them back; Mark colours stays its own toggle
  await pressLabel('Tajweed');
  expect(tajweedStyles()).toEqual([]);
  await pressLabel('Tajweed');
  expect(tajweedStyles()).toHaveLength(3);
  await pressLabel('Mark colours');
  expect(root.root.find(n => (n.type as unknown) === 'QvpPageView').props.theme).not.toBeNull();
  expect(tajweedStyles()).toHaveLength(3);
  await ReactTestRenderer.act(() => root.unmount());
  expect(callsOf('freeTajweed')).toEqual([[5]]);
});

test('a tap on a letter shows its tajweed class', async () => {
  const { root, fire, shown } = await openApp(true);
  await fire('onTouchStart', { locationX: 120, locationY: 240 });
  await fire('onWordTap', { word: WORD, hit: HIT });
  expect(last('tajweedClassAt').slice(1)).toEqual([5, 3, 2]);
  expect(shown()).toContain('Qalqalah · قلقلة · word 3, offset 2');
  M.__answer('hitTestLetterView', { ...LETTER_HIT, at: 0 });
  await fire('onWordTap', { word: WORD, hit: HIT });
  expect(shown()).toContain('no Tajweed class on this letter');
  await ReactTestRenderer.act(() => root.unmount());
});

test('with no letter layer the panel says so and a tap asks nothing', async () => {
  const { root, fire, shown } = await openApp(false);
  expect(shown()).toContain('the colours need the page letter layer');
  await fire('onTouchStart', { locationX: 120, locationY: 240 });
  await fire('onWordTap', { word: WORD, hit: HIT });
  expect(callsOf('tajweedClassAt')).toEqual([]);
  await ReactTestRenderer.act(() => root.unmount());
});

test('with no scheme the example says where to put one', async () => {
  M.__answer('loadTajweed', () => Promise.reject(new Error('no such asset')));
  const { root, shown, tajweedStyles } = await openApp(true);
  expect(shown()).toContain('no Tajweed scheme');
  expect(tajweedStyles()).toEqual([]);
  await ReactTestRenderer.act(() => root.unmount());
});
