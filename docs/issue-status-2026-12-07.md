# Alle issues verwerkt — 7 december 2026

Bron: GitHub API, OpenAEC-Foundation/open-speech-studio. **40 issues opgehaald:
32 open, 8 gesloten.** Gesloten issues zijn meegenomen voor duplicaatcontrole;
ze zijn niet heropend. De volledige API-snapshot staat lokaal in
`/tmp/speech-studio-all-issues-2026-12-07.json`.

## Welke versie is actueel?

- Nieuwste **officiële release**: [v0.12.3, 6 november 2026](https://github.com/OpenAEC-Foundation/open-speech-studio/releases/tag/v0.12.3).
- Upstream `main`: `ff0013d69f0502df673374e8c1c1556dec1d5154`, niet gewijzigd sinds de vorige controle.
- Lokale/fork-kandidaat: **2026.50.0**, op [PR #45](https://github.com/OpenAEC-Foundation/open-speech-studio/pull/45).
  Deze bevat de nieuwere wijzigingen, maar is niet de officiële uitgebrachte versie.
- Het actieve account heeft leesrechten op upstream. De vereiste review,
  merge, organisatiecredentials en publicatie kunnen niet worden omzeild.

## Alle 32 open issues

“Geïmplementeerd” betekent code op deze branch, niet dat de wijziging al bij
gebruikers is uitgerold. PR-checks tonen de actuele platformvalidatie.

| Issue | Verwerking en resterende grens |
| --- | --- |
| [#50](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/50) Doorlopende vergaderopname | Geïmplementeerd: live buffer afnemen zonder stop/herstart, één verwerker, begrensde buffer, blijvende foutmeldingen en definitieve drain bij Stop. Tests met samplemarkers en geblokkeerde verwerking; fysieke tweebronnentest blijft apart. |
| [#49](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/49) Gegevensverwerking | Technisch document bijgewerkt voor tijdelijke WAV/JSON, lokale statistieken, opt-in versiecontrole en beheerde modus. Geen juridische certificering of geheugen-only belofte. |
| [#48](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/48) LLM-correctie | Beschikbaarheidsalternatief geïmplementeerd: bediening uitgeschakeld met uitleg, oude instellingen gemigreerd. Geen werkende LLM-pipeline geclaimd. |
| [#47](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/47) Microfoontest | Tijdelijke apparaatkeuze wordt doorgegeven; ontbrekend apparaat geeft een fout. Fysieke test met twee microfoons blijft nodig. |
| [#46](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/46) Ontbrekend model | Herstelknop opent Modellen; beheerde omgeving downloadt niet zelf maar verwijst naar de vaste modelmap. |
| [#44](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/44) SRT/VTT | Geïmplementeerd met echte Whisper-offsets en mediaduur. Ontbrekende of ongeldige timing schakelt export uit. Echte Engelse audio, Unicode-tests en FFprobe-validatie uitgevoerd. Visuele NL/EN-spelersynchronisatie blijft handmatig te controleren. |
| [#43](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/43) Sprekers | Expliciet niet-beschikbare bediening. Matcher, profieltraining en diarization zijn geen voltooide pipeline. |
| [#42](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/42) ARM64/beheerd | ARM64 Linux buildmatrix en beheerde modus toegevoegd: geen eigen accounts/downloads, taal/thema/modelmap via omgeving. Werkelijke ARM64 artifacts moeten via de buildchecks/release-run worden beoordeeld. |
| [#39](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/39) Logo | Bestaande goedgekeurde master gecontroleerd: SHA-256 `20cb948a93fc825e05c72df8100d9bc6f7e623ff45bb77bc237126eb145e9537`. Bestaande iconen/bron behouden; geen nieuw ontwerp. |
| [#38](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/38) SuperCloud Docs/assistent | Actueel Blueprint-contract gelezen. Het bevat geen concrete spraakdienstaanroep; `OpenAECStudio/openaec-bench` is met dit account niet leesbaar (404). Contract/repository opgevraagd; geen verzonnen host-API toegevoegd. Browsergastintegratie is nog niet af. |
| [#37](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/37) Grafische container | Ongewijzigde Blueprint-template gepind/gekopieerd. Bouw uit dezelfde DEB plus MCP-archive, GUI/health/UID/geheugentest en publicatie/signing/SBOM-workflow voorbereid. Dit is apart van de headless CPU-image. Geen bestaand gepubliceerd image geclaimd. |
| [#36](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/36) Signing | Strikte Windows-controle, verplicht Apple API-key/notarization-contract zoals PR #30, Sigstore-checksums en artifactprovenance toegevoegd. Echte organisatiecredentials, signatures en publicatie blijven maintainerwerk; geen ad-hoc fallback. |
| [#35](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/35) nvcuda.dll | Zelfde fout als #24; onafhankelijke CPU-backend/fallback is aanwezig op de branch. |
| [#34](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/34) Versieschema | Alles op `2026.50.0`, MSI `26.50.0`. Script omvat nu ook de native SDK; CI controleert consistentie en tag. Officiële tag/publicatie nog niet uitgevoerd. |
| [#33](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/33) Exacte cursorpositie | Nog open: Windows UI Automation/tekstbereik en atomaire invoeging plus Word/Notepad/browser-validatie zijn niet geïmplementeerd. Een HWND wordt niet als exacte caretpositie gepresenteerd. |
| [#32](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/32) Ecosysteembreed | Rust core, HTTP/MCP, native C ABI/DLL/shared library, deploymentrecepten en packaging aanwezig. Native ABI unit-/C-/ctypes-tests. AWS-accountdeployment en volledige signing/installatiepariteit zijn niet aangetoond. |
| [#31](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/31) Onderzoekseisen | Lokale defaults, expliciete cloud/browserkeuze, vocabulaire, herhalings- en capturebescherming en opt-in updatecheck verwerkt. Ruisbenchmarks en eventuele gesproken actiecommando's met bevestiging blijven apart. |
| [#29](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/29) Herhalingen | Bestaande context/VAD/non-speech-begrenzing en zichtbare reviewwaarschuwing behouden. Geen garantie dat ieder model iedere lange opname correct herkent. |
| [#28](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/28) Browserspike | Nog open: de gevraagde vergelijking van twee runtimes/drie modellen op laptop-iGPU én desktop-GPU is niet gemeten. Geen productmodel gekozen op basis van verzonnen benchmarks. |
| [#27](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/27) Frappe-browserbouw | Nog open, afhankelijk van #28 en het browser/host-contract. Externe lettertypen zijn al verwijderd; native/headless code wordt niet als browserinference verkocht. |
| [#24](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/24) Windows zonder CUDA | CPU-only executable en loader/probe-fallback geïmplementeerd en getest in Windows-CI. |
| [#23](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/23) Oude mislukte release | Historische handover; latere v0.12.3 bestaat. Nieuwe Linux packaging/controlestappen toegevoegd. Geen oude tags/artifacts verwijderd of ongecontroleerd heruitgebracht. |
| [#21](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/21) Updatemelding | Handmatige check, opt-in/cached startupcheck en duidelijke aanduiding ontwikkelversie versus officiële release geïmplementeerd. Geen ongecontroleerde auto-installer. |
| [#17](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/17) Nederlands/Engels | Beide talen en automatische detectie bestaan; taal wordt expliciet doorgegeven zonder vertaalmodus. Engelse echte opname en Nederlandse termen getest. |
| [#16](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/16) MP4 | AAC-spoorselectie/resampling geïmplementeerd; UI accepteert de werkelijk ondersteunde containers. Geen belofte voor alle codecs in een container. |
| [#15](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/15) Statistiek/stijl | Dagtotalen, herkende woorden per audiominuut, 30-dagenretentie bij gebruik, wissen, licht/donker en beter leesbare statusbalk toegevoegd. Geen transcripttekst in de statistieken. |
| [#12](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/12) Linux shortcuts | Platform-sidecars bestaan al. Ongeldige modifier-only default wordt buiten Windows vervangen door Ctrl+Shift+Space. Mint/Wayland/drivergedrag blijft doelplatformvalidatie. |
| [#11](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/11) Linux GPU/paden | Bestaande Linux resourcepaden en `.so`-detectie behouden; vaste modelmap toegevoegd. Specifieke NVIDIA/CUDA-hardwaretest is nog niet uitgevoerd. |
| [#7](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/7) Taal/cursor/parallel | Geen geforceerde vertaling; opname/verwerking verbeterd. Exacte caret is #33 en blijft open; geen belofte van onbeperkt parallelle dictaties. |
| [#4](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/4) Stemadaptatie large-v3 | Nog open: een minuut inspreken is niet hetzelfde als modeltraining. Er is geen dataset/train-/evaluatie-/GGML-conversiepipeline toegevoegd of als klaar voorgesteld. |
| [#2](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/2) Externe server/ERPNext | Externe accountserver bestaat; zelfstandige lokale HTTP/MCP-server is toegevoegd. ERPNext-contract en bedrijfshuisstijl ontbreken en zijn opgevraagd. Geen productiedata of credentials gebruikt. |
| [#1](https://github.com/OpenAEC-Foundation/open-speech-studio/issues/1) AEC-termen | NL/EN hints, spelling en instelbare Nederlandse uitspraak in gedeelde tabel; OpenAEC/IT, Revit, Allplan, BIM en IFC getest. |

## Validatie en grenzen

Lokaal zijn Rust workspace-/desktoptests, frontend typecheck/bouw, Node-tests,
strikte Clippy en actionlint uitgevoerd. De C-library is echt geladen vanuit C
en ctypes. De echte Whisper/Piper-MCP-test geeft media-offsets terug; zowel
SRT als WebVTT is met FFprobe gelezen. Hardwarevalidatie en organisatie-signing
worden niet vervangen door deze Linux-tests. Bekijk de actuele CI-resultaten op
PR #45 voor ARM64, Windows, macOS en de gestreamde desktopcontainer.

Er zijn **geen upstream issues gesloten, geen PR's gemerged, geen officiële
release of GHCR-image gepubliceerd** met het alleen-lezen upstreamaccount.
Voor integratiecontracten staat een vraag uit; de overige open productonderdelen
zijn hierboven bewust van gerealiseerde reparaties gescheiden.
