<h1 align="center"><img src="assets/AppLogo.png" alt="MasterQ" width="420"></h1>

**English** · [한국어](README.ko.md)

> **AI Native** — MasterQ is built AI-native: designed, written and iterated together with AI (Claude), and its CLI is engineered to be driven by AI agents as a first-class user (`--json` output, deterministic exit codes, non-destructive defaults).
>
> **AI Native 제작** — 이 프로젝트는 AI와 함께 설계·구현한 AI Native 프로젝트이며, CLI는 AI 에이전트가 직접 호출하도록(`--json` 출력, 결정적 exit code, 비파괴 기본값) 설계되었습니다.

Cross-platform (macOS · Windows · Linux) music mastering tool with a **CLI** and a **GUI**, built in Rust. No ffmpeg required.

- EBU R128 loudness (integrated LUFS / LRA / true peak) measurement
- Mastering chain: high-pass → tilt EQ → bass-mono → compressor → loudness match → true-peak limiter → dither
- **Recommendation**: `masterq recommend` analyzes audio (loudness, dynamics, spectral balance, low-end stereo width, clipping, phase) and suggests mastering parameters, each with a reason
- Album mode: loudness matching across tracks, deviation check, optional continuous file with gaps
- YAML presets (`streaming`, `loud`, `warm` built in)
- Non-destructive: originals are never modified; output goes to `mastered/`

## Install

**Prebuilt binaries** (Linux x86_64 · macOS arm64/x86_64 · Windows x86_64) are attached to each
[GitHub Release](https://github.com/emotionq-labs/masterq/releases). Download the archive for your platform,
verify it with the `.sha256` file, and put `masterq` on your `PATH`:

```bash
# example: macOS Apple Silicon
gh release download v0.8.0 -R emotionq-labs/masterq -p "*aarch64-apple-darwin.tar.gz*"
shasum -a 256 -c masterq-v0.8.0-aarch64-apple-darwin.tar.gz.sha256
tar xzf masterq-v0.8.0-aarch64-apple-darwin.tar.gz
```

The binaries are not code-signed yet. If macOS blocks a browser-downloaded binary, run
`xattr -d com.apple.quarantine ./masterq`.

**From source** (requires a Rust toolchain):

```bash
cargo install --git https://github.com/emotionq-labs/masterq masterq-cli
```

## Usage

```bash
masterq analyze ./album --json
masterq track song.wav --lufs -14 --tp -1.0
masterq recommend ./album --goal streaming --save my.yaml   # analyze + suggest (with reasons)
masterq album ./album --preset my.yaml
masterq album ./album --preset streaming --gap 2 --concat
masterq track song.wav --dry-run                  # measure and report only; writes nothing
masterq track song.wav --format flac            # lossless FLAC (16/24-bit)
masterq track song.wav --sample-rate 48000      # resample to 48 kHz before mastering
masterq preset list
```

**Output formats:** `wav` (default), `flac`, and `mp3`. MP3 uses LAME (LGPL). The prebuilt binaries and
installers include it from 0.7.0; when building from source it is opt-in:
`cargo install --git https://github.com/emotionq-labs/masterq masterq-cli --features mp3`.

**Metadata:** mastering an MP3 keeps its cover art and tags (title, artist, album, lyrics, ...) in every output format. MP3 and
WAV get the original ID3 frames unchanged; FLAC gets them as Vorbis comments and pictures, and the CLI warns about frames
FLAC cannot hold (e.g. synchronised lyrics). ReplayGain, iTunes volume/gapless data and byte-position tables are left out because
they describe the old audio. `--no-metadata` (or `keep_metadata: false` in a preset) writes files without tags. The continuous file of `album --concat` has no tags.

**Sample rate:** by default each track keeps its own rate. `--sample-rate N` (or `sample_rate:` in a preset) converts
to `N` Hz *before* the DSP chain, so the true-peak limiter guards the final signal. `album --concat` with mixed rates
automatically converts every track to the highest rate found.

Recommendations are rule-based heuristics (not a trained model); review the printed reasons before applying.

Exit codes: `0` ok · `2` spec not met (LUFS/true-peak/deviation) · other = error.

## Status

CLI, core and a first desktop GUI (Tauri, `crates/masterq-gui`) are implemented.

## GUI

The desktop app drives the same core as the CLI: drop a file or an album folder (or use the open buttons), review the
analysis, choose the settings, and master with a progress bar. There are two modes:

- **Auto:** pick a goal (streaming, balanced or loud). The settings come from the analysis, shown with the reasons.
- **Advanced:** start from the recommendation or a preset and fine-tune every value with a slider or a number box:
  loudness, true-peak ceiling, high-pass, tilt, bass mono, compressor, limiter, fades, album gap and match tolerance.
  Changed values are highlighted and can be undone.

Output format, bit depth, sample rate and dither are available in both modes. Choosing MP3 shows an option to keep or drop the cover art and metadata of MP3 sources. Originals are never modified; output goes to `mastered/` next to the input (or a folder you choose, never the input folder itself).
The track list shows every track; select one to see its waveform and loudness before and after mastering.
The preferences button at the top right has the language: **System** (follows the OS, the default), **한국어**, **English**, **简体中文**,
**繁體中文** or **日本語**. It also has the theme: **System** (follows the OS, the default), **Light** or **Dark**.

**Listening:** play the selected track with the button below the waveforms, or click (or drag on) a waveform to play from that
place. Before mastering you hear the original; afterwards you can switch between *Original* and *Mastered* while it plays.
- **Sync position** (on by default): both share one position, so switching continues at the same moment. Off: each keeps its own.
- **Equal loudness** (on by default): the louder one is turned down to match the other, so louder does not simply sound better.
  Turn it off to hear the real levels. It only affects playback.

```bash
cargo run -p masterq-gui --release     # run from source
cargo run -p masterq-gui --release --features mp3   # with MP3 output (LAME, LGPL)
```

### Updates

When it starts, the desktop app checks GitHub Releases for a new version and offers to install it; nothing is downloaded
until you click *Install and restart*. Update files are signed and verified before they are installed. The check
only requests a small file from GitHub, and you can turn it off in the preferences (top right). Versions up to 0.4.0 have no
updater: install 0.5.0 or later by hand once. A `.deb` install asks for your administrator password.
An app run from source does not check for updates.

### Install the GUI

Installers are attached to each [GitHub Release](https://github.com/emotionq-labs/masterq/releases) (from 0.3.0);
the GUI is not part of the prebuilt CLI archives. Each file has a matching `.sha256`.

| Platform | File |
|---|---|
| macOS (Apple Silicon + Intel) | `masterq-gui-vX.Y.Z-universal-apple-darwin.dmg` |
| Windows x86_64 | `masterq-gui-vX.Y.Z-x86_64-pc-windows-msvc-setup.exe` or `.msi` |
| Linux x86_64 | `masterq-gui-vX.Y.Z-x86_64-unknown-linux-gnu.AppImage` or `.deb` |

The installers are **not code-signed or notarized** yet, so the OS warns about an unidentified developer:

- **macOS:** open the `.dmg` and drag `MasterQ` to *Applications*. The first launch is blocked with
  *"MasterQ.app" Not Opened — Apple could not verify "MasterQ.app" is free of malware*. This is Gatekeeper reacting to
  the missing notarization; the file is not damaged (compare it with the `.sha256` if in doubt). Do **not** click
  *Move to Trash*. Click *Done*, then either:
  1. Open *System Settings → Privacy & Security*, scroll down to the message that `MasterQ.app` was blocked, click
     *Open Anyway* and confirm with your password or Touch ID. The button only appears after the app has been blocked
     once, and for about an hour afterwards. Control-click → *Open* no longer bypasses the check on recent macOS.
  2. Or remove the quarantine flag from a terminal, then open the app normally:
     `xattr -dr com.apple.quarantine /Applications/MasterQ.app`

  You only need to do this once per downloaded copy.
- **Windows:** SmartScreen shows "Windows protected your PC". Click *More info → Run anyway*.
- **Linux:** `chmod +x masterq-gui-*.AppImage && ./masterq-gui-*.AppImage`, or `sudo apt install ./masterq-gui-*.deb`.
  Built on Ubuntu 22.04; it needs WebKitGTK 4.1 (`libwebkit2gtk-4.1-0`).

To build the GUI from source on Linux you need the WebKitGTK development packages first (see the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/#linux)).

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

The prebuilt binaries and installers also contain the MP3 encoder LAME (LGPL); see [`licenses/`](licenses/README.md).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project shall be dual licensed as above, without any additional terms or conditions.
