#!/bin/sh
set -eu

cd "$(dirname "$0")"
mkdir -p audio
mkdir -p ../../target
work="$(mktemp -d ../../target/moodbar-audio.XXXXXX)"
trap 'rm -f "$work/cover.png" "$work/segment.mp3"; rmdir "$work"' EXIT

ff() {
    ffmpeg -hide_banner -loglevel error -nostdin -y "$@"
}

tones() {
    ff -f lavfi -i "aevalsrc=0.5*sin(2*PI*t*if(lt(t\,1)\,200\,if(lt(t\,2)\,1800\,7000))):s=48000:d=3" \
        -map_metadata -1 "$@"
}

tones -c:a libmp3lame -b:a 128k audio/tones-cbr.mp3
tones -c:a libmp3lame -q:a 3 audio/tones-vbr.mp3
tones -c:a libmp3lame -b:a 128k -write_xing 0 -id3v2_version 0 audio/tones-no-tag.mp3
tones -c:a aac -b:a 96k -movflags +faststart audio/tones-moov-first.m4a
tones -c:a aac -b:a 96k audio/tones-moov-last.m4a
tones -c:a aac -b:a 96k -movflags +empty_moov+default_base_moof -frag_duration 1000000 \
    audio/tones-fragmented.m4a
tones -c:a libopus -b:a 32k audio/tones-opus.ogg

head -c 45 audio/tones-cbr.mp3 > audio/tones-two-tags.mp3
cat audio/tones-cbr.mp3 >> audio/tones-two-tags.mp3

segment() {
    ff -f lavfi -i "aevalsrc=0.5*sin(2*PI*t*$1):s=48000:d=1" -ac "$2" \
        -c:a libmp3lame -b:a 128k -write_xing 0 -id3v2_version 0 "$work/segment.mp3"
    head -c 16128 "$work/segment.mp3"
}

head -c 429 audio/tones-cbr.mp3 > audio/tones-channels.mp3
{
    segment 200 2
    segment 1800 1
    segment 7000 2
} >> audio/tones-channels.mp3

ff -f lavfi -i 'anoisesrc=c=pink:r=44100:d=4:s=74291' \
    -af 'volume=0.15+0.7*abs(sin(2*PI*t/4)):eval=frame' -map_metadata -1 \
    -c:a libmp3lame -q:a 4 audio/noise-vbr.mp3
ff -f lavfi -i 'testsrc=size=64x64:rate=1' -frames:v 1 -threads:v 1 "$work/cover.png"
ff -i audio/tones-cbr.mp3 -i "$work/cover.png" -map 0:a -map 1:v -map_metadata -1 \
    -c copy -disposition:v attached_pic -id3v2_version 3 audio/tones-picture.mp3
