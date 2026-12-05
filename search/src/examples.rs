//! The list of example queries (musicindex ADR 0118 R-QUERY-21).
//!
//! Each app shows the examples that [`example_queries`] gives, in this order,
//! and a click on an example runs it. The case file holds the list. The
//! JavaScript module has the same list.
//!
//! The module has no I/O.

use crate::plan::{IndexSearchPlan, PlanOptions};
use crate::query::SearchQuery;

/// The example queries, in the order that each app shows them (musicindex ADR
/// 0118 R-QUERY-21 item 9). An example names no artist, no release, no track and
/// no playlist (item 6). The review of each change of the list does that check.
pub const EXAMPLE_QUERIES: [&str; 5] = [
    "kind:single after:2026-01-01",
    "kind:album -host:wavlake.com",
    "duration:3m..5m -title:remix",
    "kind:playlist after:2025-01-01",
    "role:label",
];

/// The examples whose plan with `options` sends an Index request, in the order
/// of [`EXAMPLE_QUERIES`] (musicindex ADR 0118 R-QUERY-21 item 7).
#[must_use]
pub fn example_queries(options: PlanOptions) -> Vec<&'static str> {
    EXAMPLE_QUERIES
        .into_iter()
        .filter(|text| {
            matches!(
                IndexSearchPlan::for_query_with(&SearchQuery::parse(text), options),
                IndexSearchPlan::Send(_)
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::IndexEntity;
    use crate::query::QueryScope;
    use crate::request::index_filter_pairs;

    /// Each set of the plan options.
    fn each_option_set() -> Vec<PlanOptions> {
        (0..8_u8)
            .map(|bits| PlanOptions {
                send_exclusions_only: bits & 1 != 0,
                search_medium: bits & 2 != 0,
                search_role_filter: bits & 4 != 0,
            })
            .collect()
    }

    /// R-QUERY-21 item 7: each example that the function gives sends a request,
    /// and each other example does not.
    #[test]
    fn adr_0118_r_query_21_item_7_each_given_example_sends_a_request() {
        for options in each_option_set() {
            let given = example_queries(options);
            for text in EXAMPLE_QUERIES {
                let sends = matches!(
                    IndexSearchPlan::for_query_with(&SearchQuery::parse(text), options),
                    IndexSearchPlan::Send(_)
                );
                assert_eq!(
                    given.contains(&text),
                    sends,
                    "musicindex ADR 0118 R-QUERY-21 item 7: {text:?} with {options:?}. An app \
                     shows only an example whose plan sends a request. Correct \
                     examples::example_queries."
                );
            }
        }
        assert!(
            !example_queries(PlanOptions::default()).is_empty(),
            "musicindex ADR 0118 R-QUERY-21: a node with no capability must get examples. Add \
             an example that sends a request with the default options to EXAMPLE_QUERIES."
        );
    }

    /// Stophammer ADR 0123 §1: the node runs a request only with a word, a
    /// positive filter, or an exclusion. `medium` is none of them. The node runs
    /// a request with only exclusions only when the app sends one
    /// (`send_exclusions_only`).
    #[test]
    fn stophammer_adr_0123_each_example_request_has_a_positive_term() {
        let positive = [
            "artist",
            "title",
            "release",
            "host",
            "kind",
            "tracks",
            "min_tracks",
            "max_tracks",
            "after",
            "before",
            "min_duration",
            "max_duration",
            "role",
        ];
        for options in each_option_set() {
            for text in example_queries(options) {
                let IndexSearchPlan::Send(request) =
                    IndexSearchPlan::for_query_with(&SearchQuery::parse(text), options)
                else {
                    panic!("{text:?} is an example, so its plan sends a request");
                };
                for entity in [
                    IndexEntity::Feed,
                    IndexEntity::Track,
                    IndexEntity::Publisher,
                ] {
                    let Some(request) = request.for_entity(entity) else {
                        continue;
                    };
                    let pairs = index_filter_pairs(&request.filters);
                    let takes = request.q.is_some()
                        || pairs.iter().any(|(name, _)| positive.contains(name))
                        || (options.send_exclusions_only
                            && pairs.iter().any(|(name, _)| name.starts_with("not_")));
                    assert!(
                        takes,
                        "Stophammer ADR 0123 §1: the {entity:?} request of {text:?} with \
                         {options:?} has no word, no positive filter and no exclusion, so the \
                         node gives missing_positive_term. Correct IndexFilters::has_positive_field \
                         or the example in EXAMPLE_QUERIES."
                    );
                }
            }
        }
    }

    /// R-QUERY-21 items 5 and 8: an example is a correct query with no Library
    /// field, and a `-` shows only before a term that the Index can exclude.
    #[test]
    fn adr_0118_r_query_21_items_5_and_8_each_example_is_a_correct_index_query() {
        for text in EXAMPLE_QUERIES {
            let query = SearchQuery::parse(text);
            let fix = "Change the example in examples::EXAMPLE_QUERIES and in the case file.";
            assert!(
                query.field_errors().is_empty(),
                "musicindex ADR 0118 R-QUERY-21 item 5: {text:?} has a field error. {fix}"
            );
            assert_eq!(
                query.scope(),
                QueryScope::Everything,
                "musicindex ADR 0118 R-QUERY-21 item 8: {text:?} has a Library field or in:. {fix}"
            );
            for term in query.terms() {
                assert!(
                    !term.excluded || term.index_can_exclude(),
                    "musicindex ADR 0118 R-QUERY-21 item 5: {text:?} has a - before a field that \
                     the Index cannot exclude. {fix}"
                );
            }
        }
    }
}
