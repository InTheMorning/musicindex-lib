use std::collections::BTreeMap;
use std::f64::consts::TAU;

use symphonia_core::audio::{Audio, GenericAudioBufferRef};
use symphonia_core::dsp::complex::Complex;
use symphonia_core::dsp::fft::Fft;

use crate::ranges::Ranges;

#[derive(Default)]
pub(crate) struct Levels {
    values: BTreeMap<u32, [u8; 3]>,
    known: Ranges,
    len: u64,
}

impl Levels {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn len(&self) -> u64 {
        self.len
    }

    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn last_step(&self) -> Option<u64> {
        self.known.last_end().map(|end| end - 1)
    }

    pub(crate) fn gaps(&self, first: u64, end: u64) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.known.gaps(first, end)
    }

    pub(crate) fn contains(&self, step: u32) -> bool {
        self.known.end_at(u64::from(step)).is_some()
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = u32> + '_ {
        self.known
            .after(0)
            .flat_map(|(start, end)| start..end)
            .filter_map(|step| u32::try_from(step).ok())
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (u32, [u8; 3])> + '_ {
        let mut values = self.values.iter().peekable();
        self.keys().map(move |step| {
            let level = values
                .next_if(|&(&key, _)| key == step)
                .map_or([0; 3], |(_, &level)| level);
            (step, level)
        })
    }

    fn add_silence(&mut self, start: u64, end: u64) {
        self.len += self.known.gaps(start, end).map(|(a, b)| b - a).sum::<u64>();
        self.known.add(start, end);
    }

    pub(crate) fn insert(&mut self, step: u32, level: [u8; 3]) {
        if !self.contains(step) {
            let first = u64::from(step);
            self.known.add(first, first + 1);
            self.len += 1;
        }
        if level == [0; 3] {
            self.values.remove(&step);
        } else {
            self.values.insert(step, level);
        }
    }
}

const STEPS: u64 = crate::STEPS_PER_SECOND as u64;
const RED_LIMIT_HZ: u64 = 920;
const GREEN_LIMIT_HZ: u64 = 3_150;
pub(crate) const LEVEL_SPAN_DB: f64 = 96.0;

pub(crate) fn step_at(sample: u64, rate: u32) -> u64 {
    ((sample + 1) * STEPS - 1) / u64::from(rate)
}

pub(crate) fn step_end(step: u64, rate: u32) -> u64 {
    step_start(step + 1, rate)
}

pub(crate) fn step_start(step: u64, rate: u32) -> u64 {
    step * u64::from(rate) / STEPS
}

pub(crate) fn step_count(samples: u64, rate: u32) -> u64 {
    if samples == 0 {
        0
    } else {
        step_at(samples - 1, rate) + 1
    }
}

pub(crate) struct Spectrum {
    rate: u32,
    window: Vec<f32>,
    bins: [Vec<usize>; 3],
    reference: f64,
    fft: Fft,
    work: Vec<Complex<f32>>,
}

impl Spectrum {
    #[expect(clippy::cast_possible_truncation)]
    pub(crate) fn new(rate: u32) -> Self {
        let shortest = rate / crate::STEPS_PER_SECOND;
        let size = shortest.next_power_of_two() / if shortest.is_power_of_two() { 1 } else { 2 };
        let window: Vec<_> = (0..size)
            .map(|i| (0.5 - 0.5 * (TAU * f64::from(i) / f64::from(size - 1)).cos()) as f32)
            .collect();
        let reference =
            2.0 * f64::from(size) * window.iter().map(|&w| f64::from(w).powi(2)).sum::<f64>();
        let mut bins = [Vec::new(), Vec::new(), Vec::new()];
        for i in 1..=size / 2 {
            let frequency = u64::from(i) * u64::from(rate);
            let band = usize::from(frequency >= RED_LIMIT_HZ * u64::from(size))
                + usize::from(frequency > GREEN_LIMIT_HZ * u64::from(size));
            if let Some(bins) = bins.get_mut(band) {
                bins.push(i as usize);
            }
        }
        Self {
            rate,
            window,
            bins,
            reference,
            fft: Fft::new(size as usize),
            work: vec![Complex::default(); size as usize],
        }
    }

    fn measure(&mut self, pcm: &[Complex<f32>], mono: bool) -> [u8; 3] {
        let size = self.window.len();
        let mut energy = [0.0; 3];
        for start in [0, pcm.len().saturating_sub(size)] {
            for ((work, &window), &sample) in self
                .work
                .iter_mut()
                .zip(&self.window)
                .zip(pcm.iter().skip(start))
            {
                *work = sample * window;
            }
            self.fft.fft_inplace(&mut self.work);
            for (total, bins) in energy.iter_mut().zip(&self.bins) {
                for &i in bins {
                    *total += self.work.get(i).map_or(0.0, |z| f64::from(z.norm_sqr()));
                    if i != size - i {
                        *total += self
                            .work
                            .get(size - i)
                            .map_or(0.0, |z| f64::from(z.norm_sqr()));
                    }
                }
            }
        }
        let reference = if mono {
            self.reference / 2.0
        } else {
            self.reference
        };
        energy.map(|e| level_byte(10.0 * (e / reference).log10()))
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) fn level_byte(db: f64) -> u8 {
    ((db + LEVEL_SPAN_DB) * (255.0 / LEVEL_SPAN_DB))
        .round()
        .clamp(0.0, 255.0) as u8
}

#[derive(Default)]
pub(crate) struct Pcm {
    next: u64,
    samples: Vec<Complex<f32>>,
    mono: bool,
}

impl Pcm {
    pub(crate) fn has_partial_step(&self) -> bool {
        !self.samples.is_empty()
    }

    pub(crate) fn set_mono(&mut self, mono: bool) {
        self.mono = mono;
    }

    pub(crate) fn feed(
        &mut self,
        spectrum: &mut Spectrum,
        levels: &mut Levels,
        start: u64,
        length: usize,
        audio: (Option<&[f32]>, Option<&[f32]>),
    ) {
        let (left, right) = audio;
        if self.next != start {
            self.samples.clear();
        }
        if left.is_some() {
            self.mono = right.is_none();
        }
        let rate = spectrum.rate;
        let mut pos = start;
        let end = start + length as u64;
        while pos < end {
            let step = step_at(pos, rate);
            let boundary = step_end(step, rate);
            let first = step_start(step, rate);
            let to = end.min(boundary);
            if pos == first || !self.samples.is_empty() {
                for offset in pos - start..to - start {
                    let i = usize::try_from(offset).unwrap_or(usize::MAX);
                    let sample = |channel: Option<&[f32]>| {
                        channel
                            .and_then(|pcm| pcm.get(i))
                            .copied()
                            .filter(|v| v.is_finite())
                            .unwrap_or_default()
                    };
                    self.samples.push(Complex::new(sample(left), sample(right)));
                }
                if to == boundary {
                    if let Ok(step) = u32::try_from(step) {
                        levels.insert(step, spectrum.measure(&self.samples, self.mono));
                    }
                    self.samples.clear();
                }
            }
            pos = to;
        }
        self.next = end;
    }

    pub(crate) fn finish(&mut self, spectrum: &mut Spectrum, levels: &mut Levels) {
        if !self.samples.is_empty() {
            let step = step_at(self.next - 1, spectrum.rate);
            let padding = step_end(step, spectrum.rate) - self.next;
            if let Ok(padding) = usize::try_from(padding) {
                self.feed(spectrum, levels, self.next, padding, (None, None));
            }
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "Each partial step has at most 4,800 samples"
    )]
    pub(crate) fn feed_silence(
        &mut self,
        spectrum: &mut Spectrum,
        levels: &mut Levels,
        start: u64,
        end: u64,
    ) {
        if start >= end {
            return;
        }
        let rate = spectrum.rate;
        let first = step_count(start, rate);
        let first_boundary = step_start(first, rate).min(end);
        if first_boundary > start {
            self.feed(
                spectrum,
                levels,
                start,
                (first_boundary - start) as usize,
                (None, None),
            );
        }
        let last = step_at(end, rate);
        if first < last {
            levels.add_silence(first, last);
            self.samples.clear();
            self.next = step_start(last, rate);
        }
        let tail = first_boundary.max(step_start(last, rate));
        if tail < end {
            self.feed(spectrum, levels, tail, (end - tail) as usize, (None, None));
        }
    }
}

pub(crate) fn planes<'a>(
    audio: Option<&GenericAudioBufferRef<'a>>,
    skip: usize,
) -> (Option<&'a [f32]>, Option<&'a [f32]>) {
    match audio {
        Some(GenericAudioBufferRef::F32(buffer)) => (
            buffer.plane(0).and_then(|pcm| pcm.get(skip..)),
            buffer.plane(1).and_then(|pcm| pcm.get(skip..)),
        ),
        _ => (None, None),
    }
}
