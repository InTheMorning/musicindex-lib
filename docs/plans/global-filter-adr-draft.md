# ADR 0128: One Saved Filter Applies To Each Catalog Request

This file is the draft text of musicindex ADR 0128. The musicindex-lib session wrote it on 2026-12-09 for the
orchestrator session. The musicindex session commits it as `docs/adr/0128-one-saved-filter-applies-to-each-catalog-request.md`.
This draft states no rule until that commit exists. After that commit, the ADR in `../musicindex` is the owner, and
this file is deleted.

- Status: Accepted on 2026-12-09. The operator selected method B in a wider form (the operator choice at the end of
  "Orchestrator Check" in `research_notes/search/global-host-filter-findings.md` of `../musicindex-research`, commit
  `fc91468`). The orchestrator session sent the request with five points to decide. The musicindex-lib session
  wrote the rules from them, and the operator can change each rule. No test enforces each rule yet, so this record
  stays current.
- Date: 2026-12-09
- Owner: operator
- Bar: crosses repositories. The rules bind the crates and the bindings of `../musicindex-lib`, HitIt, Rainbrook and
  Rainbrook for Android, and they use a Stophammer capability.
- Changes: ADR 0062 R-QUERY-14 item 2 (a warning for a host value of the saved filter) and R-QUERY-16 item 2 (one
  function for each field of the saved filter on a Library row).
- Changes: ADR 0112 R-QUERY-18 item 5. Each request of a type also gets the fields of the saved filter that its route
  takes.
- Uses: ADR 0049 (the query text), ADR 0117 R-CORE-1 (shared client logic in musicindex-lib), ADR 0125 R-API-1 (the
  API client), Stophammer ADR 0100 items 15 to 21, Stophammer ADR 0124 §3 and Stophammer ADR 0126 items 53 to 62
  (commit `d41c51e`).

This record is in the `docs/` tree. It applies to HitIt, Rainbrook and Rainbrook for Android, and to the crates
`musicindex-search` and `musicindex-api` and the binding `musicindex-ffi` of `../musicindex-lib`.

## Terms

- **Saved filter**: one query text that a person saves in the settings of an app, for example `-host:wavlake.com`.
  This record names it. It is not a term of a different record.
- **Catalog request**: a request to `GET /v1/search` or to a list route of Stophammer ADR 0126 item 53. A request to
  `GET /v1/hosts`, to a feed read or to the capabilities is not a catalog request.
- **Not fully filtered**: a result of this record. The request goes to the node without one or more fields of the
  saved filter, because the route cannot apply them.

## Context

On 2026-12-09 the operator asked for one global filter in each catalog view. The example is `-host:wavlake.com`:
9,183 of 10,416 feeds (88.2%) are on `wavlake.com` or `feeds.wavlake.com`.

The findings note measured the list routes. A list route ignored `not_host` and gave HTTP 200 with the same body. A
filter in the client needed 2 to 17 requests to fill 20 rows. Thus the operator selected a server filter.

Stophammer ADR 0126 items 53 to 62 give the server contract:

- The five list routes `/v1/feeds/recent`, `/v1/feeds/by-name`, `/v1/feeds/playlist-publishers`,
  `/v1/artist-names` and `/v1/live-items` take the filter fields of `/v1/search` (item 53).
- A route applies a field to one row type, and it refuses a field that it cannot apply with HTTP 400
  `unsupported_filter` (items 54 and 55). An older node ignores each field (item 52).
- `GET /v1/node/capabilities` gives `list_filters`, a map from route to row type to the field names (item 61).
  `search_filters` gives the field names of `/v1/search` for each type.
- `medium` and `q` are not fields of the shared filter (item 53).

A host value needs the full host name. `not_host=wavlake` does not remove the feeds of `wavlake.com`, because the
match of Stophammer ADR 0100 item 20 reads the same host or a subdomain.

## Decision

### R-QUERY-24: The saved filter is a query text

1. The saved filter is a query text. The app stores the text. The crate parses it with the parser of ADR 0049
   R-QUERY-1. An empty text is no filter.
2. The saved filter takes these terms:
   - The positive fields `artist:`, `title:`, `release:`, `kind:` with `album`, `ep` or `single`, `after:`,
     `before:`, `duration:`, `host:` and `role:`.
   - The exclusions: a `-` word, a `-` phrase, `-artist:`, `-title:`, `-release:`, `-host:` and `-role:`.
3. The crate refuses the text, with one error for each cause, when the text has one of these terms:
   - A field value error of ADR 0049 R-QUERY-1, ADR 0062 R-QUERY-14 or ADR 0118 R-QUERY-23.
   - A word or a phrase with no `-`. `q` is not a field of the shared filter (Stophammer ADR 0126 item 53).
   - `in:` or a Library field (`is:`, `playlist:`, `has:`). The saved filter applies to the catalog.
   - `kind:playlist`. It gives `medium`, and `medium` is not a field of the shared filter.
   - A `-` before `kind:`, `after:`, `before:` or `duration:`. The node has no such exclusion.
   - `kind:` terms with no common kind, or more than 10 exclusions.
   - `kind:` terms that give no catalog parameter. `kind:ep` alone gives none (ADR 0049 R-QUERY-6), so a list
     with it gets no kind filter.
4. When the crate refuses the text, the app keeps the previous saved filter and shows each error. Each error has a
   text that the app shows.
5. The crate gives a warning for a value of `host:` or `-host:` that has no dot and is not an address in square
   brackets. An example is `-host:wavlake`. The warning tells the person to use the full host name, for example
   `wavlake.com`. The app saves the text and shows the warning. A host with no dot is possible, so this is not an
   error. This item changes ADR 0062 R-QUERY-14 item 2 for the saved filter only, and not for the query text of a
   search.

### R-QUERY-25: The saved filter and the filter of a request

1. The crate adds the saved filter to each catalog request that it builds. The filter of the request comes from the
   query text of a search, or it is empty for a list.
2. When the saved filter and the request have the same field, the two apply. The result is the rows that both keep:
   - A positive text field (`artist`, `title`, `release`) joins the two values with a space, as two terms of one
     query text do.
   - `kind` keeps the common kinds. `after` keeps the later day. `before` keeps the earlier day. `min_duration`
     keeps the larger value, and `max_duration` keeps the smaller value.
   - `host`: when one value matches the other with the rule of ADR 0062 R-QUERY-16 item 2, the request keeps the
     longer value. An example is `host:wavlake.com` with `host:feeds.wavlake.com`, which keeps `feeds.wavlake.com`.
   - `role`: two equal values keep the value. A publisher feed has a set of roles (Stophammer ADR 0124 §1), and
     `role` takes one token. Thus two different values do not give "no row". The request keeps its own value, and
     the saved value does not go (R-QUERY-26 item 5).
   - Each exclusion list keeps each value of the two lists. A value in the two lists is sent one time.
3. When no row can match, the crate sends no request and gives the result "no row". Two `host` values with only
   ASCII letters that do not match, and `kind` values with no common kind, give this result. When one of two
   `host` values that do not match has a letter that is not ASCII, the crate cannot compare them, because the node
   converts that value with the IDNA rules (ADR 0062, "What this record leaves open" item 1). The request then keeps
   its own value, and the saved value does not go (R-QUERY-26 item 5).
4. When the merged request has more than 10 exclusions, the crate sends no request. It gives the result "too many
   exclusions" with the note of ADR 0118 R-QUERY-8 for that cause.
5. The saved filter does not start a search. The plan of the query text decides if a search runs (ADR 0112
   R-QUERY-18). An empty query text sends no search, and a query text with only exclusions follows R-QUERY-18
   item 3. A list runs as before.
6. The crate does not copy `medium` from the saved filter. R-QUERY-24 item 3 refuses `kind:playlist`, so the saved
   filter has no `medium`. A list keeps its own `medium`.

### R-QUERY-26: The fields that a route takes

1. The app gives the capabilities answer to the crate. The crate reads `list_filters` and `search_filters` from it.
2. A list request gets a field of the saved filter only when `list_filters` lists its parameter name for that route
   and row type. The route key is the path after `v1/`, for example `feeds/recent`.
   - `feeds/recent` and `feeds/by-name` use the row type `publisher` with `medium=publisher`. They use `feed` with
     a medium that has an index row type. With `medium=all`, or with a medium that has no index row type, they take
     no field (Stophammer ADR 0126 item 54).
   - `feeds/playlist-publishers` uses `publisher`. `live-items` uses `feed`.
   - `artist-names` gives two row types in one list. It gets only the names that `list_filters` lists for each of its
     row types.
3. A search request for one type gets a field of the saved filter only when `search_filters` lists its parameter
   name for that type. The fields of the query text keep the rules of ADR 0062 R-QUERY-15, ADR 0112 R-QUERY-18 and
   ADR 0118.
4. One field can give more than one parameter. An example is `kind:`, which gives the track count parameters. The
   field goes with the request only when the route takes each of its parameters.
5. When a field of the saved filter cannot go with a request, the crate sends the request without it. The result is
   "not fully filtered", with the token of each field that did not go, for example `duration:`. The app then does
   not show the rows as filtered, and it shows the note that the crate gives.
6. A node with no `list_filters` gives "not fully filtered" for each list request with a saved filter. A failed or
   missing capabilities answer gives the same result.
7. The app does not filter the rows of a catalog request in the client when the result is "not fully filtered".
   Only the rows that the app stores (R-QUERY-27) get a filter in the client.
8. A change of the saved filter or of the capabilities answer opens each open list again from the first page. The
   list removes its rows and its cursor, because a cursor is valid only with the parameters of its request
   (Stophammer ADR 0126 item 56). The list ignores a response to a request with the previous filter.

### R-QUERY-27: The saved filter on the Library rows

1. An app with a Library applies the saved filter to its Library rows with one function of the crate. HitIt and
   Rainbrook do not each write their own match. This item changes ADR 0062 R-QUERY-16 item 2: the crate function
   applies each field of the saved filter, and `host:` keeps the rule of R-QUERY-16.
2. The app gives each row with the values that it has: the title, the artist, the release title, the host of the
   feed URL, the release kind, the release date and the track duration. Each value except the title can be absent.
3. The function is not the Library search. An empty saved filter keeps each row, and a saved filter with only
   exclusions keeps each row that no exclusion removes. A text field and a `-` word or phrase use the compare of
   the Library search (search task 004 in `../musicindex-lib`): it ignores case and diacritics, and a term matches
   a part of a word. A `-` word or phrase reads the title, the artist and the release title.
4. A row with no value for a positive field does not match it, and an exclusion of that field does not remove the
   row. This is the rule of ADR 0062 R-QUERY-16 item 3 for each field.
5. `role:` and `-role:` read a publisher feed. A Library row is a release or a track, so these two fields do not
   change the Library rows. The function gives the token of each field that it did not apply. When it gives a
   token, the app shows the Library rows as "not fully filtered", with the note of R-QUERY-26 item 5.

### Durable And Situational Rules

All rules of this record are situational. They hold while the apps have a saved filter and Stophammer ADR 0126
items 53 to 62 stay current.

## How This Decision Is Checked

Mechanical, in the CI of `../musicindex-lib`, with a recorded capabilities answer, because the Stophammer code is not
deployed:

- R-QUERY-24: the crate refuses each term of item 3 with its error, keeps an empty text as no filter, and gives the
  warning of item 5.
- R-QUERY-25: the crate merges each field of item 2, gives "no row" for each case of item 3 and "too many
  exclusions" for item 4, and does not start a search for an empty query text.
- R-QUERY-26: the crate selects the fields of each route and row type from `list_filters`, and of each search type
  from `search_filters`. It gives "not fully filtered" with the tokens for a field that a route does not take, and
  for a node with no `list_filters`, for `medium=all`, for two different roles and for a host that is not ASCII.
  A list with a new saved filter removes its rows and its cursor, and ignores a response to the previous filter.
- R-QUERY-27: the crate keeps and removes the Library rows of each field, keeps each row for an empty filter, and
  gives the tokens of `role:` and `-role:`.
- The Swift and Kotlin bindings run the same case file (ADR 0117 R-CORE-5).

Visual, for the operator, in each app after its change:

- A list with a saved filter shows the note of R-QUERY-26 item 5 when the node does not apply a field.
- The settings field shows an error of R-QUERY-24 item 3 and the warning of item 5.

## What This Record Leaves Open

1. The website and Studio have no saved filter. The JavaScript module of ADR 0049 R-QUERY-4 has no copy of these
   functions.
2. The settings screen of each app: its place, its label and its help text. Each app records them in its own ADR.
3. A `GET /v1/hosts` request for the value rows after `host:` (ADR 0112 R-QUERY-20) gets no saved filter, because it
   is not a catalog request.

## Alternatives Considered

### A filter in the client for each catalog row

The findings note measured 2 to 17 requests to fill 20 rows, and 10 to 20 times more data than the app shows. Rows of
`/v1/artist-names` and `/v1/live-items` have no feed URL. The operator selected the server filter.

### The request filter replaces the saved filter for the same field

A person who searches `host:feeds.wavlake.com` with the saved filter `-host:wavlake.com` then gets Wavlake rows,
although the setting removes them. The intersection keeps the setting true in each view. The cost is that a search
can give no row, and the app shows why.

### Refuse a host value with no dot

A host with no dot can be correct on a private network. A warning tells the person about the common error and keeps
the choice with the person.

## Consequences

- A person sets one filter and each catalog view applies it, on a node that gives `list_filters`.
- A list on an older node shows its rows with the note "not fully filtered". It does not show fewer rows than the
  node gives.
- The capabilities answer is an input of each list request. The app reads it before the first catalog request.
