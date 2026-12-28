#!/usr/bin/env bash
# Derives this repo's release channel, adapted from Quartermaster's
# module-calver-release-channels kit. The original kit's 4-channel
# alpha/beta/rc/stable cascade with moving pointers is a Docker-registry-
# tag concept -- GitHub Releases are per-tag and immutable, with no
# equivalent moving pointer to advance. Here, any pre-release suffix
# collapses into a single "unstable" channel (surfaced via the release's
# `prerelease` flag); a plain tag is "stable" and, being the most recent
# non-prerelease release, automatically becomes GitHub's own "Latest
# release" -- no separate moving tag needed to get channel-like behavior.
#
# Usage: scripts/derive_channel.sh <tag>   # tag WITHOUT leading "v"
# Outputs (appended to $GITHUB_OUTPUT if set, else printed to stdout):
#   channel=unstable|stable
#   prerelease=true|false
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <tag-without-leading-v>" >&2
  exit 2
fi

tag="$1"

case "$tag" in
  *-alpha.*|*-beta.*|*-rc.*)
    channel="unstable"
    prerelease="true"
    ;;
  *)
    channel="stable"
    prerelease="false"
    ;;
esac

if [ -n "${GITHUB_OUTPUT:-}" ]; then
  {
    echo "channel=$channel"
    echo "prerelease=$prerelease"
  } >> "$GITHUB_OUTPUT"
fi

echo "channel=$channel"
echo "prerelease=$prerelease"
