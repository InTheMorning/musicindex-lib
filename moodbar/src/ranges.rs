use std::collections::BTreeMap;

use crate::ReadRange;

#[derive(Default)]
pub(crate) struct Ranges(BTreeMap<u64, u64>);

impl Ranges {
    pub(crate) fn add(&mut self, mut start: u64, mut end: u64) {
        if start >= end {
            return;
        }
        if let Some((&left, &right)) = self.0.range(..=start).next_back()
            && right >= start
        {
            start = left;
        }
        while let Some((&left, &right)) = self.0.range(start..).next() {
            if left > end {
                break;
            }
            end = end.max(right);
            self.0.remove(&left);
        }
        self.0.insert(start, end);
    }

    pub(crate) fn remove(&mut self, start: u64, end: u64) {
        if start >= end {
            return;
        }
        if let Some((&left, &right)) = self.0.range(..start).next_back()
            && right > start
        {
            self.0.insert(left, start);
            if right > end {
                self.0.insert(end, right);
                return;
            }
        }
        while let Some((&left, &right)) = self.0.range(start..end).next() {
            self.0.remove(&left);
            if right > end {
                self.0.insert(end, right);
                break;
            }
        }
    }

    pub(crate) fn end_at(&self, offset: u64) -> Option<u64> {
        self.range_at(offset).map(|(_, end)| end)
    }

    pub(crate) fn range_at(&self, offset: u64) -> Option<(u64, u64)> {
        self.0
            .range(..=offset)
            .next_back()
            .map(|(&start, &end)| (start, end))
            .filter(|&(_, end)| end > offset)
    }

    pub(crate) fn after(&self, offset: u64) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.0.range(offset..).map(|(&start, &end)| (start, end))
    }

    pub(crate) fn intersecting(
        &self,
        start: u64,
        end: u64,
    ) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.0
            .range(..start)
            .next_back()
            .filter(|&(_, &right)| right > start)
            .into_iter()
            .map(move |(_, &right)| (start, right.min(end)))
            .chain(
                self.after(start)
                    .take_while(move |&(left, _)| left < end)
                    .map(move |(left, right)| (left, right.min(end))),
            )
    }

    pub(crate) fn last_end(&self) -> Option<u64> {
        self.0.last_key_value().map(|(_, &end)| end)
    }

    pub(crate) fn first(&self) -> Option<(u64, u64)> {
        self.0.first_key_value().map(|(&start, &end)| (start, end))
    }

    pub(crate) fn gaps(&self, start: u64, end: u64) -> impl Iterator<Item = (u64, u64)> + '_ {
        let mut next = self.end_at(start).unwrap_or(start);
        self.after(start)
            .take_while(move |&(left, _)| left < end)
            .chain(std::iter::once((end, end)))
            .filter_map(move |(left, right)| {
                let gap = (next < left).then_some((next, left));
                next = next.max(right);
                gap
            })
    }

    pub(crate) fn missing_from(&self, loaded: &Self) -> Vec<(u64, u64)> {
        self.after(0)
            .flat_map(|(start, end)| loaded.gaps(start, end))
            .collect()
    }

    pub(crate) fn read(&self, offset: u64, limit: u64) -> Option<ReadRange> {
        let end = self.end_at(offset)?.min(limit);
        let length = u32::try_from(end.checked_sub(offset)?.min(65_536)).ok()?;
        (length > 0).then_some(ReadRange { offset, length })
    }
}
