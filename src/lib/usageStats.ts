export interface UsageDay { day: string; words: number; timed_words?: number; audio_ms: number; processing_ms: number; recordings: number }
const key="oss_usage_stats_v1";
export function addUsage(days: UsageDay[], text: string, audioMs: number, processingMs: number, now=new Date()): UsageDay[] {
  if (![audioMs,processingMs].every(x=>Number.isFinite(x)&&x>=0)) return days;
  const words=text.match(/[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*/gu)?.length||0;
  if (!words) return days;
  const day=`${now.getFullYear()}-${String(now.getMonth()+1).padStart(2,"0")}-${String(now.getDate()).padStart(2,"0")}`;
  const result=days.map(x=>({...x}));let bucket=result.find(x=>x.day===day);
  if (!bucket) {bucket={day,words:0,timed_words:0,audio_ms:0,processing_ms:0,recordings:0};result.push(bucket);}
  if (audioMs>0) bucket.timed_words=(bucket.timed_words??(bucket.audio_ms>0?bucket.words:0))+words;
  bucket.words+=words;bucket.audio_ms+=audioMs;bucket.processing_ms+=processingMs;bucket.recordings++;
  const threshold=new Date(now);threshold.setDate(threshold.getDate()-29);
  const cutoff=`${threshold.getFullYear()}-${String(threshold.getMonth()+1).padStart(2,"0")}-${String(threshold.getDate()).padStart(2,"0")}`;
  return result.filter(x=>x.day>=cutoff&&x.day<=day).sort((a,b)=>a.day.localeCompare(b.day)).slice(-30);
}
export function readUsage(): UsageDay[] {
  try {
    const data=JSON.parse(localStorage.getItem(key)||"[]");
    if (!Array.isArray(data)) return [];
    const now=new Date(), cutoff=new Date();cutoff.setDate(now.getDate()-29);
    const dateKey=(date:Date)=>`${date.getFullYear()}-${String(date.getMonth()+1).padStart(2,"0")}-${String(date.getDate()).padStart(2,"0")}`;
    const lower=dateKey(cutoff), upper=dateKey(now);
    const valid=data.filter(x=>typeof x.day==="string" && /^\d{4}-\d{2}-\d{2}$/.test(x.day) && x.day>=lower && x.day<=upper && [x.words,x.audio_ms,x.processing_ms,x.recordings].every(n=>Number.isFinite(n)&&n>=0)).slice(-30);
    if (valid.length!==data.length) localStorage.setItem(key,JSON.stringify(valid));
    return valid;
  } catch { return []; }
}

export function recordUsage(text: string,audioMs: number,processingMs: number) {try{localStorage.setItem(key,JSON.stringify(addUsage(readUsage(),text,audioMs,processingMs)));window.dispatchEvent(new Event("oss-usage-changed"));}catch{}}
export function clearUsage(){try{localStorage.removeItem(key);window.dispatchEvent(new Event("oss-usage-changed"));}catch{}}
