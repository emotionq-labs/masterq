# Roadmap — what to do next

**English** · [한국어](ROADMAP.ko.md)

Status as of **2026-12-14** (latest release `v0.4.0`). For what already exists and why it was built
this way, read [HISTORY.md](HISTORY.md) first. Items are ordered by priority inside each group; none of them is
promised for a specific version. When you finish one, move it to `HISTORY.md` (as a release entry) and delete it here.

## How to pick up an item

1. Read the item, its **Why** and its **Done when** list. Open the files it names.
2. Branch from `develop` (`feature/<name>`), keep the change small, and follow [CONTRIBUTING.md](../CONTRIBUTING.md).
3. Before pushing: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
   (also `--features mp3` when touching encoding).
4. Update both languages of every document you touch, and add a `CHANGELOG.md` + `CHANGELOG.ko.md` entry.
5. A change to the preset YAML format must stay backwards compatible. Breaking it is a `MAJOR` bump.

## 1. Distribution and trust

### R1. Sign and notarize the macOS app
- **Why:** the installers are unsigned, so the first launch shows Gatekeeper's "Apple could not verify ..." dialog and
  users must use *Open Anyway* or `xattr`. This is the largest friction for new users.
- **Needs:** an Apple Developer Program membership (a Developer ID Application certificate and an app-specific password).
  This is the owner's decision, so ask before starting.
- **How:** store the certificate and credentials as repository secrets and pass the Tauri variables
  (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`,
  `APPLE_TEAM_ID`) in the macOS GUI build step of `.github/workflows/release.yml`; remove
  `bundle.macOS.signingIdentity: "-"` from `crates/masterq-gui/tauri.conf.json`.
- **Done when:** a downloaded `.dmg` opens without a warning on a clean Mac, `spctl -a -vv MasterQ.app` reports
  *accepted*, and the macOS notes in both READMEs are shortened accordingly.

### R2. Windows code signing (optional)
- **Why:** SmartScreen shows "Windows protected your PC" for the unsigned NSIS and MSI installers.
- **Needs:** a code-signing certificate or a signing service; again the owner's decision.
- **Done when:** the installers carry a valid signature and the SmartScreen note in the READMEs can be removed or softened.

### R3. More install channels
- Homebrew (cask for the GUI, formula for the CLI), winget and Scoop manifests, and publishing `masterq-core` /
  `masterq-cli` on crates.io (check that every dependency licence is compatible and that the `mp3` feature stays opt-in).
- Linux arm64 and Windows arm64 builds. Add them to the matrix in `release.yml` only after the existing three stay green.

### R4. Make the release job prove its assets
- **Why:** the GUI steps in `release.yml` use `continue-on-error`, so a failed installer build still shows a green run
  (this already hid a real failure once). Today the only guard is checking the artifacts by hand.
- **Do:** in the `release` job, fail if the expected asset names (CLI archive per target, GUI installer per platform, and
  every `.sha256`) are not all present before `gh release create`. Keep the pre-release rule: no `.msi` for `v*-*` tags.

## 2. Product features

### R5. GUI: waveform view and loudness-matched A/B listening
- **Why:** the largest gap in the GUI since 0.2.0 (see `CHANGELOG.md` known limitations). Judging a master by numbers alone is
  not enough; A/B must compare original and mastered at **equal loudness**, otherwise the louder one always sounds better.
- **Constraints:** the frontend is plain HTML/JS with no Node build step and a strict CSP (`default-src 'self'`); all audio
  work stays in `masterq-core` behind the commands in `crates/masterq-gui/src/lib.rs`. Decide first how audio reaches the
  webview (decoded peaks for drawing; a playback path for A/B, in Rust or Web Audio) and how gain matching is applied.
- **Done when:** a loaded file shows a waveform, the mastered result can be played and switched with the original
  without a level jump, and the behaviour is documented in both READMEs.

### R6. DSP: parametric EQ
- **Why:** the chain only has a high-pass and a single tilt EQ (`tilt_db`). Real mastering needs a few peaking/shelving bands.
- **Do:** add an optional `eq:` list to the preset schema (type, frequency, gain, Q) using the existing biquads in
  `crates/masterq-core/src/dsp.rs`; place it after the tilt stage; let `recommend` suggest it only where its rules can
  justify a reason.
- **Done when:** unit tests check the magnitude response at the band centres, a golden regression test covers the new stage,
  and old presets still load unchanged.

### R7. DSP: multiband compressor
- **Why:** a single-band compressor reacts to the loudest band (usually the bass). The original plan included a multiband
  compressor with the low band tied to the bass-mono split.
- **Do:** Linkwitz-Riley crossovers (3 bands to start), per-band threshold/ratio/attack/release in the preset, bands that sum
  flat when the compressor is idle.
- **Done when:** a test proves the crossover sums to unity with no gain applied, the true-peak limiter still guards the
  final signal, and the loudness search in `pipeline.rs` still converges.

### R8. `masterq gui` launcher
- **Why:** it was in the first design: one entry point from the CLI to the desktop app.
- **Do:** a subcommand that finds an installed MasterQ app (or a local build) and opens it, and otherwise prints the
  download URL. It must not make the CLI depend on Tauri or WebKit.

### R13. GUI: install the `masterq` CLI from the app
- **Why:** people who install the desktop app do not get the command. They have to find the CLI archive on the release
  page, check it, unpack it and set up `PATH` themselves.
- **How:** ship the CLI of the same version inside the app (Tauri `bundle.externalBin`), so installing works offline and
  the versions cannot drift; add an *Install command line tool* action that reports where it installed. macOS and Linux:
  put `masterq` in a user-writable directory such as `~/.local/bin`, and say so when that directory is not on `PATH`
  (`/usr/local/bin` needs administrator rights). Windows: copy to a per-user folder and add it to the user `PATH`.
  Copy rather than link from an AppImage, whose mount path changes on every run.
- **Watch out:** never overwrite a `masterq` the app did not install (Homebrew, a manual copy) without asking; keep the
  `mp3` feature out of the bundled binary; the extra binary must be signed with the macOS bundle (see R1); `release.yml`
  has to build the CLI before the installers, including both architectures for the universal `.dmg`.
- **Done when:** on a clean macOS, Windows and Linux machine a user can install the CLI from the app, run
  `masterq --version` in a new terminal and get the app's version, update it after upgrading the app, and remove it again;
  both READMEs describe it.

### R9. Album-level extras
- Ideas, not yet requested: a loudness/true-peak summary export for distributors, reference-track matching, a watch mode
  for batch folders. Confirm with the owner before building any of them.

## 3. Quality and maintenance

### R10. Test the installers, not just the build
- The Windows and Linux installers have **never been installed and launched** on real machines, and the macOS Gatekeeper
  dialog has only been seen by the owner. Add a smoke job that installs the artifact and starts it headlessly, or at least
  document a manual checklist per OS.

### R11. GUI tests
- There are no automated tests for the frontend or the Tauri commands beyond compiling. Add command-level tests in
  `ops.rs` and a small Playwright smoke test against `crates/masterq-gui/ui`.

### R12. Small cleanups
- `masterq track --help` still says "writes WAV"; FLAC (and optional MP3) exist since 0.2.0 (`crates/masterq-cli/src/main.rs`).
- The README logo has a transparent background, so the dark blue text has low contrast on GitHub's dark theme. Provide a
  light variant and switch with `<picture>`.
- The Linux `.deb` is now named `master-q`; an old `masterq` package is not replaced on upgrade. Decide whether to keep
  that name or pin it in the bundler config before many people install it.
- Docs-only pull requests still run the full CI matrix. `paths-ignore` is **not** an option: the required checks
  `test (ubuntu-latest)`, `test (macos-15)` and `test (windows-latest)` would never report and the PR could not be merged. If
  this matters, skip the heavy steps inside the jobs when only `docs/**` changed, keeping the job names intact.
