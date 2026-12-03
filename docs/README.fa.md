<p align="center">
  <img src="../assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">ویرایشگر ویدیوی رایگان، متن‌باز و چندسکویی.</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.13-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.13" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">دانلود</a> · <a href="https://phamduchieu.site">وب‌سایت</a>
</p>

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · **🇮🇷 فارسی** · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> ترجمه‌شده از README انگلیسی در ۱۱ اکتبر ۲۰۲۶. نسخهٔ انگلیسی همان نسخه‌ای است که به‌روز نگه داشته می‌شود.

</div>


## دربارهٔ PDH Cut

PDH Cut یک ویرایشگر ویدیوی رایگان و متن‌باز برای macOS، Windows، Linux است. هر آنچه بیشتر تدوین‌ها لازم دارند را پوشش می‌دهد: زیرنویس خودکار، تبدیل متن به گفتار، حذف پس‌زمینه، انیمیشن با فریم‌های کلیدی، جلوه‌ها و عنوان‌ها، برش چندتراکی، خروجی 4K. و بدون هیچ دامی: بدون واترمارک، بدون حساب کاربری، بدون اشتراک، بدون بارگذاری.

همه‌چیز به‌صورت محلی روی یک موتور بومی Rust با ترکیب‌کنندهٔ GPU اجرا می‌شود. نصب کنید، فیلم‌ها را بیندازید، برش بزنید. مدل‌های هوش مصنوعی برای زیرنویس، صدا و برش پس‌زمینه یک بار از تنظیمات دانلود می‌شوند و بعد از آن آفلاین کار می‌کنند. فیلم‌های شما هرگز از دیسکتان خارج نمی‌شوند.

**مناسب برای:** TikTok، Reels و Shorts، ویدیوهای YouTube، آموزش‌ها و ضبط صفحه، کلیپ‌های پادکست، میم‌ها.

**برای ماشین‌ها هم:** یک API به‌صورت JSON-RPC، تا اسکریپت‌ها و عامل‌های هوش مصنوعی هم بتوانند با آن ویدیو برش بزنند.

## نکات برجسته

- 🚫 **بدون واترمارک. بدون حساب کاربری. بدون دیوار پرداخت.** هرگز.
- 🔒 **۱۰۰ ٪ محلی.** هیچ‌چیز بارگذاری نمی‌شود. آفلاین کار می‌کند.
- 💬 **زیرنویس خودکار.** Whisper محلی. اندازهٔ مدل را انتخاب کنید و زیرنویس‌های سبک‌دار را روی خط زمان بگیرید.
- 🗣️ **تبدیل متن به گفتار + شبیه‌سازی صدا.** صداهای محلی رایگان، یا هر صدایی از چند ثانیه ضبط.
- 🧍 **حذف پس‌زمینه.** افراد، اشیا، یا خودتان ماسک را نقاشی کنید.
- 🎞️ **فریم‌های کلیدی.** موقعیت، مقیاس، چرخش، شفافیت، بلندی صدا، پارامترهای جلوه‌ها. ویرایشگر منحنی داخلی.
- ✨ **۱۰۰ جلوه، فیلتر و گذار.** رندر با GPU، زنده در پیش‌نمایش.
- ✂️ **برش سریع.** تقسیم، تریم، ریپل، ادغام، فریز فریم، سرعت. خط زمان مغناطیسی اگر بخواهید.
- 🎚️ **چندتراکی، چند خط زمان.** چند تدوین در یک پروژه. حالت‌های ترکیب، کراپ، وارونه‌سازی.
- 📝 **عنوان‌ها.** فونت، خط دور، سایه، صفحهٔ پس‌زمینه. پیش‌تنظیم‌هایی برای شروع.
- 🎙️ **پاک‌سازی صدا با یک کلید.** حذف نویز، تقویت صدا، یکنواخت‌سازی بلندی. به‌علاوهٔ سنجاب، ربات، تلفن و دوستان.
- 📤 **خروجی.** H.264، HEVC، AV1. تا 4K 60، رنگ ۱۰ بیتی.
- 🦀 **موتور بومی Rust.** ترکیب‌کنندهٔ GPU، پراکسی، رمزگشایی سخت‌افزاری. 4K روان جلو و عقب می‌رود.
- 🤖 **اسکریپت‌پذیر.** یک API به‌صورت JSON-RPC که اسکریپت‌ها و عامل‌های هوش مصنوعی می‌توانند با آن ویدیو برش بزنند. ساختن از کد منبع، یک ابزار خط فرمان را هم اضافه می‌کند.
- 🖥️ **macOS، Windows، Linux.** ۲۷ زبان. همان برنامه، همان فایل‌های پروژه.

## دانلود

دو راه ورود:

1. **[وب‌سایت](https://phamduchieu.site)**
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** همهٔ نسخه‌ها را برای همهٔ سکوها دارد، با نصب‌کننده‌ها، بسته‌ها و چک‌سام‌ها. برای وقتی که می‌خواهید خودتان انتخاب کنید.

PDH Cut در مرحلهٔ **بتا** است: کار می‌کند و هنوز لبه‌های تیزی دارد. وقتی یکی را پیدا کردید [بگویید](https://github.com/phamduchieu3112/pdh-cut/issues).

**سکوها**

- ✅ **Windows** · x86_64. یک نصب‌کننده و یک `.msi`. اگر SmartScreen یک نسخهٔ امضانشده را متوقف کرد: **More info** › **Run anyway**
- ✅ **macOS** · Intel و Apple Silicon. اگر macOS از باز کردن نسخهٔ امضانشده خودداری کرد: `xattr -dr com.apple.quarantine /Applications/PDH\ Cut.app`
- ✅ **Linux** · x86_64 و ARM. ‏`.deb`، `.rpm`، `.AppImage` و یک بستهٔ Arch.

✅ پشتیبانی‌شده · 🚧 در دست کار · 🧪 در انتظار آزمایش

**نیازمندی‌های سیستم** و اندازهٔ مدل‌های اختیاری در [وب‌سایت](../README.md#build-from-source) آمده است.

**[Code signing policy](../CODE_SIGNING.md)**

## چطور مشارکت کنیم

> [!IMPORTANT]
> بهترین راه مشارکت این است که نسخه‌ای از صفحهٔ [Releases](https://github.com/phamduchieu3112/pdh-cut/releases) بگیرید و از آن استفاده کنید: پیدا کنید کجا خراب می‌شود و بگویید کجا می‌تواند بهتر باشد.
>
> آمادهٔ کدنویسی هستید؟ [CONTRIBUTING.md](../CONTRIBUTING.md) راه‌اندازی، چیدمان درخت، بررسی‌هایی که باید اجرا شوند و نحوهٔ مجوزدهی مشارکت‌ها را پوشش می‌دهد. PDH Cut را از یک اسکریپت، سرویس یا عامل هدایت می‌کنید؟ [مستندات توسعه‌دهندگان](../src/README.md#driving-pdh-cut-without-the-window) API و روش انتقال PDH Cut را پوشش می‌دهد: JSON-RPC.

## Credits & License

PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.

[AGPL-3.0-or-later](../LICENSE) · [Third-party notices](../THIRD_PARTY_NOTICES.md)

## DMCA

اگر فکر می‌کنید چیزی در این مخزن، نسخه‌های منتشرشدهٔ آن، یا بسته یا مدلی که توزیع می‌کند حق نشر شما را نقض می‌کند، به [phamduchieu.robotics@gmail.com](mailto:phamduchieu.robotics@gmail.com) ایمیل بزنید و این موارد را بفرستید: شرحی از اثری که مالک آن هستید، پیوندی به جایی که محتوای ناقض در اینجا آمده است، اطلاعات تماس خود، بیانیه‌ای مبنی بر اینکه با حسن نیت باور دارید این استفاده از سوی شما، نمایندهٔ شما یا قانون مجاز نشده است، و بیانیه‌ای، با پذیرش مجازات شهادت دروغ، مبنی بر اینکه اعلان دقیق است و شما مالک هستید یا مجازید از طرف مالک اقدام کنید، با امضای دستی یا الکترونیکی شما. به اعلان‌های معتبر به‌سرعت رسیدگی می‌شود و هر کسی که محتوایش حذف شود می‌تواند اعلان متقابل را به همین نشانی بفرستد.
