# Changelog

**English** · [한국어](CHANGELOG.ko.md)

All notable changes to this project are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · Versioning: [SemVer](https://semver.org/).

## [Unreleased]

## [0.9.0] - 2027-01-03

### Added
- The desktop app is also available in Traditional Chinese. With the system setting, it is used for Taiwan, Hong Kong and Macau, which got
  Simplified Chinese in 0.8.0.

## [0.8.0] - 2027-01-03

### Added
- The desktop app is available in Korean, English, Simplified Chinese and Japanese, including the reasons for a recommendation and
  error messages. It follows the system language (English if that is another one); choose a language under *Language* in the
  preferences. The change applies at once and keeps the open album and your settings.

### Changed
- `masterq-core`: `Recommendation::reasons` and `warnings` are now `Note` values (a kind and its numbers) instead of strings. They display
  and serialize as the same English sentences, so the CLI output and its JSON are unchanged.

## [0.7.1] - 2027-01-01

### Fixed
- Mastering again into a folder that a cloud client syncs (seen with OneDrive) could stop with "Operation timed out" and leave an
  empty file. Every output is now finished in a temporary folder and then replaces the old file in one step, with a few
  retries while the file is busy. If writing fails, the previous file stays as it was and the error names the file.

## [0.7.0] - 2027-01-01

### Added
- The desktop app shows the waveform of the selected track, before and after mastering.
- The desktop app plays the selected track: the original before mastering, and either one afterwards. Click a waveform to play from
  that place. *Sync position* keeps both at the same moment when you switch, and *Equal loudness* plays them equally loud.
- MP3 output (LAME, LGPL) is part of the prebuilt CLI binaries and the desktop app; the licence texts come with them in
  `licenses/`. In the app you can choose whether to keep the cover art and metadata of MP3 sources. Builds from source still need
  `--features mp3`.
- `--no-metadata` and the preset value `keep_metadata` turn off copying metadata in the CLI.

### Changed
- The desktop app has a new layout: the track list on the left, the selected track in the middle with its waveform and loudness
  before and after, and the settings on the right. Each part scrolls by itself, so the *Master* button stays visible.
  Opening a file, analyzing, mastering and errors have their own screens or messages, and the window opens larger.
- Theme and update settings moved to the preferences button at the top right.
- In advanced mode, *Start from* picks a recommendation or a preset; it replaces the separate goal, preset and
  *Use recommendation* controls.
- After a run, the app tells you when settings have changed since that result.
- While a file or folder is analyzed, the app shows the overall progress as a percentage and a line that moves across the
  waveform like a player.

### Fixed
- MP3 output started about 50 ms late and lost the same amount at the end. Files now carry the LAME info tag, so they have the
  exact length of the source and play without a gap.

### Known limitations
- Playback has not been tried on real Windows and Linux machines yet. On Linux it needs GStreamer: the AppImage bundles it, the
  `.deb` installs its plugins.

## [0.6.0] - 2026-12-31

### Added
- Mastering an MP3 keeps its cover art and metadata, in the CLI and the desktop app, for single tracks and albums. MP3 and WAV
  outputs carry the original ID3 frames unchanged; FLAC outputs get Vorbis comments and pictures. Values that describe the old
  audio (ReplayGain, iTunes volume and gapless data, byte-position tables) are left out.
- Track reports (`--json`) have a `metadata` field with the number of tags and pictures written and the frames that were
  skipped; the CLI also prints a warning for skipped frames.

## [0.5.0] - 2026-12-22

### Added
- The desktop app has two modes. **Auto** needs only a goal: the settings come from the analysis, and the app shows what it
  will apply and why. **Advanced** exposes every mastering value with a slider and a number box, including ones the app
  did not offer before: compressor attack and release, limiter look-ahead and release, and fades. It starts from the
  recommendation or a preset, highlights the values you changed and can undo them. The mode is remembered.
- The desktop app has a dither switch.
- The desktop app updates itself. It checks GitHub for a new release when it starts, shows what is new, and installs it
  when you click *Install and restart*. Downloads are verified with the project's update signature. The check at startup
  can be turned off at the bottom of the window, where *Check now* also is. Versions up to 0.4.0 do not have this, so
  0.5.0 must be installed by hand once.

### Changed
- Desktop app: recommendations for all goals are computed when a file is loaded, so changing the goal no longer analyzes
  the audio again. Format, bit depth and sample rate stay as chosen when you pick a preset, and the sample rate is now
  picked from a list of standard rates. Advanced values outside a field's range are rejected with a message.

## [0.4.0] - 2026-12-14

### Added
- The desktop app has a theme setting in the header: **System** (follows the OS, the default), **Light** or **Dark**.
  The choice is remembered and also applied to the window title bar where the platform supports it.

### Changed
- The desktop app header now shows the MasterQ logo (icon and wordmark), with light lettering in dark mode.

## [0.3.1] - 2026-12-13

### Changed
- The app is now branded **MasterQ**: the desktop app is named `MasterQ` (window title, `MasterQ.app`, installer names)
  and the docs use the same spelling. The `masterq` CLI command, crate names, repository URL and release asset names
  are unchanged.
- New app icon for the desktop app (also shown in the app header) and a new logo at the top of the READMEs.
- The Linux `.deb` package is now named `master-q` (it follows the new product name); the installed executable is still
  `masterq-gui`. Remove it with `sudo apt remove master-q`. An earlier `.deb` is not replaced by an upgrade.
- The READMEs explain in detail how to open the unsigned macOS app (the Gatekeeper "Not Opened" dialog, *Open Anyway*,
  `xattr`).

## [0.3.0] - 2026-12-13

### Added
- Desktop GUI installers are now published with each release, unsigned: a universal macOS `.dmg`, a Windows
  NSIS `-setup.exe` and `.msi`, and a Linux `.AppImage` and `.deb`, each with a `.sha256`. The release workflow also
  builds them in pull requests that touch it (without publishing), so a broken installer build is caught before a tag.

### Changed
- The Linux CLI archive is now built on Ubuntu 22.04 instead of the latest runner, so it runs on older distributions
  (glibc 2.35 instead of 2.39).
- The macOS GUI bundle is ad-hoc signed, so its code signature is valid and sealed (it was only linker-signed before).

## [0.2.4] - 2026-12-13

### Fixed
- Bass mono (`mono_below_hz`) did not make the low end mono. It split the signal with `x - lowpass(x)`, which is
  not a high-pass for a non-linear-phase low-pass, so stereo width around 60-120 Hz was boosted by 2-5 dB instead
  of removed. It now high-passes only the side signal (4th-order Butterworth at the cutoff): 80 Hz side drops
  about 16 dB, 40 Hz about 38 dB, while mono bass and everything above the cutoff stay as they were. Audio
  mastered with 0.2.3 or earlier has the old behaviour; re-master to get the corrected bass.

## [0.2.3] - 2026-12-13

### Added
- `masterq track --dry-run` runs the full mastering pass and reports the resulting loudness, true peak and gain,
  but writes nothing (`masterq album` already had it). With `--json` the output carries `"dry_run": true` and the
  path it would have written to.

### Fixed
- `gain_applied_db` in the report now includes the final true-peak safety trim, so it matches the gain actually
  applied. Before, it could be off by the trim (about 0.01 dB) on the rare passes that needed one.

## [0.2.2] - 2026-12-12

### Changed
- True peak now lands just under the ceiling (about -1.0 dBTP for a -1.0 ceiling, previously about -1.3): the
  limiter no longer reserves a fixed 0.3 dB. If the meter still reads above the ceiling, only the limiter ceiling
  is lowered, not the track gain. Output of the same input and preset differs from 0.2.1.

### Fixed
- The loudness search keeps the pass that came closest to the target instead of whichever ran last, which
  matters for targets that are hard to reach.

## [0.2.1] - 2026-12-12

### Changed
- Release workflow: both macOS targets are built in a single job, so a release needs one hosted macOS runner
  instead of two (lowers the chance of a release stalling on GitHub's macOS runner capacity; it cannot remove it).
- CI and release workflows use Node.js 24 based actions (`actions/checkout@v5`, `upload-artifact@v6`,
  `download-artifact@v7`).

### Fixed
- The limiter now detects inter-sample (true) peaks with a 4x windowed-sinc interpolator. Its linear
  interpolation could never exceed the neighbouring samples, so true peaks slipped through, the pipeline turned
  the whole track down to compensate, and loud targets were missed (e.g. `loud` landing at -10.6 LUFS and
  failing). Output of the same input and preset differs slightly from 0.2.0.
- The limiter no longer delays the audio by half its lookahead (2.5 ms by default). Output was late, the first
  sample was repeated and the end of the track was cut off; mastered files now line up sample for sample with
  the input. Gain reduction now ramps down smoothly over the lookahead instead of ending in a step.

## [0.2.0] - 2026-12-11

### Added
- FLAC output (`--format flac`, 16/24-bit, lossless; pure Rust `flac-codec`, MIT/Apache-2.0).
- Optional MP3 output (`--format mp3 --mp3-kbps N`) behind the `mp3` cargo feature. It links LAME
  (LGPL-3.0), so it is **off by default** and not part of the prebuilt release binaries.
  Build with `cargo install --git https://github.com/emotionq-labs/masterq masterq-cli --features mp3`.
- Preset fields `output_format` and `mp3_kbps`; album mode writes the chosen format.
- Sample-rate conversion (`--sample-rate N` / preset `sample_rate`, pure Rust FFT resampler `rubato`, MIT/Apache-2.0).
  Conversion runs before the DSP chain so the true-peak limiter protects the final signal.
- `album --concat` no longer rejects tracks with different sample rates: all tracks are converted to the highest
  rate found. Reports gain `sample_rate_hz` (album) and `resampled_from_hz` (track).
- Desktop GUI (`crates/masterq-gui`, Tauri 2): drag & drop or open a file/album folder, analysis table, recommendation
  with reasons, preset selection and editing, mastering with progress, result table and JSON report copy. Same core as
  the CLI; non-destructive (output folder can never be the input folder; single-track output never replaces a file).
  Static frontend (no Node build step); the `mp3` feature is not enabled in the GUI. Waveform and A/B listening, installers
  and release bundling are not included yet.

### Changed
- CI installs the WebKitGTK development packages on Linux so the GUI crate builds in the workspace checks.
- CI runs on pushes to `main`/`develop` and on pull requests only, and cancels superseded runs
  (avoids duplicate runs and macOS runner queue pressure).

### Docs
- README: install from prebuilt release binaries with checksum verification.
- All documentation is now bilingual (English + Korean): `README.ko.md`, `CONTRIBUTING.ko.md`, `CHANGELOG.ko.md`;
  release notes carry both languages. Added project `CLAUDE.md` with this rule.

### Known limitations
- The GUI has no waveform view or loudness-matched A/B listening yet, and it is not packaged: release assets contain
  the CLI only (no `.dmg` / `.msi` / `.AppImage` installers). Run it from source with `cargo run -p masterq-gui`.

## [0.1.0] - 2026-12-10

### Added
- `masterq-core`: EBU R128 measurement (integrated LUFS, LRA, true peak), mastering chain
  (high-pass, tilt EQ, bass-mono, compressor, true-peak limiter, TPDF dither), YAML presets,
  track and album pipelines.
- `masterq recommend`: analysis-based parameter recommendation with reasons and warnings.
- `masterq-cli`: `track`, `album`, `analyze`, `recommend`, `preset` commands; `--json` output;
  exit code `2` when the loudness/true-peak spec is not met.
- Album mode: inter-track loudness matching, deviation check, optional continuous file with gaps;
  same-name files in several formats resolve to the best (lossless) one.
- Built-in presets `streaming`, `loud`, `warm`.
- Dual license MIT OR Apache-2.0; CI on Linux, macOS and Windows.
- Release workflow publishing CLI binaries (Linux x86_64, macOS arm64/x86_64, Windows x86_64) with SHA-256 checksums.

### Known limitations
- WAV output only (no MP3/FLAC encoding yet).
- No sample-rate conversion; `--concat` rejects tracks with different sample rates.
- GUI is planned and not included.
