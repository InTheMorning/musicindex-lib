use std::collections::BTreeMap;

use musicindex_api::library::{LibraryEffect, LibraryEvent, LibraryModel};
use musicindex_language::Language;

#[derive(Default)]
pub struct RevisionChecks {
    equal_views: BTreeMap<&'static str, usize>,
    day_start: Option<i64>,
}

impl RevisionChecks {
    pub fn update(
        &mut self,
        model: &mut LibraryModel,
        case: &str,
        step: usize,
        event: LibraryEvent,
    ) -> Vec<LibraryEffect> {
        let languages = [Language::En, Language::Fr];
        let before = languages.map(|language| model.view(language));
        let revision = model.view_revision();
        let equal_view_exception = match &event {
            // A new day can give the same view when New has no rows.
            LibraryEvent::Clock { day_start_secs, .. }
                if self.day_start.replace(*day_start_secs) != Some(*day_start_secs) =>
            {
                Some("Clock")
            }
            LibraryEvent::Load { .. } => Some("Load"),
            // The search inputs can change with the same matches.
            LibraryEvent::Search { .. } => Some("Search"),
            LibraryEvent::SearchMessage { .. } => Some("SearchMessage"),
            // This event also carries the time, so it can start a new day.
            LibraryEvent::AutoDownloadPodcasts { .. } => Some("AutoDownloadPodcasts"),
            _ => None,
        };
        let effects = model.update(event);
        let after = languages.map(|language| model.view(language));
        if before != after {
            assert_ne!(
                model.view_revision(),
                revision,
                "{case} step {step}. Task 001 rule 1 requires a new revision when a view changes."
            );
        } else if model.view_revision() != revision {
            let name = equal_view_exception.unwrap_or_else(|| {
                panic!("{case} step {step}. Task 001 rule 4 requires the same revision for an equal view.")
            });
            *self.equal_views.entry(name).or_default() += 1;
        }
        effects
    }

    pub fn report(&self) {
        let count: usize = self.equal_views.values().sum();
        println!(
            "Steps with equal views and a new revision = {count}. {:?}",
            self.equal_views
        );
    }
}
