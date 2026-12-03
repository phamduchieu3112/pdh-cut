# PDH Cut Engine

The video engine behind PDH Cut. Rust, no GC, no hidden control flow.

## Layout

| Crate | What it is | Dependencies |
|---|---|---|
| `pdh-cut-core` | Time, arena, frames, timeline model. The vocabulary every other crate speaks. | **none** (std only) |
| `pdh-cut-media` | Getting pixels and samples in and out of files. Links FFmpeg (libav*), and is the only crate that knows it exists. | `pdh-cut-core`, ffmpeg-the-third |
| `pdh-cut-doc` | The edit itself: the document model, every edit as a command checked before it is kept, undo, and the project file. | serde, serde_json |
| `pdh-cut-render` | Turning a timeline plus a timestamp into one finished frame. | `pdh-cut-core`, wgpu (optional) |
| `pdh-cut-effects` | Effect packages: manifests, WGSL shaders for pictures and FFmpeg chain templates for sound, the catalogue. Each built-in effect is a folder under `packages/`. | `pdh-cut-doc`, serde, toml |
| `pdh-cut-export` | Timeline to file: flatten, the frame-by-frame render loop, the paused monitor's true frame. | `pdh-cut-core`, `pdh-cut-media`, `pdh-cut-render`, `pdh-cut-doc`, `pdh-cut-effects` |
| `pdh-cut-api` | The PDH Cut API: JSON requests in, responses and events out. Projects, edits, media, the catalogue, templates, exports as jobs, frames. | `pdh-cut-host`, `pdh-cut-export`, `pdh-cut-effects`, `pdh-cut-doc` |
| `pdh-cut-server` | The API on a socket: JSON-RPC lines over TCP or a Unix socket. One dispatcher, many callers. | `pdh-cut-api` |
| `pdh-cut-cli` | A binary to drive the above: `probe`, `render`, `api` (the API over stdin and stdout) and `serve` (the API on a socket). | `pdh-cut-server`, `pdh-cut-api`, the engine crates |
| `pdh-cut-host` | What the window needs that is not the edit: sessions, project folders, previews, playback, templates, job slots. | `pdh-cut-media`, `pdh-cut-doc`, `pdh-cut-export`, cpal |
| `pdh-cut-speech` | Transcription (whisper.cpp, in-process) and text to speech (Kokoro via sherpa-onnx). | `pdh-cut-host`, `pdh-cut-media`, whisper-rs, sherpa-onnx |
| `pdh-cut` | The editor window: every pane, dialog and primitive, in Slint. The app a user launches. | slint, `pdh-cut-host`, `pdh-cut-speech` |
| `pdh-cut-mobile` | The engine for the Android app (`android-native/`, Kotlin and Compose): the API and the preview, through UniFFI. | `pdh-cut-api`, `pdh-cut-host`, uniffi |

The dependency arrows point one way:

```
pdh-cut -> pdh-cut-speech -> pdh-cut-host -> {export, doc, media} -> core
                                       -> render -> core
                                          export -> effects -> doc
pdh-cut-cli -> pdh-cut-server -> pdh-cut-api -> pdh-cut-host
```

If you ever find yourself wanting `core` to depend on `media`, something has
been put in the wrong crate.

`pdh-cut` is the app. It opens project folders through `pdh-cut-host`, reads
the engine's project to draw the bin and the lanes, and writes every edit as
a `pdh-cut-doc` command.

## Build and run

```sh
cargo build
cargo test
cargo run -p pdh-cut-cli -- probe some-video.mp4
cargo run -p pdh-cut-cli -- render some-video.mp4 out.mp4 --frames 120
cargo run -p pdh-cut-cli -- api '{"method":"catalogue.list","kind":"filter"}'
cargo run -p pdh-cut-cli -- api < edits.jsonl   # one JSON-RPC call per line; see below
cargo run -p pdh-cut-cli -- serve               # the same API on 127.0.0.1:7420
cargo run -p pdh-cut                    # the editor window, debug
cargo run --profile quick -p pdh-cut    # optimised, rebuilds in seconds: for trying changes
cargo build --profile app -p pdh-cut    # the shipping binary: fat LTO, panic=abort, stripped
```

Nothing is spawned at run time: FFmpeg is linked, whisper.cpp and sherpa-onnx
are compiled in. A build needs the FFmpeg 7+ development libraries (headers
and import libraries) - `brew install ffmpeg` on macOS, a BtbN `shared` build
unpacked and pointed at with `FFMPEG_DIR` on Windows and on Linux
distributions whose packaged FFmpeg is older than 7 - plus cmake and a C++
toolchain for whisper.cpp. The window draws with Slint's Skia renderer on
every platform, from prebuilt Skia binaries fetched at build time.
On Linux, Skia needs the fontconfig and freetype headers at build time (see
`.github/workflows/build-app.yml` for the package list).

On Nix, the flake at the repository root builds the window with every native
dependency pinned: `nix build path:.` (then `./result/bin/pdh-cut`), `nix run path:.`,
or `nix develop path:.` for a shell with the toolchain and libraries. The
explicit path lets Nix evaluate checkouts that use Git’s SHA-256 object format. Linux
x86_64 and aarch64.

### Android

The engine builds for Android (arm64). The app is `android-native/`,
Kotlin and Jetpack Compose over `pdh-cut-mobile`. Two native libraries come
from source for a phone, because no prebuilt covers them: FFmpeg, which
`scripts/ffmpeg-mobile.sh` cross-builds as static archives with
MediaCodec turned on, and whisper.cpp, which its crate builds with cmake
for the target. sherpa-onnx ships as the shared library k2-fsa publishes,
fetched by `scripts/sherpa-mobile.sh`, and the app carries it in
`jniLibs`. Both scripts leave their output under `vendor/`, outside
`target/`, and `scripts/mobile-env.sh` turns that into the build
environment:

```sh
# Android: the NDK under the SDK, JDK 17 and cargo-ndk.
scripts/ffmpeg-mobile.sh aarch64-linux-android
scripts/sherpa-mobile.sh aarch64-linux-android
scripts/android-libs.sh aarch64-linux-android
../android-native/build-rust.sh release                         # the engine and its bindings
(cd ../android-native && ./gradlew assembleRelease)             # the APK
```

`.github/workflows/mobile.yml` runs exactly this on every pull request
and on a release tag, and keeps the FFmpeg builds cached. The window is one
library: `pdh-cut` runs it from `main.rs`, and `crates/pdh-cut/src/platform.rs`
is where the desktops differ - how the backend is chosen, how files are
picked, and whether there is a title strip to drag.

## Driving PDH Cut without the window

The full reference - every method, every edit command, every type, and a
page per transport - lives on the website at
[the MCP setup guide](../docs/MCP.md). What follows
is the short version.

Everything the window does to a project, a script can do through the PDH Cut
API: `pdh-cut-api` is the one dispatcher, and the transports only carry it.
On a line - stdin, TCP, a Unix socket - a call is JSON-RPC 2.0, one object
per line, and the response comes back with the call's id:

```jsonl
{"jsonrpc":"2.0","id":1,"method":"project.open","params":{"path":"/edits/Reel"}}
{"jsonrpc":"2.0","id":1,"result":{"project":{...},"canUndo":false,...}}
{"jsonrpc":"2.0","id":2,"method":"edit.apply","params":{"path":"/edits/Reel","command":{"op":"addTextClip","start":1.5}}}
{"jsonrpc":"2.0","id":2,"result":{...}}
{"jsonrpc":"2.0","id":3,"method":"export.run","params":{"path":"/edits/Reel","output":"/edits/reel.mp4"}}
{"jsonrpc":"2.0","id":3,"result":{"job":"j1","path":"/edits/Reel","output":"/edits/reel.mp4"}}
{"jsonrpc":"2.0","method":"export.progress","params":{"job":"j1","path":"/edits/Reel","frame":30,"total":900,"stage":"video"}}
{"jsonrpc":"2.0","method":"export.done","params":{"job":"j1","path":"/edits/Reel","output":"/edits/reel.mp4","width":1920,"height":1080}}
```

An `edit.apply` carries a `pdh-cut-doc` command as it is, so every edit
the window can make is one a caller can make, with the same refusals. An
error is `{"code": -32001, "message": "...", "data": {"code": "notOpen"}}`:
the number is JSON-RPC's, the name in `data` is the API's - `parse`,
`invalid`, `notOpen`, `notFound`, `refused`, `busy`, `cancelled`, `failed`,
`unauthorized`. Exports are jobs: the response names one at once and its
events follow, to every connected caller, each naming its job and project.

`pdh-cut-cli serve` puts the same lines on a socket. It binds loopback unless
told otherwise, and every connection, loopback included, presents a token
as its first line, `{"jsonrpc":"2.0","id":0,"method":"auth","params":{"token":"..."}}`:
the one given with `--token` (or `PDH_CUT_API_TOKEN`), or else one minted
at start and printed under the addresses, so only whoever started the
server can hand it out. There is no encryption; a bind off loopback belongs
behind something that has it. `version` is the call to make first: its
reply's `capabilities` names what the build serves (`events`, `json-rpc`,
`unix-socket`, `gpu`) before anything is asked of it.

## Reading this codebase cold

1. The layout table and dependency arrows above - the map of the whole system.
2. `crates/*/src/lib.rs` - every crate opens with a `//!` block saying what it is for.
3. `cargo doc --open` - the generated API map of the whole engine.

## Conventions

- **Time is exact.** All timestamps are `pdh_cut_core::time::Rational` seconds, never `f64`.
  Frame-accurate editing and floating point do not mix.
- **Graphs use handles, not pointers.** `pdh_cut_core::arena` explains why.
- **Shallow generics.** Concrete types until three call sites demand otherwise.
- **Threads, not async.** The render path is CPU-bound; `async` buys nothing here.
