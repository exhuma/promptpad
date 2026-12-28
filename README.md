# promptpad

A local-first desktop scratchpad for capturing and managing prompts
during agentic coding sessions — a "better Notepad" for the
capture-work-copy-paste loop, not a task manager.

Full product spec: Vikunja task #713 (Agentic Helper project),
attachment `agentic-prompt-scratchpad-spec-v2.md`. See `AGENTS.md` for
the resolved architecture decisions (runtime, storage, UI framework) and
this repo's layout.

## Status

First vertical slice implemented: buckets, prompts, inline edit with
autosave, drag-and-drop reorder, copy-to-clipboard, and global-hotkey
quick-capture — all backed by plain files on disk, fully offline, no
server component of any kind. Compiles and passes its tests (see
`SETUP.md`'s "Verification status"); not yet run against a real display
or walked through end-to-end by hand.

## Keyboard

Everything works without a mouse. The app is in one of two modes, shown
at the left of the status bar by name and colour:

- **Navigate** (green): single keys are commands for the bucket or prompt
  that has the focus.
- **Edit** (amber): keys go into the text. `Enter` or a click into a text
  starts editing, `Esc` stops it. The text is always saved.

On macOS, `Cmd` works in place of `Ctrl`, except for quick capture. `?`
shows this list in the app.

| Keys | Action |
|---|---|
| `Ctrl+Shift+Space` | Quick capture, from any application |
| `Tab` / `Shift+Tab` | Next / previous area: buckets, prompts, status bar |
| `Ctrl+N` | New prompt, also while editing |
| `u` or `Ctrl+Z` | Undo deletes, moves, duplicates and new prompts |
| `U` or `Ctrl+Shift+Z` | Redo |
| `?` or `F1` | Show the shortcuts |
| **Prompts** | |
| `↑` `↓` or `k` `j` | Previous / next prompt |
| `Home` / `End` | First / last prompt |
| `Enter` | Edit |
| `c`, `y` or `Ctrl+C` | Copy to the clipboard |
| `d` | Duplicate, and edit the copy |
| `n` | New prompt; it goes away again if left empty |
| `x` or `Del` | Delete |
| `Alt+↑` `Alt+↓` or `K` `J` | Move the prompt up / down |
| `←` or `h` | Go to the buckets |
| **Buckets** | |
| `↑` `↓` or `k` `j` | Open the previous / next bucket |
| `Enter`, `→` or `l` | Go to the prompts |
| `n` | New bucket |
| `x` or `Del` | Delete the bucket and its prompts |
| **While editing** | |
| `Esc` or `Ctrl+Enter` | Stop editing |
| `Ctrl+Z` | Undo typing |

The open bucket is also the target of the next quick capture. In the
capture window, `Ctrl+Enter` saves and `Esc` closes. `Esc` keeps the text
for the next time, until you save it or quit the app.

## Development

See [SETUP.md](./SETUP.md) for first-time Linux environment setup
(system packages, Rust, running the app). Short version, once set up:

```sh
npm install
npm run tauri dev       # run the app
cargo test -p promptpad-core   # run the storage-engine/data-model tests
```

Wayland desktops find a window's icon through an installed menu entry.
`task desktop:install` adds one for the local release build, and
`task desktop:remove` removes it. Remove it before you install the `.deb`,
because it would hide the package's own entry.

## Releasing

`.github/workflows/release.yml` builds installers for Linux, macOS
(universal), and Windows, and publishes them to a GitHub Release,
triggered by pushing a CalVer tag:

```
vYYYY.M.D                  # stable -- becomes GitHub's "Latest release"
vYYYY.M.D-alpha.N           # unstable
vYYYY.M.D-beta.N            # unstable
vYYYY.M.D-rc.N              # unstable
```

To cut a release, bump the version in one step with `Taskfile.yml`
(`crates/promptpad-core/Cargo.toml` is intentionally left alone — it's
an internal-only crate with no user-facing version):

```sh
task version:bump VERSION=2026.9.29-alpha.1   # or VERSION=2026.9.29 for stable
git diff                                       # review, then commit
git tag v2026.9.29-alpha.1
git push origin v2026.9.29-alpha.1
```

`task version:current` prints the current version if you need it before
deciding the next one.

A version mismatch across those three manifests fails the workflow
immediately (before the multi-platform build even starts) with an
actionable error naming the offending file — see
`scripts/check_version_sync.sh`. `scripts/derive_channel.sh` decides
whether the release is marked a GitHub "prerelease" (any `-alpha.`/
`-beta.`/`-rc.` suffix = unstable) or the new "Latest release" (no
suffix = stable). Run `scripts/test_release_scripts.sh` after touching
any of these scripts.

**Windows quirk:** WiX (the MSI bundler)'s legacy `ProductVersion` is
strictly `Major.Minor.Build` (Major ≤ 255, Minor ≤ 255, Build ≤ 65535),
which a 4-digit CalVer year as "major" violates outright — no amount of
pre-release-only massaging fixes it. The workflow's Windows leg patches
its own ephemeral checkout's `tauri.conf.json` to an MSI-legal numeric
triple (`major = year % 100`, `minor = month`,
`build = day*1000 + channel*100 + (N mod 100)`, e.g.
`2026.9.29-alpha.2` → `26.9.29102`) via
`scripts/windows_msi_version.sh`, purely for that platform's build —
the committed version and the release tag itself are unaffected.
