# Fit Check Task 004: Content That A Box Cuts Off

Owner: musicindex ADR 0065 R-FIT-3 item 1 (the edge of a panel cuts a control or a text) and R-FIT-5. The orchestrator
session sent this task on 2026-12-22. The incident is Studio finding 217: at 761 px, the head of a page cut off its
title, its address, its hint and a button, and the walk gave no finding.

Status: done on 2026-12-22. The walk of the website with the new module gives no fault at 390 px and 761 px. The walk
of Studio did not run with it.

## The Cause

Three rules of `fit/web/fit-check.mjs` together hide the fault:

- `overflows` skips each element with an ancestor whose `overflow-x` is not `visible` and whose right edge is in the
  window. It does not examine whether that ancestor can scroll, or whether it cuts its content.
- The control part of `overflows` skips a control that clips, and it examines only controls.
- `edgeCuts` examines only the groups of the app, and it measures only the part of a text that the ancestors show.

The page does not scroll to the side, because the box clips. Thus the finding "the page" also does not show.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Overflow helper | extend | fit/web/fit-check.mjs | The new part is in `overflows`, so each walk gets it with its next copy. |
| Failure message | extend | fit/web/fit-check.mjs | `fitMessage` gets the text of the new box. |
| Browser test with the protocol | extend | fit/tests/fit_check.test.mjs | The new tests use its Chromium and its pages. |

## Files

- Change only `fit/web/fit-check.mjs` and `fit/tests/fit_check.test.mjs`. A different agent changes `search/` at the
  same time.

## The Rules Of The New Part Of `overflows`

1. A box that clips has the computed `overflow-x` `hidden` or `clip`. `auto` and `scroll` do not clip, because a
   person can scroll to the content. An element with the display `inline` or `contents` does not clip.
2. The content is each text node with a text and each `button`, `input`, `select`, `textarea`, `a[href]` and element
   with a role of the option `controls`. An image or a decoration is not in this check.
3. For each content rect, go up through the ancestors to `body`. Keep the visible part of the rect:
   - At an ancestor that scrolls, make the visible part smaller to its box. When nothing stays, stop with no finding.
   - At a box that clips, the rect is cut when its right edge is more than 1 px past the right edge of the padding
     box. Then give the finding, or skip it as rule 4 gives. Then make the visible part smaller and continue.
   - An element with the position `absolute` is not clipped by an ancestor that is not its containing block or above
     it. The same applies to `fixed`. An ancestor with a position, a transform, a filter, a perspective or a `contain`
     value for paint or layout is a containing block (`fixed` ignores the position).
4. An intended cut gives no finding:
   - An ellipsis: the box has a `text-overflow` that is not `clip`, its display is not a flex or grid container, and
     the content is in a line of that box itself. Thus each element between the content and the box has the display
     `contents` or an inline display. An ellipsis box that a different box cuts is still a finding, because a person
     does not see the ellipsis.
   - A line clamp: the box has a `-webkit-line-clamp` or `line-clamp` value that is not `none`.
   - A visually hidden element, as the existing function `hidden` finds it.
   - An element that a person cannot see. Use `checkVisibility` with `visibilityProperty`, `opacityProperty` and the
     older names of these options. The other parts of `overflows` keep their visibility test.
   - A box with a padding box of at most 1 px in one of the two directions, for example a closed side panel.
   - Content with no visible part in the vertical direction, for example in a closed disclosure with a height
     animation.
   - Content in an element that matches the new option `allowCut`, a selector. Its default is an empty text.
5. Give one finding for each box that clips: `{ fault: 'overflow', box: 'clip', text, detail }`. `text` is the label
   of the first cut content, with a maximum of 60 characters. `detail` gives the largest cut in px, the box as its tag
   and its classes or its id, and the number of the other cut texts and controls when there are some. Two boxes that
   cut the same content at the same edge give one finding, for the inner box.
6. An element that already has a finding for the window gives no second finding for the same content.
7. The new part examines only the right edge, as the window part does. It does not examine a vertical cut. State this
   in the comment.
8. The helper uses no name from outside its own body, because the walk sends its source to the page.
9. `fitMessage` gives the box, the size and the fix: let the grid column get smaller with `minmax(0, 1fr)` or
   `min-width: 0`, let the text wrap, or give the text an ellipsis.

Update the head comment, the comment of `overflows` and the list of the `box` values.

## Tests

Use the existing helper functions and give each case its own test or a table of pages:

- Findings: the head of Studio finding 217 (a grid with the columns `auto 1fr`, `overflow: hidden`, a long title and
  address with `white-space: nowrap`, a hint and a button) gives one finding. `edgeCuts`, `overlaps` and `wordBreaks`
  give no finding for it. Also a cut button, a cut text with `overflow-x: clip`, a cut text in a flex box with
  `text-overflow: ellipsis`, and an ellipsis box that an outer box cuts.
- No finding: the same head with `minmax(0, 1fr)` and a wrap, an ellipsis on the box, an ellipsis with an inline
  child, a line clamp, a visually hidden text, content with `visibility: hidden`, a scroll area in a box that clips, a
  closed box of 0 px, an absolute element that is not clipped, a cut image, and content that matches `allowCut`.
- The failure message names ADR 0065, the width, the box and the fix.

## Acceptance Criteria

Mechanical: `deno test -A fit/tests/fit_check.test.mjs` passes, and each existing test stays with no change of its
expected result.
