#!/usr/bin/env bash
# Computes a Windows/MSI-safe version override for a given CalVer app
# version.
#
# WiX's (legacy MSI) ProductVersion is strictly Major.Minor.Build, with
# Major <= 255, Minor <= 255, Build <= 65535, and no real support for a
# pre-release identifier (Tauri accepts one only if it's numeric, but that
# alone doesn't help -- our CalVer major component is a 4-digit year,
# which violates the Major <= 255 cap on its own, before pre-release even
# enters into it). There's no way to keep the literal year for Windows, so
# this remaps the whole version into an MSI-legal numeric triple:
#
#   major = year % 100                             (26 for 2026)
#   minor = month                                  (1-12)
#   build = day*1000 + channel*100 + (N mod 100)
#           channel: stable=0, alpha=1, beta=2, rc=3
#
# e.g. 2026.9.29-alpha.2 -> 26.9.29102
#      2026.9.29          -> 26.9.29000
#
# Purely a CI-time override applied to a throwaway checkout of
# tauri.conf.json on the Windows runner -- the canonical CalVer version in
# package.json, src-tauri/Cargo.toml, the committed tauri.conf.json, and
# the release tag itself are never touched, and Linux/macOS builds are
# unaffected.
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
[ "$prerelease" = "$version" ] && prerelease=""

IFS='.' read -r year month day <<<"$base"

if ! [[ "$year" =~ ^[0-9]+$ && "$month" =~ ^[0-9]+$ && "$day" =~ ^[0-9]+$ ]]; then
  echo "error: '$base' doesn't look like a YYYY.M.D CalVer base" >&2
  exit 1
fi

channel_code=0
number=0

if [ -n "$prerelease" ]; then
  channel="${prerelease%%.*}"
  number="${prerelease#*.}"

  if ! [[ "$number" =~ ^[0-9]+$ ]]; then
    echo "error: pre-release counter '$number' in version $version is not numeric" >&2
    exit 1
  fi

  case "$channel" in
    alpha) channel_code=1 ;;
    beta) channel_code=2 ;;
    rc) channel_code=3 ;;
    *)
      echo "error: unrecognized pre-release channel '$channel' in version $version" >&2
      exit 1
      ;;
  esac
fi

# `10#` forces base-10 interpretation so a leading zero (e.g. a "09" month)
# is never misread as octal by bash arithmetic.
major=$((10#$year % 100))
minor=$((10#$month))
build=$((10#$day * 1000 + channel_code * 100 + (10#$number) % 100))

echo "$major.$minor.$build"
