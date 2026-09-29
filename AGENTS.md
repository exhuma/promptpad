# promptpad

Local-first Tauri desktop app for capturing and managing prompts during
agentic coding sessions — a "better Notepad" scratchpad. Full spec:
Vikunja task #713 (Agentic Helper project), attachment
`agentic-prompt-scratchpad-spec-v2.md`.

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

No `.quartermaster.toml` pin exists yet in this repo.

## Project-specific direction (from spec v2, see task #713 for full detail)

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

Not yet decided — Tauri is frontend-framework-agnostic. If/when `module-
vue-ui-toolbelt`'s Vuetify-vs-Reka-UI question becomes relevant (i.e. if
Vue is chosen for the webview UI), follow its "ask, don't infer" rule and
record the decision here once made.
