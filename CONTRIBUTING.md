# Contributing to MasterQ

**English** · [한국어](CONTRIBUTING.ko.md)

MasterQ follows **Git flow** and **Semantic Versioning**.

## Branches

| Branch | Purpose | Branches from | Merges into |
|---|---|---|---|
| `main` | Released code only. Every commit on `main` is a tagged release (`vX.Y.Z`). | — | — |
| `develop` | Integration branch for the next release. **Open pull requests against this branch.** | `main` | — |
| `feature/<name>` | New features and non-urgent fixes. | `develop` | `develop` |
| `release/<X.Y.Z>` | Release stabilization: version bump, changelog, final fixes only. | `develop` | `main` and `develop` |
| `hotfix/<X.Y.Z>` | Urgent fix for a released version. | `main` | `main` and `develop` |

## Workflow

1. `git checkout develop && git pull`, then `git checkout -b feature/<name>`.
2. Open a pull request into `develop`. CI (`fmt`, `clippy -D warnings`, `test` on Linux/macOS/Windows) must pass.
3. Every pull request is merged with a **merge commit**; squash and rebase merging are disabled.
4. A branch that is behind its base must be updated (*Update branch*) and pass CI again before it can be merged.
5. `main` and `develop` reject direct pushes, also from administrators. The `branch-policy` check enforces which
   branches may target them: `develop` takes `feature/*`, `bugfix/*`, `release/*`, `hotfix/*` and
   `chore/backmerge-*`; `main` takes only `release/*` and `hotfix/*` from this repository.

## Releasing

1. Start: `git checkout -b release/X.Y.Z develop` and push it.
2. On the release branch: bump `version` in the workspace `Cargo.toml`, update `CHANGELOG.md`, fix release-blocking bugs only.
3. Finish: merge `release/X.Y.Z` into `main` (merge commit), tag `vX.Y.Z` on `main`, merge `main` back into `develop`, delete the release branch.
4. Create the GitHub Release from the tag.

The desktop app finds updates through `latest.json`, which the release workflow attaches to the release. It needs the
repository secret `TAURI_SIGNING_PRIVATE_KEY` (the key matching `plugins.updater.pubkey` in `tauri.conf.json`; also
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if the key has a password). Without it the installers are still built, but installed
apps are not offered the release. Check after publishing that `latest.json` is attached and lists every platform.

## Hotfixes

`git checkout -b hotfix/X.Y.Z main` → fix → merge into `main` + tag → merge into `develop`.

## Versioning

SemVer: `MAJOR` for breaking CLI/preset-format changes, `MINOR` for backwards-compatible features, `PATCH` for fixes.

## Commits

Clear, imperative summaries. Korean or English is fine. Keep unrelated changes in separate commits.

## Documentation language

All documentation is written in **both English and Korean**: `README.md`/`README.ko.md`,
`CONTRIBUTING.md`/`CONTRIBUTING.ko.md`, `CHANGELOG.md`/`CHANGELOG.ko.md`. GitHub Release notes contain
the English section followed by the Korean section (the release workflow assembles them from the two
changelogs). Update both files in the same pull request, and write PR descriptions in both languages.

## Before you push

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Working on the GUI

`crates/masterq-gui` is a Tauri 2 app with a static frontend in `crates/masterq-gui/ui/` (plain HTML/JS/CSS, no Node
build step). Audio logic belongs in `masterq-core`; `masterq-gui/src/ops.rs` holds GUI-independent operations with unit
tests, and `lib.rs` only wraps them as Tauri commands. Run it with `cargo run -p masterq-gui`. On Linux install the
[WebKitGTK prerequisites](https://v2.tauri.app/start/prerequisites/#linux) first. Keep the GUI's `mp3` feature off by
default (LGPL isolation).

Every text of the app is in `ui/messages.js`, in English, Korean, Simplified and Traditional Chinese and Japanese. Put new text there, not in the HTML or
the scripts, in all five (`ui/i18n.js` explains how to use it). `cargo test -p masterq-gui` fails if a translation or a
placeholder is missing or a message is unused.

By contributing you agree that your contributions are dual licensed under MIT OR Apache-2.0.
