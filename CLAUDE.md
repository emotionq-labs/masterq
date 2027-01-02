# MasterQ — project guidelines

Open-source cross-platform music mastering tool (Rust core · CLI · Tauri GUI). Hosted at `emotionq-labs/masterq`.

## Project documents in `docs/` — read before starting work

- `docs/ROADMAP.md` — what to do next (prioritized items with why / how / done-when). Check it before proposing or
  starting a feature, and pick items from it unless the owner asks for something else.
- `docs/HISTORY.md` — what has been built, the architecture, the decisions behind it, and the release/CI lessons that
  are easy to forget. Read it before touching the release workflow, packaging, or the DSP chain.
- Keep them current in the same PR as the change: finishing a roadmap item means moving it into `HISTORY.md` (and the
  release timeline) and deleting it from `ROADMAP.md`; a new decision or pitfall goes into `HISTORY.md`.
- Both are bilingual (`*.ko.md`) like every other document, and `docs/` is documentation only: it is excluded from
  GitHub source archives (`.gitattributes` `export-ignore`) and is never part of a build, installer or crate.
  Do not put build inputs or assets that the app needs in `docs/` (shared images live in `assets/`).

## Documentation must be bilingual (English + Korean)

- Every user-facing document exists in **English and Korean**: `README.md` + `README.ko.md`,
  `CONTRIBUTING.md` + `CONTRIBUTING.ko.md`, `CHANGELOG.md` + `CHANGELOG.ko.md`. Any new document (e.g. under `docs/`)
  follows the same pattern: `<name>.md` (English) and `<name>.ko.md` (Korean), cross-linked at the top.
- Change both languages **in the same PR**. The two must stay equivalent in content; do not let one drift.
- **GitHub Release notes** contain the English changelog section followed by the Korean one
  (assembled by `.github/workflows/release.yml` from `CHANGELOG.md` and `CHANGELOG.ko.md`).
  A new version entry must exist in both changelogs before tagging.
- **Pull request descriptions** are written in English and Korean.
- CLI `--help` and runtime messages stay English. Code comments in English.
- GUI text is in five languages (English, Korean, Simplified and Traditional Chinese, Japanese) in `crates/masterq-gui/ui/messages.js`; a test checks that
  none is missing. A new reason or warning in `masterq-core` (`note.rs`) and a new `Failure` (`ops.rs`) need a message there too.
- Commit messages follow the contributor's convention (Korean or English; see `CONTRIBUTING.md`).

## Workflow

- Git flow + SemVer — see `CONTRIBUTING.md`. PRs target `develop`; `main` and `develop` are protected (PR + 3 CI checks).
- Before pushing: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
  (also with `--features mp3` when touching encoding).
- Licensing: `MIT OR Apache-2.0`. Do not add dependencies with incompatible licenses to the default build
  (LGPL LAME is isolated behind the opt-in `mp3` feature; releases enable it and ship `licenses/`).
- Never modify user audio in place; output goes to `mastered/` unless `--overwrite`.
