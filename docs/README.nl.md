<p align="center">
  <img src="../assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">De gratis, open-source en cross-platform video-editor.</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.15-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.15" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">Downloaden</a> · <a href="https://phamduchieu.site">De website</a>
</p>

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · **🇳🇱 Nederlands** · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> Vertaald uit de Engelse README van 11 oktober 2026. De Engelse versie is degene die actueel wordt gehouden.

</div>


## Over PDH Cut

PDH Cut is een gratis, open-source video-editor voor macOS, Windows, Linux. Het doet wat de meeste montages nodig hebben: automatische ondertitels, tekst-naar-spraak, achtergrond verwijderen, keyframe-animatie, effecten en titels, monteren op meerdere sporen, exporteren in 4K. En dat zonder addertjes onder het gras: geen watermerk, geen account, geen abonnement, geen upload.

Alles draait lokaal, op een native Rust-engine met een GPU-compositor. Installeren, beeldmateriaal erin slepen, knippen. De AI-modellen voor ondertitels, stemmen en uitsnijden download je één keer via Instellingen, daarna werken ze offline. Je beeldmateriaal verlaat je schijf nooit.

**Geschikt voor:** TikTok, Reels en Shorts, YouTube-video’s, tutorials en schermopnames, podcastfragmenten, memes.

**Ook voor machines:** een JSON-RPC-API, zodat ook scripts en AI-agents er video mee kunnen knippen.

## Hoogtepunten

- 🚫 **Geen watermerken. Geen account. Geen betaalmuur.** Nooit.
- 🔒 **100% lokaal.** Er wordt niets geüpload. Werkt offline.
- 💬 **Automatische ondertitels.** Lokale Whisper. Kies een modelgrootte en je krijgt opgemaakte ondertitels op de tijdlijn.
- 🗣️ **Tekst-naar-spraak + stemklonen.** Gratis lokale stemmen, of elke stem op basis van een paar seconden opname.
- 🧍 **Achtergrond verwijderen.** Mensen, objecten, of teken het masker zelf.
- 🎞️ **Keyframes.** Positie, schaal, rotatie, dekking, volume, effectparameters. Met ingebouwde curve-editor.
- ✨ **100 effecten, filters en overgangen.** Gerenderd op de GPU, live in het voorbeeld.
- ✂️ **Snel knippen.** Splitsen, trimmen, ripple, samenvoegen, stilstaand beeld, snelheid. Een magnetische tijdlijn als je dat wilt.
- 🎚️ **Meerdere sporen, meerdere tijdlijnen.** Verschillende montages in één project. Overvloeimodi, bijsnijden, spiegelen.
- 📝 **Titels.** Lettertypen, omlijning, schaduw, achtergrondvlak. Presets om mee te beginnen.
- 🎙️ **Stem opschonen met één schakelaar.** Ruis verwijderen, stem verbeteren, luidheid gelijktrekken. Plus chipmunk, robot, telefoon en meer.
- 📤 **Exporteren.** H.264, HEVC, AV1. Tot 4K 60, 10-bit kleur.
- 🦀 **Native Rust-engine.** GPU-compositor, proxy’s, hardwaredecodering. Zelfs 4K scrubt soepel.
- 🤖 **Scriptbaar.** Een JSON-RPC-API waarmee scripts en AI-agents video kunnen knippen. Een build vanaf de broncode voegt een opdrachtregeltool toe.
- 🖥️ **macOS, Windows, Linux.** 27 talen. Dezelfde app, dezelfde projectbestanden.

## Downloaden

Twee manieren:

1. **[De website](https://phamduchieu.site)**
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** heeft elke build voor elk platform, met installers, pakketten en checksums. Voor als je zelf wilt kiezen.

PDH Cut is in **bèta**: het werkt, maar er zitten nog ruwe randjes aan. [Laat het weten](https://github.com/phamduchieu3112/pdh-cut/issues) als je er een tegenkomt.

**Platforms**

- ✅ **Windows** · x86_64. Een setup en een `.msi`. Als SmartScreen een niet-ondertekende build tegenhoudt: **Meer informatie** › **Toch uitvoeren**
- ✅ **macOS** · Intel en Apple silicon. Als macOS een niet-ondertekende build niet wil openen: `xattr -dr com.apple.quarantine /Applications/PDH\ Cut.app`
- ✅ **Linux** · x86_64 en ARM. `.deb`, `.rpm`, `.AppImage` en een Arch-pakket.

✅ Ondersteund · 🚧 In ontwikkeling · 🧪 Nog te testen

**Systeemvereisten** en de groottes van de optionele modellen staan op [de website](../README.md#build-from-source).

**[Code signing policy](../CODE_SIGNING.md)**

## Bijdragen

> [!IMPORTANT]
> De beste manier om bij te dragen is een build van de [Releases](https://github.com/phamduchieu3112/pdh-cut/releases)-pagina te halen en die te gebruiken: zoek uit waar hij stukgaat, en zeg wat er beter kan.
>
> Klaar om code te schrijven? [CONTRIBUTING.md](../CONTRIBUTING.md) beschrijft de installatie, de indeling van de broncode, de controles die je moet draaien en onder welke licentie bijdragen vallen. Stuur je PDH Cut aan vanuit een script, een service of een agent? [De ontwikkelaarsdocumentatie](../src/README.md#driving-pdh-cut-without-the-window) beschrijft de PDH Cut-API en het transport ervan: JSON-RPC.

## Credits & License

PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.

[AGPL-3.0-or-later](../LICENSE) · [Third-party notices](../THIRD_PARTY_NOTICES.md)

## DMCA

Als je denkt dat iets in deze repository, in de releases ervan, of in een pakket of model dat ermee wordt verspreid inbreuk maakt op jouw auteursrecht, stuur dan een e-mail naar [phamduchieu.robotics@gmail.com](mailto:phamduchieu.robotics@gmail.com) met een beschrijving van het werk waarvan je de rechthebbende bent, een link naar de plek waar het inbreukmakende materiaal hier staat, je contactgegevens, een verklaring dat je te goeder trouw meent dat het gebruik niet is toegestaan door jou, je vertegenwoordiger of de wet, en een verklaring, op straffe van meineed, dat de melding juist is en dat je de rechthebbende bent of bevoegd bent namens de rechthebbende op te treden, ondertekend met je handgeschreven of elektronische handtekening. Geldige meldingen worden snel afgehandeld, en iedereen van wie materiaal is verwijderd, kan een tegenmelding (counter-notice) naar hetzelfde adres sturen.
