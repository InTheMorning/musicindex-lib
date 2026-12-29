//! Calculates moodbar colors from file ranges supplied by the app (musicindex ADR 0176).
#![forbid(unsafe_code)]

mod bytes;
mod colors;
mod levels;
mod mp3;
mod mp4;
mod ranges;
mod record;

use std::fmt;

use levels::Levels;
use ranges::Ranges;
use symphonia_core::{
    audio::GenericAudioBufferRef,
    codecs::audio::AudioDecoder,
    packet::PacketRef,
    units::{Duration, Timestamp},
};

/// The number of color steps in one second.
pub const STEPS_PER_SECOND: u32 = 20;
const MAX_SECONDS: u64 = 48 * 60 * 60;

/// A range that the app can read from the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadRange {
    /// The offset of the first byte.
    pub offset: u64,
    /// The number of bytes.
    pub length: u32,
}

/// One continuous part of the moodbar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorPart {
    /// The index of the first step.
    pub first_step: u32,
    /// The red, green and blue bytes of each step.
    pub rgb: Vec<u8>,
}

/// A file error that stops the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoodbarError {
    /// The file format is unknown.
    UnknownFormat,
    /// The file uses an unsupported feature.
    Unsupported,
    /// The file has missing or incorrect data.
    Damaged,
}

impl fmt::Display for MoodbarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownFormat => "Unknown audio file format",
            Self::Unsupported => "Unsupported audio file",
            Self::Damaged => "Damaged audio file",
        })
    }
}

impl std::error::Error for MoodbarError {}

struct Input {
    offset: u64,
    data: Vec<u8>,
}

impl Input {
    fn new(offset: u64) -> Self {
        Self {
            offset,
            data: Vec::new(),
        }
    }

    fn next(&self) -> u64 {
        self.offset + self.data.len() as u64
    }

    fn consume(&mut self, count: usize) {
        self.offset += count as u64;
        self.data.drain(..count);
    }
}

fn decode<'a>(
    decoder: &'a mut impl AudioDecoder,
    data: &[u8],
) -> Option<GenericAudioBufferRef<'a>> {
    let packet = PacketRef::new(0, Timestamp::ZERO, Duration::new(0), data);
    // Use silence if the decoder stops with an error.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        decoder.decode_ref(&packet).map(|_| ())
    }))
    .ok()?
    .ok()?;
    Some(decoder.last_decoded())
}

enum Format {
    Detect(Vec<u8>),
    FindMp3(mp3::Probe),
    FindMp4(mp4::Probe),
    Mp3(Box<mp3::Mp3>),
    Mp4(Box<mp4::Mp4>),
    Done,
}

/// The data that the crate uses to calculate a moodbar.
///
/// The app calls [`Self::add_loaded`] for each available range. It supplies the bytes of
/// [`Self::next_read`] to [`Self::give`]. The app can read the current colors between calls.
///
/// # Examples
///
/// ```
/// use musicindex_moodbar::Moodbar;
///
/// let mut moodbar = Moodbar::new(1024, None);
/// moodbar.add_loaded(0, 256);
/// let read = moodbar.next_read().unwrap();
/// assert_eq!(read.offset, 0);
/// assert!(read.length <= 256);
/// ```
pub struct Moodbar {
    file: u64,
    loaded: Ranges,
    format: Format,
    read: Option<ReadRange>,
    error: Option<MoodbarError>,
    complete: bool,
    rate: u32,
    levels: Levels,
    provisional: Levels,
}

impl fmt::Debug for Moodbar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Moodbar")
            .field("file_length", &self.file)
            .field("read", &self.read)
            .field("complete", &self.complete)
            .field("error", &self.error)
            .field("known_steps", &self.levels.len())
            .finish_non_exhaustive()
    }
}

impl Moodbar {
    /// Starts with the record for this file if the record is correct.
    #[must_use]
    pub fn new(file_length: u64, record: Option<&[u8]>) -> Self {
        let mut state = Self {
            file: file_length,
            loaded: Ranges::default(),
            format: Format::Detect(Vec::new()),
            read: None,
            error: (file_length == 0).then_some(MoodbarError::UnknownFormat),
            complete: false,
            rate: 0,
            levels: Levels::new(),
            provisional: Levels::new(),
        };
        if let Some(record) = record.and_then(|data| record::Record::read(file_length, data)) {
            if record.complete {
                state.format = Format::Done;
            } else if let Some(restart) = record.restart {
                let Ok(mp3) = mp3::Mp3::new(restart, file_length) else {
                    return state;
                };
                state.format = Format::Mp3(Box::new(mp3));
            }
            state.rate = record.rate;
            state.complete = record.complete;
            state.levels = record.main;
            state.provisional = record.sparse;
        }
        state
    }

    /// Adds a half-open range that the app can read.
    pub fn add_loaded(&mut self, start: u64, end: u64) {
        let end = end.min(self.file);
        if start < end && self.loaded.end_at(start).is_none_or(|limit| limit < end) {
            match &mut self.format {
                Format::Mp3(mp3) => {
                    for (start, end) in self.loaded.gaps(start, end) {
                        mp3.ranges_changed(start, end);
                    }
                }
                Format::Mp4(mp4) => {
                    for (start, end) in self.loaded.gaps(start, end) {
                        mp4.ranges_changed(start, end);
                    }
                }
                _ => (),
            }
            self.loaded.add(start, end);
            let _ = self.schedule();
        }
    }

    /// Removes a half-open range from the available bytes.
    pub fn remove_loaded(&mut self, start: u64, end: u64) {
        self.loaded.remove(start, end);
        if let Format::Mp3(mp3) = &mut self.format {
            mp3.ranges_removed(start, end);
        }
        let _ = self.schedule();
    }

    /// Gives the next read that fits in an available range.
    #[must_use]
    pub fn next_read(&self) -> Option<ReadRange> {
        self.read
    }

    /// Gives the most important missing half-open range first.
    ///
    /// Read the available bytes first. Then make the first missing range available.
    #[must_use]
    pub fn needed_ranges(&self) -> Vec<(u64, u64)> {
        match &self.format {
            Format::Detect(prefix) => self
                .loaded
                .gaps(prefix.len() as u64, self.file.min(65_536))
                .collect(),
            Format::FindMp3(probe) => probe.needed_ranges(&self.loaded, self.file),
            Format::FindMp4(probe) => probe.needed_ranges(&self.loaded, self.file),
            Format::Mp3(mp3) => {
                mp3.needed_ranges(&self.loaded, self.file, &self.levels, &self.provisional)
            }
            Format::Mp4(mp4) => mp4.needed_ranges(&self.loaded, &self.levels),
            Format::Done => Vec::new(),
        }
    }

    /// Supplies bytes for the current read at its requested offset.
    ///
    /// # Errors
    ///
    /// Returns the first file error. This error stops the crate.
    pub fn give(&mut self, offset: u64, bytes: &[u8]) -> Result<(), MoodbarError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let Some(read) = self.read.filter(|read| read.offset == offset) else {
            return Ok(());
        };
        let bytes = bytes
            .get(..bytes.len().min(read.length as usize))
            .unwrap_or_default();
        if bytes.is_empty() {
            return Ok(());
        }
        if let Err(error) = self.process(offset, bytes) {
            return self.fail(error);
        }
        self.schedule()
    }

    /// Gives the known colors in time sequence and joins adjacent steps.
    #[must_use]
    pub fn colors(&self) -> Vec<ColorPart> {
        colors::parts(&self.levels, &self.provisional)
    }

    /// Tells if the crate has all the colors.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// Gives the first file error, if one occurred.
    #[must_use]
    pub fn error(&self) -> Option<MoodbarError> {
        self.error
    }

    /// Gives a record of the current levels for this file.
    #[must_use]
    pub fn record(&self) -> Vec<u8> {
        let restart = match &self.format {
            Format::Mp3(mp3) => Some(mp3.restart()),
            _ => None,
        };
        record::write(
            self.file,
            self.rate,
            self.complete,
            restart,
            &self.levels,
            &self.provisional,
        )
    }

    fn fail(&mut self, error: MoodbarError) -> Result<(), MoodbarError> {
        self.error = Some(error);
        self.read = None;
        self.levels.clear();
        self.provisional.clear();
        self.rate = 0;
        self.format = Format::Done;
        Err(error)
    }

    fn schedule(&mut self) -> Result<(), MoodbarError> {
        if self.complete || self.error.is_some() {
            self.read = None;
            return Ok(());
        }
        let read = match &mut self.format {
            Format::Detect(prefix) => Ok(self.loaded.read(prefix.len() as u64, 8.min(self.file))),
            Format::FindMp3(probe) => Ok(probe.read(&self.loaded, self.file)),
            Format::FindMp4(probe) => Ok(probe.read(&self.loaded, self.file)),
            Format::Mp3(mp3) => mp3.plan(&self.loaded, self.file),
            Format::Mp4(mp4) => {
                let read = mp4.plan(&self.loaded, &mut self.levels);
                if read.is_ok() && mp4.is_complete(&self.levels) {
                    self.finish();
                    Ok(None)
                } else {
                    read
                }
            }
            Format::Done => Ok(None),
        };
        match read {
            Ok(None) if !self.complete && self.loaded.end_at(0) == Some(self.file) => {
                self.fail(MoodbarError::Damaged)
            }
            Ok(read) => {
                self.read = read;
                Ok(())
            }
            Err(error) => self.fail(error),
        }
    }

    fn process(&mut self, offset: u64, data: &[u8]) -> Result<(), MoodbarError> {
        let mut complete = false;
        match &mut self.format {
            Format::Detect(prefix) => {
                prefix.extend_from_slice(data);
                if prefix.len() < 8 && (prefix.len() as u64) < self.file {
                    return Ok(());
                }
                if matches!(
                    bytes::array::<4>(prefix, 4).as_ref(),
                    Some(
                        b"ftyp"
                            | b"moov"
                            | b"free"
                            | b"wide"
                            | b"mdat"
                            | b"skip"
                            | b"uuid"
                            | b"styp"
                            | b"moof"
                    )
                ) {
                    let mut probe = mp4::Probe::new(prefix);
                    let result = probe.give(&[], self.file)?;
                    self.format = Format::FindMp4(probe);
                    if let Some(mp4) = result {
                        self.start_mp4(mp4);
                    }
                } else if prefix.starts_with(b"OggS") {
                    return Err(MoodbarError::UnknownFormat);
                } else {
                    let recognized = prefix.starts_with(b"ID3")
                        || bytes::u16(prefix, 0).is_some_and(|word| word & 0xffe0 == 0xffe0);
                    let mut probe = mp3::Probe::new(recognized);
                    let result = probe.give(prefix, self.file)?;
                    self.format = Format::FindMp3(probe);
                    if let Some((mp3, data)) = result {
                        self.start_mp3(mp3, &data)?;
                    }
                }
            }
            Format::FindMp3(probe) => {
                if let Some((mp3, data)) = probe.give(data, self.file)? {
                    self.start_mp3(mp3, &data)?;
                }
            }
            Format::FindMp4(probe) => {
                if let Some(mp4) = probe.give(data, self.file)? {
                    self.start_mp4(mp4);
                }
            }
            Format::Mp3(mp3) => {
                complete = mp3.give(
                    offset,
                    data,
                    self.file,
                    &mut self.levels,
                    &mut self.provisional,
                )?;
            }
            Format::Mp4(mp4) => {
                mp4.give(data, &mut self.levels)?;
            }
            Format::Done => (),
        }
        if complete {
            self.finish();
        }
        Ok(())
    }

    fn start_mp3(&mut self, mut mp3: mp3::Mp3, data: &[u8]) -> Result<(), MoodbarError> {
        self.levels.clear();
        self.rate = mp3.rate();
        let offset = mp3.restart().offset;
        let complete = mp3.give(
            offset,
            data,
            self.file,
            &mut self.levels,
            &mut self.provisional,
        )?;
        self.format = Format::Mp3(Box::new(mp3));
        if complete {
            self.finish();
        }
        Ok(())
    }

    fn start_mp4(&mut self, mp4: mp4::Mp4) {
        if self.rate != mp4.rate() || !mp4.accepts_levels(&self.levels) {
            self.levels.clear();
        }
        self.rate = mp4.rate();
        self.format = Format::Mp4(Box::new(mp4));
    }

    fn finish(&mut self) {
        self.complete = true;
        self.format = Format::Done;
    }
}
