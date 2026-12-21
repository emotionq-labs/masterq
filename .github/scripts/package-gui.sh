#!/usr/bin/env bash
# Collect the Tauri installers produced by `cargo tauri build` into ./gui-dist with release-style names
# (masterq-gui-<tag>-<target>.<ext>) and write a .sha256 next to each. Updater signatures (.sig) are
# taken along when the build made them; updater-manifest.sh turns them into latest.json.
#
# usage: package-gui.sh <tag> <macos|windows|linux>
set -euo pipefail

tag="$1"
kind="$2"
bundle=target/release/bundle
out=gui-dist
mkdir -p "$out"

# take <dir>/<glob> (must match exactly one file) and copy it to $out/masterq-gui-<tag>-<suffix>
collect() {
  local pattern="$1" suffix="$2" matches
  matches=$(compgen -G "$pattern" || true)
  if [ "$(printf '%s\n' "$matches" | grep -c .)" -ne 1 ]; then
    echo "expected exactly one file for '$pattern', found: ${matches:-none}" >&2
    return 1
  fi
  cp "$matches" "$out/masterq-gui-${tag}-${suffix}"
  if [ -f "$matches.sig" ]; then cp "$matches.sig" "$out/masterq-gui-${tag}-${suffix}.sig"; fi
}

case "$kind" in
  macos)
    collect "target/universal-apple-darwin/release/bundle/dmg/*.dmg" "universal-apple-darwin.dmg"
    # The updater replaces the .app itself, so it needs this archive instead of the dmg.
    if compgen -G "target/universal-apple-darwin/release/bundle/macos/*.app.tar.gz" > /dev/null; then
      collect "target/universal-apple-darwin/release/bundle/macos/*.app.tar.gz" "universal-apple-darwin.app.tar.gz"
    fi
    ;;
  windows)
    collect "$bundle/nsis/*-setup.exe" "x86_64-pc-windows-msvc-setup.exe"
    # MSI rejects pre-release versions (e.g. 1.0.0-rc.1), so it is only built for stable ones.
    if compgen -G "$bundle/msi/*.msi" > /dev/null; then
      collect "$bundle/msi/*.msi" "x86_64-pc-windows-msvc.msi"
    fi
    ;;
  linux)
    collect "$bundle/appimage/*.AppImage" "x86_64-unknown-linux-gnu.AppImage"
    collect "$bundle/deb/*.deb" "x86_64-unknown-linux-gnu.deb"
    ;;
  *)
    echo "unknown kind: $kind" >&2
    exit 2
    ;;
esac

cd "$out"
for f in masterq-gui-*; do
  case "$f" in *.sha256 | *.sig) continue ;; esac
  if command -v sha256sum > /dev/null; then sha256sum "$f" > "$f.sha256"; else shasum -a 256 "$f" > "$f.sha256"; fi
done
ls -l
