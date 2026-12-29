use std::collections::{BTreeMap, VecDeque};

use symphonia_bundle_mp3::MpaDecoder;
use symphonia_core::codecs::audio::{
    AudioCodecParameters, AudioDecoderOptions, well_known::CODEC_ID_MP3,
};

use crate::{
    Input, MAX_SECONDS, MoodbarError, ReadRange, bytes, decode,
    levels::{self, Levels, Pcm, Spectrum},
    ranges::Ranges,
};

const SEARCH_LIMIT: u64 = 256 * 1024;
const RESERVOIR: usize = 511;
const SYNTHESIS_FRAMES: usize = 2;
const TRAILING_TAG_ALLOWANCE: u64 = 4096;
const MAX_WAITING_RUNS: usize = 32;

#[derive(Clone, Copy)]
struct Header {
    word: u32,
    rate: u32,
    samples: usize,
    bitrate: u32,
    length: usize,
    overhead: usize,
}

impl Header {
    fn read(data: &[u8], offset: usize) -> Option<Self> {
        Self::parse(bytes::u32(data, offset)?)
    }

    fn parse(word: u32) -> Option<Self> {
        let version = (word >> 19) & 3;
        if word >> 21 != 0x7ff || version == 1 || (word >> 17) & 3 != 1 {
            return None;
        }
        let v1 = version == 3;
        let divisor = match version {
            3 => 1,
            2 => 2,
            _ => 4,
        };
        let rate = [44_100, 48_000, 32_000].get(((word >> 10) & 3) as usize)? / divisor;
        let table = if v1 {
            [
                0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
            ]
        } else {
            [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160]
        };
        let bitrate = table.get(((word >> 12) & 15) as usize)? * 1000;
        let samples = if v1 { 1152 } else { 576 };
        let length =
            (u32::try_from(samples).ok()? * bitrate / (8 * rate) + ((word >> 9) & 1)) as usize;
        let mono = (word >> 6) & 3 == 3;
        let side = match (v1, mono) {
            (true, false) => 32,
            (false, true) => 9,
            (true, true) | (false, false) => 17,
        };
        let overhead = 4 + side + if word & 0x10000 == 0 { 2 } else { 0 };
        (bitrate != 0 && length >= overhead).then_some(Self {
            word,
            rate,
            samples,
            bitrate,
            length,
            overhead,
        })
    }

    fn matches(self, other: Self) -> bool {
        const FORMAT_BITS: u32 = 0x001e_0c00;
        (self.word & FORMAT_BITS) == (other.word & FORMAT_BITS)
    }

    fn average_numerator(self) -> u64 {
        self.samples as u64 * u64::from(self.bitrate)
    }

    fn is_mono(self) -> bool {
        (self.word >> 6) & 3 == 3
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Restart {
    pub(crate) offset: u64,
    pub(crate) frame: u64,
    pub(crate) first: u64,
    pub(crate) header: u32,
    pub(crate) delay: u32,
    pub(crate) count: u32,
}

impl Restart {
    pub(crate) fn valid(self, file: u64, rate: u32, front: u64) -> bool {
        Header::parse(self.header).is_some_and(|header| {
            let capacity = file / header.overhead as u64;
            let first_unknown = front * u64::from(rate) / u64::from(crate::STEPS_PER_SECOND);
            self.first <= self.offset
                && self.offset < file
                && self.frame <= capacity
                && self.frame <= (first_unknown + u64::from(self.delay)) / header.samples as u64
                && u64::from(self.count) <= capacity
                && rate == header.rate
                && self.delay <= 4095 + 529
        })
    }
}

struct Warmup {
    main: usize,
    extra: usize,
}

impl Warmup {
    fn ready() -> Self {
        Self {
            main: RESERVOIR,
            extra: SYNTHESIS_FRAMES,
        }
    }

    fn new() -> Self {
        Self { main: 0, extra: 0 }
    }

    fn accept(&mut self, main: usize) -> bool {
        if self.main < RESERVOIR {
            self.main += main;
            return false;
        }
        if self.extra < SYNTHESIS_FRAMES {
            self.extra += 1;
            return false;
        }
        true
    }
}

struct FramePoint {
    offset: u64,
    frame: u64,
    main: usize,
}

struct Run {
    input: Input,
    decoder: Box<MpaDecoder>,
    frame: u64,
    synced: bool,
    warmup: Warmup,
    pcm: Pcm,
    mono: Option<bool>,
}

impl Run {
    fn decoder() -> Result<Box<MpaDecoder>, MoodbarError> {
        let mut params = AudioCodecParameters::new();
        params.for_codec(CODEC_ID_MP3);
        MpaDecoder::try_new(&params, &AudioDecoderOptions::default())
            .map(Box::new)
            .map_err(|_| MoodbarError::Unsupported)
    }

    fn new(offset: u64, frame: u64, front_origin: bool) -> Result<Self, MoodbarError> {
        Ok(Self {
            input: Input::new(offset),
            decoder: Self::decoder()?,
            frame,
            synced: front_origin,
            warmup: if front_origin {
                Warmup::ready()
            } else {
                Warmup::new()
            },
            pcm: Pcm::default(),
            mono: None,
        })
    }

    fn sparse_frame(position: u64, origin: Restart, header: Header) -> Option<u64> {
        let distance = u128::from(position - origin.first) * 8 * u128::from(header.rate);
        let average = u128::from(header.average_numerator());
        let number = (distance + average / 2) / average;
        if distance.abs_diff(number * average) * 10 > average * 3
            || number >= u128::from(origin.count)
        {
            return None;
        }
        u64::try_from(number).ok()
    }

    fn scan(
        &mut self,
        file: u64,
        origin: Restart,
        format: Header,
        spectrum: &mut Spectrum,
        levels: &mut Levels,
        history: &mut Option<&mut VecDeque<FramePoint>>,
    ) -> Result<bool, MoodbarError> {
        const HISTORY_FRAMES: usize = RESERVOIR + SYNTHESIS_FRAMES + 16;
        let mut index = 0;
        let mut lost_cbr = false;
        let front = history.is_some();
        while index < self.input.data.len() {
            let position = self.input.offset + index as u64;
            let header = match sync(
                &self.input.data,
                index,
                file - position,
                Some(format),
                self.synced,
            ) {
                Sync::Skip => {
                    index += 1;
                    self.synced = false;
                    continue;
                }
                Sync::Wait => break,
                Sync::Frame(header) => header,
            };
            lost_cbr |= header.bitrate != format.bitrate;
            let end = index + header.length;
            if !front {
                if lost_cbr {
                    break;
                }
                if !self.synced {
                    let Some(frame) = Self::sparse_frame(position, origin, header) else {
                        index = end;
                        continue;
                    };
                    self.frame = frame;
                    self.decoder = Self::decoder()?;
                    self.warmup = Warmup::new();
                    self.pcm = Pcm::default();
                    self.mono = None;
                }
                if self.frame >= u64::from(origin.count) {
                    index = self.input.data.len();
                    break;
                }
            }
            self.synced = true;
            let main = header.length - header.overhead;
            let payload = self
                .input
                .data
                .get(index..end)
                .ok_or(MoodbarError::Damaged)?;
            let delay = u64::from(origin.delay);
            let start = self
                .frame
                .checked_mul(header.samples as u64)
                .ok_or(MoodbarError::Damaged)?;
            let visible = start.saturating_sub(delay);
            let skip = usize::try_from(delay.saturating_sub(start).min(header.samples as u64))
                .map_err(|_| MoodbarError::Damaged)?;
            let samples = header.samples - skip;
            if visible.saturating_add(samples as u64) > MAX_SECONDS * u64::from(header.rate) {
                return Err(MoodbarError::Damaged);
            }
            let mono = header.is_mono();
            if self.mono.is_some_and(|previous| previous != mono) {
                self.decoder = Self::decoder()?;
                // Each run starts a decoder at a channel change.
                self.warmup = Warmup::ready();
            }
            self.mono = Some(mono);
            let usable = self.warmup.accept(main);
            let audio = decode(&mut *self.decoder, payload);
            if usable && samples > 0 {
                self.pcm.set_mono(mono);
                self.pcm.feed(
                    spectrum,
                    levels,
                    visible,
                    samples,
                    levels::planes(audio.as_ref(), skip),
                );
            }
            if let Some(history) = history {
                history.push_back(FramePoint {
                    offset: position,
                    frame: self.frame,
                    main,
                });
                if history.len() > HISTORY_FRAMES {
                    history.pop_front();
                }
            }
            self.frame += 1;
            index = end;
        }
        self.input.consume(index);
        Ok(lost_cbr)
    }
}

struct Tag {
    metadata: bool,
    count: u32,
    delay: u32,
}

fn frame_tag(frame: &[u8], header: Header) -> Tag {
    let offsets = [
        header.overhead,
        header.overhead - usize::from(header.word & 0x10000 == 0) * 2,
    ];
    let (offset, xing) = offsets
        .into_iter()
        .find_map(|offset| {
            let tag = bytes::array::<4>(frame, offset)?;
            matches!(&tag, b"Info" | b"Xing").then_some((offset, tag))
        })
        .unwrap_or_default();
    let info = xing == *b"Info";
    let mut tag = Tag {
        metadata: info || xing == *b"Xing",
        count: 0,
        delay: 0,
    };
    if tag.metadata {
        let flags = bytes::u32(frame, offset + 4).unwrap_or_default();
        if info
            && flags & 3 == 3
            && let Some(count) = bytes::u32(frame, offset + 8)
            && let Some(length) = bytes::u32(frame, offset + 12)
            && let Some(audio_length) = u64::from(length).checked_sub(header.length as u64)
        {
            let scale = 8 * u64::from(header.rate);
            let expected = u64::from(count) * header.average_numerator();
            if (audio_length * scale).abs_diff(expected) <= header.length as u64 * scale {
                tag.count = count;
            }
        }
        let extension = offset
            + 8
            + usize::from(flags & 1 != 0) * 4
            + usize::from(flags & 2 != 0) * 4
            + usize::from(flags & 4 != 0) * 100
            + usize::from(flags & 8 != 0) * 4;
        if frame
            .get(extension..)
            .is_some_and(|data| data.starts_with(b"LAME") || data.starts_with(b"Lavc"))
            && let Some([a, b]) = bytes::array(frame, extension + 21)
        {
            tag.delay = (u32::from(a) << 4 | u32::from(b) >> 4) + 529;
        }
    } else {
        tag.metadata = bytes::array::<4>(frame, 36) == Some(*b"VBRI");
    }
    tag
}

enum Sync {
    Frame(Header),
    Skip,
    Wait,
}

fn sync(
    data: &[u8],
    index: usize,
    remaining: u64,
    format: Option<Header>,
    sequential: bool,
) -> Sync {
    if data.len().saturating_sub(index) < 4 {
        return if remaining < 4 {
            Sync::Skip
        } else {
            Sync::Wait
        };
    }
    let Some(header) =
        Header::read(data, index).filter(|header| format.is_none_or(|f| f.matches(*header)))
    else {
        return Sync::Skip;
    };
    let length = header.length as u64;
    if remaining < length {
        return Sync::Skip;
    }
    let end = index + header.length;
    if sequential || remaining == length {
        return if end <= data.len() {
            Sync::Frame(header)
        } else {
            Sync::Wait
        };
    }
    if remaining - length < 4 {
        return Sync::Skip;
    }
    if data.len().saturating_sub(end) < 4 {
        return Sync::Wait;
    }
    if Header::read(data, end).is_some_and(|next| header.matches(next)) {
        Sync::Frame(header)
    } else {
        Sync::Skip
    }
}

pub(crate) struct Probe {
    input: Input,
    search_start: Option<u64>,
    bad_format: MoodbarError,
}

impl Probe {
    pub(crate) fn new(recognized: bool) -> Self {
        Self {
            input: Input::new(0),
            search_start: None,
            bad_format: if recognized {
                MoodbarError::Damaged
            } else {
                MoodbarError::UnknownFormat
            },
        }
    }

    pub(crate) fn read(&self, loaded: &Ranges, file: u64) -> Option<ReadRange> {
        loaded.read(self.input.next(), self.limit(file))
    }

    pub(crate) fn needed_ranges(&self, loaded: &Ranges, file: u64) -> Vec<(u64, u64)> {
        let start = self.input.next();
        loaded
            .gaps(start, self.limit(file).min(start.saturating_add(65_536)))
            .collect()
    }

    fn limit(&self, file: u64) -> u64 {
        self.search_start
            .map_or_else(
                || self.input.offset.saturating_add(10),
                |start| start.saturating_add(SEARCH_LIMIT + 2048),
            )
            .min(file)
    }

    pub(crate) fn give(
        &mut self,
        data: &[u8],
        file: u64,
    ) -> Result<Option<(Mp3, Vec<u8>)>, MoodbarError> {
        self.input.data.extend_from_slice(data);
        if self.search_start.is_none() {
            let bytes = &self.input.data;
            if bytes.len() < 3 && self.input.next() < file {
                return Ok(None);
            }
            if bytes.starts_with(b"ID3") {
                let Some([version, _, flags, a, b, c, d]) = bytes::array(bytes, 3) else {
                    return if self.input.next() == file {
                        Err(MoodbarError::Damaged)
                    } else {
                        Ok(None)
                    };
                };
                if !(2..=4).contains(&version) || (a | b | c | d) & 0x80 != 0 {
                    return Err(MoodbarError::Damaged);
                }
                let length = 10
                    + (u64::from(a) << 21 | u64::from(b) << 14 | u64::from(c) << 7 | u64::from(d))
                    + if version == 4 && flags & 0x10 != 0 {
                        10
                    } else {
                        0
                    };
                let end = self
                    .input
                    .offset
                    .checked_add(length)
                    .filter(|&end| end < file)
                    .ok_or(MoodbarError::Damaged)?;
                self.input = Input::new(end);
                return Ok(None);
            }
            self.search_start = Some(self.input.offset);
        }
        let limit = self
            .search_start
            .unwrap_or_default()
            .saturating_add(SEARCH_LIMIT)
            .min(file);
        let mut index = 0;
        while self.input.offset + (index as u64) < limit {
            let offset = self.input.offset + index as u64;
            match sync(&self.input.data, index, file - offset, None, false) {
                Sync::Skip => index += 1,
                Sync::Wait => {
                    self.input.consume(index);
                    return Ok(None);
                }
                Sync::Frame(header) => {
                    let frame = self
                        .input
                        .data
                        .get(index..index + header.length)
                        .ok_or(MoodbarError::Damaged)?;
                    let tag = frame_tag(frame, header);
                    let start = if tag.metadata {
                        offset + header.length as u64
                    } else {
                        offset
                    };
                    let restart = Restart {
                        offset: start,
                        first: start,
                        frame: 0,
                        header: header.word,
                        delay: tag.delay,
                        count: tag.count,
                    };
                    let mp3 = Mp3::new(restart, file)?;
                    let begin = index + if tag.metadata { header.length } else { 0 };
                    self.input.consume(begin);
                    return Ok(Some((mp3, std::mem::take(&mut self.input.data))));
                }
            }
        }
        Err(self.bad_format)
    }
}

pub(crate) struct Mp3 {
    header: Header,
    origin: Restart,
    front: Run,
    sparse: Option<Run>,
    sparse_limit: u64,
    waiting: BTreeMap<u64, Run>,
    pending: Ranges,
    seed_pending: bool,
    history: VecDeque<FramePoint>,
    latest_restart: Restart,
    spectrum: Spectrum,
}

impl Mp3 {
    pub(crate) fn new(restart: Restart, file: u64) -> Result<Self, MoodbarError> {
        let header = Header::parse(restart.header).ok_or(MoodbarError::Damaged)?;
        let mut origin = restart;
        origin.offset = origin.first;
        origin.frame = 0;
        let denom = 8 * u64::from(header.rate);
        let expected = u64::try_from(
            u128::from(origin.count) * u128::from(header.average_numerator()) / u128::from(denom),
        )
        .map_err(|_| MoodbarError::Damaged)?;
        if expected.abs_diff(file.saturating_sub(origin.first))
            > header.length as u64 + TRAILING_TAG_ALLOWANCE
        {
            origin.count = 0;
        }
        let samples = u64::from(origin.count) * header.samples as u64;
        if samples.saturating_sub(u64::from(origin.delay)) > MAX_SECONDS * u64::from(header.rate) {
            return Err(MoodbarError::Damaged);
        }
        let mut front = Run::new(restart.offset, restart.frame, restart.frame == 0)?;
        front.synced = true;
        let mut latest_restart = restart;
        latest_restart.count = origin.count;
        Ok(Self {
            header,
            origin,
            front,
            sparse: None,
            sparse_limit: 0,
            waiting: BTreeMap::new(),
            pending: Ranges::default(),
            seed_pending: true,
            history: VecDeque::new(),
            latest_restart,
            spectrum: Spectrum::new(header.rate),
        })
    }

    pub(crate) fn rate(&self) -> u32 {
        self.header.rate
    }

    pub(crate) fn restart(&self) -> Restart {
        self.latest_restart
    }

    pub(crate) fn needed_ranges(
        &self,
        loaded: &Ranges,
        file: u64,
        front_levels: &Levels,
        sparse_levels: &Levels,
    ) -> Vec<(u64, u64)> {
        let front = self.front.input.next();
        if self.origin.count == 0 {
            return loaded.gaps(front, file).collect();
        }

        let rate = self.rate();
        let samples = self.header.samples as u64;
        let delay = u64::from(self.origin.delay);
        let sample_end = (u64::from(self.origin.count) * samples).saturating_sub(delay);
        let first_unknown = front_levels.last_step().map_or(0, |step| step + 1);
        let position = |frame: u64| {
            self.origin
                .first
                .saturating_add(frame * self.header.average_numerator() / (8 * u64::from(rate)))
        };
        let mut wanted = Ranges::default();
        for (first, end) in sparse_levels.gaps(first_unknown, levels::step_count(sample_end, rate))
        {
            let first_sample = levels::step_start(first, rate);
            let end_sample = levels::step_end(end - 1, rate);
            let first_frame = (first_sample + delay) / samples;
            let end_frame = (end_sample + delay).div_ceil(samples);
            let start = position(first_frame).saturating_sub(1).max(front);
            let end = position(end_frame).saturating_add(1).min(file);
            wanted.add(start, end);
        }
        let mut missing = wanted.missing_from(loaded);
        if missing.is_empty() {
            // The front checks the provisional colors and reads to the end of the file.
            missing.extend(loaded.gaps(front, file).next());
        }
        missing
    }

    pub(crate) fn ranges_changed(&mut self, start: u64, end: u64) {
        if self.origin.count != 0 {
            self.pending.add(start, end);
        }
    }

    pub(crate) fn plan(
        &mut self,
        loaded: &Ranges,
        file: u64,
    ) -> Result<Option<ReadRange>, MoodbarError> {
        let front = self.front.input.next();
        if let Some(read) = loaded.read(front, file) {
            return Ok(Some(read));
        }
        if self.origin.count == 0 {
            return Ok(None);
        }
        if self.seed_pending {
            self.seed_pending = false;
            for (start, end) in loaded.after(front.saturating_add(1)) {
                self.pending.add(start, end);
            }
        }
        self.pending.remove(0, front);
        while self
            .waiting
            .first_key_value()
            .is_some_and(|(&cursor, _)| cursor <= front)
        {
            self.waiting.pop_first();
        }
        if let Some(run) = self.sparse.take() {
            let cursor = run.input.next();
            if cursor > front && cursor < file {
                if let Some(loaded_end) = loaded.end_at(cursor) {
                    self.sparse_limit = self.extend_sparse_limit(self.sparse_limit, loaded_end);
                    if let Some(read) = loaded.read(cursor, self.sparse_limit) {
                        self.sparse = Some(run);
                        return Ok(Some(read));
                    }
                } else {
                    self.waiting.insert(cursor, run);
                    if self.waiting.len() > MAX_WAITING_RUNS {
                        self.waiting.pop_first();
                    }
                }
            }
        }
        while let Some((start, end)) = self.pending.first() {
            if let Some((loaded_start, loaded_end)) = loaded.range_at(start) {
                self.sparse_limit = self.extend_sparse_limit(start, loaded_end);
                let run = if let Some(run) = self.waiting.remove(&start) {
                    run
                } else {
                    let warmup = start.saturating_sub(self.join_bytes()).max(loaded_start);
                    Run::new(warmup, 0, false)?
                };
                let read = loaded.read(run.input.next(), self.sparse_limit);
                self.sparse = Some(run);
                return Ok(read);
            }
            let next = loaded
                .after(start)
                .next()
                .map_or(end, |(left, _)| left.min(end));
            self.pending.remove(start, next);
        }
        Ok(None)
    }

    fn extend_sparse_limit(&self, mut limit: u64, loaded_end: u64) -> u64 {
        limit = limit.min(loaded_end);
        while limit < loaded_end {
            let Some(end) = self.pending.end_at(limit) else {
                break;
            };
            limit = end.saturating_add(self.join_bytes()).min(loaded_end);
        }
        limit
    }

    fn join_bytes(&self) -> u64 {
        let header = self.header;
        let minimum_length = header.average_numerator() / (8 * u64::from(header.rate));
        let overhead = if header.samples == 1152 { 38 } else { 23 };
        let main = minimum_length.saturating_sub(overhead).max(1);
        let step = u64::from(header.rate).div_ceil(u64::from(crate::STEPS_PER_SECOND));
        let frames = 2 * (RESERVOIR as u64).div_ceil(main)
            + SYNTHESIS_FRAMES as u64
            + 2 * step.div_ceil(header.samples as u64)
            + 5;
        frames * (minimum_length + 1)
    }

    pub(crate) fn ranges_removed(&mut self, start: u64, end: u64) {
        self.pending.remove(start, end);
    }

    pub(crate) fn give(
        &mut self,
        offset: u64,
        data: &[u8],
        file: u64,
        front_levels: &mut Levels,
        sparse_levels: &mut Levels,
    ) -> Result<bool, MoodbarError> {
        let front = offset == self.front.input.next();
        let run = if front {
            &mut self.front
        } else {
            self.sparse.as_mut().ok_or(MoodbarError::Damaged)?
        };
        let levels = if front {
            &mut *front_levels
        } else {
            &mut *sparse_levels
        };
        run.input.data.extend_from_slice(data);
        let mut history = front.then_some(&mut self.history);
        let lost_cbr = run.scan(
            file,
            self.origin,
            self.header,
            &mut self.spectrum,
            levels,
            &mut history,
        )?;
        let eof = run.input.next() == file;
        if !front {
            self.pending.remove(offset, offset + data.len() as u64);
        }
        if eof && (front || run.frame == u64::from(self.origin.count) && !lost_cbr) {
            run.pcm.finish(&mut self.spectrum, levels);
        }
        if front {
            Self::update_restart(
                self.header,
                self.origin.delay,
                &self.history,
                &mut self.latest_restart,
                levels,
            );
        }
        if lost_cbr && self.origin.count != 0 {
            self.origin.count = 0;
            self.latest_restart.count = 0;
            sparse_levels.clear();
            self.sparse = None;
            self.waiting.clear();
            self.pending = Ranges::default();
        }
        if eof && front {
            sparse_levels.clear();
        }
        Ok(eof && front)
    }

    fn update_restart(
        header: Header,
        delay: u32,
        history: &VecDeque<FramePoint>,
        restart: &mut Restart,
        levels: &Levels,
    ) {
        let steps = levels.last_step().map_or(0, |step| step + 1);
        let first_unknown = steps * u64::from(header.rate) / u64::from(crate::STEPS_PER_SECOND);
        let frame = (first_unknown + u64::from(delay)) / header.samples as u64;
        let mut main = 0;
        for point in history
            .iter()
            .rev()
            .filter(|point| point.frame + (SYNTHESIS_FRAMES as u64) < frame)
        {
            main += point.main;
            if main >= RESERVOIR {
                restart.offset = point.offset;
                restart.frame = point.frame;
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Format, Moodbar, bytes};

    fn drain(bar: &mut Moodbar, audio: &[u8]) {
        while let Some(read) = bar.next_read() {
            let start = usize::try_from(read.offset).unwrap();
            bar.give(read.offset, &audio[start..start + read.length as usize])
                .unwrap();
        }
    }

    #[test]
    fn waiting_runs_stay_bounded_and_restart_at_the_join() {
        let original = include_bytes!("../cases/audio/tones-cbr.mp3");
        let info = original
            .windows(4)
            .position(|bytes| bytes == b"Info")
            .unwrap();
        let first = info - 21 + 384;
        let mut audio = original[..first].to_vec();
        audio.extend(original[first..].repeat(12));
        let count = bytes::u32(original, info + 8).unwrap() * 12;
        audio[info + 8..info + 12].copy_from_slice(&count.to_be_bytes());
        audio[info + 12..info + 16].copy_from_slice(&((count + 1) * 384).to_be_bytes());
        let mut bar = Moodbar::new(audio.len() as u64, None);
        bar.add_loaded(0, 16_000);
        drain(&mut bar, &audio);
        for index in 0..40 {
            let start = 30_000 + index * 12_000;
            bar.add_loaded(start, start + 6000);
            drain(&mut bar, &audio);
            let Format::Mp3(mp3) = &bar.format else {
                panic!("Expected an MP3 reader");
            };
            assert!(mp3.waiting.len() <= 32);
        }
        for index in 0..40 {
            let end = 36_000 + index * 12_000;
            bar.add_loaded(end, end + 6000);
            drain(&mut bar, &audio);
        }
        assert!(bar.provisional.gaps(50, 625).next().is_none());
    }
}
