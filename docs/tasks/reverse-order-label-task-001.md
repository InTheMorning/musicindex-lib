# Reverse Order Label Task 001: The Menu Entry Has The Words "Reverse order"

The reverse entry of the ⋯ menu shows "Reverse". The phone apps must show "Reverse order".

The owners are musicindex ADR 0166 R-PAGEHEADER-1 item 3 and ADR 0122, "The Phone Lists". The accessible name does not
change. ADR 0054 R-LIST-14 item 3 owns it.

## Work

1. `language/texts/en.ftl`: `page-reverse = Reverse order`.
2. `language/texts/fr.ftl`: `page-reverse = Inverser l’ordre`. Use the character ’ (U+2019). The iPhone app has this text.
3. `api/cases/page-actions-cases.json`: change each `"title": "Reverse"` to `"title": "Reverse order"`. Do not change
   an `accessible_name`. Do not format the file again.
4. `api/src/page_header.rs` and `ffi/src/api.rs`: the documentation of the field `title` says
   `The visible words "Reverse order" (musicindex ADR 0166 R-PAGEHEADER-1 item 3).`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Text catalog | extend | language/texts/en.ftl | It has the message `page-reverse`. |
| Reverse entry | reuse | api/src/page_header.rs | `reverse_item` gives the title from the catalog. |

## Acceptance criteria (mechanical)

1. `reverse_item` gives the title "Reverse order" in each case with an item.
2. `cargo test` passes in `language` and `api`.

## Constraints

Do not commit. Change only the five files of "Work".
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
