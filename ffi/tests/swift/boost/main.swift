// Runs the shared boost cases through Swift (musicindex ADR 0117 R-CORE-5).
import Foundation
import CoreFoundation

typealias Object = [String: Any]
let null = NSNull()
func nullable<T>(_ v: T?) -> Any { v.map { $0 as Any } ?? null }
func text(_ v: Object, _ k: String) -> String { v[k] as! String }
func number(_ v: Object, _ k: String) -> Double { (v[k] as! NSNumber).doubleValue }
func int(_ v: Object, _ k: String) -> Int64 { (v[k] as! NSNumber).int64Value }
func bool(_ v: Object, _ k: String) -> Bool { v[k] as! Bool }
func data(_ v: Any) -> Data { try! JSONSerialization.data(withJSONObject:v, options:.fragmentsAllowed) }
func equal(_ a: Any, _ b: Any) -> Bool {
    if a is NSNull { return b is NSNull }
    if let a=a as? Object,let b=b as? Object { return Set(a.keys)==Set(b.keys) && a.allSatisfy { equal($0.value,b[$0.key]!) } }
    if let a=a as? [Any],let b=b as? [Any] { return a.count==b.count && zip(a,b).allSatisfy { equal($0.0,$0.1) } }
    if let a=a as? NSNumber,let b=b as? NSNumber {
        let ab=CFGetTypeID(a)==CFBooleanGetTypeID(),bb=CFGetTypeID(b)==CFBooleanGetTypeID()
        if ab || bb { return ab==bb && a==b }
        let real={(n:NSNumber) in ["d","f"].contains(String(cString:n.objCType))}
        if !real(a) && !real(b) { return a.int64Value==b.int64Value }
        return abs(a.doubleValue-b.doubleValue)<=1e-9
    }
    // Swift `==` accepts canonical Unicode equivalents, so the runner compares the UTF-8 bytes.
    guard let a=a as? String,let b=b as? String else { return false }
    return Array(a.utf8)==Array(b.utf8)
}
func track(_ v: Any?) -> RelayTrackDisplay? {
    guard let v=v as? Object else { return nil }
    return try! decodeTrackDisplay(body:data(["track":v]))
}
func payload(_ v: Any?) -> RelayValuePayload? {
    guard let v=v as? Object else { return nil }
    return try! decodeLiveValue(body:data(v))
}
func boostSender(_ v: Object) -> BoostSender {
    BoostSender(message:v["message"] as? String,senderName:v["sender_name"] as? String,appName:text(v,"app_name"),appVersion:v["app_version"] as? String)
}
func boostContext(_ c: Object, auto: Bool) -> BoostContext {
    var show: BoostShow? = nil
    if let v=c["show"] as? Object {
        let source: BoostShowSource = text(v,"source")=="live_item" ? .liveItem : text(v,"source")=="show_payload" ? .showPayload : text(v,"source")=="episode" ? .episode : .station
        show=BoostShow(title:text(v,"title"),source:source)
    }
    let feed=(c["feed"] as? Object).map { BoostFeed(key:text($0,"key"),url:text($0,"url")) }
    return BoostContext(action:auto ? .auto : .boost,uuid:text(c,"uuid"),show:show,songFeedTitle:c["song_feed_title"] as? String,feed:feed,positionSeconds:(c["position_seconds"] as? NSNumber)?.doubleValue)
}
func showJSON(_ s: BoostShow?) -> Any {
    guard let s else { return null }
    let source = s.source == .liveItem ? "live_item" : s.source == .showPayload ? "show_payload" : s.source == .episode ? "episode" : "station"
    return ["title":s.title,"source":source] as Object
}
func trackJSON(_ t: RelayTrackDisplay?) -> Any {
    guard let t else { return null }
    return ["artist":t.artist,"title":t.title,"block":nullable(t.value?.blockGuid),"song_line":nullable(t.songLine)] as Object
}
func destinationJSON(_ d: RelayValueDestination) -> Object {
    let kind:String,address:String
    switch d.kind { case .node(let key):kind="node";address=key;case .lightningAddress(let name,let host):kind="lnaddress";address=name+"@"+host }
    return ["type":kind,"address":address,"name":nullable(d.name),"split":d.split,"fee":d.fee,"customKey":nullable(d.customKey),"customValue":nullable(d.customValue)]
}
func target(_ v: Object) -> BoostOverrideTarget {
    text(v,"type")=="release" ? .release(feedGuid:text(v,"feed_guid")) : .station(id:text(v,"id"))
}
func targetJSON(_ v: BoostOverrideTarget) -> Object {
    switch v { case .release(let guid):return ["type":"release","feed_guid":guid];case .station(let id):return ["type":"station","id":id] }
}
func amount(_ v: Object) -> AutoBoostAmount {
    switch text(v,"type") { case "amount":return .amount(sats:int(v,"sats"));case "not_permitted":return .notPermitted;default:return .never(target:target(v["target"] as! Object)) }
}
func amountJSON(_ v: AutoBoostAmount) -> Object {
    switch v { case .amount(let sats):return ["type":"amount","sats":sats];case .notPermitted:return ["type":"not_permitted"];case .never(let t):return ["type":"never","target":targetJSON(t)] }
}
func choice(_ v: Object) -> BoostOverrideChoice { text(v,"type")=="amount" ? .amount(sats:int(v,"sats")) : .never }
func choiceJSON(_ v: BoostOverrideChoice) -> Object { switch v { case .amount(let sats):return ["type":"amount","sats":sats];case .never:return ["type":"never"] } }
func override(_ v: Object) -> BoostOverride { BoostOverride(target:target(v["target"] as! Object),name:text(v,"name"),choice:choice(v["choice"] as! Object)) }
func overrideJSON(_ v: BoostOverride) -> Object { ["target":targetJSON(v.target),"name":v.name,"choice":choiceJSON(v.choice)] }
func daily(_ v: Object) -> DailyLimit { text(v,"type")=="no_limit" ? .noLimit : .sats(sats:int(v,"sats")) }
func dailyJSON(_ v: DailyLimit) -> Object { switch v { case .noLimit:return ["type":"no_limit"];case .sats(let sats):return ["type":"sats","sats":sats] } }
func limit(_ v: Object) -> SpendingLimit { SpendingLimit(daily:daily(v["daily"] as! Object),spentSats:int(v,"spent_sats"),day:text(v,"day")) }
func limitJSON(_ v: SpendingLimit) -> Object { ["daily":dailyJSON(v.daily),"spent_sats":v.spentSats,"day":v.day] }
func reason(_ v: Object) -> BoostSkipReason {
    switch text(v,"type") {
    case "disabled":return .disabled;case "out_of_scope":return .outOfScope;case "no_track":return .noTrack;case "no_payload":return .noPayload
    case "already_paid":return .alreadyPaid;case "song_paid_today":return .songPaidToday;case "nothing_to_pay":return .nothingToPay
    case "never":return .never(target:target(v["target"] as! Object));case "too_short":return .tooShort(minimumSeconds:int(v,"minimum_seconds"))
    default:return .overDailyLimit(remainingSats:int(v,"remaining_sats"))
    }
}
func reasonJSON(_ v: BoostSkipReason) -> Object {
    switch v {
    case .disabled:return ["type":"disabled"];case .outOfScope:return ["type":"out_of_scope"];case .noTrack:return ["type":"no_track"];case .noPayload:return ["type":"no_payload"]
    case .alreadyPaid:return ["type":"already_paid"];case .songPaidToday:return ["type":"song_paid_today"];case .nothingToPay:return ["type":"nothing_to_pay"]
    case .never(let t):return ["type":"never","target":targetJSON(t)];case .tooShort(let s):return ["type":"too_short","minimum_seconds":s]
    case .overDailyLimit(let s):return ["type":"over_daily_limit","remaining_sats":s]
    }
}
func partJSON(_ p: BoostPart) -> Object { ["destination":destinationJSON(p.destination),"msat":p.msat,"sats":wholeSats(msat:UInt64(max(0,p.msat)))] }
func payloadJSON(_ p: RelayValuePayload) -> Object {
    ["title":p.title,"event_guid":p.eventGuid,"block_guid":p.blockGuid,"feed_guid":nullable(p.feedGuid),"item_guid":nullable(p.itemGuid),
     "destinations":p.destinations.map(destinationJSON),"podcast_name":nullable(p.podcastName),"image":nullable(p.image),"is_dead_block":p.isDeadBlock,"is_payable":p.isPayable]
}
func decisionJSON(_ v: BoostDecision) -> Object {
    switch v { case .skip(let r):return ["type":"skip","reason":reasonJSON(r)];case .pay(let p,let parts):return ["type":"pay","block":p.blockGuid,"payload":payloadJSON(p),"parts":parts.map(partJSON)] }
}
func result(_ v: Object) -> BoostResult { BoostResult(paidMsat:int(v,"paid_msat"),unknownMsat:int(v,"unknown_msat"),paidParts:int(v,"paid_parts"),unknownParts:int(v,"unknown_parts"),totalParts:int(v,"total_parts")) }
func moment(_ v: Object) -> PlayMoment { PlayMoment(playId:text(v,"play_id"),itemId:text(v,"item_id"),playedSeconds:number(v,"played_seconds"),durationSeconds:v["duration_seconds"] as? Double) }
func pairingCapacity() -> Int {
    let p=BoostPairing()
    let first=track(["artist":"Artist","title":"Song","value":["eventGuid":"event","blockGuid":"capacity-0"]])!
    for index in 0..<32 {
        let v=payload(["title":"Song","eventGuid":"event","blockGuid":"capacity-\(index)","value":["destinations":[["type":"lnaddress","address":"artist@merchant.io","split":100]]]])!
        p.receive(payload:v,audioAt:nil,liveAt:nil)
        if p.payload(track:first)==nil { return index }
    }
    fatalError("The capacity test exceeded its bound")
}
func lightningStep(_ e: Object) -> Any {
    let op=text(e,"op")
    let bytes=(e["body_bytes"] as? [UInt8]).map { Data($0) } ?? Data((e["body"] as? String ?? "").utf8)
    do {
        switch op {
        case "keysend_url":return lightningAddressKeysendUrl(name:text(e,"name"),host:text(e,"host"))
        case "pay_request_url":return lightningAddressPayRequestUrl(name:text(e,"name"),host:text(e,"host"))
        case "bolt11_amount":return nullable(bolt11AmountMsat(invoice:text(e,"invoice")))
        case "comment":
            let v=e["sender"] as! Object
            return lightningAddressComment(sender:boostSender(v))
        case "decode_keysend":
            let v=try lightningAddressDecodeKeysend(body:bytes)
            return ["pubkey":v.pubkey,"records":v.records.map { ["tlv_type":String($0.tlvType),"value":$0.value] as Object }] as Object
        case "decode_pay_request":
            let v=try lightningAddressDecodePayRequest(body:bytes)
            return ["callback":v.callback,"min_sendable":v.minSendable,"max_sendable":v.maxSendable,"comment_allowed":v.commentAllowed,"accepts_payer_name":v.acceptsPayerName] as Object
        case "callback_url":
            let v=try lightningAddressDecodePayRequest(body:bytes)
            return try lightningAddressCallbackUrl(request:v,amountMsat:int(e,"amount_msat"),comment:text(e,"comment"),payerName:e["payer_name"] as? String)
        default:return try lightningAddressDecodeInvoice(body:bytes,amountMsat:int(e,"amount_msat"))
        }
    } catch let error as LightningAddressError {
        switch error {
        case .InvalidResponse:return ["error":"invalid_response"] as Object
        case .NotPayRequest:return ["error":"not_pay_request"] as Object
        case .InsecureCallback:return ["error":"insecure_callback"] as Object
        case .AmountOutOfRange:return ["error":"amount_out_of_range"] as Object
        case .InvoiceAmountMismatch:return ["error":"invoice_amount_mismatch"] as Object
        case .NotKeysend:return ["error":"not_keysend"] as Object
        case .ServiceError(let reason):return ["error":"service_error","reason":reason] as Object
        }
    } catch { fatalError("Unexpected lightning address error: \(error)") }
}

func numberEditJSON(_ edit: BoostNumberEdit) -> Object {
    switch edit { case .valid(let value): return ["valid":value]; case .invalid(let text): return ["invalid":text] }
}
func textEditJSON(_ edit: BoostTextEdit) -> Object {
    switch edit { case .valid(let value): return ["valid":value]; case .invalid(let text): return ["invalid":text] }
}
func settingsStep(_ e: Object) -> Any {
    switch text(e,"op") {
    case "constants":
        let c=boostSettingsConstants()
        precondition(c.defaultAppName == boostDefaultAppName())
        return ["default_amount_sats":c.defaultAmountSats,"max_message_length":c.maxMessageLength,"max_name_length":c.maxNameLength,"default_app_name":c.defaultAppName,"minimum_play_seconds_minimum":c.minimumPlaySecondsMinimum,"minimum_play_seconds_maximum":c.minimumPlaySecondsMaximum,"default_minimum_play_seconds":c.defaultMinimumPlaySeconds,"default_enabled":c.defaultEnabled,"default_stations_and_live_items":c.defaultStationsAndLiveItems,"default_once_per_song_each_day":c.defaultOncePerSongEachDay,"default_episodes_without_songs":c.defaultEpisodesWithoutSongs] as Object
    case "parse_amount": return nullable(boostParseAmount(text:text(e,"text")))
    case "parse_minimum_play_seconds": return nullable(boostParseMinimumPlaySeconds(text:text(e,"text")))
    case "edit_amount": return numberEditJSON(boostEditAmount(text:text(e,"text"),stored:int(e,"stored"), language:"en"))
    case "edit_minimum_play_seconds": return numberEditJSON(boostEditMinimumPlaySeconds(text:text(e,"text"),stored:int(e,"stored"), language:"en"))
    case "edit_daily_limit": return numberEditJSON(boostEditDailyLimit(text:text(e,"text"),stored:int(e,"stored"), language:"en"))
    case "edit_message": return textEditJSON(boostEditMessage(text:text(e,"text"), language:"en"))
    case "edit_sender_name": return textEditJSON(boostEditSenderName(text:text(e,"text"), language:"en"))
    case "stored_amount_sats": return boostStoredAmountSats(stored:(e["stored"] as? NSNumber)?.int64Value)
    case "stored_minimum_play_seconds": return boostStoredMinimumPlaySeconds(stored:(e["stored"] as? NSNumber)?.int64Value)
    case "cut_message": return boostCutMessage(text:text(e,"text"))
    case "cut_name": return boostCutName(text:text(e,"text"))
    default: fatalError("Unknown settings operation")
    }
}

func playValueJSON(_ v: BoostPlayValue) -> Object {
    ["payload":nullable(v.payload?.blockGuid),"release":targetJSON(v.release),"release_name":v.releaseName]
}
final class State {
    let trigger=BoostTrigger(),pairing=BoostPairing(),mark=AutoBoostHeartMark(),values=BoostPlayValues()
    var record=DailySongRecord()
    func apply(_ e: Object) -> Any {
        let op=text(e,"op")
        switch op {
        case "receive_text","selected_track","end_session","scope":
            let completed:BoostCompleted?
            switch op {
            case "receive_text":completed=trigger.receiveText(text:text(e,"text"),track:track(e["track"]),time:number(e,"time"))
            case "selected_track":completed=trigger.selectedTrack(track:track(e["track"]),time:number(e,"time"))
            case "scope":trigger.setStationsAndLiveItems(value:bool(e,"enabled"));completed=nil
            default:trigger.endSession();completed=nil
            }
            let c:Any=completed.map { ["icy_text":$0.icyText,"track":trackJSON($0.track),"played_seconds":$0.playedSeconds,"in_scope":$0.inScope] as Object } ?? null
            let r:Any=trigger.running().map { ["id":$0.id,"track":trackJSON($0.track),"start_time":$0.startTime,"in_scope":$0.inScope] as Object } ?? null
            return ["completed":c,"running":r] as Object
        case "running_seconds":return boostRunningPlayedSeconds(running:trigger.running()!,time:number(e,"time"))
        case "receive","hear","position_jumped","position_lost","clear","pairing_read":
            switch op {
            case "receive":pairing.receive(payload:payload(e["payload"])!,audioAt:e["audio_at"] as? Double,liveAt:e["live_at"] as? Double)
            case "hear":pairing.hear(now:number(e,"now"));case "position_jumped":pairing.positionJumped();case "position_lost":pairing.positionLost();case "clear":pairing.clear();default:break
            }
            let t=track(e["track"])
            return ["next_audio_time":nullable(pairing.nextAudioTime()),"dead":pairing.deadBlockIsHeard(),"payload":nullable(t.flatMap { pairing.payload(track:$0)?.blockGuid }),"manual":nullable(t.flatMap { pairing.manualPayload(track:$0,valueEnded:e["value_ended"] as? Bool ?? false)?.blockGuid })] as Object
        case "song_payload":
            let selectedTrack = track(e["track"])!
            let payload = pairing.songPayload(track: selectedTrack, valueEnded: e["value_ended"] as? Bool ?? false)
            let song = playerSongFeed(queue: nil, payload: payload)
            return ["block": nullable(payload?.blockGuid), "song_feed": nullable(song?.feedGuid)] as Object
        case "heart":
            let a=amount(e["amount"] as! Object),enabled=bool(e,"enabled"),value=e["has_value"] as? Bool,p=number(e,"played"),t=number(e,"threshold")
            let h=autoBoostHeart(enabled:enabled,amount:a,hasValue:value,playedSeconds:p,thresholdSeconds:t,reduceMotion:bool(e,"reduce_motion"), language:"en")
            return ["heart":["fill":h.fill,"amount":nullable(h.amount),"accessibility_value":nullable(h.accessibilityValue)],"line":nullable(autoBoostLineBefore(enabled:enabled,amount:a,hasValue:value,playedSeconds:p,thresholdSeconds:t, language:"en"))] as Object
        case "heart_none":
            // No candidate gives the empty heart in the app.
            return ["fill":0,"amount":null,"accessibility_value":null] as Object
        case "mark_record":mark.record(failed:bool(e,"failed"),boostedPlayId:e["boosted"] as? String,currentPlayId:e["current"] as? String);return mark.isShown()
        case "mark_play":mark.playStarted(id:text(e,"id"));return mark.isShown()
        case "mark_read":return mark.isShown()
        case "pv_start":return values.start(playId:text(e,"play"))
        case "pv_read_feed":
            let feed=(e["feed"] as? Object).map { PlayFeed(title:$0["title"] as? String,websiteUrl:nil,npub:nil,feedUrl:nil) }
            return values.readFeed(playId:text(e,"play"),feedGuid:text(e,"feed_guid"),itemTitle:text(e,"item_title"),feed:feed,payload:payload(e["payload"]))
        case "pv_read_library":return values.readLibrary(playId:text(e,"play"),feedGuid:text(e,"feed_guid"),itemTitle:text(e,"item_title"),releaseTitle:e["release_title"] as? String,payload:payload(e["payload"]))
        case "pv_read":
            let play=text(e,"play")
            let manual:Any=values.manualTarget(playId:play,title:text(e,"title"),artist:e["artist"] as? String).map { t -> Object in
                guard case .onDemand(let title,let artist,let payload)=t else { fatalError("A play gives an on-demand target") }
                return ["title":title,"artist":artist,"payload":payload.blockGuid]
            } ?? null
            return ["value":values.value(playId:play).map(playValueJSON) ?? null,"has_value":nullable(values.hasValue(playId:play)),"manual":manual] as Object
        case "pv_moment":return values.moment(playId:text(e,"play"))
        case "pv_end":return values.end(playId:text(e,"play")).map(playValueJSON) ?? null
        case "result":
            let r=result(e["result"] as! Object)
            return ["text":boostStatusText(result:r,language:"en"),"retry":boostRetryText(result:r,language:"en"),"failed":boostResultFailed(result:r),"paid_sats":wholeSats(msat:UInt64(max(0,r.paidMsat))),"unknown_sats":wholeSats(msat:UInt64(max(0,r.unknownMsat))),"after":autoBoostLineAfter(title:text(e,"title"),amountSats:int(e,"amount_sats"),recipients:e["recipients"] as! [String],result:r, language:"en")] as Object
        case "spent_sats":return boostSpentSats(result:result(e["result"] as! Object))
        case "skip_text":return nullable(boostSkipText(reason:reason(e["reason"] as! Object),language:"en"))
        case "skip_log_name":return boostSkipLogName(reason:reason(e["reason"] as! Object))
        case "no_wallet":return boostNoWalletText(language:"en")
        case "keysend_url","pay_request_url","decode_keysend","decode_pay_request","callback_url","decode_invoice","comment","bolt11_amount":return lightningStep(e)
        case "default_app_name":return boostDefaultAppName()
        case "payload_kind":
            let p=payload(e["payload"])!
            let kind: String
            switch relayPayloadKind(payload:p) {
            case .song: kind="song"
            case .show: kind="show"
            case .other: kind="other"
            }
            return ["kind":kind,"kept":nullable(boostKeptShowTitle(kept:e["kept"] as? String,payload:p))] as Object
        case "show":
            return showJSON(boostShow(liveItemTitle:e["live_item_title"] as? String,showPayloadTitle:e["show_payload_title"] as? String,playingStationName:e["station_name"] as? String))
        case "record":
            let pv=e["payload"] as! Object,partValue=e["part"] as! Object,d=partValue["destination"] as! Object
            var p=payload(pv)!
            p.podcastName=pv["podcastName"] as? String
            var destination=p.destinations[0]
            destination.name=d["name"] as? String
            destination.customKey=d["customKey"] as? String
            destination.customValue=d["customValue"] as? String
            let part=BoostPart(destination:destination,msat:int(partValue,"msat"))
            let sv=e["sender"] as! Object,cv=e["context"] as! Object
            let sender=boostSender(sv)
            let context=boostContext(cv,auto:text(cv,"action")=="auto")
            let records=boostTlvRecords(part:part,payload:p,totalSats:int(e,"total_sats"),sender:sender,context:context)
            return ["json":boostRecordJson(part:part,payload:p,totalSats:int(e,"total_sats"),sender:sender,context:context),"tlv_records":records.map { ["tlv_type":String($0.tlvType),"value":$0.value] as Object }] as Object
        case "split":
            let ds=payload(e["payload"])!.destinations
            for d in ds { precondition(Double(String(d.split))==d.split) }
            let parsedPercents=percentages(shares:ds.map { String($0.split) })
            let rustShares=boostShares(amountSats:int(e,"amount_sats"),destinations:ds)
            for (s,p) in zip(rustShares,parsedPercents) { precondition(abs(s.percent-(p ?? 0))<=1e-9) }
            let shares=boostShares(amountSats:int(e,"amount_sats"),destinations:ds).map { ["destination":destinationJSON($0.destination),"percent":$0.percent,"msat":$0.msat,"sats":wholeSats(msat:UInt64(max(0,$0.msat)))] as Object }
            return ["shares":shares,"parts":boostParts(amountSats:int(e,"amount_sats"),destinations:ds).map(partJSON)] as Object
        case "decide":return decisionJSON(boostDecide(enabled:bool(e,"enabled"),amountSats:int(e,"amount_sats"),track:track(e["track"]),pairing:pairing,paidBlocks:e["paid_blocks"] as! [String],limit:limit(e["limit"] as! Object),day:text(e,"day"),playedSeconds:number(e,"played"),minimumPlaySeconds:int(e,"minimum"),inScope:bool(e,"in_scope"),paidSongs:bool(e,"use_record") ? record : nil))
        case "on_demand":return decisionJSON(boostDecideOnDemand(enabled:bool(e,"enabled"),amount:amount(e["amount"] as! Object),payload:payload(e["payload"]),paidBlocks:e["paid_blocks"] as! [String],limit:limit(e["limit"] as! Object),day:text(e,"day"),moment:moment(e["moment"] as! Object),minimumPlaySeconds:int(e,"minimum"),paidSongs:bool(e,"use_record") ? record : nil))
        case "manual":
            let target:ManualBoostTarget?
            if let v=e["target"] as? Object {
                if text(v,"type")=="station" { target = .station(track:track(v["track"])!) }
                else { target = .onDemand(title:text(v,"title"),artist:text(v,"artist"),payload:payload(v["payload"])!) }
            } else { target=nil }
            return decisionJSON(boostDecideManual(amountSats:int(e,"amount_sats"),target:target,pairing:pairing))
        case "read_overrides":
            let bytes = (e["body_hex"] as? String).map { Data($0.split(separator:" ").map { UInt8($0,radix:16)! }) } ?? Data(text(e,"body").utf8)
            let stored = boostReadOverrides(bytes:bytes)
            return ["overrides":stored.overrides.map(overrideJSON),"rewrite":stored.rewrite]
        case "write_overrides":
            guard let bytes = boostWriteOverrides(overrides:(e["overrides"] as! [Object]).map(override)) else { return null }
            var result: Object = ["body":String(decoding:bytes,as:UTF8.self)]
            if e["roundtrip"] as? Bool == true {
                let stored = boostReadOverrides(bytes:bytes)
                result["read"] = ["overrides":stored.overrides.map(overrideJSON),"rewrite":stored.rewrite]
            }
            return result
        case "override_amount":return amountJSON(boostOverrideAmount(overrides:(e["overrides"] as! [Object]).map(override),permitted:bool(e,"permitted"),release:(e["release"] as? Object).map(target),station:(e["station"] as? Object).map(target),defaultAmount:int(e,"default")))
        case "set_override":return boostSetOverride(overrides:(e["overrides"] as! [Object]).map(override),choice:(e["choice"] as? Object).map(choice),target:target(e["target"] as! Object),name:text(e,"name")).map { $0.map(overrideJSON) } ?? null
        case "valid_overrides":return boostValidOverrides(overrides:(e["overrides"] as! [Object]).map(override)).map(overrideJSON)
        case "on_demand_target":return targetJSON(boostOnDemandTarget(feedGuid:text(e,"feed_guid")))
        case "pairing_capacity":
            let exported=Int(boostPairingCapacity())
            if exported != pairingCapacity() { fatalError("boostPairingCapacity differs from the pairing list") }
            return ["capacity":exported] as Object
        case "constants":
            let a=boostAmountRange(),d=dailyLimitConstants()
            return ["amount_range":[a.minimum,a.maximum],"custom_range":[d.minimum,d.maximum],"default":dailyJSON(d.defaultDailyLimit),"fallback":d.fallbackDailySats,"choices":d.choices,"capacity":pairingCapacity()] as Object
        case "limit":
            let l=limit(e["limit"] as! Object),day=text(e,"day"),a=int(e,"amount")
            return ["remaining":nullable(spendingLimitRemaining(limit:l,day:day)),"permits":spendingLimitPermits(limit:l,amount:a,day:day),"recording":limitJSON(spendingLimitRecording(limit:l,amount:a,day:day))] as Object
        case "stored_limit":
            let s=(e["daily_sats"] as? NSNumber)?.int64Value
            return ["stored":storedDailySats(stored:s),"limit":limitJSON(spendingLimitFromStored(dailySats:s,limitOff:bool(e,"off"),spentSats:(e["spent_sats"] as? NSNumber)?.int64Value,spentDay:e["spent_day"] as? String,today:text(e,"today")))] as Object
        case "day_key":return dayKey(year:Int32(int(e,"year")),month:Int32(int(e,"month")),day:Int32(int(e,"day")))
        case "song_identity":return nullable(dailySongIdentity(payload:payload(e["payload"])!))
        case "record_insert","record_read","record_roundtrip","record_contains":
            switch op { case "record_insert":record.insert(identity:text(e,"identity"),day:text(e,"day"));case "record_read":record=DailySongRecord.read(bytes:Data(text(e,"body").utf8));case "record_roundtrip":record=DailySongRecord.read(bytes:record.write());default:break }
            return ["day":nullable(record.day()),"json":try! JSONSerialization.jsonObject(with:record.write()),"contains":record.contains(identity:text(e,"identity"),day:text(e,"day"))] as Object
        default:fatalError("Unknown boost operation: \(op)")
        }
    }
}
func payerRecords(_ v: Any) -> [NwcTlvRecord] { (v as! [Object]).map { NwcTlvRecord(tlvType:UInt64(text($0,"tlv_type"))!,value:text($0,"value")) } }
func payerRecordsJSON(_ v: [NwcTlvRecord]) -> [Object] { v.map { ["tlv_type":String($0.tlvType),"value":$0.value] } }
func payerFailure(_ v: Any?) -> BoostFailure? {
    guard let v=v as? Object else { return nil }
    switch text(v,"type") { case "wallet_error":return .walletError(code:text(v,"code"),message:text(v,"message"));case "unsupported":return .unsupported;case "invalid_response":return .invalidResponse;case "not_sent":return .notSent;default:return .lightningAddress }
}
func payerFailureJSON(_ v: BoostFailure) -> Object {
    switch v { case .walletError(let code,let message):return ["type":"wallet_error","code":code,"message":message];case .unsupported:return ["type":"unsupported"];case .invalidResponse:return ["type":"invalid_response"];case .notSent:return ["type":"not_sent"];case .lightningAddress:return ["type":"lightning_address"] }
}
func payerRetry(_ v: Any?) -> BoostRetryPayment? {
    guard let v=v as? Object else { return nil }
    if text(v,"type")=="keysend" { return .keysend(pubkey:text(v,"pubkey"),amountMsat:int(v,"amount_msat"),tlvRecords:payerRecords(v["tlv_records"]!)) }
    return .lightningAddress(name:text(v,"name"),host:text(v,"host"),amountMsat:int(v,"amount_msat"),comment:text(v,"comment"),tlvRecords:(v["tlv_records"] as? [Object]).map(payerRecords),payerName:v["payer_name"] as? String)
}
func payerRetryJSON(_ v: BoostRetryPayment) -> Object {
    switch v {
    case .keysend(let pubkey,let msat,let records):return ["type":"keysend","pubkey":pubkey,"amount_msat":msat,"tlv_records":payerRecordsJSON(records)]
    case .lightningAddress(let name,let host,let msat,let comment,let records,let payerName):return ["type":"lightning_address","name":name,"host":host,"amount_msat":msat,"comment":comment,"tlv_records":nullable(records.map(payerRecordsJSON)),"payer_name":nullable(payerName)]
    }
}
func payerPart(_ v: Object) -> BoostPartResult {
    BoostPartResult(name:v["name"] as? String,kind:text(v,"kind")=="keysend" ? .keysend : .lightningAddress,msat:int(v,"msat"),result:text(v,"result")=="confirmed" ? .confirmed : text(v,"result")=="unknown" ? .unknown : .failed,failure:payerFailure(v["failure"]),retry:payerRetry(v["retry"]),attempts:int(v,"attempts"),path:(v["path"] as? String).map { $0=="keysend" ? .keysend : .invoice })
}
func payerPartJSON(_ v: BoostPartResult) -> Object {
    ["name":nullable(v.name),"kind":v.kind == .keysend ? "keysend" : "lightning_address","msat":v.msat,"result":v.result == .confirmed ? "confirmed" : v.result == .unknown ? "unknown" : "failed","failure":nullable(v.failure.map(payerFailureJSON)),"retry":nullable(v.retry.map(payerRetryJSON)),"attempts":v.attempts,"path":nullable(v.path.map { $0 == .keysend ? "keysend" : "invoice" })]
}
func payerOutcome(_ v: Object) -> NwcPaymentOutcome {
    switch text(v,"type") { case "paid":return .paid;case "timeout":return .timeout;case "unsupported":return .unsupported;case "invalid_response":return .invalidResponse;case "not_sent":return .notSent;default:return .walletError(code:text(v,"code"),message:text(v,"message")) }
}
func payerStep(_ e: Object) -> Object {
    let payer:BoostPayer
    if text(e,"op")=="pay" {
        let parts=(e["parts"] as! [Object]).map { p -> BoostPart in
            let d=p["destination"] as! Object
            var destination=payload(["title":"T","eventGuid":"e","blockGuid":"b","value":["destinations":[d]]])!.destinations[0]
            destination.name=d["name"] as? String;destination.customKey=d["customKey"] as? String;destination.customValue=d["customValue"] as? String
            return BoostPart(destination:destination,msat:int(p,"msat"))
        }
        let s=e["sender"] as! Object,c=e["context"] as! Object
        payer=BoostPayer.pay(parts:parts,payload:payload(e["payload"])!,totalSats:int(e,"total_sats"),sender:boostSender(s),context:boostContext(c,auto:text(c,"action") != "boost"))
    } else { payer=BoostPayer.retry(parts:(e["parts"] as! [Object]).map(payerPart)) }
    var effect=payer.start(),requests:[String]=[],calls:[[Object]]=[]
    for _ in 0..<100 {
        switch effect {
        case .fetch(let url):
            requests.append(url)
            if e["interrupt_at"] as? String == "fetch" { effect=payer.step(input:.walletFailed) }
            else if let r=(e["responses"] as! Object)[url] as? Object { effect=payer.step(input:.fetched(status:UInt16(int(r,"status")),body:Data(text(r,"body").utf8))) }
            else { effect=payer.step(input:.fetchFailed) }
        case .pay(let payments):
            calls.append(payments.map { p -> Object in
                switch p { case .payKeysend(let msat,let pubkey,let records):return ["type":"keysend","pubkey":pubkey,"amount_msat":msat,"tlv_records":payerRecordsJSON(records)];case .payInvoice(let invoice):return ["type":"invoice","invoice":invoice];default:fatalError("Unexpected wallet request") }
            })
            if e["interrupt_at"] as? String == "pay" { effect=payer.step(input:.fetchFailed) }
            else {
                let w=(e["wallet"] as! [Any])[calls.count-1]
                effect=payer.step(input:(w as? String)=="fails" ? .walletFailed : .walletAnswered(outcomes:(w as! [Object]).map(payerOutcome)))
            }
        case .finished(let parts):
            if e["after_finished"] as? Bool == true { precondition(payer.step(input:.walletFailed)==effect) }
            let s=boostResultSummary(parts:parts)
            return ["requests":requests,"calls":calls,"parts":parts.map(payerPartJSON),"summary":["paid_msat":s.paidMsat,"unknown_msat":s.unknownMsat,"paid_parts":s.paidParts,"unknown_parts":s.unknownParts,"total_parts":s.totalParts]]
        }
    }
    fatalError("Payer did not finish")
}

func historyEntry(_ v:Object) -> BoostHistoryEntry {
    BoostHistoryEntry(id:text(v,"id"),dateSeconds:int(v,"date_seconds"),kind:text(v,"kind")=="auto" ? .auto : .manual,title:text(v,"title"),artist:v["artist"] as? String,amountSats:int(v,"amount_sats"),message:v["message"] as? String,parts:(v["parts"] as! [Object]).map(payerPart))
}
func historyEntryJSON(_ v:BoostHistoryEntry) -> Object {
    ["id":v.id,"date_seconds":v.dateSeconds,"kind":v.kind == .auto ? "auto" : "manual","title":v.title,"artist":nullable(v.artist),"amount_sats":v.amountSats,"message":nullable(v.message),"parts":v.parts.map(payerPartJSON)]
}
func historyReadJSON(_ bytes:Data) -> Object {
    let v=boostReadHistory(bytes:bytes)
    return ["entries":v.entries.map(historyEntryJSON),"rewrite":v.rewrite]
}
func historyStep(_ e:Object) -> Any {
    switch text(e,"op") {
    case "read_history":
        let bytes=(e["body_hex"] as? String).map { Data($0.split(separator:" ").map { UInt8($0,radix:16)! }) } ?? Data(text(e,"body").utf8)
        return historyReadJSON(bytes)
    case "write_history":
        guard let bytes=boostWriteHistory(entries:(e["entries"] as! [Object]).map(historyEntry)) else {return null}
        var v:Object=["body":String(data:bytes,encoding:.utf8)!]
        if e["roundtrip"] as? Bool == true { v["read"]=historyReadJSON(bytes) }
        return v
    case "add","update":
        let entries=(e["entries"] as! [Object]).map(historyEntry),entry=historyEntry(e["entry"] as! Object)
        let result=text(e,"op")=="add" ? boostHistoryAdd(entries:entries,entry:entry) : boostHistoryUpdate(entries:entries,entry:entry)
        if text(e,"op")=="update" { precondition(result==Array(entries.prefix(200)).map { $0.id==entry.id ? entry : $0 }) }
        return result.map { $0.id }
    case "merge":
        return boostHistoryMerge(session:(e["session"] as! [Object]).map(historyEntry),loaded:(e["loaded"] as! [Object]).map(historyEntry)).map { $0.id }
    case "retry_spent":
        return boostRetrySpentSats(old:(e["old"] as! [Object]).map(payerPart),new:(e["new"] as! [Object]).map(payerPart))
    case "retryable":
        let v=historyEntry(e["entry"] as! Object)
        return ["parts":v.parts.map { boostPartIsRetryable(part:$0) },"count":boostEntryRetryableCount(entry:v)] as Object
    case "entry":
        let v=historyEntry(e["entry"] as! Object),r=boostEntryResult(entry:v)
        let result:String
        switch r {case .confirmed:result="confirmed";case .partlyFailed:result="partly_failed";case .failed:result="failed";case .notKnownYet:result="not_known_yet"}
        return ["result":result,"confirmed_sats":boostEntryConfirmedSats(entry:v),"has_retryable_parts":boostEntryHasRetryableParts(entry:v),"retryable_sats":boostEntryRetryableSats(entry:v),"result_words":boostHistoryResultWords(entry:v, language:"en"),"result_line":boostHistoryResultLine(entry:v, language:"en")] as Object
    case "part_texts":
        let v=payerPart(e["part"] as! Object)
        return ["mark":boostHistoryPartMark(result:v.result),"label":boostHistoryPartLabel(result:v.result, language:"en"),"path":boostHistoryPathText(part:v, language:"en"),"reason":nullable(boostHistoryReasonText(part:v, language:"en"))] as Object
    case "marks":
        precondition(boostHistoryCapacity()==200)
        return ["confirmed":boostHistoryEntryMark(result:.confirmed),"partly_failed":boostHistoryEntryMark(result:.partlyFailed),"failed":boostHistoryEntryMark(result:.failed),"not_known_yet":boostHistoryEntryMark(result:.notKnownYet)]
    default:fatalError("Unknown history operation")
    }
}

func specialNumber(_ v: Any) -> Double {
    if let s=v as? String { return s == "NaN" ? .nan : s == "∞" ? .infinity : -.infinity }
    return (v as! NSNumber).doubleValue
}
func floatJSON(_ v: Double) -> Any { v.isNaN ? "NaN" : v == .infinity ? "∞" : v == -.infinity ? "-∞" : v as Any }
func routeDestination(_ v: Object) -> RelayValueDestination {
    let address=text(v,"address"),parts=address.split(separator:"@",maxSplits:1,omittingEmptySubsequences:false)
    let kind:RelayDestinationKind=text(v,"type")=="node" ? .node(pubkey:address) : .lightningAddress(name:String(parts[0]),host:String(parts[1]))
    return RelayValueDestination(kind:kind,name:v["name"] as? String,split:specialNumber(v["split"]!),fee:bool(v,"fee"),customKey:v["customKey"] as? String,customValue:v["customValue"] as? String)
}
func routeShare(_ v: Object) -> BoostShare { BoostShare(destination:routeDestination(v["destination"] as! Object),percent:specialNumber(v["percent"]!),msat:int(v,"msat")) }
func shareJSON(_ s: BoostShare) -> Object { ["destination":destinationJSON(s.destination),"percent":floatJSON(s.percent),"msat":s.msat] }
func routeRowJSON(_ r: BoostRouteRow) -> Object {
    ["share":shareJSON(r.share),"name":r.name,"full_address":r.fullAddress,"short_address":r.shortAddress,"type_text":r.typeText,"shares_text":r.sharesText,"fee":r.fee,"fraction":floatJSON(r.fraction),"percentage_text":r.percentageText,"sats_text":r.satsText,"fee_text":nullable(r.feeText)]
}
func routesStep(_ e: Object) -> Any {
    let r=boostRoutes(shares:(e["shares"] as! [Object]).map(routeShare), language:"en")
    return ["groups":r.groups.map { ["title":$0.title,"empty_text":$0.emptyText,"rows":$0.rows.map(routeRowJSON)] as Object },
            "segments":r.segments.map { ["name":$0.name,"rows":$0.rows.map(routeRowJSON),"is_other":$0.isOther,"fraction":floatJSON($0.fraction),"fee":$0.fee] as Object },"names_line":r.namesLine,"accessibility_name":r.accessibilityName] as Object
}
// The table stores each expected row in one location. Each list compares each row field.
func routesExpected(_ e: Object, _ expected: Object) -> Object {
    let shares=e["shares"] as! [Object]
    let rows=(expected["rows"] as! [Object]).map { r -> Object in var row=r;row["share"]=shares[(r["share"] as! NSNumber).intValue];return row }
    var result=expected
    result.removeValue(forKey:"rows")
    for list in ["groups","segments"] {
        result[list]=(result[list] as! [Object]).map { item -> Object in var item=item;item["rows"]=(item["rows"] as! [NSNumber]).map { rows[$0.intValue] };return item }
    }
    return result
}
func sheetStep(_ e: Object) -> Any {
    switch text(e,"op") {
    case "routing_fee":
        let d=routeDestination(e["destination"] as! Object)
        return boostRoutingFeeSats(parts:(e["msats"] as! [NSNumber]).map { BoostPart(destination:d,msat:$0.int64Value) })
    case "preview","estimate":
        let p=boostManualPreview(amountSats:int(e,"amount_sats"),destinations:(e["destinations"] as! [Object]).map(routeDestination))
        if text(e,"op")=="estimate" { return boostRoutingFeeEstimate(preview:p, language:"en") }
        return ["shares":p.shares.map(shareJSON),"routing_fee_sats":p.routingFeeSats] as Object
    case "send_button":
        let preview = boostManualPreview(amountSats:int(e,"amount_sats"),destinations:[])
        return boostSendButton(preview:preview, language:"en")
    case "payments_footer":
        let t:ManualBoostTarget
        if let track=track(e["track"]) { t = .station(track:track) } else { t = .onDemand(title:text(e,"title"),artist:"",payload:payload(e["payload"])!) }
        let preview = boostManualPreview(amountSats:int(e,"amount_sats"),destinations:[])
        return boostPaymentsFooter(target:t,preview:preview, language:"en")
    case "auto_boost_settings_value":return boostAutoBoostSettingsValue(enabled:bool(e,"enabled"),amountSats:int(e,"amount_sats"), language:"en")
    case "override_title":return boostOverrideTitle(target:target(e["target"] as! Object), language:"en")
    case "override_value":return boostOverrideValue(choice:(e["choice"] as? Object).map(choice), language:"en")
    case "auto_boost_footer":return boostAutoBoostFooter(language:"en")
    case "history_footer":return boostHistoryFooter(language:"en")
    case "amount_range_text":return boostAmountRangeText(language:"en")
    case "sats_label":return boostSatsLabel(msat:int(e,"msat"), language:"en")
    case "count_text":
        let units:[String:CountUnit]=["sat":.sat,"track":.track,"release":.release,"artist":.artist]
        return boostCountText(count:int(e,"count"),unit:units[text(e,"unit")]!,language:"en")
    default:fatalError("Unknown sheet operation")
    }
}

let root=CommandLine.arguments[1]
func trackValueStep(_ e: Object) -> Any {
    if text(e,"op") == "permitted" {
        let group: MediumGroup = (e["group"] as? String) == "podcast" ? .podcast : .music
        let feed = text(e,"feed_guid"), medium = e["private_medium"] as? String, songs = e["has_songs"] as? Bool
        let withoutSongs = bool(e,"episodes_without_songs")
        if let known = e["is_known_song"] as? Bool {
            return boostOnDemandPermitted(feedGuid:feed,group:group,privateMedium:medium,hasSongs:songs,episodesWithoutSongs:withoutSongs,isKnownSong:known)
        }
        return boostOnDemandPermitted(feedGuid:feed,group:group,privateMedium:medium,hasSongs:songs,episodesWithoutSongs:withoutSongs)
    }
    if text(e,"op")=="url" { return nullable(boostTrackValueUrl(base:text(e,"base"),feedGuid:text(e,"feed_guid"),trackGuid:text(e,"track_guid"),group:(e["group"] as? String)=="podcast" ? .podcast : .music)) }
    guard let v=boostReadTrackValue(bytes:Data(text(e,"bytes").utf8),playId:text(e,"play_id")) else { return null }
    let p=v.play
    return ["play":["title":p.title,"feed_guid":p.feedGuid,"item_guid":p.itemGuid,"feed_title":nullable(p.feedTitle),"play_id":p.playId,"destinations":p.destinations.map(destinationJSON)] as Object,
            "payload":nullable(v.payload.map(payloadJSON)),"has_value":v.hasValue,"has_songs":nullable(v.hasSongs)] as Object
}
for subject in ["trigger","heart","split","plan","override","limit","song-record","pairing","status-text","record","lightning-address","settings","payer","history","routes","sheet","track-value","play-values"] {
    let file=URL(fileURLWithPath:root).appendingPathComponent(subject+"-cases.json")
    let cases=(try! JSONSerialization.jsonObject(with:Data(contentsOf:file)) as! Object)["cases"] as! [Object]
    for c in cases {
        let state=State()
        for (index,step) in (c["steps"] as! [Object]).enumerated() {
            let event=step["event"] as! Object
            let actual=subject == "track-value" ? trackValueStep(event) : subject == "routes" ? routesStep(event) : subject == "sheet" ? sheetStep(event) : subject == "history" ? historyStep(event) : subject == "payer" ? payerStep(event) : subject == "settings" ? settingsStep(event) : state.apply(event),expected=subject == "routes" ? routesExpected(event,step["expected"] as! Object) : step["expected"]!
            precondition(equal(actual,expected),"\(subject) \(text(c,"name")) step \(index): actual \(actual), expected \(expected)")
        }
    }
    print("Swift boost: \(cases.count) cases of \(subject) passed")
}

func episodeSongResponse(_ event: Object) -> Data {
    func track(_ input: Any?) -> Any {
        guard var fields = input as? Object else { return null }
        if fields["explicit"] == nil { fields["explicit"] = false }
        if fields["created_at"] == nil { fields["created_at"] = 0 }
        if fields["updated_at"] == nil { fields["updated_at"] = 0 }
        return fields
    }
    if let raw = event["raw"] as? String { return Data(raw.utf8) }
    if let batch = event["batch"] as? [[Any]] {
        let rows: [Object] = batch.map {
            ["feed_guid":$0[0],"track_guid":$0[1],"track":track($0[2]),"superseded_by":$0.count > 3 ? $0[3] : null]
        }
        return data(["data":rows,"pagination":["has_more":false],"meta":["api_version":"v1","node_pubkey":"node"]] as Object)
    }
    if let body = event["body"] { return data(body) }
    return data(["data":track(event["track"]),"superseded_by":event["superseded_by"] ?? null])
}

func episodeBoostStep(_ songs: EpisodeSongs, _ event: Object) -> Any {
    let language = event["language"] as? String ?? "en"
    switch songs.boost(position:number(event,"position"),playId:"play",language:language) {
    case .reading:return "reading"
    case .failed:return "failed"
    case .ready(let target, let show, let note):
        guard case .onDemand(_, _, let payload)? = target else { return ["title":null,"note":nullable(note)] as Object }
        let amount = (event["amount_sats"] as? NSNumber)?.int64Value ?? 1_000
        let preview = boostManualPreview(amountSats:amount,destinations:payload.destinations,episodePart:payload.episodePart)
        if text(event,"op") == "boost_preview" {
            precondition(preview.unpaidSats + preview.sentSats == preview.amountSats)
            return ["amount_sats":preview.amountSats,"unpaid_sats":preview.unpaidSats,"sent_sats":preview.sentSats,
                    "unpaid_part":nullable(boostUnpaidPart(preview:preview,language:language)),
                    "send_button":boostSendButton(preview:preview,language:language),
                    "payments_footer":boostPaymentsFooter(target:target!,preview:preview,language:language)] as Object
        }
        let shares = boostShares(amountSats:amount,destinations:payload.destinations,episodePart:payload.episodePart)
        precondition(preview.shares == shares)
        guard case .pay(_, let parts) = boostDecideManual(amountSats:amount,target:target,pairing:BoostPairing()) else {
            fatalError("The boost has no payable parts")
        }
        precondition(parts == boostParts(amountSats:amount,destinations:payload.destinations,episodePart:payload.episodePart))
        let moment = PlayMoment(playId:payload.eventGuid,itemId:"episode",playedSeconds:10,durationSeconds:10)
        let limit = SpendingLimit(daily:.noLimit,spentSats:0,day:"day")
        guard case .pay(_, let automatic) = boostDecideOnDemand(enabled:true,amount:.amount(sats:amount),payload:payload,paidBlocks:[],limit:limit,day:"day",moment:moment,minimumPlaySeconds:0,paidSongs:nil) else {
            fatalError("The automatic boost has no payable parts")
        }
        precondition(parts == automatic)
        let context = BoostContext(action:.boost,uuid:"uuid",show:show,songFeedTitle:nil,feed:nil,positionSeconds:nil)
        let sender = BoostSender(message:nil,senderName:nil,appName:"Rainbrook",appVersion:nil)
        let json = boostRecordJson(part:parts[0],payload:payload,totalSats:amount,sender:sender,context:context)
        let record = try! JSONSerialization.jsonObject(with:Data(json.utf8)) as! Object
        let shareRows: [[Any]] = shares.map { [nullable($0.destination.name),$0.percent,$0.msat] }
        return ["title":payload.title,"note":nullable(note),"shares":shareRows,"parts":parts.map(\.msat),
                "fee":preview.routingFeeSats,"record":["episode","podcast","guid","episode_guid"].map { record[$0] ?? null }] as Object
    }
}

func episodeSongStep(_ songs: EpisodeSongs, _ event: Object) -> Any {
    let input: EpisodeSongsEvent
    let now = (event["now_ms"] as? NSNumber)?.uint64Value ?? 0
    func request() -> UInt64 { (event["request"] as! NSNumber).uint64Value }
    func position() -> Double { number(event,"position") }
    let language = event["language"] as? String ?? "en"
    let duration = (event["duration"] as? NSNumber)?.doubleValue
    switch text(event,"op") {
    case "options":
        let capabilities = bool(event,"track_batch") ? ["track_batch"] : []
        input = .nodeOptions(options:nodeOptions(status:200,body:data(["capabilities":capabilities])))
    case "open":input = .open
    case "position":input = .position(position:position())
    case "sheet":input = .sheetOpened(position:position())
    case "response":
        input = .response(request:request(),status:UInt16(int(event,"status")),retryAfter:event["retry_after"] as? String,body:episodeSongResponse(event),nowMs:now)
    case "network_failed":input = .networkFailed(request:request())
    case "clock":input = .clock(nowMs:now)
    case "resume":input = .appResumed(nowMs:now)
    case "pause":input = .appPaused
    case "songs":
        return songs.songs(language:language).map { song -> [Any] in
            let state: String
            switch song.state {
            case .reading:state = "reading"
            case .known:state = "known"
            case .unknown:state = "unknown"
            case .failed:state = "failed"
            }
            return [song.split,song.start,state,nullable(song.title),nullable(song.artist),nullable(song.imageUrl),song.isTitleUnknown]
        }
    case "ranges":
        return songs.ranges().map { ["split":$0.split,"start":$0.start,"end":nullable($0.end)] as Object }
    case "transport":
        return [songs.previous(position:position()),nullable(songs.next(position:position(),duration:duration))] as [Any]
    case "current":
        return [nullable(songs.currentIndex(position:position())),songs.buttonText(position:position(),language:language)] as [Any]
    case "marks":return songs.marks(duration:duration)
    case "shown":
        guard let song = songs.shownSong(position:position()) else { return null }
        return [song.title,nullable(song.artist),nullable(song.imageUrl)] as [Any]
    case "boost","boost_preview":return episodeBoostStep(songs, event)
    case "song_payment":
        switch songs.songPayment(split:UInt32(int(event,"split")),playId:"visit") {
        case .reading:return "reading"
        case .unknown:return "unknown"
        case .failed:return "failed"
        case .known(let payload, let show):
            return ["state":"known","title":payload.title,"event_guid":payload.eventGuid,"block_guid":payload.blockGuid,
                    "show":showJSON(show),"song_percentage":payload.episodePart!.songPercentage] as Object
        }
    default:fatalError("Unknown episode song operation")
    }
    return songs.update(event:input).map { effect -> Object in
        switch effect {
        case .send(let request, let url, let body):
            var fields: Any = body.map { try! JSONSerialization.jsonObject(with:Data($0.utf8)) } ?? null
            if event["batch_summary"] as? Bool == true {
                let tracks = (fields as! Object)["tracks"] as! [Any]
                fields = [tracks.count,tracks.first!,tracks.last!] as [Any]
            }
            return ["request":request,"url":url,"body":fields]
        case .wakeAt(let at):return ["wake_at":at]
        }
    }
}

let episodeCasesURL = URL(fileURLWithPath:root+"/episode-songs-cases.json")
let episodeCases = (try! JSONSerialization.jsonObject(with:Data(contentsOf:episodeCasesURL)) as! Object)["cases"] as! [Object]
for c in episodeCases {
    precondition(!text(c,"owner").isEmpty)
    var value = boostReadTrackValue(bytes:data(["data":c["episode"]!]),playId:"play")!
    if let count = c["extra_songs"] as? Int {
        value.splits += (0..<count).map {
            EpisodeSplit(start:Double($0),duration:nil,percentage:100,target:.remote(feedGuid:"album",itemGuid:"song-\($0)"))
        }
    }
    let songs = newEpisodeSongs(baseUrl:"https://node.example",value:value)
    for (index, step) in (c["steps"] as! [Object]).enumerated() {
        let actual = songs.map { episodeSongStep($0,step["event"] as! Object) } ?? null
        let expected = step["expected"]!
        precondition(equal(actual,expected),"\(text(c,"name")) step \(index): actual \(actual), expected \(expected)")
    }
}
print("Swift boost: \(episodeCases.count) cases of episode-songs passed")
