<p align="center">
  <img src="../assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">Ingyenes, nyílt forráskódú videovágó minden platformra.</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.15-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.15" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">Letöltés</a> · <a href="https://phamduchieu.site">A weboldal</a>
</p>

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · **🇭🇺 Magyar** · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> Az angol README-ből fordítva 2026. november 19-én. Az angol változat az, amelyet naprakészen tartunk.

</div>


## A projektről

A PDH Cut ingyenes, nyílt forráskódú videovágó macOS-re, Windowsra és Linuxra. Lefedi, amire a legtöbb vágáshoz szükség van: automatikus feliratok, hangleválasztás, szövegfelolvasás, háttér-eltávolítás, animációk és kulcskockák, effektek és címek, többsávos vágás, 4K-s exportálás. Nincs apró betű: nincs vízjel, nincs fiók, nincs előfizetés, nincs feltöltés.

Minden helyben fut, egy natív Rust motoron, GPU-s kompozitorral. Telepítsd, húzd be a felvételeket, vágj. A feliratokhoz, hangokhoz és kivágáshoz használt MI-modellek egyszer töltődnek le a Beállításokból, utána offline működnek. A felvételeid sosem hagyják el a lemezedet.

**Jó ehhez:** TikTok, Reels és Shorts, YouTube-videók, oktatóanyagok és képernyőfelvételek, podcastrészletek, mémek.

**És gépeknek is:** JSON-RPC API, így szkriptek és MI-ügynökök is vághatnak vele videót.

## Kiemelt funkciók

- 🚫 **Nincs vízjel. Nincs fiók. Nincs fizetés.** Soha.
- 🔒 **100%-ban helyi.** Semmi nem töltődik fel, a MI sem. Offline is működik.
- 💬 **Automatikus feliratok.** Azon a nyelven, amelyen beszélsz, a saját gépeden készülnek, formázva, egyenesen az idővonalra.
- 🎤 **Hangleválasztás.** Emeld ki a hangot a zenéből vagy a zajból, vagy vedd ki belőle, mindegyik részt a saját szintjén.
- 🗣️ **Szövegfelolvasás + hangklónozás.** Ingyenes helyi hang, vagy bármilyen hang néhány másodpercnyi felvételből. Asztali gépen.
- 🧍 **Háttér-eltávolítás, chroma key és maszkok.** A személyeket és tárgyakat kivágja helyetted, a zöld háttér magától kulcsolódik, és minden klipen maszkok halma lehet, mindegyik saját móddal és kulcskockákkal.
- 🌀 **Be-, Ki- és Ismétlés-animációk.** Klipekhez, képekhez, címekhez és alakzatokhoz. Mindegyik lejátszódik a kártyáján, mielőtt kiválasztod.
- ✨ **Több mint 100 effekt, szűrő és áttűnés, 25 hangeffekt.** Filmes megjelenések, rázkódások és becsapódások, retró, törlések, mind élőben az előnézetben. Az áttűnés is klip, amelyet ugyanúgy mozgatsz és vágsz, mint bármelyik másikat.
- 🎞️ **Kulcskockák.** Pozíció, méretarány, méret, forgatás, átlátszatlanság, hangerő, effektparaméterek. Beépített görbeszerkesztő.
- 🏃 **Sebességrámpák és -görbék.** Állandó vagy rajzolt, lágy vagy egyenes. Kimerevítés és visszafelé lejátszás.
- 🪄 **Feljavítás és stabilizálás.** Állítsd helyre a homályos vagy régi felvételeket, akár 2K-ig. Nyugtass meg egy remegő snittet.
- ✂️ **Gyors vágás, pontos vágás.** Vágás, megvágás, ripple, egyesítés, összekapcsolt feliratok és rétegek, mágneses idővonal, ha szeretnéd. Minden vágás képkockára esik, ugyanúgy az előnézetben és az exportban.
- 🎚️ **Több sáv, több idővonal.** Videót, állóképeket, címeket és alakzatokat halmozhatsz annyi sávra, amennyire csak szeretnéd. Több vágás egy projektben. Keverési módok, körbevágás, tükrözés.
- 📝 **Címek és alakzatok.** Betűtípusok, körvonal, árnyék, háttérdobozok, színes emojik, és sablonok arab, kínai, hindi, thai és további nyolc nyelvhez. Alakzatok színátmenettel, csillagok, körvonalak és árnyékok.
- 🎙️ **Narráció és hangtisztítás egy kapcsolóval.** Vegyél fel hangot a vágásod fölé. Zajcsökkentés, hangjavítás, hangosság-normalizálás. Plusz mókus, robot, telefon és társaik.
- 📤 **Exportálás.** H.264, HEVC, AV1, a számítógéped saját kódolójával. Akár 4K 60, 10 bites szín.
- ⚡ **Gyors.** Beépített proxyk, így a 4K is akadásmentesen görgethető. A címek minden processzormagon rajzolódnak, és minden effekt kész, amint megnyílik az ablak.
- 🛟 **Bármilyen gépen tovább megy.** Ha a grafikus chip feladja, az előnézet akkor is rajzol tovább.
- 🤖 **Szkriptelhető.** JSON-RPC API, amellyel szkriptek és MI-ügynökök vághatnak videót. A forrásból fordított változat parancssori eszközt is ad.
- 🖥️ **macOS, Windows, Linux.** 27 nyelv. Ugyanaz az alkalmazás, ugyanazok a projektfájlok.

## Letöltés

Két út:

1. **[A weboldal](https://phamduchieu.site)**
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** minden platformra minden változatot tartalmaz, telepítőkkel, csomagokkal és ellenőrzőösszegekkel. Ha magad szeretnél választani.

A PDH Cut **béta**: működik, de még vannak durva szélei. [Szólj](https://github.com/phamduchieu3112/pdh-cut/issues), ha belefutsz egybe.

**Platformok**

- ✅ **Windows** · x86_64. Telepítő és `.msi`. Ha a SmartScreen megállít egy aláíratlan változatot: **További információ** › **Futtatás mindenképp**
- ✅ **macOS** · Intel és Apple Silicon. Ha a macOS nem hajlandó megnyitni egy aláíratlan változatot: `xattr -dr com.apple.quarantine /Applications/PDH\ Cut.app`
- ✅ **Linux** · x86_64 és ARM. `.deb`, `.rpm`, `.AppImage` és Arch-csomag.

✅ Támogatott · 🚧 Fejlesztés alatt · 🧪 Tesztelésre

A **rendszerkövetelmények** és az opcionális modellek mérete a [weboldalon](../README.md#build-from-source) található.

**[Code signing policy](../CODE_SIGNING.md)**

## Közreműködés

> [!IMPORTANT]
> A legjobb módja a közreműködésnek, ha letöltesz egy változatot a [Releases](https://github.com/phamduchieu3112/pdh-cut/releases) oldalról, és használod: megtalálod, hol törik el, és elmondod, hol lehetne jobb.
>
> Készen állsz kódot írni? A [CONTRIBUTING.md](../CONTRIBUTING.md) leírja a beállítást, a forrásfa felépítését, a futtatandó ellenőrzéseket és a hozzájárulások licencelését. Szkriptből, szolgáltatásból vagy ügynökből vezérled a PDH Cutot? A [fejlesztői dokumentáció](../src/README.md#driving-pdh-cut-without-the-window) bemutatja a PDH Cut API-t és átvitelét: JSON-RPC.

## Credits & License

PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.

[AGPL-3.0-or-later](../LICENSE) · [Third-party notices](../THIRD_PARTY_NOTICES.md)

## DMCA

Ha úgy gondolod, hogy valami ebben a tárolóban, a kiadásaiban vagy az általa terjesztett csomagban vagy modellben sérti a szerzői jogodat, írj e-mailt a [phamduchieu.robotics@gmail.com](mailto:phamduchieu.robotics@gmail.com) címre, amelyben leírod a tulajdonodban lévő művet, megadod a hivatkozást arra a helyre, ahol a kifogásolt anyag itt megjelenik, a kapcsolattartási adataidat, egy nyilatkozatot arról, hogy jóhiszeműen úgy véled, a felhasználást sem te, sem a képviselőd, sem a jogszabály nem engedélyezte, valamint egy hamis nyilatkozat esetén büntetőjogi felelősséged tudatában tett nyilatkozatot arról, hogy az értesítés pontos, és te vagy a jogtulajdonos, vagy jogosult vagy a nevében eljárni, a saját kezű vagy elektronikus aláírásoddal ellátva. Az érvényes értesítéseket haladéktalanul feldolgozzuk, és bárki, akinek az anyagát eltávolították, ugyanerre a címre küldhet ellenértesítést.
