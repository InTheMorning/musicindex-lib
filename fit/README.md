# Fit and UI checks

`web/fit-check.mjs` gives browser fit checks and UI checks.
musicindex ADR 0065 and ADR 0148 own the rules.
The website and Studio keep copies of the module from a pinned commit.
Research: `research_notes/agent-ui-checks/README.md` in `../musicindex-research`.

## App boundary

The app walk runs the page helpers and reads their results through the browser protocol.
The walk injects `vendor/axe-core/axe.min.js` before it runs axe.
Each app keeps its own baseline list and reports new gate findings.
The overflow check finds cuts at the right edge, but not at other edges.

## Check

Run `node --test fit/tests/fit_check.test.mjs` from the repository root.
