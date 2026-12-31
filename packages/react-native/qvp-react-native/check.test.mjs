// The strings React Native refuses before they reach the native side: conformance/parsing.tsv.
// Run with `bun check.test.mjs`.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { css, checkTarget, oneOf, SEARCH_MODES } from './src/check.ts';

const cases = readFileSync(new URL('../../../conformance/parsing.tsv', import.meta.url)).toString();
let n = 0;
for (const line of cases.split('\n').filter(l => l && !l.startsWith('#'))) {
  const [kind, input, want] = line.split('\t');
  n++;
  const run = () => (kind === 'color' ? css(input) : checkTarget(input));
  if (want === '-') assert.throws(run, TypeError, line);
  else if (kind === 'color') assert.equal(run(), '#' + want, line);
  else run();
}
assert.equal(n, 34);
assert.throws(() => oneOf('search mode', 'nonsense', SEARCH_MODES), TypeError);
oneOf('search mode', undefined, SEARCH_MODES);
console.log('react native checks: ok');
