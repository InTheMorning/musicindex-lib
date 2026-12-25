//! Keeps the HLS quality for one play (musicindex ADR 0165 R-SELECT-7).

use musicindex_stream::hls_master_playlist::{self, HlsPlayback, HlsVariant};

use super::SelectionItem;

#[derive(Debug)]
enum Selection {
    Usual,
    Stored(i64),
    Variant(HlsVariant),
}

/// The quality state for a station or live item
#[derive(Debug)]
pub struct Quality {
    item: SelectionItem,
    usual_maximum: Option<i64>,
    selection: Selection,
    can_retry_usual: Option<bool>,
}

impl Quality {
    /// Starts a play with the app maximum and the bandwidth of a typed station
    #[must_use]
    pub fn new(
        item: SelectionItem,
        stored_bandwidth: Option<i64>,
        usual_maximum: Option<i64>,
    ) -> Option<Self> {
        (item != SelectionItem::Track).then(|| {
            let selection = if item == SelectionItem::TypedStation {
                stored_bandwidth
                    .filter(|bandwidth| *bandwidth >= 0)
                    .map_or(Selection::Usual, Selection::Stored)
            } else {
                Selection::Usual
            };
            Self {
                item,
                usual_maximum,
                selection,
                can_retry_usual: None,
            }
        })
    }

    /// Gives the playback for the current source
    ///
    /// Call this for each source, with an empty list when it has no variants.
    #[must_use]
    pub fn playback(&mut self, master_url: &str, variants: &[HlsVariant]) -> Option<HlsPlayback> {
        let selected = self.selected_variant(variants);
        let usual = hls_master_playlist::select(self.usual_maximum, variants);
        self.can_retry_usual = selected.map(|variant| Some(variant) != usual);
        selected
            .or(usual)
            .map(|variant| hls_master_playlist::playback(master_url, variant))
    }

    /// Selects a variant or restores the usual quality
    pub fn select(&mut self, variant: Option<HlsVariant>) {
        self.selection = variant.map_or(Selection::Usual, Selection::Variant);
        self.can_retry_usual = None;
    }

    /// Restores the usual quality after a selected variant fails
    ///
    /// The result gives whether to try the same source again.
    #[must_use]
    pub fn failed(&mut self) -> bool {
        let Some(retry) = self.can_retry_usual.take() else {
            return false;
        };
        self.selection = Selection::Usual;
        retry
    }

    /// Applies a format selection by the listener
    pub fn source_changed(&mut self) {
        self.can_retry_usual = None;
        if self.item != SelectionItem::TypedStation {
            self.selection = Selection::Usual;
        }
    }

    pub(super) fn selected_variant<'a>(
        &self,
        variants: &'a [HlsVariant],
    ) -> Option<&'a HlsVariant> {
        match &self.selection {
            Selection::Usual => None,
            Selection::Stored(maximum) => hls_master_playlist::select(Some(*maximum), variants),
            Selection::Variant(selected) => variants
                .iter()
                .find(|variant| variant.quality_key() == selected.quality_key())
                .or_else(|| hls_master_playlist::select(Some(selected.bandwidth), variants)),
        }
    }
}
