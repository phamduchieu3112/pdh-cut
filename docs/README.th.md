<p align="center">
  <img src="../assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">โปรแกรมตัดต่อวิดีโอที่ฟรี โอเพนซอร์ส และใช้ได้ทุกแพลตฟอร์ม</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.14-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.14" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">ดาวน์โหลด</a> · <a href="https://phamduchieu.site">เว็บไซต์</a>
</p>

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · **🇹🇭 ไทย** · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> แปลจาก README ภาษาอังกฤษ ณ วันที่ 11 ตุลาคม 2026 ฉบับภาษาอังกฤษคือฉบับที่ได้รับการอัปเดตอยู่เสมอ

</div>


## เกี่ยวกับ PDH Cut

PDH Cut คือโปรแกรมตัดต่อวิดีโอที่ฟรีและเป็นโอเพนซอร์ส บน macOS, Windows, Linux ทำได้ครบในสิ่งที่งานตัดต่อส่วนใหญ่ต้องใช้ ทั้งคำบรรยายอัตโนมัติ แปลงข้อความเป็นเสียงพูด ลบพื้นหลัง แอนิเมชันคีย์เฟรม เอฟเฟกต์และไตเติล ตัดต่อหลายแทร็ก และส่งออก 4K โดยไม่มีข้อแม้ใด ๆ ไม่มีลายน้ำ ไม่ต้องมีบัญชี ไม่ต้องสมัครสมาชิก ไม่ต้องอัปโหลด

ทุกอย่างทำงานบนเครื่องของคุณเอง ด้วยเอนจิน Rust แบบเนทีฟพร้อมตัวคอมโพสิตบน GPU ติดตั้ง ลากฟุตเทจเข้ามา แล้วตัดได้เลย โมเดล AI สำหรับคำบรรยาย เสียงพูด และการตัดพื้นหลัง ดาวน์โหลดครั้งเดียวจากหน้าการตั้งค่า แล้วหลังจากนั้นก็ใช้งานแบบออฟไลน์ได้ ฟุตเทจของคุณไม่เคยออกจากดิสก์ของคุณ

**เหมาะสำหรับ:** TikTok, Reels และ Shorts, วิดีโอ YouTube, วิดีโอสอนและการบันทึกหน้าจอ, คลิปพอดแคสต์, มีม

**ใช้กับโปรแกรมอัตโนมัติได้ด้วย:** มี API แบบ JSON-RPC เพื่อให้สคริปต์และเอเจนต์ AI ใช้ตัดต่อวิดีโอได้เช่นกัน

## จุดเด่น

- 🚫 **ไม่มีลายน้ำ ไม่ต้องมีบัญชี ไม่มีส่วนที่ต้องจ่ายเงินเพื่อปลดล็อก** ตลอดไป
- 🔒 **ทำงานบนเครื่อง 100%** ไม่มีอะไรถูกอัปโหลด ใช้งานออฟไลน์ได้
- 💬 **คำบรรยายอัตโนมัติ** ใช้ Whisper บนเครื่อง เลือกขนาดโมเดล แล้วรับคำบรรยายพร้อมสไตล์บนไทม์ไลน์
- 🗣️ **แปลงข้อความเป็นเสียงพูด + โคลนเสียง** เสียงฟรีที่ทำงานบนเครื่อง หรือเสียงใดก็ได้จากการบันทึกเพียงไม่กี่วินาที
- 🧍 **ลบพื้นหลัง** คน วัตถุ หรือจะระบายมาสก์เองก็ได้
- 🎞️ **คีย์เฟรม** ตำแหน่ง สเกล การหมุน ความทึบ ระดับเสียง พารามิเตอร์ของเอฟเฟกต์ มีตัวแก้ไขเส้นโค้งในตัว
- ✨ **เอฟเฟกต์ ฟิลเตอร์ และทรานซิชัน 100 แบบ** เรนเดอร์ด้วย GPU เห็นผลสดในหน้าพรีวิว
- ✂️ **ตัดได้รวดเร็ว** แยกคลิป ทริม ripple รวมคลิป เฟรมค้าง ปรับความเร็ว และมีไทม์ไลน์แบบแม่เหล็กถ้าต้องการ
- 🎚️ **หลายแทร็ก หลายไทม์ไลน์** ตัดได้หลายเวอร์ชันในโปรเจกต์เดียว โหมดผสม ครอป พลิกภาพ
- 📝 **ไตเติล** ฟอนต์ เส้นขอบ เงา แผ่นพื้นหลัง พร้อมพรีเซ็ตให้เริ่มต้น
- 🎙️ **ปรับเสียงพูดให้สะอาดด้วยสวิตช์เดียว** ลดเสียงรบกวน ทำให้เสียงพูดชัดขึ้น ปรับระดับความดังให้เท่ากัน แถมเสียงชิปมังก์ หุ่นยนต์ โทรศัพท์ และอื่น ๆ อีกมาก
- 📤 **ส่งออก** H.264, HEVC, AV1 สูงสุด 4K 60 สี 10 บิต
- 🦀 **เอนจิน Rust แบบเนทีฟ** คอมโพสิตบน GPU, พร็อกซี, ถอดรหัสด้วยฮาร์ดแวร์ เลื่อนดูวิดีโอ 4K ได้ลื่นไหล
- 🤖 **สั่งงานด้วยสคริปต์ได้** มี API แบบ JSON-RPC ที่สคริปต์และเอเจนต์ AI ใช้ตัดต่อวิดีโอได้ ถ้าบิลด์จากซอร์สโค้ดจะได้เครื่องมือบรรทัดคำสั่งเพิ่มมาด้วย
- 🖥️ **macOS, Windows, Linux** 27 ภาษา แอปเดียวกัน ไฟล์โปรเจกต์เดียวกัน

## ดาวน์โหลด

มีสองช่องทาง:

1. **[เว็บไซต์](https://phamduchieu.site)**
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** มีทุกบิลด์สำหรับทุกแพลตฟอร์ม พร้อมตัวติดตั้ง แพ็กเกจ และเช็กซัม สำหรับตอนที่คุณอยากเลือกเอง

PDH Cut อยู่ในช่วง **เบต้า**: ใช้งานได้แล้ว แต่ยังมีจุดที่ไม่เรียบร้อยอยู่บ้าง เจอเมื่อไหร่ [บอกเราได้เลย](https://github.com/phamduchieu3112/pdh-cut/issues)

**แพลตฟอร์ม**

- ✅ **Windows** · x86_64  มีทั้งตัวติดตั้งแบบ setup และ `.msi` หาก SmartScreen บล็อกบิลด์ที่ไม่ได้ลงนาม: **More info** › **Run anyway**
- ✅ **macOS** · Intel และ Apple silicon หาก macOS ไม่ยอมเปิดบิลด์ที่ไม่ได้ลงนาม: `xattr -dr com.apple.quarantine /Applications/PDH\ Cut.app`
- ✅ **Linux** · x86_64 และ ARM มี `.deb`, `.rpm`, `.AppImage` และแพ็กเกจสำหรับ Arch

✅ รองรับ · 🚧 กำลังพัฒนา · 🧪 รอการทดสอบ

**ความต้องการของระบบ** และขนาดของโมเดลเสริมดูได้ที่[เว็บไซต์](../README.md#build-from-source)

**[Code signing policy](../CODE_SIGNING.md)**

## วิธีมีส่วนร่วม

> [!IMPORTANT]
> วิธีที่ดีที่สุดในการมีส่วนร่วม คือดาวน์โหลดบิลด์จากหน้า [Releases](https://github.com/phamduchieu3112/pdh-cut/releases) แล้วใช้งานจริง: หาว่าตรงไหนพัง และบอกว่าตรงไหนน่าจะดีขึ้นได้
>
> พร้อมเขียนโค้ดแล้วหรือยัง? [CONTRIBUTING.md](../CONTRIBUTING.md) อธิบายการตั้งค่า โครงสร้างของซอร์สโค้ด การตรวจสอบที่ต้องรัน และสัญญาอนุญาตของงานที่ส่งเข้ามา จะควบคุม PDH Cut จากสคริปต์ บริการ หรือเอเจนต์ใช่ไหม? [เอกสารสำหรับนักพัฒนา](../src/README.md#driving-pdh-cut-without-the-window) อธิบาย PDH Cut API และช่องทางรับส่งข้อมูลของมัน คือ JSON-RPC ส่วน [Discussion นี้](https://github.

## Credits & License

PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.

[AGPL-3.0-or-later](../LICENSE) · [Third-party notices](../THIRD_PARTY_NOTICES.md)

## DMCA

หากคุณเชื่อว่ามีสิ่งใดในรีโพสิทอรีนี้ ในรีลีสของรีโพสิทอรีนี้ หรือในแพ็กเกจหรือโมเดลที่รีโพสิทอรีนี้เผยแพร่ ละเมิดลิขสิทธิ์ของคุณ โปรดส่งอีเมลถึง [phamduchieu.robotics@gmail.com](mailto:phamduchieu.robotics@gmail.com) โดยระบุคำอธิบายผลงานที่คุณเป็นเจ้าของ ลิงก์ไปยังตำแหน่งที่เนื้อหาที่ละเมิดปรากฏอยู่ที่นี่ ข้อมูลติดต่อของคุณ ถ้อยแถลงว่าคุณเชื่อโดยสุจริตว่าการใช้งานดังกล่าวไม่ได้รับอนุญาตจากคุณ ตัวแทนของคุณ หรือกฎหมาย และถ้อยแถลงภายใต้บทลงโทษฐานให้การเท็จว่าการแจ้งนี้ถูกต้อง และคุณเป็นเจ้าของหรือได้รับมอบอำนาจให้ดำเนินการแทนเจ้าของ โดยลงลายมือชื่อจริงหรือลายมือชื่ออิเล็กทรอนิกส์ของคุณ การแจ้งที่ถูกต้องจะได้รับการดำเนินการโดยเร็ว และผู้ใดก็ตามที่เนื้อหาของตนถูกนำออก สามารถส่งการแจ้งโต้แย้ง (counter-notice) มายังที่อยู่เดียวกันได้
