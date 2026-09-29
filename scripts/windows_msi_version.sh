#!/usr/bin/env bash
# Computes a Windows/MSI-safe version override for a given app version.
#
# WiX's ProductVersion requires any optional pre-release identifier to be
# numeric-only (Tauri's own error: "optional pre-release identifier in app
# version must be numeric-only and cannot be greater than 65535 for msi
# target"). Our CalVer scheme's pre-release identifiers (-alpha.N, -beta.N,
# -rc.N) aren't numeric, so this remaps them to a numeric-only equivalent
# for the Windows build only -- the canonical version in package.json,
# src-tauri/Cargo.toml, and src-tauri/tauri.conf.json (as committed) is
# never touched; this is purely a CI-time override applied to a throwaway
# checkout of tauri.conf.json on the Windows runner.
#
# Usage: scripts/windows_msi_version.sh <version>   # version WITHOUT leading v
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <version-without-leading-v>" >&2
  exit 2
fi

version="$1"
base="${version%%-*}"
prerelease="${version#*-}"

if [ "$prerelease" = "$version" ]; then
  # No pre-release suffix (a stable tag) -- already numeric-only.
  echo "$base"
  exit 0
fi

channel="${prerelease%%.*}"
number="${prerelease#*.}"

case "$channel" in
  alpha) code=1 ;;
  beta) code=2 ;;
  rc) code=3 ;;
  *)
    echo "error: unrecognized pre-release channel '$channel' in version $version" >&2
    exit 1
    ;;
esac

if ! [[ "$number" =~ ^[0-9]+$ ]]; then
  echo "error: pre-release counter '$number' in version $version is not numeric" >&2
  exit 1
fi

echo "$base-$((code * 1000 + number))"
