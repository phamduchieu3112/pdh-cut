<p align="center">
  <img src="assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">The free, open-source, cross-platform video editor.</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.15-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.15" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">Download PDH Cut</a> · <a href="https://phamduchieu.site">Official website</a>
</p>

**🇬🇧 English** · [🇩🇪 Deutsch](docs/README.de.md) · [🇪🇸 Español](docs/README.es.md) · [🇫🇷 Français](docs/README.fr.md) · [🇮🇹 Italiano](docs/README.it.md) · [🇳🇱 Nederlands](docs/README.nl.md) · [🇵🇱 Polski](docs/README.pl.md) · [🇧🇷 Português (Brasil)](docs/README.pt-BR.md) · [🇷🇺 Русский](docs/README.ru.md) · [🇺🇦 Українська](docs/README.uk.md) · [🇹🇷 Türkçe](docs/README.tr.md) · [🇦🇿 Azərbaycanca](docs/README.az.md) · [🇭🇷 Hrvatski](docs/README.hr.md) · [🇭🇺 Magyar](docs/README.hu.md) · [🇮🇩 Bahasa Indonesia](docs/README.id.md) · [🇻🇳 Tiếng Việt](docs/README.vi.md) · [🇹🇭 ไทย](docs/README.th.md) · [🇯🇵 日本語](docs/README.ja.md) · [🇰🇷 한국어](docs/README.ko.md) · [🇨🇳 简体中文](docs/README.zh-Hans.md) · [🇹🇼 繁體中文](docs/README.zh-TW.md) · [🇸🇦 العربية](docs/README.ar.md) · [🇮🇱 עברית](docs/README.he.md) · [🇮🇷 فارسی](docs/README.fa.md) · [🇮🇳 हिन्दी](docs/README.hi.md) · [🇵🇰 اردو](docs/README.ur.md) · [🇧🇩 বাংলা](docs/README.bn.md)

</div>


## About

PDH Cut is a free, open-source video editor for macOS, Windows and Linux. It covers what most edits need: auto-captions, voice isolation, text-to-speech, background removal, animations and keyframes, effects and titles, multi-track cutting, 4K export. With none of the catches: no watermark, no account, no subscription, no upload.

Everything runs on your machine. Install it, drop in footage, cut. The AI models for captions, voices and cutout download once from Settings and work offline after that. Your footage never leaves your disk.

**Good for:** TikTok, Reels and Shorts, YouTube videos, tutorials and screen recordings, podcast clips, memes.

**Also for machines:** a built-in MCP server for AI agents (`pdh-cut --mcp`, [set up](docs/MCP.md)) and a JSON-RPC API for scripts, so they can cut video with it too.

## Highlights

- 🚫 **No watermarks. No account. No paywall.** Ever.
- 🔒 **100% local.** Nothing uploads, the AI included. Works offline.
- 💬 **Auto-captions.** In the language you speak, made on your machine, styled and on the timeline.
- 🎤 **Voice isolation.** Pull a voice out of its music or its noise, or take it out, each part at its own level.
- 🗣️ **Text-to-speech + voice cloning.** A free local voice, or any voice from a few seconds of a recording. On the desktop.
- 🧍 **Background removal, chroma key and masks.** People and objects cut out for you, a green screen that keys itself, and a stack of masks on every clip, each with its own mode and keyframes.
- 🌀 **In, Out and Loop animations.** For clips, pictures, titles and shapes. Every one plays on its card before you pick it.
- ✨ **100+ effects, filters and transitions, 25 sound effects.** Cinematic looks, shakes and impacts, retro, wipes, all live in the preview. A transition is a clip you move and trim like any other.
- 🎞️ **Keyframes.** Position, scale, size, rotation, opacity, volume, effect parameters. Curve editor built in.
- 🏃 **Speed ramps and curves.** Constant or drawn, smooth or straight. Freeze frames and reverse.
- 🪄 **Enhance and Stabilize.** Restore soft or old footage, up to 2K. Steady a shaky shot.
- ✂️ **Cut fast, cut exact.** Split, trim, ripple, merge, linked captions and overlays, a magnetic timeline if you want it. Every cut lands on the frame, the same in the preview and the export.
- 🎚️ **Multi-track, multi-timeline.** Stack video, stills, titles and shapes on as many tracks as you like. Several cuts in one project. Blend modes, crop, flips.
- 📝 **Titles and shapes.** Fonts, stroke, shadow, plates, colour emoji, and presets for Arabic, Chinese, Hindi, Thai and eight more languages. Shapes with gradients, stars, outlines and shadows.
- 🎙️ **Voiceover and one-switch voice cleanup.** Record over your cut. Denoise, enhance voice, level the loudness. Plus chipmunk, robot, telephone and friends.
- 📤 **Export.** H.264, HEVC, AV1, on your computer's own encoder. Up to 4K 60, 10-bit colour.
- ⚡ **Fast.** Proxies built in, so 4K scrubs smoothly. Titles paint on every core, and every effect is ready the moment the window opens.
- 🛟 **Keeps going on any machine.** When the graphics chip gives up, the preview keeps drawing.
- 🤖 **Scriptable.** An MCP server built in, so Claude and other AI agents can edit with it ([one line to set up](docs/MCP.md)), and a JSON-RPC API for scripts. A build from source adds a command-line tool.
- 🖥️ **macOS, Windows, Linux.** 27 languages. Same app, same project files.

## Download

Two ways in:

1. **[The website](https://phamduchieu.site)** is the official PDH Cut site.
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** has every build for every platform, with installers, packages and checksums. For when you want to pick.

PDH Cut is in **beta**: it works, and it still has edges. [Say so](https://github.com/phamduchieu3112/pdh-cut/issues) when you find one.

**Platforms**

- ✅ **Windows** · x86_64 (ARM builds are paused). A setup and an `.msi`. If SmartScreen stops an unsigned build: **More info** › **Run anyway**
- ✅ **macOS** · Intel and Apple silicon. If macOS refuses to open an unsigned build: `xattr -dr com.apple.quarantine "/Applications/PDH Cut.app"`
- ✅ **Linux** · x86_64 and ARM. `.deb`, `.rpm`, `.AppImage` and an Arch package.

✅ Supported · 🚧 Work in progress · 🧪 To be tested

See the [release notes](https://github.com/phamduchieu3112/pdh-cut/releases) for platform details.

**[Code signing policy](CODE_SIGNING.md)**: why the Windows builds are not signed yet, and what PDH Cut sends over the network (nothing you did not ask for).

## Build from source

You need Rust 1.95 or newer (see `rust-version` in `src/Cargo.toml`), the FFmpeg 7+ development libraries, cmake and a C++ compiler.

- **macOS:** `brew install ffmpeg`
- **Windows:** from [FFmpeg's Windows downloads](https://ffmpeg.org/download.html#build-windows), take BtbN's `win64-lgpl-shared` build (the one CI uses), unpack it and point `FFMPEG_DIR` at it
- **Linux:** use your distro's FFmpeg if it is version 7 or newer, otherwise use a BtbN `shared` build with `FFMPEG_DIR` like on Windows

Then:

```sh
cd src
cargo run -p pdh-cut          # the editor window
```

Other useful commands:

```sh
cargo build --profile app -p pdh-cut   # the shipping binary (fat LTO, stripped)
cargo test                            # run the test suite
cargo fmt --check && cargo clippy --all-targets -- -D warnings   # what CI checks
```

If you change text the interface shows, run `python3 scripts/locales.py` from the repo root so the string inventory stays in sync. Full details live in [CONTRIBUTING.md](CONTRIBUTING.md).

## How to Contribute

> [!IMPORTANT]
> The best way to contribute is to grab a build from the [Releases](https://github.com/phamduchieu3112/pdh-cut/releases) page and use it: find where it breaks, and say where it could be better.
>
> [CONTRIBUTING.md](CONTRIBUTING.md) covers setup, checks and contribution terms. [docs/MCP.md](docs/MCP.md) explains how to connect an agent or script. For project inquiries, [email Pham Duc Hieu](mailto:phamduchieu.robotics@gmail.com).

## Credits & License

PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.

See [LICENSE](LICENSE) for the license text and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party credits.

## DMCA

If you believe something in this repository, its releases, or a package or model it distributes infringes your copyright, email [phamduchieu.robotics@gmail.com](mailto:phamduchieu.robotics@gmail.com) with a description of the work you own, a link to where the infringing material appears here, your contact details, a statement that you believe in good faith the use is not authorised by you, your agent, or the law, and a statement, under penalty of perjury, that the notice is accurate and that you are the owner or authorised to act for the owner, signed with your physical or electronic signature; valid notices are acted on promptly, and anyone whose material is removed may send a counter-notice to the same address.
