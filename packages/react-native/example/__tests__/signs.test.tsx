/**
 * A word's texts and signs. The native module is the stand-in in jest/qvpModule.js: the package
 * passes what a text takes to it unchanged, as named options.
 */
import { NativeModules } from 'react-native';
import { Qvp, Sel } from '@quran.ws/qvp-react-native';

const M = NativeModules.QvpModule as any;
const callsOf = (name: string) => M.__calls.filter((c: [string, unknown[]]) => c[0] === name);

beforeEach(() => { M.__calls.length = 0; });

test('the word accessors and pathSign name the word or the path', async () => {
  await Qvp.wordText(1, 3);
  await Qvp.wordTextStandard(1, 3);
  await Qvp.wordSigns(1, 3);
  await Qvp.pathSign(1, 7);
  expect(['wordText', 'wordTextStandard', 'wordSigns', 'pathSign'].map(n => callsOf(n)[0][1])).toEqual([[1, 3], [1, 3], [1, 3], [1, 7]]);
});

test('text and selectionText send standard and signs by name', async () => {
  await Qvp.text(1, 'page', { standard: false, signs: true });
  await Qvp.selectionText(1, { signs: false, citation: true });
  await Qvp.selectionText(1);
  expect(callsOf('text')[0][1][2]).toEqual({ standard: false, signs: true });
  expect(callsOf('selectionText').map((c: [string, unknown[]]) => c[1][1])).toEqual([{ signs: false, citation: true }, {}]);
});

test('a sign is selected by its word and index', () => {
  expect(Sel.wordSign(4, 1)).toEqual({ selector: 20, a: 4, b: 1 });
});
