#!/usr/bin/env bash
# Cross-manifest version-sync guard, adapted from Quartermaster's
# module-calver-release-channels kit for this Tauri app. No Python/Docker
# manifests here, so no PEP 440 mapping is needed -- all three manifests
# below carry the CalVer tag verbatim.
#
# crates/promptpad-core/Cargo.toml is deliberately NOT checked: it's an
# internal-only crate (never published, no user-facing version), not part
# of the app's public version surface.
#
# Usage: scripts/check_version_sync.sh <tag>   # tag WITHOUT leading "v"
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <tag-without-leading-v>" >&2
  exit 2
fi

tag="$1"
fail=0

check() {
  local file="$1" actual="$2"
  if [ "$actual" != "$tag" ]; then
    echo "::error::$file version ($actual) != tag ($tag)"
    fail=1
  fi
}

pkg_version="$(jq -r '.version' package.json)"
check "package.json" "$pkg_version"

tauri_conf_version="$(jq -r '.version' src-tauri/tauri.conf.json)"
check "src-tauri/tauri.conf.json" "$tauri_conf_version"

cargo_version="$(grep -m1 '^version' src-tauri/Cargo.toml | sed -E 's/version *= *"([^"]*)"/\1/')"
check "src-tauri/Cargo.toml" "$cargo_version"

if [ "$fail" -ne 0 ]; then
  echo "::error::Version mismatch -- bump every manifest to $tag before tagging a release."
  exit 1
fi

echo "All manifests match tag $tag"
