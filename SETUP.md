# SETUP.md — Linux development setup

Tested against Debian/Ubuntu-family Linux. Package names differ on
Fedora/Arch/openSUSE — check the
[official Tauri v2 Linux prerequisites page](https://v2.tauri.app/start/prerequisites/#linux)
if you're on a different distro family.

You'll need a few gigabytes of free disk space — a debug build's
`target/` directory alone reached ~7GB while verifying this (run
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

## Verification status

As of this writing, the following have actually been run (in a sandbox
with the same package list above, once a Rust toolchain and these
system packages were installed) and confirmed passing:

- `cargo test -p promptpad-core` — all 19 tests pass.
- `cargo clippy` on both `promptpad-core` and `promptpad` (the full
  Tauri app) — zero warnings.
- `cargo build -p promptpad` — a full debug build compiles **and
  links** successfully (Tauri runtime, both plugins, GTK/WebKit
  bindings, all of it).
- `npm install`, `npx vue-tsc --noEmit`, and `npx vite build` (both
  the main and capture window entry points) — all clean.

Three real bugs were caught and fixed this way that no amount of
manual code review had found (see the `fix:` commit in the repo
history for detail) — treat a compiler as load-bearing here, not a
formality.

**What's still unverified: actually running the app.** That sandbox has
no display server at all (no X11, no Wayland, not even Xvfb), so
`npm run tauri dev` has never been launched, and the full §31 manual
walkthrough (create bucket → create prompt → drag reorder → copy →
reload → trigger the global hotkey with the main window closed →
confirm the capture lands in the last-active bucket) still needs to
happen on a machine with an actual display — most likely yours.
