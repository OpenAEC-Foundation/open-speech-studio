import { createSignal, onMount, onCleanup, For, Show } from "solid-js";
import { api } from "../lib/api";
import { useI18n } from "../lib/i18n";
import terms from "../../resources/aec-terminology.json";

export default function TerminologyEditor() {
  const { t } = useI18n();
  const [enabled, setEnabled] = createSignal(true);
  const [pronunciations, setPronunciations] = createSignal<Record<string, string>>({});
  const [message, setMessage] = createSignal("");
  const [busy, setBusy] = createSignal(false);
  let disposed = false;
  let previewAudio: HTMLAudioElement | null = null;
  let previewUrl: string | null = null;
  const clearPreview = () => {
    if (previewAudio) { previewAudio.onended = previewAudio.onerror = null; previewAudio.pause(); previewAudio = null; }
    if (previewUrl) { URL.revokeObjectURL(previewUrl); previewUrl = null; }
    setBusy(false);
  };
  onCleanup(() => { disposed = true; clearPreview(); });
  onMount(async () => {
    try {
      const dict = await api.getDictionary();
      setEnabled(dict.aec_terms_enabled ?? true);
      setPronunciations(dict.pronunciations ?? {});
    } catch (e) { setMessage(String(e)); }
  });
  const save = async () => {
    setBusy(true);
    try {
      const current = await api.getDictionary();
      await api.saveDictionary({ ...current, aec_terms_enabled: enabled(), pronunciations: Object.fromEntries(Object.entries(pronunciations()).filter(([, value]) => value.trim()).map(([key,value]) => [key, value.trim()])) });
      setMessage(t("dictionary.pronunciationsSaved"));
    } catch (e) { setMessage(String(e)); }
    finally { setBusy(false); }
  };
  const preview = async () => {
    setBusy(true);
    try {
      const bytes = await api.ttsSpeak("OpenAEC gebruikt Revit en Allplan. IT, IFC en BIM.");
      if (disposed) return;
      previewUrl = URL.createObjectURL(new Blob([new Uint8Array(bytes)], { type: "audio/wav" }));
      previewAudio = new Audio(previewUrl);
      previewAudio.onended = previewAudio.onerror = clearPreview;
      await previewAudio.play();
      setMessage(t("dictionary.previewHint"));
    } catch (e) { clearPreview(); setMessage(`${t("dictionary.previewHint")} ${String(e)}`); }
  };
  return (
    <section class="terminology-editor" aria-labelledby="terminology-title">
      <h3 id="terminology-title">{t("dictionary.pronunciationTitle")}</h3>
      <p class="section-description">{t("dictionary.pronunciationDescription")}</p>
      <label class="terminology-toggle"><input type="checkbox" checked={enabled()} onChange={e => setEnabled(e.target.checked)} /> {t("dictionary.enableAecRules")}</label>
      <div class="terminology-table">
        <div class="terminology-row terminology-header"><span>{t("dictionary.wordHeader")}</span><span>{t("dictionary.recognitionVariants")}</span><span>{t("dictionary.dutchPronunciation")}</span></div>
        <For each={terms}>{term => (
          <div class="terminology-row">
            <strong>{term.canonical}</strong>
            <span>{term.aliases.join(", ") || "—"}</span>
            <label><span class="sr-only">{t("dictionary.dutchPronunciation")} {term.canonical}</span>
              <input aria-label={`${t("dictionary.dutchPronunciation")} ${term.canonical}`} value={pronunciations()[term.canonical] ?? term.pronunciation_nl} placeholder={term.pronunciation_nl} onInput={e => setPronunciations(prev => ({ ...prev, [term.canonical]: e.target.value }))} />
            </label>
          </div>
        )}</For>
      </div>
      <div class="terminology-actions">
        <button class="btn btn-primary" disabled={busy()} onClick={save}>{t("dictionary.savePronunciations")}</button>
        <button class="btn" disabled={busy()} onClick={preview}>{t("dictionary.listenPronunciations")}</button>
      </div>
      <p class="setting-hint">{t("dictionary.previewHint")}</p>
      <Show when={message()}><p role="status">{message()}</p></Show>
    </section>
  );
}
