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

## Development

See [SETUP.md](./SETUP.md) for first-time Linux environment setup
(system packages, Rust, running the app). Short version, once set up:

```sh
npm install
npm run tauri dev       # run the app
cargo test -p promptpad-core   # run the storage-engine/data-model tests
```
