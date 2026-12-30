import { createSignal, onCleanup, onMount, For, Show } from "solid-js";
import { readUsage, clearUsage } from "../lib/usageStats";
import { useI18n } from "../lib/i18n";
export default function UsageStats(){
 const {t}=useI18n();const [days,setDays]=createSignal(readUsage());const refresh=()=>setDays(readUsage());
 onMount(()=>window.addEventListener("oss-usage-changed",refresh));onCleanup(()=>window.removeEventListener("oss-usage-changed",refresh));
 return <section class="about-section about-feature"><h3>{t("stats.title")}</h3><p class="setting-hint">{t("stats.privacy")}</p>
 <Show when={days().length} fallback={<p>{t("stats.empty")}</p>}><table class="usage-table"><thead><tr><th>{t("stats.day")}</th><th>{t("stats.words")}</th><th>{t("stats.recordings")}</th><th>{t("stats.minutes")}</th><th>{t("stats.wpm")}</th></tr></thead><tbody><For each={[...days()].reverse()}>{day=><tr><td>{day.day}</td><td>{day.words}</td><td>{day.recordings}</td><td>{(day.audio_ms/60000).toFixed(1)}</td><td>{day.audio_ms>0?Math.round((day.timed_words??day.words)*60000/day.audio_ms):"—"}</td></tr>}</For></tbody></table><button class="btn" onClick={clearUsage}>{t("stats.clear")}</button></Show></section>;
}
