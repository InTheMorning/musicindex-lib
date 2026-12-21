# Node Task 001: The Service Addresses Of A Node

Owner: musicindex ADR 0157 R-NODE-1 to R-NODE-5, and ADR 0137 R-COVER-1 item 6 as ADR 0157 changed it, at musicindex
commit `581a334`. The orchestrator session sent the task on 2026-12-21.

Status: done.

## Decisions

1. Main session choice, 2026-12-21: the new crate `musicindex-node` in the new folder `node/`. No crate of this
   repository has the subject. `fetch-guard` has `is_public_ip`, but it is the address test of a server fetch, and
   its default feature pulls an HTTP client. The address check of ADR 0157 reads only the text of the address. The
   crate has no network call (ADR 0121 R-IO-1). Its only dependency is `serde_json`.
2. The address check (R-NODE-1 items 3 to 5, R-NODE-5 item 1):
   ```rust
   pub fn check_base(text: &str) -> Result<String, AddressError>
   ```
   It gives the base with one `/` at the end removed. It does not remove a second one. It reads only the text, so
   that the JavaScript copy gives the same result. It does not trim spaces. It refuses the text when one of these is
   true:
   - The text does not start with `https://` or `http://` (lower case).
   - The text has `?` or `#`, or an ASCII space or control character.
   - The authority (the text after `://` up to the first `/`) is empty or has `@`.
   - The authority has a port that is not 1 to 5 digits with a value from 1 to 65535.
   - The scheme is `http` and the host is not a private address. The host of `[...]` is an IPv6 address. Else it is
     an IPv4 address in the form `a.b.c.d`, as `std::net::Ipv4Addr::from_str` reads it. A host name is never
     private, also `localhost` and a `.local` name. The private ranges are `10.0.0.0/8`, `172.16.0.0/12`,
     `192.168.0.0/16`, `127.0.0.0/8`, `fc00::/7` and `::1`. An IPv4 address in IPv6 form (`::ffff:0:0/96`) is not
     private. An IPv6 host with a zone (`%`) is refused.
   `AddressError` has the variants `Scheme`, `Form` and `NotPrivate`. `pub fn is_private_address(ip: IpAddr) -> bool`
   is public.
3. The service list (R-NODE-2, R-NODE-5 item 1):
   ```rust
   pub struct ServiceList { pub index: String, pub image_cache: Option<String>, pub lyrics: Option<String> }
   pub fn parse_service_list(bytes: &[u8]) -> Result<ServiceList, ServiceListError>
   ```
   Each base goes through `check_base`. A field that the crate does not know is ignored. A field `image_cache` or
   `lyrics` with the value `null` is no field. `ServiceListError` has these variants:
   - `Json`: the bytes are not JSON, or the JSON is not an object.
   - `Version`: `version` is missing or is not the integer `1`.
   - `MissingIndex`: `index` is missing or `null`.
   - `Base { service: Service, error: AddressError }`: a base is not a text, or `check_base` refuses it. A base that
     is not a text gives `AddressError::Form`.
   `Service` has the variants `Index`, `ImageCache` and `Lyrics`.
4. The bases of a client (R-NODE-3, R-NODE-4, R-NODE-5 item 2):
   ```rust
   pub enum ListResponse { Body(Vec<u8>), NotFound, Failed }
   pub struct Overrides { pub index: Option<String>, pub image_cache: Option<String>, pub lyrics: Option<String> }
   pub struct Services { pub index: String, pub image_cache: Option<String>, pub lyrics: Option<String> }
   pub fn node_services(node: &str, response: &ListResponse, overrides: &Overrides) -> Result<Services, ServicesError>
   ```
   - `Body` is the body of a 200 answer. The function parses it with `parse_service_list`.
   - `NotFound` is a 404 answer: the index base is the node address, and the other two services have no base.
   - `Failed` is each other result: a network error or a different status. It gives `ServicesError::Request`. The app
     then keeps its last good bases (R-NODE-6 items 2 and 4).
   - An override that is empty or has only spaces is no override. Each other override goes through `check_base` and
     replaces the base of its service only.
   - `ServicesError` has the variants `Node(AddressError)`, `Override { service, error }`, `List(ServiceListError)`
     and `Request`. The function checks the node address first, then the overrides, then the response.
5. `pub const DEFAULT_NODE: &str = "https://musicindex.org";` (R-NODE-1 item 2), and
   `pub fn service_list_url(node: &str) -> Result<String, AddressError>`. It gives the checked node address and
   `/.well-known/musicindex.json` (R-NODE-2 item 1).
6. The binding `ffi/src/node.rs` exports `check_base` as `check_node_address`, `parse_service_list`,
   `node_services`, `service_list_url`, `is_private_address` (as text input; a text that is not an IP address gives
   `false`) and the constant as the function `default_node()`. The binding copies the types, as `ffi/src/feed.rs`
   does. `ListResponse::Body` holds `Vec<u8>`. `musicindex-wasm` does not export the subject.
7. The case file `node/cases/node-cases.json` (R-NODE-5 item 4). Write the format in the key `"format"`. It has three
   sections:
   - `address_cases`: `text`, and `base` or `error` (`"scheme"`, `"form"` or `"not_private"`). Include an `http`
     address in each private range and an address just outside each range (`9.255.255.255`, `11.0.0.0`,
     `172.15.255.255`, `172.32.0.0`, `192.167.255.255`, `192.169.0.0`, `126.255.255.255`, `128.0.0.0`, `fbff::1`,
     `fe00::1`, `::2`). Include `http://localhost`, `http://nas.local`, `http://[::ffff:192.168.1.20]`,
     `http://[::ffff:c0a8:114]`, a port, an IPv6 address with a port, a base with and without one slash at the end, a
     base with two slashes, `https://`, a query, a fragment, a user name, `HTTP://10.0.0.1`, `ftp://a.example` and a
     zone.
   - `list_cases`: `body` (a JSON text, or a text that is not JSON), and `list` or `error` with `service` and
     `address_error` where they apply. Include the example of R-NODE-2, a list with an unknown field, and a bad list of
     each kind of R-NODE-2 item 5: a different `version`, `version` as the text `"1"`, no `version`, no `index`, a bad
     base for each service, a base that is a number, JSON that is not valid, and a JSON array.
   - `services_cases`: `node`, `response` (`{"body": "..."}`, `"not_found"` or `"failed"`), `overrides`, and
     `services` or `error`. Include a node with no list, an override of each service, an empty override, an override
     with only spaces, a bad override, a bad node address, a failed request and a bad list.
8. Point A, ADR 0137 R-COVER-1 item 6: `cover_address` in `feed/src/cover.rs` uses `musicindex_node::check_base` for
   `BASE` and removes its own check. `musicindex-feed` gets the dependency `musicindex-node`. The JavaScript module
   `feed/web/cover-address.mjs` gets a copy of the check as the export `checkBase(text)`, which gives the base or
   throws an `Error` whose `code` is `"scheme"`, `"form"` or `"not_private"`. The test
   `feed/tests/cover_address_module.test.mjs` also runs `address_cases` of `node/cases/node-cases.json` on
   `checkBase`. Change the cases of `feed/cases/cover-address-cases.json`: `http://musicindex.org/art` stays refused,
   and add `http://192.168.1.20:8080/art`, which gives an address.
9. Runners. `node/tests/node_cases.rs` runs the case file in Rust. Add `ffi/tests/swift/node/main.swift` and
   `ffi/tests/kotlin/node/NodeCases.kt`, as the feed runners do, and run them from `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh`. Each prints `Node: N cases passed`.
10. Add `node` to the workspace members. The crate has the license line, `rust-version = "1.93"` and the clippy
    lint set of `value/Cargo.toml`. Update `ffi/notices/THIRD-PARTY-NOTICES.txt` only if its test fails.

## Files

- Add: `node/Cargo.toml`, `node/src/lib.rs` (more modules if you need them), `node/cases/node-cases.json`,
  `node/tests/node_cases.rs`, `ffi/src/node.rs`, `ffi/tests/swift/node/main.swift`,
  `ffi/tests/kotlin/node/NodeCases.kt`.
- Change: `Cargo.toml`, `Cargo.lock`, `ffi/Cargo.toml`, `ffi/src/lib.rs`, `ffi/tests/swift/run.sh`,
  `ffi/tests/kotlin/run.sh`, `feed/Cargo.toml`, `feed/src/cover.rs`, `feed/web/cover-address.mjs`,
  `feed/cases/cover-address-cases.json`, `feed/tests/cover_address_module.test.mjs`.
- Do not change other files. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Cover address | extend | feed/src/cover.rs | It uses the one address check. |
| Cover address module | extend | feed/web/cover-address.mjs | The copy of the check for the site. |
| Binding crate | extend | ffi/src/lib.rs | The module `node`. |
| Case runner pattern | reuse | ffi/tests/swift/feed/main.swift | The same form for the node runner. |
| Node address and service list | new | node/src/lib.rs | Searched api/src, feed/src, fetch/src and fetch-guard/src. `fetch-guard` tests for a public address of a server fetch, with an HTTP client. No crate parses a service list. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `node --test feed/tests/cover_address_module.test.mjs`
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
