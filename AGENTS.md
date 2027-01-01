# promptpad

Local-first Tauri desktop app for capturing and managing prompts during
agentic coding sessions — a "better Notepad" scratchpad. Open
work is tracked in the [GitHub issues](https://github.com/exhuma/promptpad/issues).

**Hard constraint:** no server component, ever — with the sole exception
of a small STUN/TURN-style signaling service for the future P2P sync
milestone (not yet built). Storage is plain files on disk (the workspace
folder), not a database or backend service.

## Quartermaster requirement

Call `mcp__quartermaster__resolve_kits` before any edit or plan, scoped
to the specific change being made — not once per project. Re-run it
whenever the task's direction shifts, a new subsystem is touched, or
after a context compaction. This is a standing behavior, not one-time
setup; left to model discretion it decays over a long session.

**Known gap:** this project's stack (Tauri + Rust) has no dedicated kit
yet — filed as
[exhuma/ai-instructions#15](https://github.com/exhuma/ai-instructions/issues/15).
`resolve_kits` currently mismatches Tauri/Rust tasks onto
`stack-fastapi-vuetify` / `module-fastapi` / `module-database-postgresql`
(a Python backend + Postgres stack) — **do not apply those kits here**,
this project has no backend server or database. Until the gap is filled,
rely on the tech-agnostic kits below directly rather than trusting
`resolve_kits`' stack match for this repo.

Tech-agnostic kits that do apply and are worth loading as relevant:

- `module-version-control` — Conventional Commits, atomic commits,
  branching, PR hygiene.
- `module-design-principles` — dependency inversion, cohesion/coupling,
  SOLID, DRY/YAGNI.
- `module-testing-strategy` — test pyramid, AAA structure, determinism,
  test doubles.
- `module-documentation` — line wrapping, audience-appropriate docs.
- `module-code-structure-limits` — function/module size and complexity
  limits.
- `module-ux-principles` — Nielsen's heuristics, feedback/status,
  error prevention, accessibility; relevant given this app's UI-heavy,
  keyboard-first interaction model.
- `module-interaction-core` — separating core interaction logic (intents,
  sequences, decisions) from delivery (the Tauri webview UI). Worth
  applying given the natural Rust-core / webview-UI split in a Tauri app,
  but see that kit's own "when not to apply this" guidance before forcing
  the split on genuinely thin CRUD code.
- `module-calver-release-channels` — used for `.github/workflows/
  release.yml`, but adapted: its 4-channel alpha/beta/rc/stable cascade
  with moving Docker-image-tag pointers doesn't apply (no Docker here).
  Collapsed to 2 channels (unstable/stable) mapped onto GitHub Releases'
  own `prerelease` flag and "Latest release" marker instead of a custom
  moving-pointer scheme. See `README.md`'s "Releasing" section.
- `module-changelog` — `changelog.in`, rendered with clproc. A pull
  request with a change users notice adds its row with the version
  `unreleased`. The release commit stamps the version and renders
  `CHANGELOG.md`.

No `.quartermaster.toml` pin exists yet in this repo.

## Project-specific direction

- Storage: plain files on disk are canonical — no IndexedDB/OPFS, no
  separate export/import feature.
- Quick-capture: system-wide global hotkey is in MVP scope from the first
  vertical slice, lands in the last-active bucket.
- AI titles: external LLM API call using the user's own key, stored in
  the OS keychain — never blocking; must degrade to a deterministic
  placeholder (first line of the prompt) if unavailable.
- Sync roadmap: LAN-only (mDNS) milestone before full internet P2P/WebRTC;
  conflicting concurrent edits become explicit conflict copies, not
  last-write-wins.
- Buckets: archive by default; permanent delete requires confirmation.
- Search: naive in-memory substring scan, no index.

## UI framework route

Decided: Reka UI + hand-written CSS (`module-vue-ui-toolbelt` route 2),
not Vuetify — Vuetify's Material look reads as enterprise PM/dashboard
software (Jira/Linear/Notion-adjacent), which this app should avoid; Reka UI's unstyled ARIA-compliant primitives keep the UI a
plain, unbranded "better Notepad" while still getting correct
keyboard/focus/ARIA behaviour for free. The look comes from the
michel-albert-design system, copied into `src/design/` (its README says
from where and how to update it; never edit the copies). Component styles
are hand-written `<style scoped>` CSS per component that reads its tokens
(`--ink`, `--surface-200`, `--accent`, ...) and its `ma-` classes, no CSS
utility framework.

Note: the `reka-ui` package itself is **not** an installed dependency yet
— the UI is all semantic HTML, and the dialogs use the native `<dialog>`.
Add `reka-ui` only once a component genuinely needs a headless primitive,
per the "every dependency needs justification" rule — don't install it
speculatively.

## Repo layout

- `crates/promptpad-core/` — plain Rust domain logic (data model, on-disk
  storage engine, fractional-index ordering math). Zero Tauri imports on
  purpose, so it's independently unit-testable (`cargo test -p
  promptpad-core`) without the GTK/webkit toolchain `src-tauri` needs.
- `src-tauri/` — the Tauri app: thin `#[tauri::command]` handlers in
  `src/commands/` that call into `promptpad-core`, plus `tray.rs`,
  `menu.rs`, `state.rs` (settings and open workspace), `hotkey.rs` (global
  shortcuts), and one `*_window.rs` per window.
- `src/` — the Vue 3 + TypeScript frontend, one entry point per window:
  the main window (`App.vue`), the always-on-top capture window
  (`CaptureApp.vue`, opened by the global hotkey) and the user guide
  (`guide-main.ts`, built from `docs/user-guide.md`).
- `docs/user-guide.md` — the user documentation, with screenshots in
  `docs/images/`. Update both when the UI changes.
- `SETUP.md` — first-time Linux dev environment setup (system packages,
  Rust, scaffold).

## Tauri ACL gotcha (learned the hard way)

Two distinct things both gate what a window's JS can do, and it's easy to
conflate them:

- **App-defined `#[tauri::command]` functions are NOT gated by
  capabilities at all.** Once registered in `invoke_handler!`, any window
  can call any of them regardless of what's listed in its
  `capabilities/*.json` -- see `src-tauri/capabilities/capture-window.json`'s
  own description for detail. Listing them there (e.g.
  `"allow-create-bucket"`) does nothing and will fail to parse besides
  (identifiers must be kebab-case).
- **Core/plugin commands (window, event, clipboard-manager, etc.) ARE
  gated**, and each has its own narrow "default" permission set that
  often excludes mutating operations. `core:window:default` includes
  read-only queries (`is-focused`, `inner-size`, ...) but **not**
  `allow-hide`, `allow-show`, or `allow-set-focus` -- a real bug shipped
  here because of this: `capture-window.json` granted only `core:default`,
  so `getCurrentWindow().hide()` (called from the capture box on Escape,
  and after a successful save) silently failed. The failure mode is a
  rejected JS promise at runtime, not a compile error -- easy to miss
  without actually exercising the flow. Check
  `<crate>/permissions/<module>/autogenerated/reference.md` in the
  installed `tauri` crate's source (under `~/.cargo/registry/src/`) for
  the authoritative default-permission list per module rather than
  guessing.
