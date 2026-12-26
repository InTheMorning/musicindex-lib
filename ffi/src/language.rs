//! The binding for shared language functions.

use musicindex_language::{Language, credit_roles};

/// Gives the shown name of a credit role for a language tag.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn credit_role_name(role: String, group: Option<String>, language: String) -> String {
    credit_roles::role_name(&role, group.as_deref(), Language::from_tag(&language))
}

/// Gives the shown name of a credit group for a language tag.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn credit_group_name(group: String, language: String) -> String {
    credit_roles::group_name(&group, Language::from_tag(&language))
}
