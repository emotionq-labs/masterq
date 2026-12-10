# Contributing to masterq

**English** · [한국어](CONTRIBUTING.ko.md)

masterq follows **Git flow** and **Semantic Versioning**.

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
3. Use **merge commits** for `release/*` and `hotfix/*` into `main`; feature PRs into `develop` may be squashed.

## Releasing

1. Start: `git checkout -b release/X.Y.Z develop` and push it.
2. On the release branch: bump `version` in the workspace `Cargo.toml`, update `CHANGELOG.md`, fix release-blocking bugs only.
3. Finish: merge `release/X.Y.Z` into `main` (merge commit), tag `vX.Y.Z` on `main`, merge `main` back into `develop`, delete the release branch.
4. Create the GitHub Release from the tag.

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
[WebKitGTK prerequisites](https://v2.tauri.app/start/prerequisites/#linux) first. Do not enable the `mp3` feature in the
GUI crate (LGPL isolation).

By contributing you agree that your contributions are dual licensed under MIT OR Apache-2.0.
