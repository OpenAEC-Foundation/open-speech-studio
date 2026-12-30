import { test } from 'node:test';
import assert from 'node:assert/strict';
import { subtitleText } from '../src/lib/subtitles.ts';
const segments=[{start_ms:20,end_ms:1050,text:'Hé OpenAEC!\nNederlands.'},{start_ms:2050,end_ms:3250,text:'English after a pause.'}];
test('SRT and WebVTT preserve true offsets, pauses and Unicode',()=>{
 const srt=subtitleText(segments,'srt',3250), vtt=subtitleText(segments,'vtt',3250);
 assert.equal(srt,'1\n00:00:00,020 --> 00:00:01,050\nHé OpenAEC! Nederlands.\n\n2\n00:00:02,050 --> 00:00:03,250\nEnglish after a pause.\n');
 assert.equal(vtt,'WEBVTT\n\n'+srt.replace(/(\d{2}:\d{2}:\d{2}),(\d{3})/g,'$1.$2'));
});
test('no guessed timestamps, negative/overlapping/out-of-media/zero-duration cues rejected',()=>{
 assert.throws(()=>subtitleText(undefined,'srt',3000));
 for (const [start_ms,end_ms] of [[-1,500],[500,500],[0,4000],[0.2,100]]) assert.throws(()=>subtitleText([{start_ms,end_ms,text:'x'}],'vtt',3250));
 assert.throws(()=>subtitleText([segments[1],segments[0]],'srt',3250));
});
