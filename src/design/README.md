# Design system

The files in this folder are copies from
[michel-albert-design](https://github.com/exhuma/michel-albert-design),
commit `722459d`. Don't edit them here: change the design system and copy
them again.

| File | Source |
|---|---|
| `tokens.css` | `design/site/tokens.css` |
| `components.css` | `design/site/components.css` |
| `components.mjs` | `design/components.mjs` |
| `backdrops.mjs` | `design/backdrops.mjs` |
| `fonts/` | `packages/sphinx/src/michel_albert_sphinx/static/fonts/`, without the italics |

Two files are promptpad's own:

- `fonts.css` is `design/site/fonts.css` with the addresses changed to
  `fonts/`, because the app must not load fonts from the network.
- `components.d.mts` holds the types of the functions promptpad calls.

To update, copy the files again, note the new commit above, and check the
changes in `components.mjs` against `components.d.mts`.

The fonts are under the SIL Open Font License 1.1, see `fonts/OFL-*.txt`.
