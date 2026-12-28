# SETUP.md — Linux development setup

Tested against Debian/Ubuntu-family Linux. Package names differ on
Fedora/Arch/openSUSE — check the
[official Tauri v2 Linux prerequisites page](https://v2.tauri.app/start/prerequisites/#linux)
if you're on a different distro family.

You'll need a few gigabytes of free disk space — a debug build's
`target/` directory alone can reach ~7GB (run
`cargo clean` afterwards if space is tight; `node_modules/` is a much
more modest ~100MB).

## 1. System packages (Debian/Ubuntu)

```sh
sudo apt update
sudo apt install -y \
  pkg-config build-essential curl wget file patchelf \
  libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev \
  libssl-dev libgtk-3-dev librsvg2-dev \
  libayatana-appindicator3-dev
```

`libayatana-appindicator3-dev` is required for the tray icon the
global-hotkey quick-capture flow depends on to stay running with no
window open. `pkg-config` itself is easy to forget — without it, the
very first dependency (`glib-sys`) fails to build with a slightly
confusing error before it even gets to looking for the GTK/WebKit
libraries above.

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
