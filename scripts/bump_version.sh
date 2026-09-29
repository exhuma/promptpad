#!/usr/bin/env bash
# Updates package.json, src-tauri/Cargo.toml, and src-tauri/tauri.conf.json
# to the given version in one place, keeping them in sync ahead of the
# CalVer release process (see check_version_sync.sh, which enforces this
# at release time -- this script is what actually performs the bump).
#
# crates/promptpad-core/Cargo.toml is deliberately NOT touched -- see
# check_version_sync.sh's comment on why (internal-only crate, no
# user-facing version).
#
# Usage: scripts/bump_version.sh <version>   # version WITHOUT leading "v"
#        e.g. scripts/bump_version.sh 2026.9.30-alpha.1
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <version-without-leading-v>" >&2
  exit 2
fi

version="$1"

# A light sanity check, not full CalVer grammar validation -- catches the
# most common mistake (leaving the leading "v" on, which would then get
# doubled by `git tag v$version`).
if [[ "$version" == v* ]]; then
  echo "error: version should not include the leading 'v' (got: $version)" >&2
  exit 1
fi

update_json() {
  local file="$1"
  local tmp
  tmp="$(mktemp)"
  jq --arg v "$version" '.version = $v' "$file" >"$tmp"
  mv "$tmp" "$file"
  echo "updated $file -> $version"
}

update_json package.json
update_json src-tauri/tauri.conf.json

# Only the [package] section's own version field starts a line with
# "version" in src-tauri/Cargo.toml -- every dependency uses inline-table
# syntax (e.g. `tauri = { version = "2", ... }`) on the same line as its
# crate name, never a standalone "version = ..." line. Safe without GNU
# sed's first-match-only address extension, which isn't portable to BSD
# sed (e.g. on macOS).
sed -i.bak -E "s/^version = \"[^\"]*\"/version = \"$version\"/" src-tauri/Cargo.toml
rm -f src-tauri/Cargo.toml.bak
echo "updated src-tauri/Cargo.toml -> $version"

echo
echo "Review the diff, commit, then:"
echo "  git tag v$version"
echo "  git push origin v$version"
