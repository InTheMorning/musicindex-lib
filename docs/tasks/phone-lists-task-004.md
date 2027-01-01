# Phone Lists Task 004: One List Menu With Groups

The crate gives the complete list menu of each phone list. The app draws the groups and holds no rule for them. The owner is
musicindex ADR 0181 R-PHONEMENU-2 to R-PHONEMENU-6. Read
`/home/citizen/build/musicindex/docs/adr/0181-each-phone-list-has-one-list-menu.md` and R-CLIENT-6 of ADR 0180 in the same
folder. Also read `docs/tasks/phone-lists-task-001.md` and `docs/tasks/phone-lists-task-002.md`.

Write prose and comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Change no file outside this repository. Put a temporary file of more than 100 MB in `target/`, and delete your temporary files.

## Work

1. `api/src/phone_list.rs`: `ListMenu` becomes this type. Delete `SortEntry`, `LayoutEntry` and the old fields. The field
   `sort_name` and the field `layout` of the menu go away, because the control shows only a symbol. `ListArrangement.layout`
   stays.

   ```rust
   pub struct ListMenu {
       /// The groups in display sequence, with a separator between two groups.
       pub groups: Vec<ListMenuGroup>,
       /// An entry of Show that is not the default is active.
       pub filter_active: bool,
       pub accessible_name: String,
   }
   pub struct ListMenuGroup {
       /// The heading. A group with no heading shows no check mark.
       pub title: Option<String>,
       pub entries: Vec<ListMenuEntry>,
   }
   pub struct ListMenuEntry { pub choice: ListMenuChoice, pub label: String, pub checked: bool }
   pub enum ListMenuChoice {
       Sort { sort: ListSort }, Show { show: ListShow }, View { layout: ListLayout }, Shuffle, Clear, Select,
   }
   /// The filter of a list. The first entry is the default.
   pub enum ListShow { AllReleases, DownloadedOnly, PrivateFeedsOnly }
   ```

2. One private builder makes each menu. It gets the possible groups and gives `None` when no group is left. The sequence is
   Sort, Show, View, then the group of Shuffle and Clear, then Select. A group of Sort or View with fewer than two entries is
   absent. No other function makes a `ListMenu`.
3. The accessible name is "List Options" when the menu has no state to give. Else it is "List Options, now " and the parts
   with ", " between them: the current sort when the menu has Sort, the active filter when it is not the default, the current
   view when the menu has View. Delete the Fluent messages `list-sort-view-now`, `list-sort-now` and `list-view-now`.
   The French text is « Options de la liste », then « Options de la liste, actuellement … ».
4. `library_list_menu(list: LibraryList, state: &LibraryMenuState, language: Language) -> Option<ListMenu>` is a new function in
   `api/src/phone_list.rs`. `LibraryMenuState` has `sort: ListSort`, `show: ListShow`, `layout: ListLayout`, `row_count: u32`
   (the rows that the list shows), `selectable_count: u32` and `selecting: bool`.
   - Sort is `LibraryList::sorts`, and View is Rows and Tiles. They show from two rows.
   - Show is only on `Releases`. It shows from one row, and with no row while its filter is not the default. A filter of a
     different list has no effect and no mark.
   - Select shows with one or more selectable rows. It does not show while `selecting` is true, and never on `Playlists`
     (Rainbrook ADR 0046 item 7).
5. `PlaybackQueue::list_menu(&self, selecting: bool, language: Language) -> Option<ListMenu>` gives the menu of Queue from
   `rows()`:
   - Shuffle shows when `can_shuffle_up_next` is true. Clear shows when Up Next has a row. Select shows when Up Next or
     Next from has a row. In Select mode, there is no menu.
   - `can_shuffle_up_next` becomes private, and its binding goes away. Replace its case steps with `list_menu` steps.
6. Search results get the menu also. `ListSort` gets the value `Relevance`, which is the sequence of the node and has the
   label of the apps (`Relevance`, « Pertinence »). Delete `SearchSort` and its binding `SearchListSort`, and use `ListSort` in
   `SearchListEvent::Sort` and `SearchListView.sort`. Keep the sort code in one place.
   - The sorts of Search are, in sequence: Relevance, A to Z, Z to A, Newest, Oldest. The first is the default. An event with
     a different sort has no effect. No other list accepts `Relevance`, and a saved `Relevance` of such a list is ignored.
   - `SearchScopeView` and `SearchAllView` get `menu: Option<ListMenu>` with only Sort. The menu of a scope shows from two
     rows of that scope. The menu of All shows when one of its groups has two or more rows.
7. Search and Browse, the sections of an artist page, the episodes and the page of a group of singles get no Select and no
   Show. Their sorts, views and conditions do not change.
8. Texts for `language/texts/en.ftl` and `language/texts/fr.ftl`. Keep the present names of the sorts and views.

   | English | French |
   | --- | --- |
   | Show | Afficher |
   | All releases | Toutes les sorties |
   | Downloaded only | Téléchargées uniquement |
   | Private feeds only | Flux privés uniquement |
   | Shuffle | Aléatoire |
   | Clear | Effacer |
   | Select | Sélectionner |
   | Relevance | Pertinence |

9. `ffi/`: bind the changes as UniFFI records and enums with the same names. `library_list_menu` is an exported function, and
   the queue object gets `list_menu(selecting, language)`. Change the Swift and Kotlin runners.
10. `api/README.md`, "Phone list controls", and the queue and search parts: describe the new contract. Do not change
    `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Menu and saved selection | extend | api/src/phone_list.rs | It has the sorts, the layouts and the present menu. |
| Library sorts | extend | api/src/library/lists.rs | `ListSort` gets Relevance. `LibraryList::sorts` gives the sorts. |
| Queue rows | reuse | api/src/player/queue.rs | `rows` gives Up Next and Next from, and `can_shuffle_up_next` gives the state of Shuffle. |
| Search list | extend | api/src/search_list.rs | It has the sort of the results and the scopes. |
| Case runners | extend | api/tests/common/phone_lists.rs | `menu_json` writes the menu for each Rust test. |

## Acceptance criteria (mechanical)

Put the cases in `api/cases/`, so that the Rust, Swift and Kotlin runners use them. Change the expected menus of the present
cases to the new form, and change nothing else in these cases.

1. The groups and entries of each `PhoneList` and each `LibraryList` with 0, 1 and 2 rows. No `PhoneList` gives Select.
2. Each value of Show on Releases gives the correct mark. A sort or a view that is not the default gives no mark.
3. Releases with no shown row and an active filter has the group Show and no Sort, View or Select.
4. The accessible name in English and French for each combination of Sort, an active filter and View, and for none of them.
   Use a unit test of the private builder for a combination that no list gives.
5. The menu of Queue with 0, 1 and 2 rows in Up Next, each with and without rows in Next from, and the same in Select mode.
6. The menu of each Library list in Select mode has no Select. With `selecting` and only Select left, there is no menu.
7. The search menu for 0, 1 and 2 rows in a scope and in All, for each sort, in English and French. A Page Order event in
   Search has no effect. A Relevance event in the Library and a saved `Relevance` of a `PhoneList` have no effect.
8. These commands pass: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a runner cannot start in your
   sandbox, give the cause in the report.
9. A search for `SearchSort`, `SearchListSort`, `SortEntry`, `LayoutEntry`, `sort_name` of a menu and `canShuffleUpNext` in the
   code finds nothing.

## Acceptance criteria (visual)

None. ADR 0181 gives its visual checks to the operator, after the two apps use this change.
