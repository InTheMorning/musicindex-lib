# Search

`musicindex-search` and `web/query-text.mjs` give query plans, field rows and notes.
musicindex ADR 0049, ADR 0112, ADR 0117 and ADR 0118 own the rules.
musicindex ADR 0128 owns the saved filter. Stophammer ADR 0090 owns the name order contract.
Research: `research_notes/search/shared-query-text.md` in `../musicindex-research`.

## App boundary

The app sends the planned requests and supplies host values for the field list.
The app applies other fields to Library rows, then sorts and groups the IDs.
The app sets plan options from node capabilities.

## Texts

The texts live in `../language/texts` (musicindex ADR 0162). Each function that gives a text gets the language.
The module holds a copy of the texts, because it has no import. Do not edit the block between `BEGIN TEXTS` and `END TEXTS`.
After a change to a `search-` or `kind-` text, run `deno run -A search/scripts/write-module-texts.mjs`.
`createQueryText({ language })` gives `fieldTable` and `kindLabel` in that language.

## Window groups

`src/window_groups.rs` and `web/window-groups.mjs` put the singles of one artist in groups by a window of days.
Each form runs `cases/window-groups-cases.json`. musicindex ADR 0169 owns the rule.
The app gives the group key, the resolved kind and the dates of each row. It also gives the texts and loads the pages.

## Copies and open work

Stophammer keeps its own name order functions and owns the order key vectors.
The website keeps a copy of the query module.
Studio keeps a copy of `web/name-keys.mjs`.

## Checks

Run `cargo test -p musicindex-search` from the repository root.
Run `node --test search/tests/query_text_module.test.mjs search/tests/name_keys_module.test.mjs`.
Run `node --test search/tests/window_groups_module.test.mjs`.
After a change to the examples, run `deno run --allow-net search/scripts/examples-give-rows.mjs`.
The last command checks the examples against the live node.
