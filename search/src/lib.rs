//! The query text of the Music Index apps (musicindex ADR 0049).
//!
//! This crate reads one query text and gives the Index requests for HitIt and
//! Studio. It has no I/O, no HTTP type and no type of an app. Each app sends the
//! request with its own HTTP code.

pub mod examples;
pub mod field_list;
pub mod host;
pub mod kind;
pub mod library_match;
pub mod name_order;
pub mod note;
pub mod plan;
pub mod query;
pub mod request;

pub mod saved_filter;
pub mod window_groups;
