// Runs each player case through the Swift binding (musicindex ADR 0117 R-CORE-5).
import Foundation
import CoreFoundation

typealias Object = [String: Any]
let null = NSNull()
func nullable<T>(_ value: T?) -> Any { value.map { $0 as Any } ?? null }
func text(_ value: Object, _ key: String) -> String { value[key] as! String }
func double(_ value: Object, _ key: String) -> Double { (value[key] as! NSNumber).doubleValue }
func uint(_ value: Object, _ key: String) -> UInt32 { (value[key] as! NSNumber).uint32Value }
func equal(_ actual: Any, _ expected: Any) -> Bool {
    if actual is NSNull { return expected is NSNull }
    if let left = actual as? Object, let right = expected as? Object {
        return Set(left.keys) == Set(right.keys) && left.allSatisfy { equal($0.value, right[$0.key]!) }
    }
    if let left = actual as? [Any], let right = expected as? [Any] {
        return left.count == right.count && zip(left, right).allSatisfy { equal($0.0, $0.1) }
    }
    if let left = actual as? NSNumber, let right = expected as? NSNumber {
        return (CFGetTypeID(left) == CFBooleanGetTypeID()) == (CFGetTypeID(right) == CFBooleanGetTypeID()) && left == right
    }
    if let left = actual as? String, let right = expected as? String { return left == right }
    return false
}
func check(_ actual: Any, _ expected: Any, _ label: String) {
    if !equal(actual, expected) { fatalError("\(label): actual \(actual), expected \(expected)") }
}
func item(_ value: Object) -> QueueItem {
    QueueItem(id: text(value,"id"), feedGuid: text(value,"feedGuid"), trackGuid: text(value,"trackGuid"),
              title: text(value,"title"), artist: value["artist"] as? String, imageUrl: value["imageURL"] as? String,
              audioUrl: text(value,"audioURL"), durationSeconds: value["durationSeconds"] as? Double)
}
func itemJSON(_ item: QueueItem) -> Object {
    var value: Object = ["id":item.id,"feedGuid":item.feedGuid,"trackGuid":item.trackGuid,"title":item.title,"audioURL":item.audioUrl]
    if let v=item.artist { value["artist"]=v }
    if let v=item.imageUrl { value["imageURL"]=v }
    if let v=item.durationSeconds { value["durationSeconds"]=v }
    return value
}
func indexed(_ value: Object) -> IndexedQueueItem { IndexedQueueItem(index:uint(value,"index"),item:item(value["item"] as! Object)) }
func indexedJSON(_ value: IndexedQueueItem) -> Object { ["index":value.index,"item":itemJSON(value.item)] }
func action(_ value: String) -> QueueEndAction {
    switch value { case "stop":return .stop; case "playStation":return .playStation; case "repeatContext":return .repeatContext; default:fatalError(value) }
}
func origin(_ value: QueueOrigin) -> String { switch value { case .context:return "context"; case .upNext:return "upNext" } }
func queueEvent(_ value: Object) -> QueueEvent {
    switch text(value,"type") {
    case "start_context":return .startContext(items:(value["items"] as! [Object]).map(item),index:uint(value,"index"),title:value["title"] as? String)
    case "play_next":return .playNext(items:(value["items"] as! [Object]).map(item))
    case "add_to_queue":return .addToQueue(items:(value["items"] as! [Object]).map(item))
    case "move_up_next":return .moveUpNext(from:(value["from"] as! [NSNumber]).map { $0.uint32Value },to:uint(value,"to"))
    case "remove_up_next":return .removeUpNext(at:(value["at"] as! [NSNumber]).map { $0.uint32Value })
    case "clear_up_next":return .clearUpNext
    case "restore_up_next":return .restoreUpNext(items:(value["items"] as! [Object]).map(indexed))
    case "previous":return .previous(positionSeconds:double(value,"position_seconds"))
    case "next":return .next(endAction:action(text(value,"end_action")),hasStation:value["has_station"] as! Bool)
    case "set_resume_seconds":return .setResumeSeconds(seconds:double(value,"seconds"))
    default:fatalError("Unknown queue event")
    }
}
func queueResult(_ value: QueueResult) -> Object {
    switch value {
    case .none:return ["type":"none"]
    case .removed(let items):return ["type":"removed","items":items.map(indexedJSON)]
    case .play(let item):return ["type":"play","item":itemJSON(item)]
    case .restart:return ["type":"restart"]
    case .playStation:return ["type":"play_station"]
    case .endOfQueue:return ["type":"end_of_queue"]
    }
}
func queueView(_ value: QueueView) -> Object {
    ["context":value.context.map(itemJSON),"context_title":nullable(value.contextTitle),"context_position":nullable(value.contextPosition),
     "up_next":value.upNext.map(itemJSON),"history":value.history.map(itemJSON),"current":value.current.map(itemJSON) ?? null,
     "current_origin":value.currentOrigin.map(origin) ?? null,"resume_seconds":value.resumeSeconds]
}
func onDemandEvent(_ value: Object) -> OnDemandEvent {
    switch text(value,"type") {
    case "start":return .start(itemId:text(value,"item_id"),playId:text(value,"play_id"),durationSeconds:value["duration_seconds"] as? Double,position:double(value,"position"))
    case "played":return .played(position:double(value,"position"))
    case "pause":return .pause
    case "seek":return .seek(position:double(value,"position"))
    case "leave":return .leave(ended:value["ended"] as! Bool)
    case "take_boost_moment":return .takeBoostMoment(minimumPlaySeconds:(value["minimum_play_seconds"] as! NSNumber).int64Value)
    default:fatalError("Unknown audio event")
    }
}
func onDemandResult(_ value: OnDemandResult) -> Object {
    switch value {
    case .none:return ["type":"none"]
    case .boostMoment:return ["type":"boost_moment"]
    case .left(let m):return ["type":"left","moment":["play_id":m.playId,"item_id":m.itemId,"played_seconds":m.playedSeconds,"duration_seconds":nullable(m.durationSeconds)]]
    }
}
func onDemandView(_ value: OnDemandView) -> Object {
    guard let p=value.current else { return ["current":null] }
    return ["current":["play_id":p.playId,"item_id":p.itemId,"played_seconds":p.playedSeconds,"duration_seconds":nullable(p.durationSeconds),"boosted":p.boosted]]
}
func logEntry(_ value: Object) -> LogEntry { LogEntry(date:double(value,"date"),text:text(value,"text")) }
func logView(_ value: [LogEntry]) -> [Object] { value.map { ["date":$0.date,"text":$0.text] } }
func bytes(_ event: Object, _ root: String) -> Data {
    if let file=event["file"] as? String { return try! Data(contentsOf:URL(fileURLWithPath:root+"/"+file)) }
    if let value=event["body_text"] as? String { return Data(value.utf8) }
    return try! JSONSerialization.data(withJSONObject:event["body"]!)
}
let root=CommandLine.arguments[1]
var count=0
for subject in ["queue","end-action","on-demand","log"] {
    let document=try! JSONSerialization.jsonObject(with:Data(contentsOf:URL(fileURLWithPath:root+"/"+subject+"-cases.json"))) as! Object
    for c in document["cases"] as! [Object] {
        count += 1
        let label=subject+" "+text(c,"name")
        if subject == "end-action" {
            let s=queueEndActionSetting(stored:c["stored"] as? String,thenPlayStation:c["then_play_station"] as! Bool)
            check(["action":queueEndActionText(action:s.action),"write":nullable(s.write),"remove_then_play_station":s.removeThenPlayStation],c["result"]!,label)
            check(queueEndActionText(action:s.action),c["text"]!,label)
            check(queueEndActionLabel(action:s.action),c["label"]!,label)
            continue
        }
        var queue=PlaybackQueue(); let plays=OnDemandPlays(); var log=PlaybackLog()
        for (i, step) in (c["steps"] as! [Object]).enumerated() {
            let ev=step["event"] as! Object; let type=text(ev,"type"); let at=label+" step \(i)"
            var result: Any=["type":"none"]
            if subject == "queue" {
                switch type {
                case "read":queue=PlaybackQueue.read(bytes:bytes(ev,root))
                case "bad_read":
                    let data=bytes(ev,root)
                    result=["error":queueReadError(bytes:data) != nil]
                    check(queueView(PlaybackQueue.read(bytes:data).view()),queueView(PlaybackQueue().view()),at+" fallback")
                case "roundtrip":queue=PlaybackQueue.read(bytes:queue.toJson())
                default:result=queueResult(queue.update(event:queueEvent(ev)))
                }
                check(queueView(queue.view()),step["view"]!,at+" view")
            } else if subject == "on-demand" {
                if type == "threshold" { result=boostThresholdSeconds(durationSeconds:ev["duration_seconds"] as? Double,minimumPlaySeconds:(ev["minimum_play_seconds"] as! NSNumber).int64Value) }
                else { result=onDemandResult(plays.update(event:onDemandEvent(ev))) }
                check(onDemandView(plays.view()),step["view"]!,at+" view")
            } else {
                switch type {
                case "read":log=try! PlaybackLog.read(bytes:JSONSerialization.data(withJSONObject:ev["entries"]!))
                case "roundtrip":log=try! PlaybackLog.read(bytes:log.toJson())
                case "clear":log.update(event:.clear)
                case "add":log.update(event:.add(entry:logEntry(ev["entry"] as! Object)))
                default:fatalError(type)
                }
                result=null
                check(logView(log.view()),step["view"]!,at+" view")
                check(log.text(),step["text"]!,at+" text")
            }
            check(result,step["result"]!,at+" result")
        }
    }
}
let page=FeedPageItem(feedGuid:"f",trackGuid:"t",title:"Title",artist:"Artist",imageUrl:"https://example.com/art.jpg",audioUrl:"https://example.com/audio.mp3",durationSecs:123)
let converted=queueItem(item:page,id:"copy")
check(itemJSON(converted),["id":"copy","feedGuid":"f","trackGuid":"t","title":"Title","artist":"Artist","imageURL":"https://example.com/art.jpg","audioURL":"https://example.com/audio.mp3","durationSeconds":123],"queue_item")
print("Swift player: \(count) cases passed")
