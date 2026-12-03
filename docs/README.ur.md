<p align="center">
  <img src="../assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">مفت، اوپن سورس اور کراس پلیٹ فارم ویڈیو ایڈیٹر۔</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.13-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.13" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">ڈاؤن لوڈ</a> · <a href="https://phamduchieu.site">ویب سائٹ</a>
</p>

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · **🇵🇰 اردو** · [🇧🇩 বাংলা](README.bn.md)

> 28 اکتوبر 2026 کو انگریزی README سے ترجمہ کیا گیا۔ انگریزی نسخہ ہی تازہ رکھا جاتا ہے۔

</div>


## تعارف

PDH Cut ایک مفت، اوپن سورس ویڈیو ایڈیٹر ہے، macOS، Windows، Linux اور کے لیے۔ زیادہ تر ایڈٹس کو جو چاہیے وہ سب اس میں ہے: خودکار کیپشن، متن سے آواز، پس منظر ہٹانا، کی فریم اینیمیشن، ایفیکٹس اور ٹائٹل، ملٹی ٹریک کٹنگ، 4K ایکسپورٹ۔ اور کسی چالاکی کے بغیر: نہ واٹر مارک، نہ اکاؤنٹ، نہ سبسکرپشن، نہ اپ لوڈ۔

سب کچھ GPU کمپوزیٹر والے نیٹو Rust انجن پر مقامی طور پر چلتا ہے۔ انسٹال کریں، فوٹیج ڈالیں، کاٹیں۔ کیپشن، آوازوں اور کٹ آؤٹ کے AI ماڈل سیٹنگز سے ایک بار ڈاؤن لوڈ ہوتے ہیں اور اس کے بعد آف لائن کام کرتے ہیں۔ آپ کی فوٹیج کبھی آپ کی ڈسک سے باہر نہیں جاتی۔

**ان کے لیے موزوں:** TikTok، Reels اور Shorts، YouTube ویڈیوز، ٹیوٹوریل اور اسکرین ریکارڈنگ، پوڈکاسٹ کلپس، میمز۔

**مشینوں کے لیے بھی:** AI ایجنٹس کے لیے بلٹ ان MCP سرور (`pdh-cut --mcp`، [سیٹ اپ](MCP.md)) اور اسکرپٹس کے لیے ایک JSON-RPC API، تاکہ وہ بھی اس سے ویڈیو کاٹ سکیں۔

## نمایاں خصوصیات

- 🚫 **نہ واٹر مارک۔ نہ اکاؤنٹ۔ نہ پے وال۔** کبھی نہیں۔
- 🔒 **100 % مقامی۔** کچھ اپ لوڈ نہیں ہوتا۔ آف لائن کام کرتا ہے۔
- 💬 **خودکار کیپشن۔** مقامی Whisper۔ ماڈل کا سائز چنیں، ٹائم لائن پر اسٹائل شدہ کیپشن پائیں۔
- 🗣️ **متن سے آواز + آواز کی نقل۔** مفت مقامی آوازیں، یا چند سیکنڈ کی ریکارڈنگ سے کوئی بھی آواز۔
- 🧍 **پس منظر ہٹانا۔** لوگ، اشیا، یا ماسک خود پینٹ کریں۔
- 🎞️ **کی فریمز۔** پوزیشن، اسکیل، گردش، شفافیت، والیوم، ایفیکٹ پیرامیٹرز۔ کرو ایڈیٹر شامل۔
- ✨ **100 ایفیکٹس، فلٹرز اور ٹرانزیشنز۔** GPU سے رینڈر، پری ویو میں لائیو۔
- ✂️ **تیزی سے کاٹیں۔** اسپلٹ، ٹرم، رِپل، مرج، فریز فریم، اسپیڈ۔ چاہیں تو مقناطیسی ٹائم لائن۔
- 🎚️ **ملٹی ٹریک، ملٹی ٹائم لائن۔** اوورلیز اور پکچر ان پکچر: جتنی ٹریکس چاہیں، ویڈیو، تصاویر اور ٹائٹل ایک دوسرے پر رکھیں۔ ایک پراجیکٹ میں کئی کٹس۔ بلینڈ موڈز (اسکرین، ایڈ، ملٹی پلائی…)، کراپ، فلپس۔
- 📝 **ٹائٹل۔** فونٹس، اسٹروک، سایہ، پس منظر پلیٹ۔ شروعات کے لیے پری سیٹس۔
- 🎙️ **ایک سوئچ سے آواز کی صفائی۔** شور ہٹائیں، آواز نکھاریں، لاؤڈنیس برابر کریں۔ ساتھ میں چپمنک، روبوٹ، ٹیلی فون وغیرہ۔
- 📤 **ایکسپورٹ۔** H.264، HEVC، AV1۔ 4K 60 تک، 10 بٹ رنگ۔
- 🦀 **نیٹو Rust انجن۔** GPU کمپوزیٹر، پراکسیز، ہارڈویئر ڈی کوڈ۔ 4K آسانی سے اسکرب ہوتا ہے۔
- 🤖 **اسکرپٹ کے قابل۔** بلٹ ان MCP سرور، جس سے Claude اور دوسرے AI ایجنٹس اس سے ایڈٹ کر سکتے ہیں ([ایک لائن میں سیٹ اپ](MCP.md))، اور اسکرپٹس کے لیے ایک JSON-RPC API۔ سورس سے بلڈ کرنے پر ایک کمانڈ لائن ٹول بھی ملتا ہے۔
- 🖥️ **macOS، Windows، Linux۔** 27 زبانیں۔ وہی ایپ، وہی پراجیکٹ فائلیں۔

## ڈاؤن لوڈ

دو راستے:

1. **[ویب سائٹ](https://phamduchieu.site)**
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** پر ہر پلیٹ فارم کی ہر بلڈ ہے، انسٹالرز، پیکجز اور چیک سمز کے ساتھ۔ جب آپ خود چننا چاہیں۔

PDH Cut **بیٹا** میں ہے: یہ کام کرتا ہے، اور ابھی اس میں کچھ کھردرا پن ہے۔ کوئی ملے تو [بتائیں](https://github.com/phamduchieu3112/pdh-cut/issues)۔

**پلیٹ فارمز**

- ✅ **Windows** · x86_64 ۔ ایک سیٹ اپ اور ایک `.msi`۔ اگر SmartScreen غیر دستخط شدہ بلڈ روکے: **More info** › **Run anyway**
- ✅ **macOS** · Intel اور Apple Silicon۔ اگر macOS غیر دستخط شدہ بلڈ کھولنے سے انکار کرے: `xattr -dr com.apple.quarantine /Applications/PDH\ Cut.app`
- ✅ **Linux** · x86_64 اور ARM۔ ‏`.deb`، `.rpm`، `.AppImage` اور ایک Arch پیکج۔

✅ معاون · 🚧 کام جاری · 🧪 آزمائش باقی

**سسٹم کی ضروریات** اور اختیاری ماڈلز کے سائز [ویب سائٹ](../README.md#build-from-source) پر ہیں۔

**[Code signing policy](../CODE_SIGNING.md)**

## حصہ کیسے ڈالیں

> [!IMPORTANT]
> حصہ ڈالنے کا بہترین طریقہ یہ ہے کہ [Releases](https://github.com/phamduchieu3112/pdh-cut/releases) صفحے سے ایک بلڈ لیں اور اسے استعمال کریں: معلوم کریں کہاں ٹوٹتا ہے، اور بتائیں کہاں بہتر ہو سکتا ہے۔
>
> کوڈ لکھنے کو تیار ہیں؟ [CONTRIBUTING.md](../CONTRIBUTING.md) میں سیٹ اپ، ٹری کی ترتیب، چلائی جانے والی جانچیں اور شراکتوں کے لائسنس کی تفصیل ہے۔ کسی اسکرپٹ، سروس یا ایجنٹ سے PDH Cut چلا رہے ہیں؟ [ڈویلپر دستاویزات](../src/README.md#driving-pdh-cut-without-the-window) میں PDH Cut API اور اس کا ٹرانسپورٹ ہے: JSON-RPC۔

## Credits & License

PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.

[AGPL-3.0-or-later](../LICENSE) · [Third-party notices](../THIRD_PARTY_NOTICES.md)

## DMCA

اگر آپ سمجھتے ہیں کہ اس ریپوزٹری، اس کی ریلیزز، یا اس کے تقسیم کردہ کسی پیکیج یا ماڈل میں کوئی چیز آپ کے کاپی رائٹ کی خلاف ورزی کرتی ہے، تو [phamduchieu.robotics@gmail.com](mailto:phamduchieu.robotics@gmail.com) پر ای میل کریں اور اس میں یہ شامل کریں: اس تخلیق کی تفصیل جس کے آپ مالک ہیں، اس جگہ کا لنک جہاں خلاف ورزی کرنے والا مواد یہاں موجود ہے، آپ کی رابطے کی تفصیلات، یہ بیان کہ آپ نیک نیتی سے سمجھتے ہیں کہ اس استعمال کی اجازت نہ آپ نے، نہ آپ کے ایجنٹ نے اور نہ قانون نے دی ہے، اور جھوٹی گواہی کی سزا کے تحت یہ بیان کہ نوٹس درست ہے اور آپ مالک ہیں یا مالک کی جانب سے کارروائی کے مجاز ہیں، جس پر آپ کے ہاتھ کے یا الیکٹرانک دستخط ہوں۔ درست نوٹسوں پر فوری کارروائی کی جاتی ہے، اور جس کسی کا مواد ہٹایا جائے وہ اسی پتے پر جوابی نوٹس بھیج سکتا ہے۔
