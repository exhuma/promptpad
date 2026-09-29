# SETUP.md — Linux development setup

Tested against Debian/Ubuntu-family Linux. Package names differ on
Fedora/Arch/openSUSE — check the
[official Tauri v2 Linux prerequisites page](https://v2.tauri.app/start/prerequisites/#linux)
if you're on a different distro family.

## 1. System packages (Debian/Ubuntu)

```sh
sudo apt update
sudo apt install -y \
  build-essential curl wget file patchelf \
  libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev \
  libssl-dev libgtk-3-dev librsvg2-dev \
  libayatana-appindicator3-dev
```

`libayatana-appindicator3-dev` is required for the tray icon the
global-hotkey quick-capture flow depends on to stay running with no
window open.

## 2. Rust toolchain

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
```

## 3. Node / npm

Use the npm already on your machine — this repo uses npm only, never
yarn/pnpm/bun (see `AGENTS.md`).

## 4. Install and run

```sh
npm install
npm run tauri dev
```

The first run compiles all Rust dependencies (including the Tauri
runtime and the `promptpad-core` crate) — this is slow once, then fast on
subsequent runs. A window should open once it finishes.

## 5. Run the Rust tests

`promptpad-core` (the data model, storage engine, and drag-reorder
position math) has no dependency on Tauri or any GUI toolkit, so its
tests run without the system packages above:

```sh
cargo test -p promptpad-core
```

## Known limitation

This slice's code was written and hand-reviewed in a sandbox without a
Rust toolchain, without `sudo` (so the system packages in step 1 could
not be installed there), and with almost no free disk space — meaning
**none of it has actually been compiled or run anywhere yet**. Treat your
first `cargo test -p promptpad-core` and `npm run tauri dev` on this
machine as the real first build, not a formality — see `AGENTS.md`'s
"Known sandbox limitation" note for detail.
