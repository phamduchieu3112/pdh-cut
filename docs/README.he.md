<p align="center">
  <img src="../assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">עורך הווידאו החינמי, בקוד פתוח וחוצה פלטפורמות.</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.15-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.15" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">הורדה</a> · <a href="https://phamduchieu.site">האתר</a>
</p>

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · **🇮🇱 עברית** · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> תורגם מה-README האנגלי ב-11 באוקטובר 2026. הגרסה האנגלית היא זו שמתעדכנת.

</div>


## אודות

PDH Cut הוא עורך וידאו חינמי בקוד פתוח עבור macOS, Windows ו-Linux. יש בו את מה שרוב העריכות צריכות: כתוביות אוטומטיות, טקסט לדיבור, הסרת רקע, אנימציית פריימי מפתח, אפקטים וכותרות, עריכה מרובת רצועות, ייצוא ב-4K. ובלי שום מלכודות: בלי סימן מים, בלי חשבון, בלי מנוי, בלי העלאה.

הכול רץ מקומית על מנוע Rust נייטיב עם קומפוזיטור GPU. מתקינים, גוררים חומר, חותכים. מודלי ה-AI לכתוביות, לקולות ולחיתוך רקע יורדים פעם אחת מההגדרות ואחר כך עובדים במצב לא מקוון. החומר שלכם לעולם לא עוזב את הדיסק.

**מתאים ל:** TikTok, Reels ו-Shorts, סרטוני YouTube, מדריכים והקלטות מסך, קטעי פודקאסט, ממים.

**וגם למכונות:** API של JSON-RPC, כך שגם סקריפטים וסוכני AI יכולים לערוך איתו וידאו.

## עיקרי הדברים

- 🚫 **בלי סימני מים. בלי חשבון. בלי חומת תשלום.** לעולם.
- 🔒 **100 % מקומי.** שום דבר לא עולה. עובד בלי אינטרנט.
- 💬 **כתוביות אוטומטיות.** Whisper מקומי. בוחרים גודל מודל ומקבלים כתוביות מעוצבות על ציר הזמן.
- 🗣️ **טקסט לדיבור + שיבוט קול.** קולות מקומיים בחינם, או כל קול מתוך כמה שניות של הקלטה.
- 🧍 **הסרת רקע.** אנשים, עצמים, או ציירו את המסכה בעצמכם.
- 🎞️ **פריימי מפתח.** מיקום, קנה מידה, סיבוב, אטימות, עוצמה, פרמטרים של אפקטים. עורך עקומות מובנה.
- ✨ **100 אפקטים, פילטרים ומעברים.** מרונדרים ב-GPU, חיים בתצוגה המקדימה.
- ✂️ **חותכים מהר.** פיצול, קיצוץ, ripple, מיזוג, הקפאת פריים, מהירות. ציר זמן מגנטי אם רוצים.
- 🎚️ **רב-רצועתי, רב-ציר זמן.** כמה עריכות בפרויקט אחד. מצבי מיזוג, חיתוך, היפוכים.
- 📝 **כותרות.** גופנים, קו מתאר, צל, לוח רקע. הגדרות מוכנות להתחיל מהן.
- 🎙️ **ניקוי קול במתג אחד.** הפחתת רעש, חיזוק הקול, איזון עוצמה. ועוד סנאי, רובוט, טלפון וחברים.
- 📤 **ייצוא.** H.264, HEVC, AV1. עד 4K 60, צבע 10 ביט.
- 🦀 **מנוע Rust נייטיב.** קומפוזיטור GPU, פרוקסי, פענוח חומרה. 4K נגלל חלק.
- 🤖 **ניתן לתסריט.** API של JSON-RPC שאיתו סקריפטים וסוכני AI יכולים לערוך וידאו. בנייה מקוד המקור מוסיפה כלי שורת פקודה.
- 🖥️ **macOS, Windows, Linux.** 27 שפות. אותה אפליקציה, אותם קובצי פרויקט.

## הורדה

שתי דרכים פנימה:

1. **[האתר](https://phamduchieu.site)**
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** מכיל כל גרסה לכל פלטפורמה, עם מתקינים, חבילות וסכומי ביקורת. למקרה שתרצו לבחור בעצמכם.

PDH Cut נמצא ב**בטא**: הוא עובד, ועדיין יש לו קצוות. [ספרו](https://github.com/phamduchieu3112/pdh-cut/issues) כשתמצאו אחד.

**פלטפורמות**

- ✅ **Windows** · x86_64. תוכנית התקנה ו-`.msi`. אם SmartScreen עוצר גרסה לא חתומה: **מידע נוסף** › **הפעל בכל זאת**
- ✅ **macOS** · Intel ו-Apple Silicon. אם macOS מסרב לפתוח גרסה לא חתומה: `xattr -dr com.apple.quarantine /Applications/PDH\ Cut.app`
- ✅ **Linux** · x86_64 ו-ARM. ‏`.deb`, ‏`.rpm`, ‏`.AppImage` וחבילת Arch.

✅ נתמך · 🚧 בעבודה · 🧪 טרם נבדק

**דרישות המערכת** וגודלי המודלים האופציונליים נמצאים [באתר](../README.md#build-from-source).

**[Code signing policy](../CODE_SIGNING.md)**

## איך לתרום

> [!IMPORTANT]
> הדרך הטובה ביותר לתרום היא לקחת גרסה מעמוד ה-[Releases](https://github.com/phamduchieu3112/pdh-cut/releases) ולהשתמש בה: למצוא איפה היא נשברת, ולומר איפה היא יכולה להיות טובה יותר.
>
> מוכנים לכתוב קוד? [CONTRIBUTING.md](../CONTRIBUTING.md) מכסה את ההתקנה, מבנה העץ, הבדיקות שצריך להריץ ואת רישוי התרומות. מפעילים את PDH Cut מסקריפט, משירות או מסוכן? [תיעוד המפתחים](../src/README.md#driving-pdh-cut-without-the-window) מכסה את ה-API של PDH Cut ואת ערוץ התעבורה שלו: JSON-RPC.

## Credits & License

PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.

[AGPL-3.0-or-later](../LICENSE) · [Third-party notices](../THIRD_PARTY_NOTICES.md)

## DMCA

אם אתם סבורים שמשהו במאגר הזה, בגרסאות שלו, או בחבילה או במודל שהוא מפיץ מפר את זכויות היוצרים שלכם, כתבו ל-[phamduchieu.robotics@gmail.com](mailto:phamduchieu.robotics@gmail.com) וצרפו: תיאור של היצירה שבבעלותכם; קישור למקום שבו החומר המפר מופיע כאן; פרטי התקשרות; הצהרה שאתם סבורים בתום לב שהשימוש אינו מורשה על ידיכם, על ידי מי שפועל מטעמכם או על פי דין; והצהרה, בכפוף לעונש על עדות שקר, שההודעה מדויקת ושאתם בעלי הזכויות או מוסמכים לפעול בשמם, חתומה בחתימתכם הידנית או האלקטרונית. הודעות תקפות מטופלות בהקדם, וכל מי שחומר שלו הוסר רשאי לשלוח הודעה נגדית לאותה כתובת.
