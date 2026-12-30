import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { normalizeAec, replaceDictionary } from '../src/lib/terminology.ts';
const terms = JSON.parse(fs.readFileSync(new URL('../resources/aec-terminology.json', import.meta.url)));
test('browser recognition follows the shared Dutch names and protects ordinary text', () => {
  assert.equal(normalizeAec('Open A E C met Alplan, i tee en IFC.', terms), 'OpenAEC met Allplan, IT en IFC.');
  const ordinary = 'it is open access; éOpenAC en ITer. OpenAI blijft OpenAI.';
  assert.equal(normalizeAec(ordinary, terms), ordinary);
});
test('custom browser dictionary entries are literal and do not replace inside Unicode words', () => {
  assert.equal(replaceDictionary('Project.X ProjectaX éProject.X', {'Project.X':'$5'}), '$5 ProjectaX éProject.X');
});
