use crate::{MAX_SECONDS, STEPS_PER_SECOND, bytes, levels::Levels, mp3::Restart};

const MAGIC: &[u8; 4] = b"MBAR";
const VERSION: u8 = 2;
const COMPLETE_SPARSE: u8 = 3;

pub(crate) struct Record {
    pub(crate) rate: u32,
    pub(crate) complete: bool,
    pub(crate) main: Levels,
    pub(crate) sparse: Levels,
    pub(crate) restart: Option<Restart>,
}

fn checksum(data: &[u8]) -> u32 {
    data.iter().fold(2_166_136_261, |sum, &byte| {
        (sum ^ u32::from(byte)).wrapping_mul(16_777_619)
    })
}

impl Record {
    pub(crate) fn read(file: u64, data: &[u8]) -> Option<Self> {
        let end = data.len().checked_sub(4)?;
        let body = data.get(..end)?;
        if checksum(body) != bytes::u32(data, end)?
            || body.get(..4)? != MAGIC
            || *body.get(4)? != VERSION
            || bytes::u64(body, 6)? != file
        {
            return None;
        }
        let flags = *body.get(5)?;
        let rate = bytes::u32(body, 14)?;
        if flags > COMPLETE_SPARSE || !(7350..=96_000).contains(&rate) {
            return None;
        }
        let complete = matches!(flags, 1 | COMPLETE_SPARSE);
        let mut input = body.get(18..)?;
        let restart = if flags == 2 {
            let restart = Restart {
                offset: bytes::u64(input, 0)?,
                frame: bytes::u64(input, 8)?,
                first: bytes::u64(input, 16)?,
                header: bytes::u32(input, 24)?,
                delay: bytes::u32(input, 28)?,
                count: bytes::u32(input, 32)?,
            };
            input = input.get(36..)?;
            Some(restart)
        } else {
            None
        };
        let max_steps = MAX_SECONDS * u64::from(STEPS_PER_SECOND);
        let max_steps = if restart.is_some() {
            max_steps.min(file.saturating_mul(4))
        } else {
            max_steps
        };
        let main = read_levels(&mut input, max_steps)?;
        let sparse = if restart.is_some_and(|r| r.count != 0) {
            read_levels(&mut input, max_steps)?
        } else {
            Levels::new()
        };
        if !input.is_empty()
            || ((flags == 1 || restart.is_some()) && !contiguous(&main))
            || restart.is_some_and(|r| !r.valid(file, rate, main.len()))
            || sparse.keys().any(|step| main.contains(step))
        {
            return None;
        }
        Some(Self {
            rate,
            complete,
            main,
            sparse,
            restart,
        })
    }
}

fn contiguous(levels: &Levels) -> bool {
    levels
        .last_step()
        .is_none_or(|last| last + 1 == levels.len())
}

fn read_levels(input: &mut &[u8], max_steps: u64) -> Option<Levels> {
    let count = bytes::u32(input, 0)?;
    *input = input.get(4..)?;
    let mut levels = Levels::new();
    let mut previous_end = None;
    for _ in 0..count {
        let first = bytes::u32(input, 0)?;
        let length = bytes::u32(input, 4)?;
        let end = u64::from(first) + u64::from(length);
        if length == 0
            || previous_end.is_some_and(|previous| previous >= u64::from(first))
            || end > max_steps
        {
            return None;
        }
        let data_end = (length as usize).checked_mul(3)?.checked_add(8)?;
        for (step, level) in (u64::from(first)..end).zip(input.get(8..data_end)?.as_chunks::<3>().0)
        {
            levels.insert(u32::try_from(step).ok()?, *level);
        }
        *input = input.get(data_end..)?;
        previous_end = Some(end);
    }
    Some(levels)
}

fn write_levels(output: &mut Vec<u8>, mut entries: impl Iterator<Item = (u32, [u8; 3])>) {
    let count_offset = output.len();
    output.extend_from_slice(&0u32.to_be_bytes());
    let mut ranges = 0u32;
    let mut count = 0u32;
    let mut length_offset = output.len();
    let mut previous: Option<u32> = None;
    for (step, level) in entries.by_ref() {
        if previous.and_then(|v| v.checked_add(1)) != Some(step) {
            if previous.is_some()
                && let Some(bytes) = output.get_mut(length_offset..length_offset + 4)
            {
                bytes.copy_from_slice(&count.to_be_bytes());
            }
            ranges += 1;
            count = 0;
            output.extend_from_slice(&step.to_be_bytes());
            length_offset = output.len();
            output.extend_from_slice(&0u32.to_be_bytes());
        }
        count += 1;
        output.extend_from_slice(&level);
        previous = Some(step);
    }
    if previous.is_some()
        && let Some(bytes) = output.get_mut(length_offset..length_offset + 4)
    {
        bytes.copy_from_slice(&count.to_be_bytes());
    }
    if let Some(bytes) = output.get_mut(count_offset..count_offset + 4) {
        bytes.copy_from_slice(&ranges.to_be_bytes());
    }
}

pub(crate) fn write(
    file: u64,
    rate: u32,
    complete: bool,
    restart: Option<Restart>,
    main: &Levels,
    sparse: &Levels,
) -> Vec<u8> {
    let mut output = MAGIC.to_vec();
    output.push(VERSION);
    output.push(if complete {
        if contiguous(main) { 1 } else { COMPLETE_SPARSE }
    } else if restart.is_some() {
        2
    } else {
        0
    });
    output.extend_from_slice(&file.to_be_bytes());
    output.extend_from_slice(&rate.to_be_bytes());
    if let Some(restart) = restart {
        output.extend_from_slice(&restart.offset.to_be_bytes());
        output.extend_from_slice(&restart.frame.to_be_bytes());
        output.extend_from_slice(&restart.first.to_be_bytes());
        output.extend_from_slice(&restart.header.to_be_bytes());
        output.extend_from_slice(&restart.delay.to_be_bytes());
        output.extend_from_slice(&restart.count.to_be_bytes());
    }
    write_levels(&mut output, main.iter());
    if restart.is_some_and(|r| r.count != 0) {
        write_levels(
            &mut output,
            sparse.iter().filter(|&(step, _)| !main.contains(step)),
        );
    }
    output.extend_from_slice(&checksum(&output).to_be_bytes());
    output
}
