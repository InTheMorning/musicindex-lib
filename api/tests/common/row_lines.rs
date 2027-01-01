use musicindex_api::{RowCountKind, RowDatePart, RowLine, RowPart};
use serde_json::{Value, json};

pub fn row_line_json(line: &RowLine) -> Value {
    let dot = line
        .dot
        .as_ref()
        .map(|dot| json!({"color":dot.color.token(),"hollow":dot.hollow}));
    let parts: Vec<_> = line
        .parts
        .iter()
        .map(|part| match part {
            RowPart::Type { word } => json!({"type":"type","word":word}),
            RowPart::Date { unix_secs, part } => {
                let part = match part {
                    RowDatePart::Year => "year",
                    RowDatePart::Day => "day",
                };
                json!({"type":"date","unix_secs":unix_secs,"part":part})
            }
            RowPart::State { word } => json!({"type":"state","word":word}),
            RowPart::Credit { text, fallback } => {
                json!({"type":"credit","text":text,"fallback":fallback})
            }
            RowPart::FeedName { text } => json!({"type":"feed_name","text":text}),
            RowPart::ItemTitle { text } => json!({"type":"item_title","text":text}),
            RowPart::Count { kind, value, text } => {
                let kind = match kind {
                    RowCountKind::Track => "track",
                    RowCountKind::Release => "release",
                    RowCountKind::Playlist => "playlist",
                    RowCountKind::Single => "single",
                };
                json!({"type":"count","kind":kind,"value":value,"text":text})
            }
            RowPart::Duration { secs } => json!({"type":"duration","secs":secs}),
            RowPart::TimeLeft { text } => json!({"type":"time_left","text":text}),
            RowPart::Played { word } => json!({"type":"played","word":word}),
            RowPart::DateRange { oldest, newest } => {
                json!({"type":"date_range","oldest":oldest,"newest":newest})
            }
            RowPart::LiveNow { word } => json!({"type":"live_now","word":word}),
            RowPart::StartTime { unix_secs } => json!({"type":"start_time","unix_secs":unix_secs}),
            RowPart::NewItem { text } => json!({"type":"new_item","text":text}),
        })
        .collect();
    json!({"dot":dot,"parts":parts})
}
