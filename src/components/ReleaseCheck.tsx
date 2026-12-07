import { createSignal, Show } from "solid-js";
import { latestRelease, compareVersions, type ReleaseInfo } from "../lib/releases";
import { version } from "../../package.json";
import { useI18n } from "../lib/i18n";
import { type Settings } from "../lib/api";
export default function ReleaseCheck(props: { settings: Settings | null; onSave(settings: Settings): Promise<void> }) {
  const { t }=useI18n();
  const [release,setRelease]=createSignal<ReleaseInfo|null>(null), [checking,setChecking]=createSignal(false), [error,setError]=createSignal("");
  const automatic=()=>props.settings?.check_updates_enabled??false;
  const check=async(force=false)=>{ setChecking(true);setError("");try{setRelease(await latestRelease(force));}catch(e){setError(String(e));}finally{setChecking(false);} };

  return <section class="about-section about-feature">
    <h3>{t("updates.title")}</h3><p class="setting-hint">{t("updates.disclosure")}</p>
    <button class="btn" disabled={checking()} onClick={()=>check(true)}>{checking()?t("updates.checking"):t("updates.check")}</button>
    <label class="terminology-toggle"><input type="checkbox" checked={automatic()} onChange={async e=>{const enabled=e.target.checked;try{if(!props.settings)return;await props.onSave({...props.settings,check_updates_enabled:enabled});if(enabled)void check();}catch(e){setError(String(e));}}}/>{t("updates.automatic")}</label>
    <Show when={release()}>{r=><p role="status">{t(compareVersions(version,r().version)>0?"updates.ahead":compareVersions(version,r().version)<0?"updates.available":"updates.current",{installed:version,latest:r().version})} <a href={r().url} target="_blank" rel="noopener noreferrer">{t("updates.releasePage")}</a></p>}</Show>
    <Show when={error()}><p role="alert">{error()}</p></Show>
  </section>;
}
