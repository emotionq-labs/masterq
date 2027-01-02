# Development history

**English** · [한국어](HISTORY.ko.md)

What has been built so far, why it was built that way, and what is non-obvious. Status as of **2027-01-03**: latest
release `v0.9.0` (Traditional Chinese in the desktop app). The exact per-version change list is in
[CHANGELOG.md](../CHANGELOG.md); what comes next is in [ROADMAP.md](ROADMAP.md).

## What MasterQ is

An open-source, cross-platform (macOS · Windows · Linux) music mastering tool written in Rust, with a **CLI**
(`masterq`) and a **desktop GUI** (Tauri). It exists to automate the mastering step of an AI-assisted album workflow:
measure each track, apply a small mastering chain, hit a loudness and true-peak spec, and keep the tracks of an album
at the same level. It is **AI native**: the CLI is built to be driven by AI agents (`--json` output, deterministic exit
codes, non-destructive defaults), and the project itself was designed and written together with an AI assistant.

Naming: the product is written **MasterQ**; the command, crates, repository and release asset names stay lowercase
(`masterq`, `masterq-core`, `emotionq-labs/masterq`, `masterq-gui-vX.Y.Z-...`).

## Architecture

Cargo workspace, edition 2021, licence `MIT OR Apache-2.0`.

| Crate | Role |
|---|---|
| `masterq-core` | Library: audio I/O, measurement, DSP chain, presets, track/album pipelines, analysis and recommendation. |
| `masterq-cli` | The `masterq` binary (clap): `track`, `album`, `analyze`, `recommend`, `preset`. |
| `masterq-gui` | Tauri 2 desktop app. A static frontend in `ui/` (plain HTML/JS/CSS, no Node build) calls Rust commands (`capabilities`, `load`, `master`, `restart`) that wrap the same core. |

Core modules (`crates/masterq-core/src`): `audio` (decode with symphonia, WAV via hound), `measure` (EBU R128 through
`ebur128`: integrated LUFS, LRA, true peak), `dsp` (biquads, bass-mono, compressor, look-ahead limiter), `resample`
(rubato), `encode` (FLAC via `flac-codec`; optional MP3), `tags` (metadata of MP3 sources), `preset` (YAML), `pipeline` (track and album mastering),
`analysis` (analysis and rule-based recommendation).

**Mastering chain:** high-pass → tilt EQ → bass-mono → compressor → loudness match → true-peak limiter → dither.
The loudness match is a search over the gain that keeps the pass closest to the target; the limiter ceiling, not the
gain, absorbs a remaining true-peak overshoot. Album mode measures every track, matches loudness, checks the
deviation tolerance, and can write one continuous file with gaps. Reports are JSON; exit code `2` means the
loudness/true-peak/deviation spec was not met.

**Built-in presets:** `streaming` (-14 LUFS), `warm` (-12 LUFS, slight tilt toward warmth) and `loud` (-10 LUFS); the
`presets/` folder holds the same three as sample YAML files (`emotionq-*.yaml`). The GUI offers the goals streaming (-14),
balanced (-12) and loud (-10). Recommendations are heuristics, not a trained model, and every decision carries a printed reason.

## Release timeline

| Version | Date | Highlights |
|---|---|---|
| 0.1.0 | 2026-12-10 | Core, CLI, presets, `recommend`, album mode, CI on three OSes, release workflow with CLI binaries and checksums. |
| 0.2.0 | 2026-12-11 | FLAC output, optional MP3 (`mp3` feature, LAME is LGPL), sample-rate conversion, mixed-rate album concat, first GUI, bilingual docs and `CLAUDE.md`. |
| 0.2.1 | 2026-12-12 | Limiter detects inter-sample peaks (4x interpolation) and no longer delays the audio by 2.5 ms; one macOS job in the release workflow. |
| 0.2.2 | 2026-12-12 | True peak lands just under the ceiling; the loudness search keeps the best pass. |
| 0.2.3 | 2026-12-13 | `track --dry-run`; `gain_applied_db` includes the safety trim. |
| 0.2.4 | 2026-12-13 | Bass-mono fixed (it did not make the low end mono); synthetic-signal golden regression tests. |
| 0.3.0 | 2026-12-13 | GUI installers published with every release: macOS universal `.dmg`, Windows NSIS + `.msi`, Linux `.AppImage` + `.deb`; Linux CLI built on Ubuntu 22.04 (glibc 2.35). |
| 0.3.1 | 2026-12-13 | MasterQ branding, new app icon and README logo, `.deb` package renamed `master-q`, clearer macOS first-launch instructions. |
| 0.4.0 | 2026-12-14 | GUI theme setting (System / Light / Dark) and the MasterQ logo in the app header. |
| 0.5.0 | 2026-12-22 | GUI auto and advanced modes with every mastering value adjustable, and signed in-app updates. |
| 0.6.0 | 2026-12-31 | Mastering an MP3 keeps its cover art and tags in MP3, WAV and FLAC output. |
| 0.7.0 | 2027-01-01 | GUI Studio layout, waveforms, loudness-matched A/B listening and real analysis progress; MP3 output in the release binaries. |
| 0.7.1 | 2027-01-01 | Fix: mastering into a cloud-synced folder could time out and leave an empty file. |
| 0.8.0 | 2027-01-03 | GUI in Korean, English, Simplified Chinese and Japanese, with a language setting. |
| 0.9.0 | 2027-01-03 | GUI in Traditional Chinese. |

## Decisions and why

- **Own DSP, no ffmpeg.** One self-contained binary per platform and results that tests can pin down.
- **LAME is in the releases, not in default builds** (owner's decision, 2027-01-01). MP3 needs LAME (LGPL), behind the `mp3`
  feature. Until 0.6.0 release binaries left it out; now `release.yml` builds the CLI and the installers with `--features mp3`,
  because MP3 output is a basic expectation of a desktop app. In return every archive and installer carries `licenses/` (licence
  texts and how to rebuild with a changed LAME), and the app names LAME in its preferences. The default build stays
  MIT/Apache-2.0 only; do not add other incompatible licences.
- **Outputs are written in the system's temporary folder, then renamed into place.** Overwriting a 0.7.0 output inside OneDrive
  failed with `ETIMEDOUT` right after the file was truncated, which also lost the previous result. Do not write in place, and
  do not stage files next to the target first: the cloud client would pick them up. Other drives get a hidden copy and a rename.
- **MP3 needs LAME's info tag.** LAME starts the stream with an empty frame reserved for it. Without the tag and a full flush
  (`FlushGap`), the audio came out 2257 samples late and the end was cut. `mp3_has_no_delay_and_keeps_the_end` guards this; A/B
  sync depends on it.
- **Tauri with a static frontend.** No Node toolchain or bundler to maintain; the CSP is `default-src 'self'`.
- **GUI theme is resolved in JavaScript.** `ui/theme.js` puts the effective `light`/`dark` value on `<html data-theme>`, so
  the CSS and the logo never use `prefers-color-scheme` (a manual choice must beat the OS). It is a separate file loaded in
  `<head>` because the CSP forbids inline scripts and the first paint must already be themed. The choice lives in
  `localStorage`; the native title bar is set with the window `setTheme` API.
- **GUI languages (0.8.0): our own small i18n, no library.** `ui/messages.js` holds every text as `key: [en, ko, zh-CN, zh-TW, ja]`, and `ui/i18n.js` applies
  it in place, so switching needs no reload and keeps the form. The object is valid JSON so that a Rust test can check it without
  Node. Core stays English: a recommendation carries `Note` values (kind plus numbers) that print as English sentences, and the GUI
  gets the structured form (`ops::Advice`) and translates it; `ops::Failure` does the same for errors. Technical details inside an
  error (decoder or OS messages) stay as they are. `Info.plist` lists the languages (`CFBundleLocalizations`), because macOS shows
  its own file dialogs in English otherwise. Traditional
  Chinese uses Taiwanese terms and also serves Hong Kong and Macau. Not translated: the macOS menu bar, preset names and the copied JSON report.
- **GUI modes: auto and advanced (0.5.0).** Auto masters with the recommendation as is; advanced edits every DSP
  value of the preset. An untouched advanced form follows the recommendation, so it is a starting point to fine-tune; once
  edited it is kept when the mode or the file changes. `load` returns the analysis plus one recommendation per goal,
  because decoding is slow and the rules are cheap. Delivery choices (format, bit depth, sample rate, dither) are shared
  by both modes and never overwritten by a preset. Slider ranges live in `GROUPS` in `ui/app.js`; a new preset
  field needs an entry there and a `field.*` message.
- **GUI layout: Studio (0.7.0).** Track list, selected track, settings. It was chosen over a goal-first and a
  signal-chain layout because it has room for waveforms and A/B listening. The two lanes (`.lanes` in
  `ui/index.html`) draw peaks from `Audio::waveform`, sent as `waveforms` next to the analysis and the report (not in the CLI's JSON). The panes scroll, not the page, so the run bar is always visible.
  `render()` in `ui/app.js` redraws everything from `state`. A finished result stays on screen when settings change and is
  marked out of date. Inter and Space Grotesk (OFL 1.1, Latin subsets, licences in `ui/fonts/`) are bundled because the
  CSP allows no remote fonts; other scripts use the system font.
- **A/B playback uses Web Audio** (`ui/player.js`), as in `lyricq`, whose measurements showed that an `<audio>` element only guesses
  its position. Rust decodes (`pcm`, 16-bit, binary IPC, hence `connect-src ipc:` in the CSP), so every format plays in every
  WebView and lines up with the waveform. Switching schedules the new sound on the same clock. Only the selected track is
  in memory, loaded on the first play (about 23 MB per minute of 48 kHz stereo and side). Equal loudness only attenuates. WebKitGTK plays through GStreamer, so
  the AppImage bundles it (`bundleMediaFramework`) and the `.deb` depends on its plugins.
- **Analysis progress is measured, not animated.** Core has `read_with_progress`, `measure_with_progress` and
  `analyze_with_progress`; `ops::analyze_path` weighs files by size and emits `load://progress`. The shares per stage
  (`DECODE_SHARE`, `MEASURE_SHARE`) come from release-build timings; debug builds spend far longer in the loudness part.
  The waveform on that screen is decorative.
- **In-app updates (0.5.0).** `tauri-plugin-updater` reads `releases/latest/download/latest.json`; pre-releases are
  never "latest", so they are not offered. The user always confirms the install, and it is blocked while a run is active. The
  updater has its own signing key, separate from OS code signing, so it works without an Apple or Windows certificate.
  **Losing the private key means installed apps can never be updated again**; keep a backup outside GitHub.
  Only an installed app gets the updater plugin: on macOS it replaces the folder of an unbundled executable, so
  updating under `cargo run` would wipe `target/debug`.
  `requireSignedVersion` rejects an old signed file announced as a new version. The manifest has only installer-specific
  keys (`linux-x86_64-deb`, ...), because the generic key would offer an AppImage to a `.deb` install.
  `createUpdaterArtifacts` is in the separate `tauri.updater.conf.json`: in the main config it would make every build
  without the private key fail. The app version now comes only from the workspace `Cargo.toml`; a forgotten second
  copy in `tauri.conf.json` would offer the same update forever.
- **MP3 metadata is copied as raw ID3 frames (0.6.0).** `tags.rs` copies the ID3v2 frames byte for byte into MP3 and WAV
  (`id3 ` chunk) instead of re-encoding them with the `id3` crate (MIT), whose decoder stops at the first damaged frame and
  merges duplicates. The crate is used only where decoding is needed: FLAC output, ID3v1-only files and the report. Frames
  tied to the old audio (ReplayGain, `RVA2`, `iTunNORM`, `iTunSMPB`, `MLLT`, ...) are dropped, since players would apply them to
  the new master. If the frame list cannot be walked, the tag is copied whole. Only MP3 inputs are covered.
- **Non-destructive by default.** Output goes to `mastered/`; the GUI refuses an output folder equal to the input folder.
- **Unsigned distribution (for now).** There is no Apple Developer ID or Windows certificate. The macOS bundle is
  **ad-hoc signed** (`signingIdentity: "-"`): without it the bundle was only linker-signed, `codesign --verify` failed and
  Apple Silicon could report the app as damaged. It is still not notarized, so Gatekeeper warns (see R1 in the roadmap).
- **Git flow.** `main` and `develop` are protected for everyone, administrators included (pull request + the three
  `test` checks + `branch-policy`, strict). Only merge commits are allowed (squash and rebase are disabled).
  `release/X.Y.Z` goes to `main`, the tag `vX.Y.Z` is annotated and placed on that merge commit, then `main` is merged back
  into `develop` through a `chore/backmerge-*` pull request and the release branch is deleted. `branch-policy` uses
  `pull_request`: GitHub blocks `pull_request_target` on public repositories by default (the run ends in
  `startup_failure`, and the missing required check blocks every merge). A pull request can therefore change the rule it
  is checked against, so review changes to that file.
- **Linux builds on Ubuntu 22.04.** It is the oldest runner with WebKitGTK 4.1 (needed by Tauri); binaries link against
  the build machine's glibc, so a newer runner would exclude older distributions.

## Lessons that are easy to forget

- **Test numbers, not just that it runs.** The limiter once let true peaks through and added latency; bass-mono once
  boosted the side signal instead of removing it. Both were found by measuring, and the golden tests now guard them.
- **`continue-on-error` hides failures.** The GUI steps in `release.yml` must not block the CLI release, so a broken
  installer build still shows a green run. After any release-workflow change, list the run's artifacts and read the job logs.
- **PR runs differ from tag runs.** In a pull request `GITHUB_REF_NAME` is `26/merge`, not a tag, so file names are built
  from `RELEASE_TAG`, resolved in a "Resolve release name" step. The `release` job only runs for `v*` tags.
- **Windows steps run in PowerShell.** Anything with `$VAR` needs `shell: bash` (an empty `$TAURI_CLI_VERSION` once made
  `cargo install --version ''` fail silently on Windows).
- **MSI cannot carry a pre-release version**, so the workflow drops `msi` for `v*-*` tags.
- **macOS runners are scarce.** Both Apple targets and the GUI share one macOS job, and re-running a release needs a
  deliberate decision. `release.yml` also builds (never publishes) when only the packaging files change.
- **Release notes must exist in both changelogs.** The workflow assembles the GitHub Release body from the `[X.Y.Z]` entry
  of `CHANGELOG.md` and `CHANGELOG.ko.md` and fails if either is missing.
- **Tauri names packages from `productName`.** Changing it to `MasterQ` renamed the macOS bundle to `MasterQ.app` and the
  `.deb` package to `master-q`; the executable stays `masterq-gui`.

## What is verified and what is not

- **Verified:** CI (fmt, clippy `-D warnings`, tests) on Linux, macOS and Windows; installer files build on all three OSes
  with correct file types and checksums; the macOS universal `.dmg` has both architectures and a valid ad-hoc signature and
  the app launches; the owner saw the Gatekeeper dialog on a downloaded build and the documented workaround applies.
- **GUI theme:** checked in a browser with a mocked Tauri API; the owner confirmed it works in the macOS app. It has not
  been checked on Windows or Linux.
- **GUI auto/advanced modes:** checked in a browser with a mocked Tauri API, and `load` by a unit test; both modes also
  ran in a packaged macOS arm64 test build. Not checked on Windows or Linux.
- **GUI Studio layout:** checked in Chromium with a mocked Tauri API, from 820 x 600 up. Not yet checked in the packaged app
  or in the WebViews of Windows and Linux.
- **GUI languages:** all five checked in Chromium with a mocked Tauri API (no untranslated or cut-off text at 1280 x 820 and 820 x 600). The
  translations have not been reviewed by native speakers of Chinese and Japanese, and in the packaged macOS
  app only the start screen was checked (both Chinese scripts and Japanese, following the system language). Not checked on Windows or Linux.
- **In-app updates:** the full cycle (check, signature, replace, restart) ran on macOS arm64 with two test builds and a local
  server; a modified file and a wrong version were rejected. Windows, Linux and the published `latest.json` are not
  checked yet.
- **Not verified:** installing and launching the Windows and Linux installers on real machines; the Windows SmartScreen
  dialog; the look of the app icon in each OS shell. See R10 in the roadmap.

## Where things are

- `.github/workflows/ci.yml` (checks) and `release.yml` (CLI archives and GUI installers on `v*` tags);
  `.github/scripts/package-gui.sh` collects and checksums the installers.
- `crates/masterq-gui/tauri.conf.json` (product name, bundle targets, icons), `icons/` (generated from `assets/AppIcon.png`
  with `cargo tauri icon`; the CLI is pinned as `TAURI_CLI_VERSION` in `release.yml`).
- `ui/logo.png` and `ui/logo-dark.png` (the header logo) are cropped, 96 px high copies of `assets/AppLogo.png`; the dark
  one recolors the wordmark to the dark-theme text color. Regenerate both when the logo changes.
- `assets/` holds the icon and logo sources. `docs/` is documentation only and is not part of any build, installer,
  crate or GitHub source archive.
