"""The README in every language the project speaks.

    python3 scripts/readme/gen.py

Renders docs/README.<code>.md for every lang_<code>.py beside this file,
and writes the language line under the English README's download button.
The frame, badges and attribution live here once; each lang_*.py holds one language's
words for it. When the English README changes, change the frame and the
words here, then render again, rather than editing twenty files by hand.
The English README stays the one kept current; every translation says so
at its top, with the date it was made.
"""
import glob, importlib.util, os, re
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
LANGS = {}
for f in sorted(glob.glob(os.path.join(HERE, "lang_*.py"))):
    spec = importlib.util.spec_from_file_location(os.path.basename(f)[:-3], f)
    m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
    LANGS[m.CODE] = m.L

# The order of the language line, after English. It lists the same languages
# the app ships (src/crates/pdh-cut/locales), one README for each.
ORDER = ["de","es","fr","it","nl","pl","pt-BR","ru","uk","tr","az","hr","hu","id","vi","th","ja","ko","zh-Hans","zh-TW","ar","he","fa","hi","ur","bn"]

def language_line(current):
    parts = []
    for code in ["en"] + ORDER:
        if code == "en":
            name, flag = "English", "🇬🇧"
            link = "README.md" if current == "en" else "../README.md"
        else:
            if code not in LANGS: continue
            name, flag = LANGS[code]["name"], LANGS[code]["flag"]
            link = f"docs/README.{code}.md" if current == "en" else f"README.{code}.md"
        label = f"{flag} {name}"
        parts.append(f"**{label}**" if code == current else f"[{label}]({link})")
    return " · ".join(parts)

HEAD = """<p align="center">
  <img src="../assets/brand/pdh-cut-logo.svg" alt="PDH Cut" width="100" />
</p>

<h1 align="center">PDH Cut</h1>
<h3 align="center">{tagline}</h3>

<div align="center">

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/github/downloads/phamduchieu3112/pdh-cut/total?style=flat&logo=github&logoColor=F8F8F8&label=Downloads&labelColor=212123&color=0568FD" alt="Total Downloads" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/phamduchieu3112/pdh-cut/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build Status" /></a>
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases"><img src="https://img.shields.io/badge/Version-0.2.13-0568FD?style=flat&logo=semver&logoColor=F8F8F8&labelColor=212123" alt="PDH Cut Version 0.2.13" /></a>
  <a href="{license}"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
</p>

<p align="center">
  <a href="https://github.com/phamduchieu3112/pdh-cut/releases">{download_h}</a> · <a href="https://phamduchieu.site">{website}</a>
</p>

{languages}

{note}</div>


## {about_h}

{about1}

{about2}

**{good_for}** {good_for_list}

**{machines}** {machines_text}

## {highlights_h}

{highlights}

## {download_h}

{two_ways}

1. **[{website}](https://phamduchieu.site)**
2. **[GitHub Releases](https://github.com/phamduchieu3112/pdh-cut/releases)** {releases_text}

{beta}

**{platforms}**

- ✅ **Windows** · {win}
- ✅ **macOS** · {mac}
- ✅ **Linux** · {linux}

{legend}

{sysreq}

**[Code signing policy](../CODE_SIGNING.md)**

## {contribute_h}

> [!IMPORTANT]
> {contrib1}
>
> {contrib2}

## {credits_h}

{credit}

[AGPL-3.0-or-later](../LICENSE) · [Third-party notices](../THIRD_PARTY_NOTICES.md)

## DMCA

{dmca_text}
"""

def render(code):
    L = LANGS[code]
    highlights = "\n".join(f"- {h}" for h in L["highlights"])
    note = f"> {L['note']}\n\n"
    L = {"credits_h": "Credits & License", "credit": 'PDH Cut is maintained by Pham Duc Hieu (<https://github.com/phamduchieu3112/pdh-cut>), based on Concat by Jareer Abdullah, licensed under AGPL-3.0-or-later.', **L}
    return HEAD.format(languages=language_line(code), license="../LICENSE", note=note, highlights=highlights, **{k: v for k, v in L.items() if k not in ("highlights", "note")})

if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "docs"), exist_ok=True)
    assert set(ORDER) == set(LANGS), f"ORDER and lang_*.py disagree: {sorted(set(ORDER) ^ set(LANGS))}"
    for code in LANGS:
        out = os.path.join(ROOT, "docs", f"README.{code}.md")
        text = render(code)
        with open(out, "w", encoding="utf-8", newline="\n") as output:
            output.write(text)
        print("wrote", out, len(text))
    # the English README: the language line under the download button
    p = os.path.join(ROOT, "README.md")
    with open(p, encoding="utf-8") as source:
        s = source.read()
    s, replaced = re.subn(r"^\*\*🇬🇧 English\*\* .*?$", language_line("en"), s, flags=re.M)
    assert replaced == 1, "expected one language line in the English README"
    with open(p, "w", encoding="utf-8", newline="\n") as output:
        output.write(s)
    print("updated README.md")
