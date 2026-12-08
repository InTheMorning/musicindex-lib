//! The musicindex API client in the view model form (musicindex ADR 0125).
//!
//! The crate holds the routes, the types, the paging, the 429 pause, the join
//! of equal requests and the list state (R-API-1). It makes no network call and
//! reads no clock (musicindex ADR 0121 R-IO-1). The app sends each request of a
//! [`SearchListEffect::Send`], runs the timer of a [`SearchListEffect::WakeAt`]
//! and gives each result back as an event.
//!
//! [`generated`] holds the response types. `musicindex-api-codegen` writes it
//! from the pinned stophammer `OpenAPI` document (R-API-3).

#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, missing_docs, rustdoc::all)]
pub mod generated;
pub mod paging;
pub mod search_list;
mod url;

pub use search_list::{
    ALL_ROW_LIMIT, RowTarget, ScopeState, SearchAllView, SearchList, SearchListEffect,
    SearchListEvent, SearchListOptions, SearchListRow, SearchListView, SearchScope,
    SearchScopeView, SearchSort,
};
