# Task 002: The Shared UI Checks Of The Web Apps

Owner: musicindex ADR 0148 R-UICHECK-1 to R-UICHECK-3. The operator accepted ADR 0148 on 2026-12-18. The
orchestrator session sent this task on 2026-12-18. The handoff is
`research_notes/agent-ui-checks/adr-0148-handoff.md` in `../musicindex-research`, section "lib".

Status: done on 2026-12-18.

## Goal

Add the UI checks of ADR 0148 to the browser module of ADR 0065. Give the term list format and one vendored
axe-core file. The website and Studio copy the module and the file, and run the checks in their walks.

## Files

- Read: the ADR above, the handoff, `fit/web/fit-check.mjs` and `fit/tests/fit_check.test.mjs`.
- Change: `fit/web/fit-check.mjs`, `fit/tests/fit_check.test.mjs` and `AGENTS.md`.
- New: `fit/vendor/axe-core/axe.min.js`, `fit/vendor/axe-core/LICENSE`, `fit/vendor/axe-core/LICENSE-3RD-PARTY.txt`
  and `fit/vendor/axe-core/README.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Finding form and failure message | extend | fit/web/fit-check.mjs | The new faults use `{ fault, text, detail }` and `fitMessage`. |
| Browser test with the protocol | extend | fit/tests/fit_check.test.mjs | The new tests use its Chromium and its protocol calls. |
| Accessibility rule engine | new | fit/vendor/axe-core/axe.min.js | Searched musicindex-lib, the website and Studio: no rule engine. ADR 0148 R-UICHECK-3 names axe-core. |

## Selections Of This Session

ADR 0148 leaves the path, the names and the term list format to this session.

1. The checks are in `fit/web/fit-check.mjs`. Thus each app copies one module and one byte check stays.
2. `unnamedControls(tree)` reads the result of `Accessibility.getFullAXTree`. `controlNames(tree)` gives the names of
   the buttons, links, tabs and menu items for the label check.
3. The term list is a JSON object with an array `terms`. Each entry has `job`, `label` and `forbidden`. The comment
   above `termListFaults` gives an example. The compare ignores the case and the spaces at the two ends.
4. `termListFaults(list)` gives `label-two-jobs` and `term-list-format`. `labelFindings(list, names)` gives
   `forbidden-label` faults and `unlisted-label` report lines. A name that is the label of an entry is correct. This
   is also true when a different entry forbids it, because the walk cannot know the job of a control.
5. A report line is a finding with `report: true`. A finding with no `report` field is a fault, as before.
6. `axeRun` runs in the page and gives the violations in a form that the protocol returns by value.
   `axeFindings(results)` gives the faults and the report lines. `contrastFindings(results)` reads the rule
   `color-contrast`, and `axeFindings` skips it.
7. `fitMessage(finding, width, page)` has a third argument with the name of the page or the sheet.
8. The vendored file is axe-core 4.14.1 from the npm package. `fit/vendor/axe-core/README.md` gives the source and the
   integrity value.

Operator choice: the orchestrator session selected the axe rule `color-contrast` for the contrast check on
2026-12-18, because Chromium 158 has no `Audits.checkContrast`. ADR 0148 has a revision line for it.

## Open

None.

## Acceptance criteria

Mechanical:

1. `fit/tests/fit_check.test.mjs` gives the page with no fault to each check, and it gives no fault.
2. The test has one fault of each kind: a control with no name, a contrast fault, an axe fault, one label for
   two jobs, an incorrect term list entry and a forbidden control name. It also has a report line of each kind.
3. The test checks that each new message names ADR 0148, the rule, the page, the width and the fix.
4. The earlier tests of ADR 0065 pass.

Visual: none.
