/**
 * The dress surface of @quran.ws/qvp-react-native: the ornament set (loadOrnaments, ornamentList,
 * ornamentCount, ornamentInfo, ornamentPart, ornamentFind, freeOrnaments) and the page
 * (dress, undress, dressInfo, dressRevision, dressLabels), plus the `dress` prop. The native module is the
 * stand-in in jest/qvpModule.js, so this checks what the JavaScript side sends and reads back.
 * The engine's own answers are checked by the Android SDK's tests and crates/qvp-ffi/tests/abi.rs.
 */
import React from 'react';
import { NativeModules } from 'react-native';
import ReactTestRenderer from 'react-test-renderer';
import { DEFAULTS, DRESS_LABEL, ORNAMENT_KIND, Qvp, QvpOrnaments, QvpPageView, type Ornament, type PageLabel } from '@quran.ws/qvp-react-native';

const M = NativeModules.QvpModule as any;
const licence = { id: 'CC-BY-4.0', status: 'confirmed', redistributable: true, attribution: 'test' };
const part = (index: number, color: number, name: string) => ({ index, color, stroke: name === 'line', name });
const ornament = (index: number, kind: Ornament['kind'], style: string): Ornament => ({
  index, kind, lineage: 'scan', style, riwayah: "Qalun 'an Nafi'", hasPlaques: false, licence,
  parts: [part(0, 0xb8860bff, 'c0'), part(1, 0x00000000, 'slot'), part(2, 0x231f20ff, 'line')],
});
const LIST = [
  ornament(0, 'ayah_mark', 'qalun-kfgqpc-1441'), ornament(1, 'surah_header', 'qalun-kfgqpc-1441'), ornament(2, 'page_frame', 'qalun-kfgqpc-1441'),
  ornament(3, 'ayah_mark', 'font-003-regular'), ornament(4, 'lettering', 'mushaf-qalun-1443'),
  ornament(5, 'margin_frame', 'qalun-kfgqpc-1441'),
];
// the styles as the native module answers them: each ornament by its index
const STYLES = [
  { style: 'qalun-kfgqpc-1441', riwayah: "Qalun 'an Nafi'", lineage: 'scan', ayahMark: 0, surahHeader: 1, pageFrame: 2, marginFrame: 5 },
  { style: 'font-003-regular', riwayah: "Qalun 'an Nafi'", lineage: 'scan', ayahMark: 3, surahHeader: null, pageFrame: null, marginFrame: null },
];
const INFO = { ayahMark: 0, surahHeader: 1, pageFrame: 2, marginFrame: 5, lettering: 4, ayahMarks: 7, surahHeaders: 1, frameRepeats: 12, labels: 3, draws: 40, revision: 3, viewBox: [-20, -20, 400, 600] };
const LABELS: PageLabel[] = [
  { label: 'surah_name', number: 36, side: 'right', isDrawn: true, x0: 20, y0: 8, x1: 200, y1: 30, ink: { x0: 120, y0: 10, x1: 198, y1: 26 }, baseline: 24 },
  { label: 'margin_mark', number: 'nisf_al_hizb', side: 'center', isDrawn: false, x0: 0, y0: 90, x1: 18, y1: 120, ink: null, baseline: 105 },
];

const callsOf = (name: string) => M.__calls.filter((c: [string, unknown[]]) => c[0] === name).map((c: [string, unknown[]]) => c[1]);
const last = (name: string) => callsOf(name).at(-1);

beforeEach(() => {
  M.__calls.length = 0;
  M.__answer('loadOrnaments', 7);
  M.__answer('ornamentList', LIST);
  M.__answer('ornamentStyles', STYLES);
  M.__answer('ornamentCount', LIST.length);
  M.__answer('ornamentInfo', (_: number, i: number) => LIST[i] ?? null);
  M.__answer('ornamentPart', (_: number, i: number, k: number) => LIST[i]?.parts[k] ?? null);
  M.__answer('ornamentFind', (_: number, kind: string, style: string) => LIST.findIndex(o => o.kind === kind && o.style === style));
  M.__answer('dress', (_: number, __: number, spec: any) => (spec.ayahMark === 99 ? null : INFO));
  M.__answer('dressInfo', INFO);
  M.__answer('dressRevision', INFO.revision);
  M.__answer('dressLabels', LABELS);
});

test('an ornament set loads, lists, finds and groups by style', async () => {
  const set = await QvpOrnaments.load('asset://pages/ornaments.qvo');
  expect(last('loadOrnaments')).toEqual(['asset://pages/ornaments.qvo']);
  expect(last('ornamentList')).toEqual([7]);
  expect(set.id).toBe(7);
  expect(set.count).toBe(6);
  expect(set.list[2].licence.redistributable).toBe(true);
  expect(await set.find('surah_header', 'qalun-kfgqpc-1441')).toBe(set.list[1]);
  expect(last('ornamentFind')).toEqual([7, 'surah_header', 'qalun-kfgqpc-1441']);
  expect(await set.find('page_frame', 'font-003-regular')).toBeNull();
  expect(set.ofKind('ayah_mark').map(o => o.index)).toEqual([0, 3]);
  const styles = set.styles();
  // a lettering is chosen apart, so it makes no style
  expect(styles.map(s => s.style)).toEqual(['qalun-kfgqpc-1441', 'font-003-regular']);
  expect(set.ofKind('lettering').map(o => o.index)).toEqual([4]);
  expect([styles[0].pageFrame?.index, styles[0].marginFrame?.index]).toEqual([2, 5]);
  expect([styles[1].surahHeader, styles[1].marginFrame]).toEqual([null, null]);
  expect(await Qvp.ornamentCount(set.id)).toBe(6);
  expect((await Qvp.ornamentInfo(set.id, 3))?.style).toBe('font-003-regular');
  expect((await Qvp.ornamentPart(set.id, 0, 1))?.name).toBe('slot');
  await set.free();
  expect(last('freeOrnaments')).toEqual([7]);
});

test('dress sends indices, style names and colours the native side reads', async () => {
  const set = await QvpOrnaments.load('asset://pages/ornaments.qvo');
  const info = await Qvp.dress(42, set, {
    style: 'qalun-kfgqpc-1441', ayahMark: set.list[3], pageFrame: null, gap: 3, ayahMarkScale: 1.2, lineArt: ['surah_header'],
    labels: ['surah_name', 'juz'], lettering: set.list[4], labelScale: 1.5, atBinding: true, dark: true,
    colors: [[set.list[1], 0, '#c62828'], [3, 2, 0x0a7d32ff]],
  });
  expect(info).toEqual(INFO);
  const [tag, id, spec] = last('dress');
  expect([tag, id]).toEqual([42, 7]);
  // a kind key overrides the style; a kind left out takes the style's name; null is none
  expect(spec).toMatchObject({ ayahMark: 3, surahHeader: 'qalun-kfgqpc-1441', pageFrame: null, marginFrame: 'qalun-kfgqpc-1441', gap: 3, ayahMarkScale: 1.2, lineArt: ['surah_header'] });
  expect(spec).toMatchObject({ labels: ['surah_name', 'juz'], lettering: 4, labelScale: 1.5, atBinding: true, dark: true });
  expect(spec.colors).toEqual([[1, 0, '#c62828ff'], [3, 2, '#0a7d32ff']]);
  // `true` is every kind of line art and every label; a lettering has no line art
  await Qvp.dress(42, 7, { lineArt: true, labels: true });
  expect(last('dress')[2].lineArt).toEqual(ORNAMENT_KIND.filter(k => k !== 'lettering'));
  expect(last('dress')[2].labels).toEqual([...DRESS_LABEL]);
  expect(last('dress')[2]).toMatchObject({ ayahMark: null, surahHeader: null, pageFrame: null, marginFrame: null, lettering: null, atBinding: false, dark: false });
  // a style is the four ornaments: the border's own lettering goes with it, and the labels stay off
  await Qvp.dress(42, 7, { style: 'qalun-kfgqpc-1441' });
  expect(last('dress')[2]).toMatchObject({ pageFrame: 'qalun-kfgqpc-1441', marginFrame: 'qalun-kfgqpc-1441', lettering: null, labels: [] });
  // the engine refused: null comes back
  expect(await Qvp.dress(42, set, { ayahMark: 99 })).toBeNull();
  expect(await Qvp.dressInfo(42)).toEqual(INFO);
  expect(await Qvp.dressRevision(42)).toBe(3);
  expect(await Qvp.dressLabels(42)).toEqual(LABELS);
  expect(last('dressLabels')).toEqual([42]);
  await Qvp.undress(42);
  expect(last('undress')).toEqual([42]);
});

test('the dress prop goes to the native view with the set id and a normalised spec', async () => {
  const set = await QvpOrnaments.load('asset://pages/ornaments.qvo');
  let tree: ReactTestRenderer.ReactTestRenderer;
  await ReactTestRenderer.act(() => {
    tree = ReactTestRenderer.create(<QvpPageView pageUri="asset://pages/604.qvp" dress={{ ornaments: set, style: 'qalun-kfgqpc-1441', colors: [[0, 0, '#fff']] }} />);
  });
  const native = tree!.root.findAll(n => typeof n.type === 'string' && n.props.dress !== undefined)[0];
  expect(native.props.dress).toMatchObject({ ornaments: 7, ayahMark: 'qalun-kfgqpc-1441', surahHeader: 'qalun-kfgqpc-1441', pageFrame: 'qalun-kfgqpc-1441', marginFrame: 'qalun-kfgqpc-1441', colors: [[0, 0, '#ffffffff']] });
  expect([DEFAULTS.AYAH_MARK_SCALE_SCAN, DEFAULTS.BORDER_GAP]).toEqual([1.5, 12]);
  expect([DEFAULTS.REFLOW_RELAX, DEFAULTS.REFLOW_MAX_STRETCH, DEFAULTS.SELECTION_PAD_X]).toEqual([0.5, 2, 0.6]);
  // every key the native module sends is reachable under its header name, as the header's decimal
  expect([DEFAULTS.GAP_BIAS, DEFAULTS.HIGHLIGHT_PAD_X, DEFAULTS.INK, DEFAULTS.GRID_LINES]).toEqual([0.6, 1.2, 0x231f20ff, 15]);
});
