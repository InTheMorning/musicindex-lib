# Value Task 012: One Address Check For The Apps And The Publisher

Status: complete.
Owners: musicindex ADR 0114 R-AMOUNT-12 and Rainbrook ADR 0047 §Payable destinations.
The suite orchestrator approved this request of the live publisher on 2027-01-02.

## Goal

The live publisher and the apps use one check of a recipient address. At this time the publisher accepts an address that
the apps refuse, for example a host that ends with `.invalid`. The apps remove that recipient, and the show then gets
the full boost.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Address check | extend | `relay-client/src/live_value.rs` | `payable_host`, `address_parts` and the kind check of `payable_destination` move to `musicindex-value`. |
| Value crate | extend | `value/src/lib.rs` | The publisher uses this crate at this time. It gets the module `address`. |
| Case runner | reuse | `value/tests/merge_percents.rs` | The new test reads its case file in the same manner. |

## Steps

1. Add `value/src/address.rs` with this public interface:
   - `PayableAddress`, an enum with `Node { pubkey: String }` and `LightningAddress { name: String, host: String }`, and
     the derives of `DestinationKind`.
   - `payable_address(kind: &str, address: &str) -> Option<PayableAddress>`.
   - `is_reserved_address(address: &str) -> bool`. It is true for a lightning address whose host has a dot and is on the
     refused list. The dead block test needs it.
2. Move the code. Do not change its results: lowercase, 66 hexadecimal characters for `node`, one `@`, a name that is not
   empty, a host with a dot, and the list of refused hosts. Each other kind gives `None`.
3. `relay-client` gets the path dependency `musicindex-value`. Replace `DestinationKind` with
   `pub use musicindex_value::address::PayableAddress as DestinationKind;`. `payable_destination` calls
   `payable_address` and keeps the check of the split. The dead block test calls `is_reserved_address`.
   Delete `payable_host` and `address_parts` from `relay-client`. Keep no copy of the list.
4. Do not change the signature of `payable_destination`, the binding or an existing case.
5. Add `value/cases/payable-addresses.json` and `value/tests/payable_addresses.rs`. Each case has a name, a kind, an
   address, the expected result and the expected value of `is_reserved_address`. Cases:
   - A node key in capitals gives lowercase. A key of 65 or 67 characters and a key with a `g` give nothing.
   - `Artist@Merchant.IO` gives `artist` and `merchant.io`.
   - No `@`, two `@`, an empty name, an empty host and a host with no dot (`name@localhost`) give nothing.
     They are not reserved.
   - Each of the seven refused hosts gives nothing and is reserved. Use a name before each suffix, for example
     `a@station.invalid`, and one address in capitals.
   - `a@sub.example.com` and `a@notexample.com` are payable, because the code refuses only the exact host `example.com`.
   - A kind of `keysend`, an empty kind and `LNADDRESS` give nothing.
6. Name the module and the case file in `value/README.md` and in the crate documentation of `value/src/lib.rs`. Say that
   a caller must use this check before it calculates the percents.
   In `AGENTS.md`, add one sentence to the `value/` paragraph: it gives the check of a recipient address.

## Acceptance criteria

Mechanical:

- `value/tests/payable_addresses.rs` passes with each case above.
- The existing tests of `relay-client`, `api` and `ffi` pass with no change to a case file.
- `grep -rn '".invalid"' --include='*.rs' value/src relay-client/src` finds the list only in `value/src/address.rs`.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.

Visual: none.

## Rules

- Write prose and comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- Do not commit. Do not change `.claude/` or `.mcp.json`. Do not edit a different repository.
- Put temporary files of more than 100 MB in `target/`.
- If a step is not possible, stop and report.
