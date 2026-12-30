import { test } from 'node:test';
import assert from 'node:assert/strict';
import { MeetingSession } from '../src/lib/meetingSession.ts';
function deferred() { let resolve,reject; const promise=new Promise((yes,no)=>{resolve=yes;reject=no;}); return {promise,resolve,reject}; }
test('capture stays live during slow inference, overlapping segments are bounded, Stop drains in order', async () => {
  const segment=deferred(), final=deferred(); const results=[], calls=[];
  const session=new MeetingSession({start:async()=>{calls.push('start');},segment:()=>{calls.push('segment');return segment.promise;},stop:()=>{calls.push('stop');return final.promise;},result:x=>results.push(x),error:assert.fail});
  await session.start(); const processing=session.capture();
  assert.equal(session.state,'recording'); assert.deepEqual(calls,['start','segment']);
  assert.equal(await session.capture(),false);
  const stopped=session.stop(); assert.equal(session.state,'finishing'); assert.deepEqual(calls,['start','segment','stop']);
  final.resolve('tail'); await Promise.resolve(); assert.deepEqual(results,[]);
  segment.resolve('first'); await processing; await stopped;
  assert.deepEqual(results,['first','tail']); assert.equal(session.state,'idle');
});
test('a transcription error does not end capture or prevent the final drain', async () => {
  const errors=[],results=[];
  const session=new MeetingSession({start:async()=>{},segment:async()=>{throw new Error('inference failed');},stop:async()=>'tail',result:x=>results.push(x),error:e=>errors.push(String(e))});
  await session.start(); await session.capture(); assert.equal(session.state,'recording'); assert.equal(errors.length,1);
  await session.stop(); assert.deepEqual(results,['tail']);
});
