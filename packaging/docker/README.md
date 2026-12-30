# Docker-image van een OpenAEC-tool

Elke OpenAEC-tool levert bij elke release, naast de installers, een Docker-image waarin de Linux-versie van de tool draait en als venster in de browser te bekijken is. De SuperCloud start per gebruiker per tool zo'n container. Het contract staat in [OpenAEC-Blueprint#61](https://github.com/OpenAEC-Foundation/OpenAEC-Blueprint/issues/61); deze map is de uitvoering ervan. De Blueprint-app zelf gebruikt hem als eerste (`ghcr.io/openaec-foundation/openaec-blueprint`).

Dit is de gewone grafische app, gestreamd naar de browser. Een headless API of bibliotheek is iets anders.

## Wat er in de container gebeurt

| Onderdeel | Wat |
|-----------|-----|
| `Xvfb` | Een virtueel scherm, standaard 1920×1080 (`OPENAEC_SCREEN`). |
| `matchbox-window-manager` | Houdt het venster van de app schermvullend, zonder titelbalk, taakbalk of menu's. |
| `x11vnc` | Leest het scherm uit, alleen op `localhost` binnen de container. |
| noVNC met `websockify` | De stream in de browser, op één HTTP-poort (`3000`). De startpagina verbindt meteen en schaalt mee met het venster. |
| `openaec-start` | Start alles als gewone gebruiker, start de app opnieuw als die sluit, en zet `GET /gezond` op `OK` zolang app en stream draaien. |
| `openaec-gezond` | De `HEALTHCHECK`: gezond alleen als `/gezond` `OK` zegt. |

De app komt uit de `.deb` van dezelfde release; er is geen aparte build. Rust-apps op iced draaien zonder GPU met de softwarerenderer (`ICED_BACKEND=tiny-skia`).

## Starten

```bash
docker run -p 3000:3000 -v "$PWD":/openaec ghcr.io/openaec-foundation/<tool>:latest
```

Open daarna http://localhost:3000.

| Map | Wat |
|-----|-----|
| `/openaec` | De bestanden van de gebruiker. Dit is ook de thuismap en de werkmap van de app, dus bestandsdialogen openen hier. |
| `/config` | Instellingen van de app (`XDG_CONFIG_HOME`); koppel een volume om ze te bewaren. |

| Variabele | Standaard | Wat |
|-----------|-----------|-----|
| `OPENAEC_SCREEN` | `1920x1080` | Grootte van het virtuele scherm. |
| `OPENAEC_LANG` | (leeg) | Taal, bijvoorbeeld `nl` of `en`, als de tool die volgt (`LANGUAGE`). |
| `OPENAEC_OPEN` | (leeg) | Bestand onder `/openaec` om bij de start te openen, als de tool een bestand als argument aanneemt. |
| `OPENAEC_RESTART` | `1` | `0`: de container start de app niet opnieuw als die sluit. |
| `OPENAEC_MCP` | (leeg) | Opdracht voor de MCP-server van de tool, die in dezelfde container draait op een eigen poort voor het interne netwerk. |

Een tool kan eigen variabelen toevoegen met een script in `setup.d/` (zie hieronder). De Blueprint-app kent `OPENAEC_THEME` (`light`, `dark`, `blueprint`, `high-contrast-dark`, `high-contrast-light`) en `OPENAEC_TEXT_SIZE` (`compact`, `standard`, `large`); hij is alleen in het Nederlands.

Veiligheid: de app en de stream draaien als gebruiker `openaec` (uid 1000), zonder `--privileged`, FUSE of GPU. De VNC-server luistert alleen binnen de container en heeft geen eigen wachtwoord; de stream op poort 3000 is dus voor iedereen die die poort bereikt. Zet hem niet direct op internet: de SuperCloud zet er haar eigen inlog en proxy voor.

## Overnemen in een tool

1. Kopieer `Dockerfile`, `index.html`, `openaec-start`, `openaec-gezond` en `test-container.sh` uit deze map ongewijzigd naar `packaging/docker/` van de tool. Pas ze niet per tool aan; verbeteringen komen hier in de Blueprint.
2. Zet eigen voorbereiding, zoals een thema of taal uit een variabele naar het instellingenbestand schrijven, in `packaging/docker/setup.d/*.sh`. `openaec-start` voert die scripts uit vlak voor de app start. Zie `packaging/docker/setup.d/10-weergave.sh` in de Blueprint.
3. Neem de job `docker` en de stappen voor het image uit `publish` over uit [`.github/workflows/release.yml`](../../.github/workflows/release.yml) van de Blueprint, met de naam, het programma en de beschrijving van de tool:

   ```bash
   docker build <map> -t <tool>:<versie> \
     --build-arg APP_DEB=<tool>_<versie>_amd64.deb \
     --build-arg APP_COMMAND=/usr/bin/<programma> \
     --build-arg APP_NAME=<tool> --build-arg APP_TITLE="<Naam>" \
     --build-arg APP_VERSION=<versie> \
     --build-arg APP_SOURCE=https://github.com/OpenAEC-Foundation/<repo> \
     --build-arg APP_LICENSE=<SPDX-licentie> \
     --build-arg EXTRA_PACKAGES="<bibliotheken die de .deb niet zelf vraagt>"
   ```

   Tauri-apps hebben meestal `libwebkit2gtk-4.1-0` en `libgtk-3-0` nodig; die vraagt hun `.deb` zelf, en apt installeert ze mee.
4. Controleer met `test-container.sh <image> /usr/bin/<programma> <uitmap>`: de container wordt gezond, de app draait als gewone gebruiker, de stream is te fotograferen, en het geheugengebruik in rust komt in `memory.txt`.
5. Zet een korte paragraaf "Docker" in de README van de tool, met het `docker run`-voorbeeld en de variabelen die de tool kent.

## Publiceren

De releaseworkflow publiceert het geteste image als `ghcr.io/openaec-foundation/<tool>:<JJJJ.W.N>`, en bij een volledige release (geen pre-release) ook als `latest`. Het image wordt ondertekend met cosign (keyless, via GitHub OIDC) en krijgt een build-attestatie en een SBOM; de SBOM staat ook bij de release. De releasenotes noemen het image, de digest en het geheugengebruik in rust.

Het label `org.opencontainers.image.source` koppelt het pakket aan de repository, zodat het rechts onder *Packages* op de repo-pagina staat. Een nieuw pakket in de organisatie is de eerste keer mogelijk privé: zet het dan eenmalig op openbaar in de pakketinstellingen.
