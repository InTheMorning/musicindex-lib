# Search Task 006: The Name Keys And The Match Fold In The Browser

Owner: musicindex ADR 0117 R-CORE-1 and R-CORE-5 (one case file for each implementation), Stophammer ADR 0090 (the
order key). The orchestrator session sent this task on 2026-12-22 for Studio, whose browser code has no build step
(Studio ADR 0016).

Status: done on 2026-12-22. Studio does not use the module at this time.

## Result

- A comparison of the module with the crate over each Unicode code point, in three texts for each, gave the same keys.
  The exception is 4,804 code points that are newer than the Unicode version of Deno 2.9.8. A browser with older
  Unicode data can have the same exception. This comparison ran before the correction of U+02BC below. The case file
  covers the correction in Rust and in JavaScript.
- The comparison with Stophammer (`fold_search_text`) found a defect in `fold_match_text`. It kept U+02BC between two
  letters, because Unicode gives that character as a letter. The node removes it. The crate and the module now remove
  it too.

## Goal

Studio filters and sorts lists in the browser. Give it the same match fold, order key and heading letter as the crate.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Order key, heading letter and letter fold | extend | search/src/name_order.rs | The module is a port, and the crate stays the reference. |
| Match fold | extend | search/src/library_match.rs | `fold_match_text` becomes public. |
| Vector file of the order key | reuse | search/cases/order-key-vectors.json | The file is a copy from Stophammer, so it does not change. |
| Browser module | new | search/web/name-keys.mjs | Searched `search/web/`, `fit/web/` and `feed/web/`. No module has the name keys. |
| Test of a browser module | extend | search/tests/query_text_module.test.mjs | The new test has the same form in its own file. |

## Files

- Change: `search/src/library_match.rs` (only the visibility and the documentation of `fold_match_text`), and
  `.github/workflows/ci.yml`.
- Add: `search/web/name-keys.mjs`, `search/cases/name-keys-cases.json`, `search/tests/name_keys_cases.rs` and
  `search/tests/name_keys_module.test.mjs`.
- Do not change another file. A different agent changes `fit/` at the same time.

## The Module

1. The module has no dependency, no state and no I/O. A page imports it with no build step.
2. The exports are `sortKey(text)`, `foldMarks(text)`, `orderKey(text)`, `headingLetter(orderKey)`,
   `foldMatchText(text)`, `compareKeys(a, b)` and `ORDER_KEY_OTHER_GROUP`.
3. Each function gives the same text as the Rust function: `sort_key`, `fold_marks`, `order_key`, `heading_letter` and
   `fold_match_text`. Port each step in the same sequence, over code points and not over UTF-16 units.
4. The Unicode tests are: white space is `\p{White_Space}` and not `\s`, a combining mark is `\p{M}`, `is_alphabetic`
   is `\p{Alphabetic}`, and `is_alphanumeric` is `\p{Alphabetic}` or `\p{N}`. Use no function that reads the locale.
5. `compareKeys` gives -1, 0 or 1 by code point, for `Array.prototype.sort`. The operator `<` compares UTF-16 units,
   so it gives a different sequence for a character above U+FFFF.
6. The head comment names the owners, tells that an app keeps a copy with the same bytes, and names the case files.

## The Case File

1. `search/cases/name-keys-cases.json` has the lists `fold_match_cases` (`name`, `text`, `expected`), `heading_cases`
   (`name`, `text`, `expected`: the heading letter of the order key of the text) and `sequence_cases` (`name`,
   `names`, `expected`: the names sorted by the order key, then by the name, each by code point).
2. Cover each rule of `fold_match_text`: diacritics, the letters with no decomposition, each of the four apostrophes
   between two letters and at an end of a word, `&` with and with no spaces, initials with and with no last full stop,
   one letter with a full stop, `ft`, `ft.` and `featuring`, other punctuation, an empty text and a text with only
   punctuation. Also cover a full-width letter, a non-Latin text, an NFD text, U+FEFF, U+0085, a digit that is not
   ASCII, and the capital sigma at the end of a word.
3. A sequence case has a character above U+FFFF and one from U+E000 to U+FFFF that NFKD does not change.
4. Get each expected value from the rules, and then run the Rust code. Write an escape for each character that a
   person cannot see.

## Tests

1. `search/tests/name_keys_cases.rs` runs the case file on the crate.
2. `search/tests/name_keys_module.test.mjs` runs the case file and each vector of `order-key-vectors.json` on the
   module. It uses only `node:` imports, and `deno test -A` also runs it.
3. The CI step after `node --test search/tests/query_text_module.test.mjs` runs the new test.

## Acceptance Criteria

Each criterion is mechanical:

- The case file passes in Rust and in the module, and each vector of Stophammer ADR 0090 passes in the module.
- `cargo fmt --all --check` and `cargo clippy -p musicindex-search --all-targets --locked -- -D warnings` pass.
