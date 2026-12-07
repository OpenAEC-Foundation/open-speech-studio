import { test } from 'node:test';
import assert from 'node:assert/strict';
import { compareVersions, latestRelease } from '../src/lib/releases.ts';
import { addUsage } from '../src/lib/usageStats.ts';
test('numeric versions distinguish releases, newer versions and unpublished year/week builds',()=>{
 assert.equal(compareVersions('0.12.10','v0.12.3'),1);assert.equal(compareVersions('2026.50.0','0.12.3'),1);assert.equal(compareVersions('v0.12.3','0.12.3'),0);
 for(const v of ['garbage','0.12.3-beta','https://untrusted.example','2026.050.0'])assert.throws(()=>compareVersions(v,'0.12.3'));
});
test('release checks validate metadata and never use a server-supplied download URL',async()=>{
 const old=globalThis.fetch;globalThis.fetch=async()=>({ok:true,json:async()=>({tag_name:'v0.12.3',html_url:'https://untrusted.example',published_at:'2026-11-06'})});
 try{assert.equal((await latestRelease(true)).url,'https://github.com/OpenAEC-Foundation/open-speech-studio/releases/tag/v0.12.3');}finally{globalThis.fetch=old;}
});
test('daily totals store no transcript, use audio minutes for WPM, and expire older dates',()=>{
 const now=new Date(2026,11,7,12);
 const days=addUsage([{day:'2026-10-01',words:3,audio_ms:1,processing_ms:1,recordings:1}],"Hé OpenAEC, BIM-model en IT.",60000,10000,now);
 assert.equal(days.length,1);assert.equal(days[0].words,5);assert.equal(days[0].audio_ms,60000);assert.equal(days[0].processing_ms,10000);assert.equal(days[0].recordings,1);
 assert(!JSON.stringify(days).includes('OpenAEC'));assert.deepEqual(addUsage(days,'x',NaN,0,now),days);
});

test('words from sources with unknown audio duration do not inflate words/minute',()=>{
 const now=new Date(2026,11,7,12);
 const first=addUsage([], 'one two', 60000,1000,now);
 const mixed=addUsage(first, 'three four five',0,2000,now);
 assert.equal(mixed[0].words,5);assert.equal(mixed[0].timed_words,2);assert.equal(mixed[0].audio_ms,60000);
});
