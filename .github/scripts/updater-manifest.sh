#!/usr/bin/env bash
# Write <dir>/latest.json, the file the desktop app reads to find updates, from the signed installers in
# <dir>, and remove the .sig files (their content is in the manifest). Without any signature nothing is
# written and running apps simply see no update.
#
# Only installer-specific keys are used: a plain "linux-x86_64" would offer the AppImage to a .deb install.
#
# usage: updater-manifest.sh <dir> <tag> <owner/repo> <notes-file>
set -euo pipefail

dir="$1" tag="$2" repo="$3" notes="$4"
platforms='{}'

# add <asset suffix> <platform key>...
add() {
  local file="masterq-gui-${tag}-$1" key
  shift
  if [ ! -f "$dir/$file" ] || [ ! -f "$dir/$file.sig" ]; then
    echo "::warning::no signed $file: no in-app update for $*"
    return
  fi
  for key in "$@"; do
    platforms=$(jq --arg key "$key" --rawfile sig "$dir/$file.sig" \
      --arg url "https://github.com/$repo/releases/download/$tag/$file" \
      '.[$key] = {signature: ($sig | rtrimstr("\n")), url: $url}' <<< "$platforms")
  done
}

add universal-apple-darwin.app.tar.gz darwin-aarch64-app darwin-x86_64-app
add x86_64-pc-windows-msvc-setup.exe windows-x86_64-nsis
add x86_64-pc-windows-msvc.msi windows-x86_64-msi
add x86_64-unknown-linux-gnu.AppImage linux-x86_64-appimage
add x86_64-unknown-linux-gnu.deb linux-x86_64-deb

rm -f "$dir"/*.sig
if [ "$platforms" = '{}' ]; then
  echo "::warning::no updater signatures; latest.json not written"
  exit 0
fi
jq -n --arg version "${tag#v}" --rawfile notes "$notes" --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  --argjson platforms "$platforms" \
  '{version: $version, notes: $notes, pub_date: $date, platforms: $platforms}' > "$dir/latest.json"
