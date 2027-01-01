func rowLineJSON(_ line: RowLine) -> Object {
    let dot: Object? = line.dot.map { ["color":"\($0.color)", "hollow":$0.hollow] }
    let parts: [Object] = line.parts.map { part in
        switch part {
        case .type(let word): return ["type":"type", "word":word]
        case .date(let unixSecs, let part):
            return ["type":"date", "unix_secs":unixSecs, "part":"\(part)"]
        case .state(let word): return ["type":"state", "word":word]
        case .credit(let text, let fallback): return ["type":"credit", "text":text, "fallback":fallback]
        case .feedName(let text): return ["type":"feed_name", "text":text]
        case .itemTitle(let text): return ["type":"item_title", "text":text]
        case .count(let kind, let value, let text):
            return ["type":"count", "kind":"\(kind)", "value":value, "text":text]
        case .duration(let secs): return ["type":"duration", "secs":secs]
        case .timeLeft(let text): return ["type":"time_left", "text":text]
        case .played(let word): return ["type":"played", "word":word]
        case .dateRange(let oldest, let newest):
            return ["type":"date_range", "oldest":oldest, "newest":newest]
        case .liveNow(let word): return ["type":"live_now", "word":word]
        case .newItem(let text): return ["type":"new_item", "text":text]
        case .startTime(let unixSecs): return ["type":"start_time", "unix_secs":unixSecs]
        }
    }
    return ["dot":dot as Any? ?? NSNull(), "parts":parts]
}
