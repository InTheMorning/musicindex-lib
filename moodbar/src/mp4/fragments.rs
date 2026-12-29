use std::collections::BTreeMap;

use super::{
    BoxScan, Boxes, Chunk, Damaged, MAX_PACKET, Result, Samples, Sizes, TimeRun, bytes, child,
    required, to_samples,
};

// ISO BMFF flags for tfhd.
const BASE_OFFSET: u32 = 0x0000_0001;
const DESCRIPTION: u32 = 0x0000_0002;
const DEFAULT_DURATION: u32 = 0x0000_0008;
const DEFAULT_SIZE: u32 = 0x0000_0010;
const DEFAULT_FLAGS: u32 = 0x0000_0020;
const EMPTY_DURATION: u32 = 0x0001_0000;
const BASE_IS_MOOF: u32 = 0x0002_0000;

// ISO BMFF flags for trun.
const DATA_OFFSET: u32 = 0x0000_0001;
const FIRST_FLAGS: u32 = 0x0000_0004;
const DURATION: u32 = 0x0000_0100;
const SIZE: u32 = 0x0000_0200;
const FLAGS: u32 = 0x0000_0400;
const COMPOSITION_OFFSET: u32 = 0x0000_0800;

#[derive(Clone, Copy)]
struct Defaults {
    description: u32,
    duration: u32,
    size: u32,
}

struct Fields<'a>(&'a [u8]);

impl Fields<'_> {
    fn word(&mut self) -> Result<u32> {
        let word = bytes::u32(self.0, 0).ok_or(Damaged)?;
        self.0 = self.0.get(4..).ok_or(Damaged)?;
        Ok(word)
    }

    fn wide(&mut self) -> Result<u64> {
        Ok(u64::from(self.word()?) << 32 | u64::from(self.word()?))
    }

    fn optional(&mut self, flags: u32, bit: u32, default: u32) -> Result<u32> {
        if flags & bit == 0 {
            Ok(default)
        } else {
            self.word()
        }
    }
}

pub(super) struct Fragments {
    pub(super) scan: BoxScan,
    pub(super) description: u32,
    track: u32,
    defaults: BTreeMap<u32, Defaults>,
    audio_ranges: BTreeMap<u64, u64>,
}

impl Fragments {
    pub(super) fn new(mvex: &[u8], track: &[u8], scan: BoxScan, description: u32) -> Result<Self> {
        let header = required(track, *b"tkhd")?;
        let track = match header.first() {
            Some(0) => bytes::u32(header, 12),
            Some(1) => bytes::u32(header, 20),
            _ => None,
        }
        .filter(|&id| id != 0)
        .ok_or(Damaged)?;
        let mut defaults = BTreeMap::new();
        for item in Boxes(mvex) {
            let (kind, body) = item?;
            if &kind != b"trex" {
                continue;
            }
            if body.len() != 24 || bytes::u32(body, 0) != Some(0) {
                return Err(Damaged);
            }
            let mut fields = Fields(body.get(4..).ok_or(Damaged)?);
            let id = fields.word()?;
            let entry = Defaults {
                description: fields.word()?,
                duration: fields.word()?,
                size: fields.word()?,
            };
            if id == 0 || entry.description == 0 || defaults.insert(id, entry).is_some() {
                return Err(Damaged);
            }
        }
        let default = defaults.get(&track).ok_or(Damaged)?;
        let description = if description == 0 {
            default.description
        } else {
            description
        };
        Ok(Self {
            scan,
            track,
            defaults,
            description,
            audio_ranges: BTreeMap::new(),
        })
    }

    pub(super) fn give(&mut self, data: &[u8], table: &mut Samples, file: u64) -> Result<()> {
        let moof = self.scan.input.offset;
        if let Some(fragment) = self.scan.give(data, file)? {
            self.append(&fragment, moof, table, file)?;
        }
        if self.scan.input.offset == file {
            self.validate(table)?;
        }
        Ok(())
    }

    pub(super) fn validate(&self, table: &Samples) -> Result<()> {
        if self.audio_ranges.iter().any(|(&start, &end)| {
            self.scan
                .media
                .end_at(start)
                .is_none_or(|limit| end > limit)
        }) || to_samples(table.duration, table.rate, table.scale)? < table.delay
        {
            return Err(Damaged);
        }
        Ok(())
    }

    fn append(&mut self, moof: &[u8], offset: u64, table: &mut Samples, file: u64) -> Result<()> {
        let mut previous_end = offset;
        let mut found_audio = false;
        let mut found_track = false;
        for item in Boxes(moof) {
            let (kind, body) = item?;
            if &kind != b"traf" {
                continue;
            }
            found_track = true;
            let tfhd = required(body, *b"tfhd")?;
            let flags = bytes::u32(tfhd, 0).ok_or(Damaged)?;
            let supported = BASE_OFFSET
                | DESCRIPTION
                | DEFAULT_DURATION
                | DEFAULT_SIZE
                | DEFAULT_FLAGS
                | EMPTY_DURATION
                | BASE_IS_MOOF;
            if flags & !supported != 0 {
                return Err(Damaged);
            }
            let mut fields = Fields(tfhd.get(4..).ok_or(Damaged)?);
            let track = fields.word()?;
            let audio = track == self.track;
            let defaults = self.defaults.get(&track).ok_or(Damaged)?;
            let base = if flags & BASE_OFFSET != 0 {
                fields.wide()?
            } else if flags & BASE_IS_MOOF != 0 {
                offset
            } else {
                previous_end
            };
            let description = fields.optional(flags, DESCRIPTION, defaults.description)?;
            let duration = fields.optional(flags, DEFAULT_DURATION, defaults.duration)?;
            let size = fields.optional(flags, DEFAULT_SIZE, defaults.size)?;
            fields.optional(flags, DEFAULT_FLAGS, 0)?;
            if !fields.0.is_empty() || description == 0 {
                return Err(Damaged);
            }
            let mut decode_time = None;
            if audio {
                if found_audio || description != self.description {
                    return Err(Damaged);
                }
                found_audio = true;
                if let Some(tfdt) = child(body, *b"tfdt")? {
                    let time = match (bytes::u32(tfdt, 0), tfdt.len()) {
                        (Some(0), 8) => bytes::u32(tfdt, 4).map(u64::from),
                        (Some(0x0100_0000), 12) => bytes::u64(tfdt, 4),
                        _ => None,
                    }
                    .ok_or(Damaged)?;
                    decode_time = Some(time);
                }
            }

            previous_end = base;
            let mut found_run = false;
            for item in Boxes(body) {
                let (kind, run) = item?;
                if &kind != b"trun" {
                    continue;
                }
                found_run = true;
                let run = TrackRun::parse(run, duration, size, audio)?;
                if flags & EMPTY_DURATION != 0 && run.count != 0 {
                    return Err(Damaged);
                }
                let start = match run.offset {
                    Some(relative) => base
                        .checked_add_signed(i64::from(relative))
                        .ok_or(Damaged)?,
                    None => previous_end,
                };
                previous_end = start
                    .checked_add(run.length)
                    .filter(|&end| end <= file)
                    .ok_or(Damaged)?;
                if audio && run.count != 0 {
                    if let Some(time) = decode_time.take() {
                        let first_delta = if run.flags & DURATION != 0 {
                            bytes::u32(run.rows, 0).ok_or(Damaged)?
                        } else {
                            run.duration
                        };
                        table.set_fragment_time(time, first_delta)?;
                    }
                    self.add_range(start, previous_end)?;
                    run.append(table, start, previous_end)?;
                }
            }
            if !found_run && flags & EMPTY_DURATION == 0 {
                return Err(Damaged);
            }
        }
        if !found_track {
            return Err(Damaged);
        }
        Ok(())
    }

    pub(super) fn add_range(&mut self, start: u64, end: u64) -> Result<()> {
        if self
            .audio_ranges
            .range(..end)
            .next_back()
            .is_some_and(|(_, &limit)| limit > start)
        {
            return Err(Damaged);
        }
        self.audio_ranges.insert(start, end);
        Ok(())
    }
}

struct TrackRun<'a> {
    offset: Option<i32>,
    count: u32,
    duration: u32,
    size: u32,
    flags: u32,
    rows: &'a [u8],
    length: u64,
}

impl<'a> TrackRun<'a> {
    fn parse(data: &'a [u8], duration: u32, size: u32, audio: bool) -> Result<Self> {
        let header = bytes::u32(data, 0).ok_or(Damaged)?;
        let flags = header & 0x00ff_ffff;
        let columns = flags & (DURATION | SIZE | FLAGS | COMPOSITION_OFFSET);
        if header >> 24 > 1
            || flags & !(columns | DATA_OFFSET | FIRST_FLAGS) != 0
            || flags & (FIRST_FLAGS | FLAGS) == FIRST_FLAGS | FLAGS
        {
            return Err(Damaged);
        }
        let mut fields = Fields(data.get(4..).ok_or(Damaged)?);
        let count = fields.word()?;
        let offset = if flags & DATA_OFFSET != 0 {
            Some(i32::from_be_bytes(fields.word()?.to_be_bytes()))
        } else {
            None
        };
        fields.optional(flags, FIRST_FLAGS, 0)?;
        if u64::from(count) * u64::from(columns.count_ones()) * 4 != fields.0.len() as u64 {
            return Err(Damaged);
        }
        let length = if flags & SIZE == 0 {
            if count != 0 && (size == 0 || audio && size > MAX_PACKET) {
                return Err(Damaged);
            }
            u64::from(count) * u64::from(size)
        } else {
            let width = columns.count_ones() as usize * 4;
            let offset = usize::from(flags & DURATION != 0) * 4;
            let mut length = 0;
            for row in fields.0.chunks_exact(width) {
                let size = bytes::u32(row, offset).ok_or(Damaged)?;
                if audio && !(1..=MAX_PACKET).contains(&size) {
                    return Err(Damaged);
                }
                length += u64::from(size);
            }
            length
        };
        Ok(Self {
            offset,
            count,
            duration,
            size,
            flags,
            rows: fields.0,
            length,
        })
    }

    fn append(self, table: &mut Samples, offset: u64, limit: u64) -> Result<()> {
        let first = table.count;
        let count = self.count as usize;
        let end = first.checked_add(count).ok_or(Damaged)?;
        let mut sizes = Sizes {
            count,
            constant: self.size,
            prefix: Vec::new(),
        };
        if self.flags & SIZE != 0 {
            sizes.constant = 0;
            sizes.prefix.push(0);
        }
        if self.flags & (DURATION | SIZE | COMPOSITION_OFFSET) == 0 {
            add_time(table, first, self.count, self.duration)?;
        } else {
            let mut fields = Fields(self.rows);
            let mut total = 0;
            for index in first..end {
                let duration = fields.optional(self.flags, DURATION, self.duration)?;
                let size = fields.optional(self.flags, SIZE, self.size)?;
                fields.optional(self.flags, FLAGS, 0)?;
                fields.optional(self.flags, COMPOSITION_OFFSET, 0)?;
                if sizes.constant == 0 {
                    total += u64::from(size);
                    sizes.prefix.push(total);
                }
                add_time(table, index, 1, duration)?;
            }
        }
        table.count = end;
        table.chunks.push(Chunk {
            first,
            end,
            offset,
            limit,
            sizes: Some(sizes),
        });
        table.update_end()
    }
}

fn add_time(table: &mut Samples, first: usize, count: u32, delta: u32) -> Result<()> {
    if delta == 0 {
        return Err(Damaged);
    }
    let time = table.duration;
    let extends_run = table.times.last().is_some_and(|run| {
        run.delta == delta
            && u64::try_from(first - run.first)
                .ok()
                .and_then(|n| n.checked_mul(u64::from(delta)))
                == time.checked_sub(run.time)
    });
    if !extends_run {
        table.times.push(TimeRun { first, time, delta });
    }
    table.duration = time
        .checked_add(u64::from(count) * u64::from(delta))
        .ok_or(Damaged)?;
    Ok(())
}
