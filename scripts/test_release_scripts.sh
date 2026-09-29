#!/usr/bin/env bash
# Manual/CI-agnostic checks for check_version_sync.sh and
# derive_channel.sh, per Quartermaster's module-calver-release-channels
# kit's "Testing" guidance ("verify the policy before relying on it").
# Not wired into the release workflow itself -- run this by hand when
# touching either script.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0

assert_eq() {
  local desc="$1" expected="$2" actual="$3"
  if [ "$expected" = "$actual" ]; then
    echo "ok   - $desc"
    pass=$((pass + 1))
  else
    echo "FAIL - $desc (expected [$expected], got [$actual])"
    fail=$((fail + 1))
  fi
}

assert_exit_code() {
  local desc="$1" expected="$2" actual="$3"
  assert_eq "$desc" "$expected" "$actual"
}

# --- derive_channel.sh ---
derive="$script_dir/derive_channel.sh"

out="$("$derive" "2026.9.29-alpha.1")"
assert_eq "alpha tag -> unstable channel" "channel=unstable" "$(grep ^channel= <<<"$out")"
assert_eq "alpha tag -> prerelease=true" "prerelease=true" "$(grep ^prerelease= <<<"$out")"

out="$("$derive" "2026.9.29-beta.1")"
assert_eq "beta tag -> unstable channel" "channel=unstable" "$(grep ^channel= <<<"$out")"

out="$("$derive" "2026.9.29-rc.1")"
assert_eq "rc tag -> unstable channel" "channel=unstable" "$(grep ^channel= <<<"$out")"

out="$("$derive" "2026.9.29")"
assert_eq "no suffix -> stable channel" "channel=stable" "$(grep ^channel= <<<"$out")"
assert_eq "no suffix -> prerelease=false" "prerelease=false" "$(grep ^prerelease= <<<"$out")"

# --- windows_msi_version.sh ---
msi_version="$script_dir/windows_msi_version.sh"

assert_eq "alpha.1 -> numeric-only pre-release" "2026.9.29-1001" "$("$msi_version" "2026.9.29-alpha.1")"
assert_eq "beta.12 -> numeric-only pre-release" "2026.9.29-2012" "$("$msi_version" "2026.9.29-beta.12")"
assert_eq "rc.3 -> numeric-only pre-release" "2026.9.29-3003" "$("$msi_version" "2026.9.29-rc.3")"
assert_eq "stable tag passes through unchanged" "2026.9.29" "$("$msi_version" "2026.9.29")"

set +e
"$msi_version" "2026.9.29-nightly.1" >/dev/null 2>&1
unknown_channel_exit=$?
set -e
assert_exit_code "unrecognized channel fails" "1" "$unknown_channel_exit"

# --- check_version_sync.sh ---
check="$script_dir/check_version_sync.sh"
cd "$tmp"
mkdir -p src-tauri

echo '{"version": "2026.9.29"}' >package.json
echo '{"version": "2026.9.29"}' >src-tauri/tauri.conf.json
printf '[package]\nname = "promptpad"\nversion = "2026.9.29"\n' >src-tauri/Cargo.toml

set +e
"$check" "2026.9.29" >/dev/null 2>&1
matching_exit=$?
set -e
assert_exit_code "matching manifests pass" "0" "$matching_exit"

echo '{"version": "2026.9.28"}' >package.json
set +e
"$check" "2026.9.29" >/dev/null 2>&1
drifted_exit=$?
set -e
assert_exit_code "drifted manifest fails" "1" "$drifted_exit"

echo
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
