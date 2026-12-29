use std::collections::BTreeMap;

use symphonia_codec_aac::AacDecoder;
use symphonia_core::codecs::audio::{
    AudioCodecParameters, AudioDecoder, AudioDecoderOptions, well_known::CODEC_ID_AAC,
};
use symphonia_core::errors::Error as DecoderError;
use symphonia_core::io::{BitReaderLtr, FiniteBitStream, ReadBitsLtr};

use crate::{
    Input, MAX_SECONDS, MoodbarError, ReadRange, bytes, decode,
    levels::{self, Levels, Pcm, Spectrum},
    ranges::Ranges,
};
use MoodbarError::{Damaged, Unsupported};

mod fragments;
use fragments::Fragments;

const MAX_METADATA_BOX: u64 = 64 * 1024 * 1024;
const MAX_PACKET: u32 = 65_536;
const AAC_SAMPLES: u64 = 1024;
const GROUP_PACKETS: usize = 32;
const PREROLL: usize = 2;
const READ_LIMIT: u64 = 65_536;

type Result<T> = std::result::Result<T, MoodbarError>;

struct BoxHeader {
    kind: [u8; 4],
    size: u64,
    header: usize,
}

impl BoxHeader {
    fn read(data: &[u8], remaining: u64) -> Result<Option<Self>> {
        let Some(size) = bytes::u32(data, 0) else {
            return Ok(None);
        };
        let Some(kind) = bytes::array(data, 4) else {
            return Ok(None);
        };
        let (size, header) = match size {
            0 => (remaining, 8),
            1 => {
                let Some(size) = bytes::u64(data, 8) else {
                    return Ok(None);
                };
                (size, 16)
            }
            _ => (u64::from(size), 8),
        };
        if size < header as u64 || size > remaining {
            return Err(Damaged);
        }
        Ok(Some(Self { kind, size, header }))
    }
}

struct Boxes<'a>(&'a [u8]);

impl<'a> Iterator for Boxes<'a> {
    type Item = Result<([u8; 4], &'a [u8])>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0.is_empty() {
            return None;
        }
        let data = std::mem::take(&mut self.0);
        Some(BoxHeader::read(data, data.len() as u64).and_then(|head| {
            let head = head.ok_or(Damaged)?;
            let end = usize::try_from(head.size).map_err(|_| Damaged)?;
            self.0 = data.get(end..).ok_or(Damaged)?;
            Ok((head.kind, data.get(head.header..end).ok_or(Damaged)?))
        }))
    }
}

fn child(data: &[u8], wanted: [u8; 4]) -> Result<Option<&[u8]>> {
    let mut found = None;
    for item in Boxes(data) {
        let (kind, body) = item?;
        if kind == wanted && found.replace(body).is_some() {
            return Err(Damaged);
        }
    }
    Ok(found)
}

fn required(data: &[u8], wanted: [u8; 4]) -> Result<&[u8]> {
    child(data, wanted)?.ok_or(Damaged)
}

struct BoxScan {
    input: Input,
    pending: Option<BoxHeader>,
    wanted: [u8; 4],
    media: Ranges,
}

impl BoxScan {
    fn new(input: Input, wanted: [u8; 4]) -> Self {
        Self {
            input,
            pending: None,
            wanted,
            media: Ranges::default(),
        }
    }

    fn window(&self, file: u64) -> (u64, u64) {
        let size = self.pending.as_ref().map_or_else(
            || {
                if bytes::u32(&self.input.data, 0) == Some(1) {
                    16
                } else {
                    8
                }
            },
            |head| head.size,
        );
        (
            self.input.next(),
            self.input.offset.saturating_add(size).min(file),
        )
    }

    fn read(&self, loaded: &Ranges, file: u64) -> Option<ReadRange> {
        let (start, end) = self.window(file);
        loaded.read(start, end)
    }

    fn give(&mut self, data: &[u8], file: u64) -> Result<Option<Vec<u8>>> {
        self.input.data.extend_from_slice(data);
        if self.pending.is_none() {
            let remaining = file - self.input.offset;
            let Some(head) = BoxHeader::read(&self.input.data, remaining)? else {
                return if self.input.next() == file {
                    Err(Damaged)
                } else {
                    Ok(None)
                };
            };
            if head.kind != self.wanted {
                if &head.kind == b"moof" && &self.wanted == b"moov" {
                    return Err(Damaged);
                }
                if &head.kind == b"mdat" {
                    self.media.add(
                        self.input.offset + head.header as u64,
                        self.input.offset + head.size,
                    );
                }
                self.advance(head.size, file)?;
                return Ok(None);
            }
            if head.size > MAX_METADATA_BOX {
                return Err(if &self.wanted == b"moov" {
                    Unsupported
                } else {
                    Damaged
                });
            }
            self.pending = Some(head);
        }
        let head = self.pending.as_ref().ok_or(Damaged)?;
        if (self.input.data.len() as u64) < head.size {
            return Ok(None);
        }
        let header = head.header;
        let size = head.size;
        let mut data = self.advance(size, file)?;
        data.drain(..header);
        Ok(Some(data))
    }

    fn advance(&mut self, size: u64, file: u64) -> Result<Vec<u8>> {
        let offset = self.input.offset + size;
        let looking_for_movie = &self.wanted == b"moov" && self.pending.is_none();
        if (looking_for_movie && file - offset < 8)
            || (&self.wanted == b"moof" && 0 < file - offset && file - offset < 8)
        {
            return Err(Damaged);
        }
        self.pending = None;
        Ok(std::mem::replace(&mut self.input, Input::new(offset)).data)
    }
}

pub(crate) struct Probe(BoxScan);

impl Probe {
    pub(crate) fn new(prefix: &[u8]) -> Self {
        Self(BoxScan::new(
            Input {
                offset: 0,
                data: prefix.to_vec(),
            },
            *b"moov",
        ))
    }

    pub(crate) fn read(&self, loaded: &Ranges, file: u64) -> Option<ReadRange> {
        self.0.read(loaded, file)
    }

    pub(crate) fn needed_ranges(&self, loaded: &Ranges, file: u64) -> Vec<(u64, u64)> {
        let (start, end) = self.0.window(file);
        loaded.gaps(start, end).collect()
    }

    pub(crate) fn give(&mut self, data: &[u8], file: u64) -> Result<Option<Mp4>> {
        let Some(movie) = self.0.give(data, file)? else {
            return Ok(None);
        };
        let mut scan = BoxScan::new(Input::new(self.0.input.offset), *b"moof");
        scan.media = std::mem::take(&mut self.0.media);
        Ok(Some(Mp4::new(&movie, scan, file)?))
    }
}

fn media_scale(mdhd: &[u8]) -> Result<u32> {
    let (offset, size) = match mdhd.first() {
        Some(0) => (12, 24),
        Some(1) => (20, 36),
        _ => return Err(Damaged),
    };
    if mdhd.len() < size {
        return Err(Damaged);
    }
    bytes::u32(mdhd, offset)
        .filter(|&scale| scale != 0)
        .ok_or(Damaged)
}

fn table<const N: usize>(data: &[u8]) -> Result<impl ExactSizeIterator<Item = &[u8]>> {
    if data.first() != Some(&0) {
        return Err(Damaged);
    }
    rows::<N>(data, 8, bytes::u32(data, 4).ok_or(Damaged)?)
}

fn rows<const N: usize>(
    data: &[u8],
    start: usize,
    count: u32,
) -> Result<impl ExactSizeIterator<Item = &[u8]>> {
    let body = data.get(start..).ok_or(Damaged)?;
    let (chunks, remainder) = body.as_chunks::<N>();
    if chunks.len() as u64 != u64::from(count) || !remainder.is_empty() {
        return Err(Damaged);
    }
    Ok(chunks.iter().map(<[u8; N]>::as_slice))
}

#[derive(Clone, Copy, Default)]
struct Edit {
    delay: u64,
    lead: u64,
}

fn edit(track: &[u8], movie: &[u8], rate: u32) -> Result<Edit> {
    let Some(edts) = child(track, *b"edts")? else {
        return Ok(Edit::default());
    };
    let elst = required(edts, *b"elst")?;
    let count = bytes::u32(elst, 4).ok_or(Damaged)?;
    let mut lead = 0u64;
    let mut delay = None;
    let mut add = |duration, time| {
        if time == -1 {
            if delay.is_none() {
                lead = lead.checked_add(duration).ok_or(Damaged)?;
            }
        } else {
            let time = u64::try_from(time).map_err(|_| Damaged)?;
            if delay.replace(time).is_some() {
                return Err(Unsupported);
            }
        }
        Ok(())
    };
    match elst.first() {
        Some(0) => {
            for row in rows::<12>(elst, 8, count)? {
                let duration = u64::from(bytes::u32(row, 0).ok_or(Damaged)?);
                let time = i64::from(i32::from_be_bytes(bytes::array(row, 4).ok_or(Damaged)?));
                add(duration, time)?;
            }
        }
        Some(1) => {
            for row in rows::<20>(elst, 8, count)? {
                let duration = bytes::u64(row, 0).ok_or(Damaged)?;
                let time = i64::from_be_bytes(bytes::array(row, 8).ok_or(Damaged)?);
                add(duration, time)?;
            }
        }
        _ => return Err(Damaged),
    }
    if lead != 0 {
        lead = to_samples(lead, rate, media_scale(required(movie, *b"mvhd")?)?)?;
    }
    Ok(Edit {
        delay: delay.unwrap_or_default(),
        lead,
    })
}

fn descriptor(data: &[u8]) -> Result<(u8, &[u8], &[u8])> {
    let (&tag, data) = data.split_first().ok_or(Damaged)?;
    let mut length = 0;
    for (index, byte) in data.iter().copied().take(4).enumerate() {
        length = length * 128 + usize::from(byte & 127);
        if byte & 128 == 0 {
            let body = data.get(index + 1..).ok_or(Damaged)?;
            return Ok((
                tag,
                body.get(..length).ok_or(Damaged)?,
                body.get(length..).ok_or(Damaged)?,
            ));
        }
    }
    Err(Damaged)
}

fn find_descriptor(mut data: &[u8], tag: u8) -> Result<&[u8]> {
    while !data.is_empty() {
        let (kind, body, rest) = descriptor(data)?;
        if kind == tag {
            return Ok(body);
        }
        data = rest;
    }
    Err(Damaged)
}

fn sample_description(data: &[u8], description: u32) -> Result<&[u8]> {
    let count = bytes::u32(data, 4).ok_or(Damaged)?;
    let mut entry = None;
    let mut actual = 0;
    for item in Boxes(data.get(8..).ok_or(Damaged)?) {
        let (kind, body) = item?;
        actual += 1;
        if actual == description {
            if &kind != b"mp4a" {
                return Err(Unsupported);
            }
            entry = Some(body);
        }
    }
    if count != actual {
        return Err(Damaged);
    }
    entry.ok_or(Damaged)
}

fn audio_config(entry: &[u8]) -> Result<&[u8]> {
    let version = bytes::u16(entry, 8).ok_or(Damaged)?;
    let offset = match version {
        0 => 28,
        1 => 44,
        2 => 64,
        _ => return Err(Unsupported),
    };
    let boxes = entry.get(offset..).ok_or(Damaged)?;
    let esds = if let Some(esds) = child(boxes, *b"esds")? {
        esds
    } else {
        required(required(boxes, *b"wave")?, *b"esds")?
    };
    let es = find_descriptor(esds.get(4..).ok_or(Damaged)?, 3)?;
    let flags = *es.get(2).ok_or(Damaged)?;
    let mut offset = 3 + usize::from(flags & 0x80 != 0) * 2;
    if flags & 0x40 != 0 {
        offset += 1 + usize::from(*es.get(offset).ok_or(Damaged)?);
    }
    offset += usize::from(flags & 0x20 != 0) * 2;
    let config = find_descriptor(es.get(offset..).ok_or(Damaged)?, 4)?;
    if !matches!(config.first(), Some(0x40 | 0x67)) {
        return Err(Unsupported);
    }
    find_descriptor(config.get(13..).ok_or(Damaged)?, 5)
}

fn decoder_error(error: &DecoderError) -> MoodbarError {
    match error {
        DecoderError::Unsupported(_) => Unsupported,
        _ => Damaged,
    }
}

fn aac_decoder(params: &AudioCodecParameters) -> Result<AacDecoder> {
    AacDecoder::try_new(params, &AudioDecoderOptions::default())
        .map_err(|error| decoder_error(&error))
}

fn aac_params(config: &[u8]) -> Result<AudioCodecParameters> {
    let mut bits = BitReaderLtr::new(config);
    let object = bits.read_bits_leq32(5).map_err(|_| Damaged)?;
    if object != 2 {
        return Err(Unsupported);
    }
    let frequency = bits.read_bits_leq32(4).map_err(|_| Damaged)?;
    if frequency == 15 {
        bits.ignore_bits(24).map_err(|_| Damaged)?;
    }
    bits.ignore_bits(5).map_err(|_| Damaged)?;
    if bits.read_bool().map_err(|_| Damaged)? {
        bits.ignore_bits(14).map_err(|_| Damaged)?;
    }
    if bits.read_bool().map_err(|_| Damaged)? {
        bits.ignore_bits(1).map_err(|_| Damaged)?;
    }
    if bits.bits_left() >= 16
        && bits.read_bits_leq32(11).map_err(|_| Damaged)? == 0x2b7
        && bits.read_bits_leq32(5).map_err(|_| Damaged)? == 5
        && bits.read_bool().map_err(|_| Damaged)?
    {
        return Err(Unsupported);
    }

    let mut params = AudioCodecParameters::new();
    params
        .for_codec(CODEC_ID_AAC)
        .with_extra_data(config.into());
    let decoder = aac_decoder(&params)?;
    // The decoder uses these parameters to start an AAC-LC decoder without a copy of the descriptor.
    let stream = decoder.codec_params();
    params.extra_data = None;
    params.sample_rate = stream.sample_rate;
    params.channels.clone_from(&stream.channels);
    Ok(params)
}

struct Sizes {
    count: usize,
    constant: u32,
    prefix: Vec<u64>,
}

impl Sizes {
    fn parse(data: &[u8]) -> Result<Self> {
        let constant = bytes::u32(data, 4).ok_or(Damaged)?;
        let count = bytes::u32(data, 8).ok_or(Damaged)?;
        if constant > MAX_PACKET || data.first() != Some(&0) {
            return Err(Damaged);
        }
        let mut prefix = Vec::new();
        if constant == 0 {
            let rows = rows::<4>(data, 12, count)?;
            prefix.reserve(rows.len() + 1);
            prefix.push(0);
            let mut total = 0u64;
            for row in rows {
                let size = bytes::u32(row, 0)
                    .filter(|n| (1..=MAX_PACKET).contains(n))
                    .ok_or(Damaged)?;
                total += u64::from(size);
                prefix.push(total);
            }
        } else if data.len() != 12 {
            return Err(Damaged);
        }
        Ok(Self {
            count: count as usize,
            constant,
            prefix,
        })
    }

    fn prefix(&self, index: usize) -> Result<u64> {
        if index > self.count {
            return Err(Damaged);
        }
        if self.constant != 0 {
            Ok(index as u64 * u64::from(self.constant))
        } else {
            self.prefix.get(index).copied().ok_or(Damaged)
        }
    }
}

struct Chunk {
    first: usize,
    end: usize,
    offset: u64,
    limit: u64,
    sizes: Option<Sizes>,
}

struct TimeRun {
    first: usize,
    time: u64,
    delta: u32,
}

struct Samples {
    sizes: Sizes,
    chunks: Vec<Chunk>,
    times: Vec<TimeRun>,
    scale: u32,
    rate: u32,
    delay: u64,
    lead: u64,
    end: u64,
    count: usize,
    duration: u64,
    empty_steps: u64,
}

fn to_samples(time: u64, rate: u32, scale: u32) -> Result<u64> {
    u64::try_from((u128::from(time) * u128::from(rate) + u128::from(scale / 2)) / u128::from(scale))
        .map_err(|_| Damaged)
}

impl Samples {
    fn parse(
        stbl: &[u8],
        scale: u32,
        edit: Edit,
        rate: u32,
        sizes: Sizes,
        chunks: Vec<Chunk>,
    ) -> Result<Self> {
        let mut times = Vec::new();
        let mut time = 0u64;
        let mut first = 0usize;
        for row in table::<8>(required(stbl, *b"stts")?)? {
            let count = bytes::u32(row, 0).filter(|&n| n != 0).ok_or(Damaged)?;
            let delta = bytes::u32(row, 4).filter(|&n| n != 0).ok_or(Damaged)?;
            times.push(TimeRun { first, time, delta });
            first = first.checked_add(count as usize).ok_or(Damaged)?;
            time = time
                .checked_add(u64::from(count) * u64::from(delta))
                .ok_or(Damaged)?;
        }
        if first != sizes.count {
            return Err(Damaged);
        }
        let mut table = Self {
            count: sizes.count,
            sizes,
            chunks,
            times,
            scale,
            rate,
            delay: to_samples(edit.delay, rate, scale)?,
            lead: edit.lead,
            end: 0,
            duration: time,
            empty_steps: 0,
        };
        table.update_end()?;
        table.empty_steps = levels::step_at(table.lead, rate);
        Ok(table)
    }

    fn chunks(stbl: &[u8], sizes: &Sizes, file: u64) -> Result<(Vec<Chunk>, u32)> {
        let offsets = match (child(stbl, *b"stco")?, child(stbl, *b"co64")?) {
            (Some(data), None) => table::<4>(data)?
                .map(|row| bytes::u32(row, 0).map(u64::from).ok_or(Damaged))
                .collect::<Result<Vec<_>>>()?,
            (None, Some(data)) => table::<8>(data)?
                .map(|row| bytes::u64(row, 0).ok_or(Damaged))
                .collect::<Result<Vec<_>>>()?,
            _ => return Err(Damaged),
        };
        let mut map = table::<12>(required(stbl, *b"stsc")?)?.peekable();
        let mut chunks = Vec::new();
        let mut index = 0usize;
        let mut count = 0;
        let mut description = 0;
        for (chunk, offset) in offsets.into_iter().enumerate() {
            let chunk = chunk as u64 + 1;
            if let Some(row) = map.peek().copied() {
                let first = u64::from(bytes::u32(row, 0).ok_or(Damaged)?);
                if first < chunk {
                    return Err(Damaged);
                }
                if first == chunk {
                    count = bytes::u32(row, 4).filter(|&n| n != 0).ok_or(Damaged)? as usize;
                    let entry = bytes::u32(row, 8).filter(|&n| n != 0).ok_or(Damaged)?;
                    if description != 0 && description != entry {
                        return Err(Unsupported);
                    }
                    description = entry;
                    map.next();
                }
            }
            if count == 0 {
                return Err(Damaged);
            }
            let end = index.checked_add(count).ok_or(Damaged)?;
            let length = sizes
                .prefix(end)?
                .checked_sub(sizes.prefix(index)?)
                .ok_or(Damaged)?;
            let limit = offset
                .checked_add(length)
                .filter(|&end| end <= file)
                .ok_or(Damaged)?;
            chunks.push(Chunk {
                first: index,
                end,
                offset,
                limit,
                sizes: None,
            });
            index = end;
        }
        if index != sizes.count || map.next().is_some() {
            return Err(Damaged);
        }
        let mut positions: Vec<_> = chunks
            .iter()
            .map(|chunk| (chunk.offset, chunk.limit))
            .collect();
        positions.sort_unstable();
        if positions
            .windows(2)
            .any(|pair| matches!(pair, [(_, end), (next, _)] if end > next))
        {
            return Err(Damaged);
        }
        Ok((chunks, description))
    }

    fn chunk(&self, index: usize) -> Result<&Chunk> {
        self.chunks
            .get(self.chunks.partition_point(|chunk| chunk.end <= index))
            .ok_or(Damaged)
    }

    fn position(&self, chunk: &Chunk, index: usize) -> Result<u64> {
        let relative = if let Some(sizes) = &chunk.sizes {
            sizes.prefix(index - chunk.first)?
        } else {
            self.sizes.prefix(index)? - self.sizes.prefix(chunk.first)?
        };
        Ok(chunk.offset + relative)
    }

    fn packet(&self, index: usize) -> Result<(u64, u64)> {
        let chunk = self.chunk(index)?;
        Ok((
            self.position(chunk, index)?,
            self.position(chunk, index + 1)?,
        ))
    }

    fn byte_boundary(&self, chunk: &Chunk, offset: u64) -> Result<usize> {
        let (mut low, mut high) = (chunk.first, chunk.end);
        while low < high {
            let mid = low + (high - low) / 2;
            if self.position(chunk, mid)? < offset {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        Ok(low)
    }

    fn packet_limit(&self, chunk: &Chunk, offset: u64) -> Result<usize> {
        if offset >= chunk.limit {
            return Ok(chunk.end);
        }
        let boundary = self.byte_boundary(chunk, offset)?;
        boundary
            .checked_sub(usize::from(self.position(chunk, boundary)? > offset))
            .ok_or(Damaged)
    }

    fn time(&self, index: usize) -> Result<(u64, u64)> {
        let i = self
            .times
            .partition_point(|run| run.first <= index)
            .checked_sub(1)
            .ok_or(Damaged)?;
        let run = self.times.get(i).ok_or(Damaged)?;
        let time = run.time + (index - run.first) as u64 * u64::from(run.delta);
        Ok((
            to_samples(time, self.rate, self.scale)?,
            to_samples(time + u64::from(run.delta), self.rate, self.scale)?,
        ))
    }

    fn update_end(&mut self) -> Result<()> {
        self.end = self
            .lead
            .checked_add(
                to_samples(self.duration, self.rate, self.scale)?.saturating_sub(self.delay),
            )
            .ok_or(Damaged)?;
        if self.end > MAX_SECONDS * u64::from(self.rate) {
            return Err(Damaged);
        }
        Ok(())
    }

    fn set_fragment_time(&mut self, time: u64, delta: u32) -> Result<()> {
        if time < self.duration {
            return if self.duration - time < u64::from(delta) {
                Ok(())
            } else {
                Err(Damaged)
            };
        }
        let previous = self.end;
        self.duration = time;
        self.update_end()?;
        // A step with no audio stays empty.
        if previous < self.end {
            let first = levels::step_count(previous, self.rate);
            let end = levels::step_at(self.end, self.rate);
            if previous == self.lead {
                self.empty_steps = end;
            } else {
                self.empty_steps += end.saturating_sub(first);
            }
        }
        Ok(())
    }

    fn visible_time(&self, sample: u64) -> u64 {
        self.lead + sample.saturating_sub(self.delay)
    }

    fn media_time(&self, visible: u64) -> u64 {
        visible.saturating_sub(self.lead).saturating_add(self.delay)
    }

    fn packet_boundary(&self, sample: u64, use_end: bool) -> Result<usize> {
        let (mut low, mut high) = (0, self.count);
        while low < high {
            let mid = low + (high - low) / 2;
            let (start, end) = self.time(mid)?;
            let before = if use_end {
                end <= sample
            } else {
                start < sample
            };
            if before {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        Ok(low)
    }
}

pub(crate) struct Mp4 {
    table: Samples,
    params: AudioCodecParameters,
    spectrum: Spectrum,
    run: Option<Run>,
    chunks_by_offset: BTreeMap<u64, usize>,
    pending: Ranges,
    fragments: Option<Fragments>,
    reading_box: bool,
    indexed_end: bool,
    file: u64,
}

struct Run {
    cursor: usize,
    group: usize,
    decoder: Box<AacDecoder>,
    next_decoder: Option<Box<AacDecoder>>,
    pcm: Pcm,
    partial: Vec<u8>,
}

fn group_start(index: usize) -> usize {
    index / GROUP_PACKETS * GROUP_PACKETS
}

impl Mp4 {
    fn new(moov: &[u8], scan: BoxScan, file: u64) -> Result<Self> {
        let mvex = child(moov, *b"mvex")?;
        for item in Boxes(moov) {
            let (kind, track) = item?;
            if &kind != b"trak" {
                continue;
            }
            let mdia = required(track, *b"mdia")?;
            if bytes::array::<4>(required(mdia, *b"hdlr")?, 8).ok_or(Damaged)? != *b"soun" {
                continue;
            }
            let stbl = required(required(mdia, *b"minf")?, *b"stbl")?;
            let sizes = Sizes::parse(required(stbl, *b"stsz")?)?;
            let (chunks, description) = Samples::chunks(stbl, &sizes, file)?;
            let mut fragments = mvex
                .map(|mvex| Fragments::new(mvex, track, scan, description))
                .transpose()?;
            let description = fragments
                .as_ref()
                .map_or(description.max(1), |fragments| fragments.description);
            let entry = sample_description(required(stbl, *b"stsd")?, description)?;
            let params = aac_params(audio_config(entry)?)?;
            let rate = params
                .sample_rate
                .filter(|rate| (7350..=96_000).contains(rate))
                .ok_or(Unsupported)?;
            let table = Samples::parse(
                stbl,
                media_scale(required(mdia, *b"mdhd")?)?,
                edit(track, moov, rate)?,
                rate,
                sizes,
                chunks,
            )?;
            if let Some(fragments) = &mut fragments {
                for chunk in &table.chunks {
                    fragments.add_range(chunk.offset, chunk.limit)?;
                }
                if fragments.scan.input.offset == file {
                    fragments.validate(&table)?;
                }
            }
            if fragments.is_none() && to_samples(table.duration, rate, table.scale)? < table.delay {
                return Err(Damaged);
            }
            return Ok(Self {
                table,
                params,
                spectrum: Spectrum::new(rate),
                run: None,
                chunks_by_offset: BTreeMap::new(),
                pending: Ranges::default(),
                fragments,
                reading_box: false,
                indexed_end: false,
                file,
            });
        }
        Err(Unsupported)
    }

    pub(crate) fn rate(&self) -> u32 {
        self.table.rate
    }

    pub(crate) fn steps(&self) -> u64 {
        levels::step_count(self.table.end, self.rate())
    }

    fn boxes_complete(&self) -> bool {
        self.fragments
            .as_ref()
            .is_none_or(|fragments| fragments.scan.input.offset == self.file)
    }

    pub(crate) fn is_complete(&self, levels: &Levels) -> bool {
        self.boxes_complete()
            && self.accepts_levels(levels)
            && levels.len() == self.steps().saturating_sub(self.table.empty_steps)
    }

    pub(crate) fn accepts_levels(&self, levels: &Levels) -> bool {
        !self.boxes_complete() || levels.last_step().is_none_or(|step| step < self.steps())
    }

    pub(crate) fn needed_ranges(&self, loaded: &Ranges, levels: &Levels) -> Vec<(u64, u64)> {
        let mut wanted = Ranges::default();
        for (first, end) in levels.gaps(0, self.steps()) {
            if self.add_needed_audio(&mut wanted, first, end).is_err() {
                break;
            }
        }
        let mut missing = Vec::new();
        if let Some(fragments) = &self.fragments {
            let (start, end) = fragments.scan.window(self.file);
            missing.extend(loaded.gaps(start, end));
            wanted.remove(start, end);
        }
        missing.extend(wanted.missing_from(loaded));
        missing
    }

    fn add_needed_audio(&self, wanted: &mut Ranges, first: u64, end: u64) -> Result<()> {
        let start_sample = self
            .table
            .media_time(levels::step_start(first, self.rate()));
        let end_sample = self.table.media_time(levels::step_start(end, self.rate()));
        let first = self.table.packet_boundary(start_sample, true)?;
        let end = self.table.packet_boundary(end_sample, false)?;
        if first >= end {
            return Ok(());
        }
        let mut index = group_start(first).saturating_sub(PREROLL);
        while index < end {
            let chunk = self.table.chunk(index)?;
            let next = end.min(chunk.end);
            let start = self.table.position(chunk, index)?;
            wanted.add(start, self.table.position(chunk, next)?);
            index = next;
        }
        Ok(())
    }

    pub(crate) fn ranges_changed(&mut self, start: u64, end: u64) {
        let inside = self.chunks_by_offset.range(..start).next_back().into_iter();
        for (_, &index) in inside.chain(self.chunks_by_offset.range(start..end)) {
            if let Some(chunk) = self.table.chunks.get(index) {
                Self::mark_groups(&self.table, &mut self.pending, chunk, start, end);
            }
        }
    }

    fn mark_groups(table: &Samples, pending: &mut Ranges, chunk: &Chunk, start: u64, end: u64) {
        let start = start.max(chunk.offset);
        let end = end.min(chunk.limit);
        if start < end
            && let (Ok(first), Ok(end)) = (
                table.byte_boundary(chunk, start + 1),
                table.byte_boundary(chunk, end),
            )
        {
            let first = first.saturating_sub(1);
            // A step can start in an earlier packet group.
            let first_group = table
                .time(first)
                .and_then(|(sample, _)| {
                    let step = levels::step_at(table.visible_time(sample), table.rate);
                    let start = table.media_time(levels::step_start(step, table.rate));
                    table.packet_boundary(start, true)
                })
                .map_or(first, |previous| previous.min(first))
                / GROUP_PACKETS;
            let last_group = (end - 1).saturating_add(PREROLL) / GROUP_PACKETS;
            pending.add(first_group as u64, last_group as u64 + 1);
        }
    }

    fn mark_last_step(table: &Samples, pending: &mut Ranges, index: usize) -> Result<()> {
        let Some(last) = index.checked_sub(1) else {
            return Ok(());
        };
        let (_, end) = table.time(last)?;
        if end <= table.delay {
            return Ok(());
        }
        let end = table.visible_time(end);
        let step = levels::step_at(end - 1, table.rate);
        if end < levels::step_end(step, table.rate) {
            let start = table.media_time(levels::step_start(step, table.rate));
            let first = table.packet_boundary(start, true)?;
            pending.add(
                (first / GROUP_PACKETS) as u64,
                (last / GROUP_PACKETS) as u64 + 1,
            );
        }
        Ok(())
    }

    fn index_chunks(&mut self, loaded: &Ranges) -> Result<()> {
        for (index, chunk) in self
            .table
            .chunks
            .iter()
            .enumerate()
            .skip(self.chunks_by_offset.len())
        {
            self.chunks_by_offset.insert(chunk.offset, index);
            Self::mark_last_step(&self.table, &mut self.pending, chunk.first)?;
            for (start, end) in loaded.intersecting(chunk.offset, chunk.limit) {
                Self::mark_groups(&self.table, &mut self.pending, chunk, start, end);
            }
        }
        if !self.indexed_end && self.boxes_complete() {
            Self::mark_last_step(&self.table, &mut self.pending, self.table.count)?;
            self.indexed_end = true;
        }
        Ok(())
    }

    fn needed_end(
        &self,
        first: usize,
        end: usize,
        levels: &Levels,
        skip_partial: bool,
    ) -> Result<usize> {
        let (start, _) = self.table.time(first)?;
        let (_, finish) = self.table.time(end - 1)?;
        let start = self.table.visible_time(start);
        let finish = self.table.visible_time(finish);
        let mut first_step = levels::step_at(start, self.rate());
        if skip_partial && first > 0 && start > self.table.lead {
            let (_, previous) = self.table.time(first - 1)?;
            if self.table.visible_time(previous) > levels::step_start(first_step, self.rate()) {
                first_step += 1;
            }
        }
        if start == finish {
            let continues_step = !skip_partial
                && start > self.table.lead
                && start < self.table.end
                && u32::try_from(first_step).is_ok_and(|step| !levels.contains(step));
            return Ok(if continues_step { end } else { first });
        }
        let last_step = levels::step_count(finish, self.rate());
        let Some((_, end_step)) = levels.gaps(first_step, last_step).last() else {
            return Ok(first);
        };
        if end_step == last_step {
            return Ok(end);
        }
        let sample_end = self
            .table
            .media_time(levels::step_start(end_step, self.rate()));
        Ok(self.table.packet_boundary(sample_end, false)?.min(end))
    }

    fn group_ready(&self, group: usize, loaded: &Ranges, levels: &Levels) -> Result<bool> {
        let mut index = group.saturating_sub(PREROLL);
        let end = group.saturating_add(GROUP_PACKETS).min(self.table.count);
        while index < end {
            let chunk = self.table.chunk(index)?;
            let start = self.table.position(chunk, index)?;
            let Some(limit) = loaded.end_at(start) else {
                break;
            };
            let next = self.table.packet_limit(chunk, limit)?;
            if next < chunk.end {
                index = next.min(end);
                break;
            }
            index = next.min(end);
        }
        Ok(index > group && self.needed_end(group, index, levels, true)? > group)
    }

    fn audio_read(&self, run: &Run, loaded: &Ranges, levels: &Levels) -> Result<Option<ReadRange>> {
        let (packet_start, _) = self.table.packet(run.cursor)?;
        let start = packet_start + run.partial.len() as u64;
        let Some(loaded_end) = loaded.end_at(start) else {
            return Ok(None);
        };
        let limit = start.saturating_add(READ_LIMIT).min(loaded_end);
        let mut group = run.group;
        let mut index = run.cursor;
        let mut end = start;
        while index < self.table.count {
            let group_end = group.saturating_add(GROUP_PACKETS).min(self.table.count);
            let first = index.max(group);
            let skip_partial = index == run.cursor && index <= group && !run.pcm.has_partial_step();
            let needed_end = self.needed_end(first, group_end, levels, skip_partial)?;
            if needed_end == first {
                break;
            }
            while index < needed_end {
                let chunk = self.table.chunk(index)?;
                let position = self.table.position(chunk, index)?;
                if (position != end && index != run.cursor) || position >= limit {
                    return Ok(loaded.read(start, end));
                }
                let through = needed_end.min(chunk.end);
                let through_end = self.table.position(chunk, through)?;
                if through_end > limit {
                    let last = self.table.packet_limit(chunk, limit)?;
                    if last > index {
                        end = self.table.position(chunk, last)?;
                    }
                    return Ok(loaded.read(start, end));
                }
                index = through;
                end = through_end;
            }
            if index != group_end {
                break;
            }
            group = group_end;
        }
        Ok(loaded.read(start, end))
    }

    pub(crate) fn plan(
        &mut self,
        loaded: &Ranges,
        levels: &mut Levels,
    ) -> Result<Option<ReadRange>> {
        let metadata = self
            .fragments
            .as_ref()
            .and_then(|fragments| fragments.scan.read(loaded, self.file));
        self.reading_box = metadata.is_some();
        if metadata.is_some() {
            return Ok(metadata);
        }

        self.index_chunks(loaded)?;
        if let Some(mut run) = self.run.take() {
            if run.cursor == self.table.count {
                if self.boxes_complete() {
                    run.pcm.finish(&mut self.spectrum, levels);
                } else {
                    self.run = Some(run);
                }
            } else {
                self.finish_before_gap(&mut run, levels)?;
                if let Some(read) = self.audio_read(&run, loaded, levels)? {
                    self.run = Some(run);
                    return Ok(Some(read));
                }
                let first = run.cursor.max(run.group);
                let end = run
                    .group
                    .saturating_add(GROUP_PACKETS)
                    .min(self.table.count);
                if self.needed_end(first, end, levels, false)? > first {
                    self.run = Some(run);
                }
            }
        }
        while let Some((group, _)) = self.pending.first() {
            self.pending.remove(group, group + 1);
            let group = usize::try_from(group)
                .ok()
                .and_then(|group| group.checked_mul(GROUP_PACKETS))
                .ok_or(Damaged)?;
            if group >= self.table.count
                || self.run.as_ref().is_some_and(|run| run.group == group)
                || !self.group_ready(group, loaded, levels)?
            {
                continue;
            }
            let run = Run {
                cursor: group.saturating_sub(PREROLL),
                group,
                decoder: Box::new(aac_decoder(&self.params)?),
                next_decoder: None,
                pcm: Pcm::default(),
                partial: Vec::new(),
            };
            if let Some(read) = self.audio_read(&run, loaded, levels)? {
                self.run = Some(run);
                return Ok(Some(read));
            }
        }
        Ok(None)
    }

    pub(crate) fn give(&mut self, mut data: &[u8], levels: &mut Levels) -> Result<()> {
        if self.reading_box {
            return self
                .fragments
                .as_mut()
                .ok_or(Damaged)?
                .give(data, &mut self.table, self.file);
        }
        let mut run = self.run.take().ok_or(Damaged)?;
        while !data.is_empty() {
            let (start, end) = self.table.packet(run.cursor)?;
            let length = usize::try_from(end - start).map_err(|_| Damaged)?;
            let remaining = length.checked_sub(run.partial.len()).ok_or(Damaged)?;
            if data.len() < remaining {
                run.partial.extend_from_slice(data);
                break;
            }
            let (bytes, rest) = data.split_at(remaining);
            data = rest;
            if run.partial.is_empty() {
                self.decode_packet(&mut run, bytes, levels)?;
            } else {
                let mut partial = std::mem::take(&mut run.partial);
                partial.extend_from_slice(bytes);
                self.decode_packet(&mut run, &partial, levels)?;
                partial.clear();
                run.partial = partial;
            }
        }
        self.run = Some(run);
        Ok(())
    }

    fn decode_packet(&mut self, run: &mut Run, bytes: &[u8], levels: &mut Levels) -> Result<()> {
        let index = run.cursor;
        let next_group = run.group.saturating_add(GROUP_PACKETS);
        if index == next_group - PREROLL {
            run.next_decoder = Some(Box::new(aac_decoder(&self.params)?));
        }
        if let Some(decoder) = &mut run.next_decoder {
            decode(&mut **decoder, bytes);
        }

        let (begin, end) = self.table.time(index)?;
        let visible = begin.max(self.table.delay);
        if index >= run.group && visible < end {
            self.pad_gap(run, begin, levels)?;
        }
        let audio = decode(&mut *run.decoder, bytes);
        if index >= run.group && visible < end {
            let start = self.table.visible_time(visible);
            let decoded_end = end.min(begin + AAC_SAMPLES);
            if decoded_end > visible {
                let length = usize::try_from(decoded_end - visible).map_err(|_| Damaged)?;
                let skip = usize::try_from(visible - begin).map_err(|_| Damaged)?;
                run.pcm.feed(
                    &mut self.spectrum,
                    levels,
                    start,
                    length,
                    levels::planes(audio.as_ref(), skip),
                );
            }
            run.pcm.feed_silence(
                &mut self.spectrum,
                levels,
                self.table.visible_time(decoded_end.max(visible)),
                self.table.visible_time(end),
            );
        }
        run.cursor += 1;
        if run.cursor == next_group {
            let group = (run.group / GROUP_PACKETS) as u64;
            self.pending.remove(group, group + 1);
            run.group = next_group;
            run.decoder = run.next_decoder.take().ok_or(Damaged)?;
        }
        self.finish_before_gap(run, levels)
    }

    fn finish_before_gap(&mut self, run: &mut Run, levels: &mut Levels) -> Result<()> {
        if run.cursor == 0 || run.cursor >= self.table.count {
            return Ok(());
        }
        let (_, end) = self.table.time(run.cursor - 1)?;
        let end = self.table.visible_time(end);
        if end == self.table.end && self.boxes_complete() {
            // The last packets can have the same start and end sample positions.
            run.pcm.finish(&mut self.spectrum, levels);
        } else {
            let (start, _) = self.table.time(run.cursor)?;
            let start = self.table.visible_time(start);
            if start > end
                && levels::step_count(end, self.rate()) <= levels::step_at(start, self.rate())
            {
                run.pcm.finish(&mut self.spectrum, levels);
            }
        }
        Ok(())
    }

    fn pad_gap(&mut self, run: &mut Run, start: u64, levels: &mut Levels) -> Result<()> {
        let start = self.table.visible_time(start);
        let previous = if run.cursor == 0 {
            0
        } else {
            self.table.visible_time(self.table.time(run.cursor - 1)?.1)
        };
        if previous < start {
            let boundary = levels::step_start(levels::step_at(start, self.rate()), self.rate());
            run.pcm
                .feed_silence(&mut self.spectrum, levels, previous.max(boundary), start);
        } else if previous == start && start == self.table.lead {
            let boundary = levels::step_start(levels::step_at(start, self.rate()), self.rate());
            run.pcm
                .feed_silence(&mut self.spectrum, levels, boundary, start);
        }
        Ok(())
    }
}
