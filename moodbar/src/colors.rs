use crate::{
    ColorPart,
    levels::{self, Levels},
};

const HIGH_PERCENTILE: u64 = 98;
const LOW_PERCENTILE: u64 = 20;
const MAX_HIGH_DISTANCE_DB: f64 = 40.0;
const MIN_SPAN_DB: f64 = 12.0;
const EXPONENT: f64 = 1.2;

fn percentile(histogram: &[u64; 256], percentile: u64) -> u8 {
    let rank = (histogram.iter().sum::<u64>() * percentile).div_ceil(100);
    if rank == 0 {
        return 0;
    }
    let mut total = 0;
    for (level, count) in histogram.iter().enumerate() {
        total += count;
        if total >= rank {
            return u8::try_from(level).unwrap_or_default();
        }
    }
    0
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) fn parts(levels: &Levels, provisional: &Levels) -> Vec<ColorPart> {
    let mut histogram = [[0u64; 256]; 3];
    let entries = || {
        let mut front = levels.iter().peekable();
        let mut sparse = provisional.iter().peekable();
        std::iter::from_fn(move || match (front.peek(), sparse.peek()) {
            (Some((a, _)), Some((b, _))) if a > b => sparse.next(),
            (Some((a, _)), Some((b, _))) if a == b => {
                sparse.next();
                front.next()
            }
            (Some(_), _) => front.next(),
            (None, _) => sparse.next(),
        })
    };
    for (_, level) in entries() {
        for (&value, bins) in level.iter().zip(&mut histogram) {
            if value != 0
                && let Some(bin) = bins.get_mut(usize::from(value))
            {
                *bin += 1;
            }
        }
    }
    let high = histogram
        .each_ref()
        .map(|bins| f64::from(percentile(bins, HIGH_PERCENTILE)));
    let floor =
        high.into_iter().fold(0.0, f64::max) - MAX_HIGH_DISTANCE_DB * 255.0 / levels::LEVEL_SPAN_DB;
    let high = high.map(|v| v.max(floor));
    let low = std::array::from_fn::<_, 3, _>(|i| {
        f64::from(percentile(&histogram[i], LOW_PERCENTILE))
            .min(high[i] - MIN_SPAN_DB * 255.0 / levels::LEVEL_SPAN_DB)
    });

    let mut parts: Vec<ColorPart> = Vec::new();
    let mut next = None;
    for (step, levels) in entries() {
        if next != Some(step) {
            parts.push(ColorPart {
                first_step: step,
                rgb: Vec::new(),
            });
        }
        if let Some(part) = parts.last_mut() {
            part.rgb.extend(std::array::from_fn::<_, 3, _>(|i| {
                if levels[i] == 0 {
                    0
                } else {
                    let value = (f64::from(levels[i]) - low[i]) / (high[i] - low[i]);
                    (255.0 * value.clamp(0.0, 1.0).powf(EXPONENT)).round() as u8
                }
            }));
        }
        next = step.checked_add(1);
    }
    parts
}
