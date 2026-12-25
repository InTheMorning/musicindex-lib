# Media Source Task 005: The Usual Quality Of A Video Stream

Status: waits. Do not build this task before a test with a real video stream and a go from the orchestrator session.

Owner: Rainbrook ADR 0020 §Stream quality. It needs a change before the build, because it states the maximum values.

## Goal

The usual quality of a video stream gives a good picture.

## Facts

- Medium has a maximum of 120,000 bits each second, and it is the default. Low has 64,000. Android always uses 120,000.
- With no variant at or below the maximum, the crate gives the variant with the lowest bandwidth.
- Inference, not tested: the variants of a video stream are usually above 120,000. Medium and Low then both give the
  variant with the lowest picture quality.

## The Test Before The Build

1. Play a real live video stream with three or more picture heights, with Medium, on each phone.
2. Record the bandwidth and the height of each variant, and the variant that plays.
3. If the variant with the lowest height does not play, this task closes with no change.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Variant selection | extend | stream/src/hls_master_playlist.rs | `select` has the maximum rule. |
| Height of a variant | reuse | stream/src/hls_master_playlist.rs | Media source task 004 adds it. |

## Options For The Decision

1. Recommended: a variant with a height uses a maximum height, and a variant with no height keeps the maximum bandwidth of
   today. The owner of ADR 0020 selects the heights, for example 480 for Medium and 240 for Low.
2. Separate maximum bandwidths for video. The correct number depends on the codec, so it can give a different picture
   quality for each stream.

## Acceptance criteria (mechanical)

1. A master playlist with no height gives the same variant as before, for each quality.
2. With option 1, a playlist with the heights 240, 480 and 1080 gives the selected heights for High, Medium and Low.
3. When each variant is above the maximum height, the lowest variant plays.

## Acceptance criteria (visual)

The test above gives an acceptable picture with Medium on each phone.
