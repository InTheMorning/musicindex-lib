# Task 003: The Baseline List Of The UI Checks

Owner: musicindex ADR 0148 R-UICHECK-4 items 4 to 7. The operator decided the ratchet gate on 2026-12-18. The
orchestrator session sent this task on 2026-12-18.

Status: done on 2026-12-18.

## Goal

Give the web apps a stable key for a finding. Compare the findings of a walk with a baseline list. Make sure
that a disabled control gives no contrast finding. The sheet check of Studio reported a visually hidden text. Make
sure that the fit helpers do not report it.

## Files

- Read: the ADR above, `fit/web/fit-check.mjs`, `fit/tests/fit_check.test.mjs` and the sheet check in
  `scripts/drive-ui.mjs` of `../musicindex-studio`.
- Change: `fit/web/fit-check.mjs`, `fit/tests/fit_check.test.mjs` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Finding form and failure message | extend | fit/web/fit-check.mjs | The baseline findings use `{ fault, text, detail }`, `report: true` and `fitMessage`. |
| Edge cut and overflow helpers | extend | fit/web/fit-check.mjs | Each helper gets the visually hidden skip in its own body. |
| Browser test with the protocol | extend | fit/tests/fit_check.test.mjs | The new tests use its Chromium, its pages and its axe run. |

## Selections Of This Session

ADR 0148 leaves the key form, the list format and the function names to this session.

1. `findingKey(finding)` gives `{ check, rule, element }`:
   - An axe finding: `axe`, the axe rule and the axe selector.
   - A low-contrast finding: `low-contrast`, `color-contrast` and the axe selector.
   - An unnamed control: `unnamed-control`, the role and the name of the nearest named landmark.
   - Each other finding: its fault, the box of an overflow or an empty text, and its text.
2. The key of an unnamed control has no selector, because the accessibility tree gives none. Thus two unnamed
   controls with one role in one landmark have one key, and one entry covers the two.
3. The baseline list is a JSON object with one array `findings`. Each entry has `check`, `rule`, `element` and
   `cause`. The cause is the comment of item 7. The comment above `GATE_CHECKS` gives an example.
4. `isGateFinding(finding)` is true for an unnamed control, a low-contrast finding and an axe finding that is not a
   report line. The phone audit issue of item 5 is not in this module.
5. `baselineFindings(findings, baseline)` takes the findings of the whole walk, at all widths and on all pages. It
   gives `baseline-format` faults for the list, each gate finding with no entry as a fault, and a `baseline-gone`
   report line for each entry that no gate finding has. A moderate axe finding does not keep its entry.
6. An entry with no cause, with a field that is not text, or with a key that an earlier entry has, is a
   `baseline-format` fault.
7. `baselineEntries(findings, cause)` makes a first list with each gate key one time. The session writes the true
   cause of each entry before the commit.
8. `edgeCuts` and `overflows` skip a visually hidden element and its content: an element or an ancestor with a box of
   at most 1 px by 1 px that clips with overflow, clip or clip-path. Before the change, a hidden text at the edge of
   its group was an edge cut, and a hidden text past the window edge was an overflow. `overlaps`, `wordBreaks` and
   `unsizedIcons` gave no finding for the same texts, so they have no skip.
9. When a hidden text makes the page scroll to the side, the overflow "the page" stays, because the scroll is real.
10. axe-core 4.14.1 skips a control with `disabled` or `aria-disabled="true"` in the rule `color-contrast`. The test
    shows it, and the module has no filter of its own.

11. The axe selector can hold page data, for example `span[title="Jun 21, 2025"]`. Then the key of one fault
    changes each day. The in-page helper `stableElements(targets)` gives the tag and the classes, or the id, of the
    element and of its two nearest ancestors with a class or an id. The walk puts the result in the field `element`
    of the finding, and `findingKey` uses it for an axe finding and a low-contrast finding. The helper comes from
    `tools/walk-fit.mjs` of the website, commit 4dff85a.

12. Studio runs its walk as separate cases, and each case sees only part of the baseline list. Thus the
    `baseline-gone` lines of one case are not true for the run. `mergeGateRuns(runs, baseline)` takes the findings
    or the `baselineEntries` result of each case. It gives the result of `baselineFindings` over the whole run. A
    gate key from an entries result gives one finding with `fromEntries: true`. The request came from Studio
    commit 87f1ad6.

## Open

None.

## Acceptance criteria

Mechanical:

1. The test gives the key of each kind of finding and shows that the key has no width.
2. The test shows that only a gate finding with no entry is a fault, that a gone entry is a report line, and that a
   moderate axe finding does not keep an entry.
3. The test shows each `baseline-format` fault and the two new messages.
4. The test shows that a hidden text and a hidden field at the edge of a group give no fit finding, and that a visible
   text at the edge is still an edge cut.
5. The test shows that a disabled button, a button with `aria-disabled="true"` and a disabled field with a pale text
   give no contrast finding, and that an enabled button gives one.
6. The test shows that two pages with other data give two other axe selectors and one stable key.
7. The test shows that two cases that each see half of the entries give gone lines alone, and that their merge
   gives only the entry that no case found. The test also shows the merge of entries results.
8. The earlier tests pass.

Visual: none.
