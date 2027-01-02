// Runs the shared boost cases through Kotlin (musicindex ADR 0117 R-CORE-5).
package musicindex.ffi.kotlin.boost
import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun obj(vararg pairs: Pair<String,Any?>) = JSONObject().apply { pairs.forEach { (k,v) -> put(k,v ?: JSONObject.NULL) } }
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONObject.stringOrNull(k:String) = if(isNull(k)) null else getString(k)
private fun JSONObject.doubleOrNull(k:String) = if(isNull(k)) null else getDouble(k)
private fun JSONObject.longOrNull(k:String) = if(isNull(k)) null else getLong(k)
private fun JSONObject.boolOrNull(k:String) = if(isNull(k)) null else getBoolean(k)
private fun strings(v:JSONArray) = (0 until v.length()).map { v.getString(it) }
private fun equal(a:Any?,b:Any?):Boolean {
    if(a==null || a===JSONObject.NULL) return b==null || b===JSONObject.NULL
    if(a is JSONObject && b is JSONObject) return a.keySet()==b.keySet() && a.keySet().all { equal(a.get(it),b.get(it)) }
    val aa=if(a is JSONArray) (0 until a.length()).map { a.get(it) } else a
    val bb=if(b is JSONArray) (0 until b.length()).map { b.get(it) } else b
    if(aa is List<*> && bb is List<*>) return aa.size==bb.size && aa.zip(bb).all { equal(it.first,it.second) }
    if((a is Int || a is Long) && (b is Int || b is Long)) return a.toLong()==b.toLong()
    if(a is Number && b is Number) return a.toString()==b.toString() || kotlin.math.abs(a.toDouble()-b.toDouble())<=1e-9
    return a==b
}
private fun track(v:JSONObject?) = v?.let { decodeTrackDisplay(obj("track" to it).toString().toByteArray()) }
private fun payload(v:JSONObject?) = v?.let { decodeLiveValue(it.toString().toByteArray()) }
private fun boostSender(v:JSONObject) =
    BoostSender(v.stringOrNull("message"),v.stringOrNull("sender_name"),v.getString("app_name"),v.stringOrNull("app_version"))
private fun boostContext(c:JSONObject,auto:Boolean):BoostContext {
    val show=if(c.isNull("show")) null else c.getJSONObject("show").let { BoostShow(it.getString("title"),when(it.getString("source")) { "live_item" -> BoostShowSource.LIVE_ITEM;"show_payload" -> BoostShowSource.SHOW_PAYLOAD;"episode" -> BoostShowSource.EPISODE;else -> BoostShowSource.STATION }) }
    val feed=c.optJSONObject("feed")?.let { BoostFeed(it.getString("key"),it.getString("url")) }
    return BoostContext(if(auto) BoostAction.AUTO else BoostAction.BOOST,c.getString("uuid"),show,c.stringOrNull("song_feed_title"),feed,c.doubleOrNull("position_seconds"))
}
private fun showJson(s:BoostShow?):Any? = s?.let { obj("title" to it.title,"source" to when(it.source) { BoostShowSource.LIVE_ITEM -> "live_item";BoostShowSource.SHOW_PAYLOAD -> "show_payload";BoostShowSource.STATION -> "station";BoostShowSource.EPISODE -> "episode" }) }
private fun trackJson(t:RelayTrackDisplay?):Any? = t?.let { obj("artist" to it.artist,"title" to it.title,"block" to it.value?.blockGuid,"song_line" to it.songLine) }
private fun destinationJson(d:RelayValueDestination):JSONObject {
    val (kind,address)=when(val k=d.kind) { is RelayDestinationKind.Node -> "node" to k.pubkey;is RelayDestinationKind.LightningAddress -> "lnaddress" to "${k.name}@${k.host}" }
    return obj("type" to kind,"address" to address,"name" to d.name,"split" to d.split,"fee" to d.fee,"customKey" to d.customKey,"customValue" to d.customValue)
}
private fun target(v:JSONObject):BoostOverrideTarget = if(v.getString("type")=="release") BoostOverrideTarget.Release(v.getString("feed_guid")) else BoostOverrideTarget.Station(v.getString("id"))
private fun targetJson(v:BoostOverrideTarget):JSONObject = when(v) { is BoostOverrideTarget.Release -> obj("type" to "release","feed_guid" to v.feedGuid);is BoostOverrideTarget.Station -> obj("type" to "station","id" to v.id) }
private fun amount(v:JSONObject):AutoBoostAmount = when(v.getString("type")) { "amount" -> AutoBoostAmount.Amount(v.getLong("sats"));"not_permitted" -> AutoBoostAmount.NotPermitted;else -> AutoBoostAmount.Never(target(v.getJSONObject("target"))) }
private fun amountJson(v:AutoBoostAmount):JSONObject = when(v) { is AutoBoostAmount.Amount -> obj("type" to "amount","sats" to v.sats);is AutoBoostAmount.NotPermitted -> obj("type" to "not_permitted");is AutoBoostAmount.Never -> obj("type" to "never","target" to targetJson(v.target)) }
private fun choice(v:JSONObject):BoostOverrideChoice = if(v.getString("type")=="amount") BoostOverrideChoice.Amount(v.getLong("sats")) else BoostOverrideChoice.Never
private fun choiceJson(v:BoostOverrideChoice):JSONObject = when(v) { is BoostOverrideChoice.Amount -> obj("type" to "amount","sats" to v.sats);is BoostOverrideChoice.Never -> obj("type" to "never") }
private fun override(v:JSONObject) = BoostOverride(target(v.getJSONObject("target")),v.getString("name"),choice(v.getJSONObject("choice")))
private fun overrideJson(v:BoostOverride) = obj("target" to targetJson(v.target),"name" to v.name,"choice" to choiceJson(v.choice))
private fun daily(v:JSONObject):DailyLimit = if(v.getString("type")=="no_limit") DailyLimit.NoLimit else DailyLimit.Sats(v.getLong("sats"))
private fun dailyJson(v:DailyLimit):JSONObject = when(v) { is DailyLimit.NoLimit -> obj("type" to "no_limit");is DailyLimit.Sats -> obj("type" to "sats","sats" to v.sats) }
private fun limit(v:JSONObject) = SpendingLimit(daily(v.getJSONObject("daily")),v.getLong("spent_sats"),v.getString("day"))
private fun limitJson(v:SpendingLimit) = obj("daily" to dailyJson(v.daily),"spent_sats" to v.spentSats,"day" to v.day)
private fun reason(v:JSONObject):BoostSkipReason = when(v.getString("type")) {
    "disabled" -> BoostSkipReason.Disabled;"out_of_scope" -> BoostSkipReason.OutOfScope;"no_track" -> BoostSkipReason.NoTrack;"no_payload" -> BoostSkipReason.NoPayload
    "already_paid" -> BoostSkipReason.AlreadyPaid;"song_paid_today" -> BoostSkipReason.SongPaidToday;"nothing_to_pay" -> BoostSkipReason.NothingToPay
    "never" -> BoostSkipReason.Never(target(v.getJSONObject("target")));"too_short" -> BoostSkipReason.TooShort(v.getLong("minimum_seconds"));else -> BoostSkipReason.OverDailyLimit(v.getLong("remaining_sats"))
}
private fun reasonJson(v:BoostSkipReason):JSONObject = when(v) {
    is BoostSkipReason.Disabled -> obj("type" to "disabled");is BoostSkipReason.OutOfScope -> obj("type" to "out_of_scope");is BoostSkipReason.NoTrack -> obj("type" to "no_track");is BoostSkipReason.NoPayload -> obj("type" to "no_payload")
    is BoostSkipReason.AlreadyPaid -> obj("type" to "already_paid");is BoostSkipReason.SongPaidToday -> obj("type" to "song_paid_today");is BoostSkipReason.NothingToPay -> obj("type" to "nothing_to_pay")
    is BoostSkipReason.Never -> obj("type" to "never","target" to targetJson(v.target));is BoostSkipReason.TooShort -> obj("type" to "too_short","minimum_seconds" to v.minimumSeconds);is BoostSkipReason.OverDailyLimit -> obj("type" to "over_daily_limit","remaining_sats" to v.remainingSats)
}
private fun partJson(v:BoostPart) = obj("destination" to destinationJson(v.destination),"msat" to v.msat,"sats" to wholeSats(v.msat.coerceAtLeast(0).toULong()).toLong())
private fun payloadJson(p:RelayValuePayload) = obj("title" to p.title,"event_guid" to p.eventGuid,"block_guid" to p.blockGuid,"feed_guid" to p.feedGuid,"item_guid" to p.itemGuid,"destinations" to p.destinations.map(::destinationJson),"podcast_name" to p.podcastName,"image" to p.image,"is_dead_block" to p.isDeadBlock,"is_payable" to p.isPayable)
private fun decisionJson(v:BoostDecision):JSONObject = when(v) { is BoostDecision.Skip -> obj("type" to "skip","reason" to reasonJson(v.reason));is BoostDecision.Pay -> obj("type" to "pay","block" to v.payload.blockGuid,"payload" to payloadJson(v.payload),"parts" to v.parts.map(::partJson)) }
private fun result(v:JSONObject) = BoostResult(v.getLong("paid_msat"),v.getLong("unknown_msat"),v.getLong("paid_parts"),v.getLong("unknown_parts"),v.getLong("total_parts"))
private fun moment(v:JSONObject) = PlayMoment(v.getString("play_id"),v.getString("item_id"),v.getDouble("played_seconds"),v.doubleOrNull("duration_seconds"))
private fun pairingCapacity():Int {
    val p=BoostPairing()
    val first=track(obj("artist" to "Artist","title" to "Song","value" to obj("eventGuid" to "event","blockGuid" to "capacity-0")))!!
    for(index in 0 until 32) {
        val v=payload(obj("title" to "Song","eventGuid" to "event","blockGuid" to "capacity-$index","value" to obj("destinations" to listOf(obj("type" to "lnaddress","address" to "artist@merchant.io","split" to 100)))))!!
        p.receive(v,null,null)
        if(p.payload(first)==null) return index
    }
    error("The capacity test exceeded its bound")
}
private fun lightningStep(e:JSONObject):Any? {
    val op=e.getString("op")
    val bytes=e.optJSONArray("body_bytes")?.let { a -> ByteArray(a.length()) { a.getInt(it).toByte() } } ?: e.optString("body", "").toByteArray()
    return try {
        when(op) {
            "keysend_url" -> lightningAddressKeysendUrl(e.getString("name"),e.getString("host"))
            "pay_request_url" -> lightningAddressPayRequestUrl(e.getString("name"),e.getString("host"))
            "bolt11_amount" -> bolt11AmountMsat(e.getString("invoice"))
            "comment" -> lightningAddressComment(boostSender(e.getJSONObject("sender")))
            "decode_keysend" -> { val v=lightningAddressDecodeKeysend(bytes);obj("pubkey" to v.pubkey,"records" to v.records.map { obj("tlv_type" to it.tlvType.toString(),"value" to it.value) }) }
            "decode_pay_request" -> { val v=lightningAddressDecodePayRequest(bytes);obj("callback" to v.callback,"min_sendable" to v.minSendable,"max_sendable" to v.maxSendable,"comment_allowed" to v.commentAllowed.toLong(),"accepts_payer_name" to v.acceptsPayerName) }
            "callback_url" -> lightningAddressCallbackUrl(lightningAddressDecodePayRequest(bytes),e.getLong("amount_msat"),e.getString("comment"),e.stringOrNull("payer_name"))
            else -> lightningAddressDecodeInvoice(bytes,e.getLong("amount_msat"))
        }
    } catch(error:LightningAddressException) {
        when(error) {
            is LightningAddressException.InvalidResponse -> obj("error" to "invalid_response")
            is LightningAddressException.NotPayRequest -> obj("error" to "not_pay_request")
            is LightningAddressException.InsecureCallback -> obj("error" to "insecure_callback")
            is LightningAddressException.AmountOutOfRange -> obj("error" to "amount_out_of_range")
            is LightningAddressException.InvoiceAmountMismatch -> obj("error" to "invoice_amount_mismatch")
            is LightningAddressException.NotKeysend -> obj("error" to "not_keysend")
            is LightningAddressException.ServiceException -> obj("error" to "service_error","reason" to error.reason)
        }
    }
}
private fun playValueJson(v:BoostPlayValue) = obj("payload" to v.payload?.blockGuid,"release" to targetJson(v.release),"release_name" to v.releaseName)
private class State {
    val trigger=BoostTrigger();val pairing=BoostPairing();val mark=AutoBoostHeartMark();var record=DailySongRecord();val values=BoostPlayValues()
    fun apply(e:JSONObject):Any? {
        val op=e.getString("op")
        return when(op) {
            "receive_text","selected_track","end_session","scope" -> {
                val c=when(op) {
                    "receive_text" -> trigger.receiveText(e.getString("text"),track(e.optJSONObject("track")),e.getDouble("time"))
                    "selected_track" -> trigger.selectedTrack(track(e.optJSONObject("track")),e.getDouble("time"))
                    "scope" -> { trigger.setStationsAndLiveItems(e.getBoolean("enabled"));null }
                    else -> { trigger.endSession();null }
                }
                obj("completed" to c?.let { obj("icy_text" to it.icyText,"track" to trackJson(it.track),"played_seconds" to it.playedSeconds,"in_scope" to it.inScope) },"running" to trigger.running()?.let { obj("id" to it.id,"track" to trackJson(it.track),"start_time" to it.startTime,"in_scope" to it.inScope) })
            }
            "running_seconds" -> boostRunningPlayedSeconds(trigger.running()!!,e.getDouble("time"))
            "receive","hear","position_jumped","position_lost","clear","pairing_read" -> {
                when(op) { "receive" -> pairing.receive(payload(e.getJSONObject("payload"))!!,e.doubleOrNull("audio_at"),e.doubleOrNull("live_at"));"hear" -> pairing.hear(e.getDouble("now"));"position_jumped" -> pairing.positionJumped();"position_lost" -> pairing.positionLost();"clear" -> pairing.clear() }
                val t=track(e.optJSONObject("track"))
                obj("next_audio_time" to pairing.nextAudioTime(),"dead" to pairing.deadBlockIsHeard(),"payload" to t?.let { pairing.payload(it)?.blockGuid },"manual" to t?.let { pairing.manualPayload(it,e.optBoolean("value_ended",false))?.blockGuid })
            }
            "song_payload" -> {
                val selectedTrack = track(e.getJSONObject("track"))!!
                val payload = pairing.songPayload(selectedTrack, e.optBoolean("value_ended", false))
                val song = playerSongFeed(null, payload)
                obj("block" to payload?.blockGuid, "song_feed" to song?.feedGuid)
            }
            "heart" -> {
                val a=amount(e.getJSONObject("amount"));val enabled=e.getBoolean("enabled");val value=e.boolOrNull("has_value");val p=e.getDouble("played");val t=e.getDouble("threshold")
                val h=autoBoostHeart(enabled,a,value,p,t,e.getBoolean("reduce_motion"), "en")
                obj("heart" to obj("fill" to h.fill,"amount" to h.amount,"accessibility_value" to h.accessibilityValue),"line" to autoBoostLineBefore(enabled,a,value,p,t, "en"))
            }
            "heart_none" -> obj("fill" to 0,"amount" to null,"accessibility_value" to null)
            "mark_record" -> { mark.record(e.getBoolean("failed"),e.stringOrNull("boosted"),e.stringOrNull("current"));mark.isShown() }
            "mark_play" -> { mark.playStarted(e.getString("id"));mark.isShown() }
            "mark_read" -> mark.isShown()
            "pv_start" -> values.start(e.getString("play"))
            "pv_read_feed" -> values.readFeed(e.getString("play"),e.getString("feed_guid"),e.getString("item_title"),
                e.optJSONObject("feed")?.let { PlayFeed(it.optString("title").takeUnless { _ -> it.isNull("title") },null,null,null) },payload(e.optJSONObject("payload")))
            "pv_read_library" -> values.readLibrary(e.getString("play"),e.getString("feed_guid"),e.getString("item_title"),
                e.optString("release_title").takeUnless { e.isNull("release_title") },payload(e.optJSONObject("payload")))
            "pv_read" -> {
                val play=e.getString("play")
                val manual=values.manualTarget(play,e.getString("title"),e.optString("artist").takeUnless { e.isNull("artist") })?.let {
                    it as ManualBoostTarget.OnDemand
                    obj("title" to it.title,"artist" to it.artist,"payload" to it.payload.blockGuid)
                }
                obj("value" to values.value(play)?.let(::playValueJson),"has_value" to values.hasValue(play),"manual" to manual)
            }
            "pv_moment" -> values.moment(e.getString("play"))
            "pv_end" -> values.end(e.getString("play"))?.let(::playValueJson) ?: JSONObject.NULL
            "result" -> {
                val r=result(e.getJSONObject("result"))
                obj("text" to boostStatusText(r,"en"),"retry" to boostRetryText(r,"en"),"failed" to boostResultFailed(r),"paid_sats" to wholeSats(r.paidMsat.coerceAtLeast(0).toULong()).toLong(),"unknown_sats" to wholeSats(r.unknownMsat.coerceAtLeast(0).toULong()).toLong(),"after" to autoBoostLineAfter(e.getString("title"),e.getLong("amount_sats"),strings(e.getJSONArray("recipients")),r, "en"))
            }
            "spent_sats" -> boostSpentSats(result(e.getJSONObject("result")))
            "skip_text" -> boostSkipText(reason(e.getJSONObject("reason")),"en")
            "skip_log_name" -> boostSkipLogName(reason(e.getJSONObject("reason")))
            "no_wallet" -> boostNoWalletText("en")
            "keysend_url","pay_request_url","decode_keysend","decode_pay_request","callback_url","decode_invoice","comment","bolt11_amount" -> lightningStep(e)
            "default_app_name" -> boostDefaultAppName()
            "payload_kind" -> {
                val p=payload(e.getJSONObject("payload"))!!
                val kind=when(relayPayloadKind(p)) { RelayPayloadKind.SONG -> "song";RelayPayloadKind.SHOW -> "show";RelayPayloadKind.OTHER -> "other" }
                obj("kind" to kind,"kept" to boostKeptShowTitle(e.stringOrNull("kept"),p))
            }
            "show" -> showJson(boostShow(e.stringOrNull("live_item_title"),e.stringOrNull("show_payload_title"),e.stringOrNull("station_name")))
            "record" -> {
                val pv=e.getJSONObject("payload");val partValue=e.getJSONObject("part");val d=partValue.getJSONObject("destination")
                val p=payload(pv)!!.copy(podcastName=pv.stringOrNull("podcastName"))
                val destination=p.destinations[0].copy(name=d.stringOrNull("name"),customKey=d.stringOrNull("customKey"),customValue=d.stringOrNull("customValue"))
                val part=BoostPart(destination,partValue.getLong("msat"))
                val sv=e.getJSONObject("sender");val cv=e.getJSONObject("context")
                val sender=boostSender(sv)
                val context=boostContext(cv,cv.getString("action")=="auto")
                val records=boostTlvRecords(part,p,e.getLong("total_sats"),sender,context)
                obj("json" to boostRecordJson(part,p,e.getLong("total_sats"),sender,context),"tlv_records" to records.map { obj("tlv_type" to it.tlvType.toString(),"value" to it.value) })
            }
            "split" -> {
                val ds=payload(e.getJSONObject("payload"))!!.destinations
                val shares=boostShares(e.getLong("amount_sats"),ds).map { obj("destination" to destinationJson(it.destination),"percent" to it.percent,"msat" to it.msat,"sats" to wholeSats(it.msat.coerceAtLeast(0).toULong()).toLong()) }
                obj("shares" to shares,"parts" to boostParts(e.getLong("amount_sats"),ds).map(::partJson))
            }
            "decide" -> decisionJson(boostDecide(e.getBoolean("enabled"),e.getLong("amount_sats"),track(e.optJSONObject("track")),pairing,strings(e.getJSONArray("paid_blocks")),limit(e.getJSONObject("limit")),e.getString("day"),e.getDouble("played"),e.getLong("minimum"),e.getBoolean("in_scope"),if(e.getBoolean("use_record")) record else null))
            "on_demand" -> decisionJson(boostDecideOnDemand(e.getBoolean("enabled"),amount(e.getJSONObject("amount")),payload(e.optJSONObject("payload")),strings(e.getJSONArray("paid_blocks")),limit(e.getJSONObject("limit")),e.getString("day"),moment(e.getJSONObject("moment")),e.getLong("minimum"),if(e.getBoolean("use_record")) record else null))
            "manual" -> {
                val t=e.optJSONObject("target")?.let { if(it.getString("type")=="station") ManualBoostTarget.Station(track(it.getJSONObject("track"))!!) else ManualBoostTarget.OnDemand(it.getString("title"),it.getString("artist"),payload(it.getJSONObject("payload"))!!) }
                decisionJson(boostDecideManual(e.getLong("amount_sats"),t,pairing))
            }
            "read_overrides" -> {
                val bytes = e.stringOrNull("body_hex")?.split(" ")?.map { it.toInt(16).toByte() }?.toByteArray() ?: e.getString("body").toByteArray(Charsets.UTF_8)
                val stored = boostReadOverrides(bytes)
                obj("overrides" to stored.overrides.map(::overrideJson),"rewrite" to stored.rewrite)
            }
            "write_overrides" -> boostWriteOverrides(e.getJSONArray("overrides").objects().map(::override))?.let { bytes ->
                obj("body" to bytes.toString(Charsets.UTF_8)).apply {
                    if(e.optBoolean("roundtrip")) {
                        val stored = boostReadOverrides(bytes)
                        put("read",obj("overrides" to stored.overrides.map(::overrideJson),"rewrite" to stored.rewrite))
                    }
                }
            }
            "override_amount" -> amountJson(boostOverrideAmount(e.getJSONArray("overrides").objects().map(::override),e.getBoolean("permitted"),e.optJSONObject("release")?.let(::target),e.optJSONObject("station")?.let(::target),e.getLong("default")))
            "set_override" -> boostSetOverride(e.getJSONArray("overrides").objects().map(::override),e.optJSONObject("choice")?.let(::choice),target(e.getJSONObject("target")),e.getString("name"))?.map(::overrideJson)
            "valid_overrides" -> boostValidOverrides(e.getJSONArray("overrides").objects().map(::override)).map(::overrideJson)
            "on_demand_target" -> targetJson(boostOnDemandTarget(e.getString("feed_guid")))
            "pairing_capacity" -> {
                val exported=boostPairingCapacity().toInt()
                check(exported==pairingCapacity()) { "boostPairingCapacity differs from the pairing list" }
                obj("capacity" to exported)
            }
            "constants" -> {
                val a=boostAmountRange();val d=dailyLimitConstants()
                obj("amount_range" to listOf(a.minimum,a.maximum),"custom_range" to listOf(d.minimum,d.maximum),"default" to dailyJson(d.defaultDailyLimit),"fallback" to d.fallbackDailySats,"choices" to d.choices,"capacity" to pairingCapacity())
            }
            "limit" -> {
                val l=limit(e.getJSONObject("limit"));val day=e.getString("day");val a=e.getLong("amount")
                obj("remaining" to spendingLimitRemaining(l,day),"permits" to spendingLimitPermits(l,a,day),"recording" to limitJson(spendingLimitRecording(l,a,day)))
            }
            "stored_limit" -> { val s=e.longOrNull("daily_sats");obj("stored" to storedDailySats(s),"limit" to limitJson(spendingLimitFromStored(s,e.getBoolean("off"),e.longOrNull("spent_sats"),e.stringOrNull("spent_day"),e.getString("today")))) }
            "day_key" -> dayKey(e.getInt("year"),e.getInt("month"),e.getInt("day"))
            "song_identity" -> dailySongIdentity(payload(e.getJSONObject("payload"))!!)
            "record_insert","record_read","record_roundtrip","record_contains" -> {
                when(op) { "record_insert" -> record.insert(e.getString("identity"),e.getString("day"));"record_read" -> record=DailySongRecord.read(e.getString("body").toByteArray());"record_roundtrip" -> record=DailySongRecord.read(record.write()) }
                obj("day" to record.day(),"json" to JSONObject(record.write().toString(Charsets.UTF_8)),"contains" to record.contains(e.getString("identity"),e.getString("day")))
            }
            else -> error("Unknown boost operation: $op")
        }
    }
}

private fun numberEditJson(edit:BoostNumberEdit):JSONObject = when(edit) {
    is BoostNumberEdit.Valid -> obj("valid" to edit.value)
    is BoostNumberEdit.Invalid -> obj("invalid" to edit.text)
}
private fun textEditJson(edit:BoostTextEdit):JSONObject = when(edit) {
    is BoostTextEdit.Valid -> obj("valid" to edit.value)
    is BoostTextEdit.Invalid -> obj("invalid" to edit.text)
}
private fun settingsStep(e:JSONObject):Any? = when(e.getString("op")) {
    "constants" -> {
        val c=boostSettingsConstants()
        check(c.defaultAppName==boostDefaultAppName())
        obj("default_amount_sats" to c.defaultAmountSats,"max_message_length" to c.maxMessageLength.toLong(),"max_name_length" to c.maxNameLength.toLong(),"default_app_name" to c.defaultAppName,"minimum_play_seconds_minimum" to c.minimumPlaySecondsMinimum,"minimum_play_seconds_maximum" to c.minimumPlaySecondsMaximum,"default_minimum_play_seconds" to c.defaultMinimumPlaySeconds,"default_enabled" to c.defaultEnabled,"default_stations_and_live_items" to c.defaultStationsAndLiveItems,"default_once_per_song_each_day" to c.defaultOncePerSongEachDay,"default_episodes_without_songs" to c.defaultEpisodesWithoutSongs)
    }
    "parse_amount" -> boostParseAmount(e.getString("text"))
    "parse_minimum_play_seconds" -> boostParseMinimumPlaySeconds(e.getString("text"))
    "edit_amount" -> numberEditJson(boostEditAmount(e.getString("text"),e.getLong("stored"), "en"))
    "edit_minimum_play_seconds" -> numberEditJson(boostEditMinimumPlaySeconds(e.getString("text"),e.getLong("stored"), "en"))
    "edit_daily_limit" -> numberEditJson(boostEditDailyLimit(e.getString("text"),e.getLong("stored"), "en"))
    "edit_message" -> textEditJson(boostEditMessage(e.getString("text"), "en"))
    "edit_sender_name" -> textEditJson(boostEditSenderName(e.getString("text"), "en"))
    "stored_amount_sats" -> boostStoredAmountSats(e.longOrNull("stored"))
    "stored_minimum_play_seconds" -> boostStoredMinimumPlaySeconds(e.longOrNull("stored"))
    "cut_message" -> boostCutMessage(e.getString("text"))
    "cut_name" -> boostCutName(e.getString("text"))
    else -> error("Unknown settings operation")
}

private fun payerRecords(v:JSONArray) = v.objects().map { NwcTlvRecord(it.getString("tlv_type").toULong(),it.getString("value")) }
private fun payerRecordsJson(v:List<NwcTlvRecord>) = v.map { obj("tlv_type" to it.tlvType.toString(),"value" to it.value) }
private fun payerFailure(v:JSONObject?):BoostFailure? = v?.let { when(it.getString("type")) {
    "wallet_error" -> BoostFailure.WalletError(it.getString("code"),it.getString("message"));"unsupported" -> BoostFailure.Unsupported;"invalid_response" -> BoostFailure.InvalidResponse;"not_sent" -> BoostFailure.NotSent;else -> BoostFailure.LightningAddress
} }
private fun payerFailureJson(v:BoostFailure):JSONObject = when(v) {
    is BoostFailure.WalletError -> obj("type" to "wallet_error","code" to v.code,"message" to v.message)
    is BoostFailure.Unsupported -> obj("type" to "unsupported");is BoostFailure.InvalidResponse -> obj("type" to "invalid_response");is BoostFailure.NotSent -> obj("type" to "not_sent");is BoostFailure.LightningAddress -> obj("type" to "lightning_address")
}
private fun payerRetry(v:JSONObject?):BoostRetryPayment? = v?.let {
    if(it.getString("type")=="keysend") BoostRetryPayment.Keysend(it.getString("pubkey"),it.getLong("amount_msat"),payerRecords(it.getJSONArray("tlv_records")))
    else BoostRetryPayment.LightningAddress(it.getString("name"),it.getString("host"),it.getLong("amount_msat"),it.getString("comment"),it.optJSONArray("tlv_records")?.let(::payerRecords),it.stringOrNull("payer_name"))
}
private fun payerRetryJson(v:BoostRetryPayment):JSONObject = when(v) {
    is BoostRetryPayment.Keysend -> obj("type" to "keysend","pubkey" to v.pubkey,"amount_msat" to v.amountMsat,"tlv_records" to payerRecordsJson(v.tlvRecords))
    is BoostRetryPayment.LightningAddress -> obj("type" to "lightning_address","name" to v.name,"host" to v.host,"amount_msat" to v.amountMsat,"comment" to v.comment,"tlv_records" to v.tlvRecords?.let(::payerRecordsJson),"payer_name" to v.payerName)
}
private fun payerPart(v:JSONObject) = BoostPartResult(v.stringOrNull("name"),if(v.getString("kind")=="keysend") BoostPartKind.KEYSEND else BoostPartKind.LIGHTNING_ADDRESS,v.getLong("msat"),when(v.getString("result")) { "confirmed" -> BoostPaymentResult.CONFIRMED;"unknown" -> BoostPaymentResult.UNKNOWN;else -> BoostPaymentResult.FAILED },payerFailure(v.optJSONObject("failure")),payerRetry(v.optJSONObject("retry")),v.getLong("attempts"),v.stringOrNull("path")?.let { if(it=="keysend") BoostPaymentPath.KEYSEND else BoostPaymentPath.INVOICE })
private fun payerPartJson(v:BoostPartResult) = obj("name" to v.name,"kind" to if(v.kind==BoostPartKind.KEYSEND) "keysend" else "lightning_address","msat" to v.msat,"result" to when(v.result) { BoostPaymentResult.CONFIRMED -> "confirmed";BoostPaymentResult.UNKNOWN -> "unknown";BoostPaymentResult.FAILED -> "failed" },"failure" to v.failure?.let(::payerFailureJson),"retry" to v.retry?.let(::payerRetryJson),"attempts" to v.attempts,"path" to v.path?.let { if(it==BoostPaymentPath.KEYSEND) "keysend" else "invoice" })
private fun payerOutcome(v:JSONObject):NwcPaymentOutcome = when(v.getString("type")) {
    "paid" -> NwcPaymentOutcome.Paid;"timeout" -> NwcPaymentOutcome.Timeout;"unsupported" -> NwcPaymentOutcome.Unsupported;"invalid_response" -> NwcPaymentOutcome.InvalidResponse;"not_sent" -> NwcPaymentOutcome.NotSent;else -> NwcPaymentOutcome.WalletError(v.getString("code"),v.getString("message"))
}
private fun payerStep(e:JSONObject):JSONObject {
    val payer=if(e.getString("op")=="pay") {
        val parts=e.getJSONArray("parts").objects().map { p ->
            val d=p.getJSONObject("destination")
            val destination=payload(obj("title" to "T","eventGuid" to "e","blockGuid" to "b","value" to obj("destinations" to listOf(d))))!!.destinations[0].copy(name=d.stringOrNull("name"),customKey=d.stringOrNull("customKey"),customValue=d.stringOrNull("customValue"))
            BoostPart(destination,p.getLong("msat"))
        }
        val s=e.getJSONObject("sender");val c=e.getJSONObject("context")
        BoostPayer.pay(parts,payload(e.getJSONObject("payload"))!!,e.getLong("total_sats"),boostSender(s),boostContext(c,c.getString("action")!="boost"))
    } else BoostPayer.retry(e.getJSONArray("parts").objects().map(::payerPart))
    var effect=payer.start();val requests=mutableListOf<String>();val calls=mutableListOf<List<JSONObject>>()
    repeat(100) {
        effect=when(val current=effect) {
            is BoostPayerEffect.Fetch -> {
                requests.add(current.url)
                val r=e.getJSONObject("responses").optJSONObject(current.url)
                payer.step(if(e.optString("interrupt_at")=="fetch") BoostPayerInput.WalletFailed else if(r!=null) BoostPayerInput.Fetched(r.getInt("status").toUShort(),r.getString("body").toByteArray()) else BoostPayerInput.FetchFailed)
            }
            is BoostPayerEffect.Pay -> {
                calls.add(current.payments.map { p -> when(p) {
                    is NwcRequest.PayKeysend -> obj("type" to "keysend","pubkey" to p.pubkey,"amount_msat" to p.amountMsat.toLong(),"tlv_records" to payerRecordsJson(p.tlvRecords))
                    is NwcRequest.PayInvoice -> obj("type" to "invoice","invoice" to p.invoice)
                    else -> error("Unexpected wallet request")
                } })
                val w=e.getJSONArray("wallet").opt(calls.size-1)
                payer.step(if(e.optString("interrupt_at")=="pay") BoostPayerInput.FetchFailed else if(w=="fails") BoostPayerInput.WalletFailed else BoostPayerInput.WalletAnswered((w as JSONArray).objects().map(::payerOutcome)))
            }
            is BoostPayerEffect.Finished -> {
                if(e.optBoolean("after_finished")) check(payer.step(BoostPayerInput.WalletFailed)==current)
                val s=boostResultSummary(current.parts)
                return obj("requests" to requests,"calls" to calls,"parts" to current.parts.map(::payerPartJson),"summary" to obj("paid_msat" to s.paidMsat,"unknown_msat" to s.unknownMsat,"paid_parts" to s.paidParts,"unknown_parts" to s.unknownParts,"total_parts" to s.totalParts))
            }
        }
    }
    error("Payer did not finish")
}

private fun historyEntry(v:JSONObject) = BoostHistoryEntry(v.getString("id"),v.getLong("date_seconds"),if(v.getString("kind")=="auto") BoostEntryKind.AUTO else BoostEntryKind.MANUAL,v.getString("title"),v.stringOrNull("artist"),v.getLong("amount_sats"),v.stringOrNull("message"),v.getJSONArray("parts").objects().map(::payerPart))
private fun historyEntryJson(v:BoostHistoryEntry) = obj("id" to v.id,"date_seconds" to v.dateSeconds,"kind" to if(v.kind==BoostEntryKind.AUTO) "auto" else "manual","title" to v.title,"artist" to v.artist,"amount_sats" to v.amountSats,"message" to v.message,"parts" to v.parts.map(::payerPartJson))
private fun historyReadJson(bytes:ByteArray):JSONObject { val v=boostReadHistory(bytes);return obj("entries" to v.entries.map(::historyEntryJson),"rewrite" to v.rewrite) }
private fun historyStep(e:JSONObject):Any? = when(e.getString("op")) {
    "read_history" -> historyReadJson(e.stringOrNull("body_hex")?.split(" ")?.map { it.toInt(16).toByte() }?.toByteArray() ?: e.getString("body").toByteArray())
    "write_history" -> boostWriteHistory(e.getJSONArray("entries").objects().map(::historyEntry))?.let { bytes -> obj("body" to bytes.toString(Charsets.UTF_8)).apply { if(e.optBoolean("roundtrip")) put("read",historyReadJson(bytes)) } }
    "add","update" -> { val entries=e.getJSONArray("entries").objects().map(::historyEntry);val entry=historyEntry(e.getJSONObject("entry"));val result=if(e.getString("op")=="add") boostHistoryAdd(entries,entry) else boostHistoryUpdate(entries,entry);if(e.getString("op")=="update") check(result==entries.take(200).map { if(it.id==entry.id) entry else it });result.map { it.id } }
    "merge" -> boostHistoryMerge(e.getJSONArray("session").objects().map(::historyEntry),e.getJSONArray("loaded").objects().map(::historyEntry)).map { it.id }
    "retry_spent" -> boostRetrySpentSats(e.getJSONArray("old").objects().map(::payerPart),e.getJSONArray("new").objects().map(::payerPart))
    "retryable" -> { val v=historyEntry(e.getJSONObject("entry"));obj("parts" to v.parts.map { boostPartIsRetryable(it) },"count" to boostEntryRetryableCount(v)) }
    "entry" -> { val v=historyEntry(e.getJSONObject("entry"));val result=when(boostEntryResult(v)) {BoostEntryResult.CONFIRMED -> "confirmed";BoostEntryResult.PARTLY_FAILED -> "partly_failed";BoostEntryResult.FAILED -> "failed";BoostEntryResult.NOT_KNOWN_YET -> "not_known_yet"};obj("result" to result,"confirmed_sats" to boostEntryConfirmedSats(v),"has_retryable_parts" to boostEntryHasRetryableParts(v),"retryable_sats" to boostEntryRetryableSats(v),"result_words" to boostHistoryResultWords(v, "en"),"result_line" to boostHistoryResultLine(v, "en")) }
    "part_texts" -> { val v=payerPart(e.getJSONObject("part"));obj("mark" to boostHistoryPartMark(v.result),"label" to boostHistoryPartLabel(v.result, "en"),"path" to boostHistoryPathText(v, "en"),"reason" to boostHistoryReasonText(v, "en")) }
    "marks" -> { check(boostHistoryCapacity()==200u);obj("confirmed" to boostHistoryEntryMark(BoostEntryResult.CONFIRMED),"partly_failed" to boostHistoryEntryMark(BoostEntryResult.PARTLY_FAILED),"failed" to boostHistoryEntryMark(BoostEntryResult.FAILED),"not_known_yet" to boostHistoryEntryMark(BoostEntryResult.NOT_KNOWN_YET)) }
    else -> error("Unknown history operation")
}

private fun specialNumber(v:Any):Double = if(v is String) when(v) { "NaN" -> Double.NaN;"∞" -> Double.POSITIVE_INFINITY;else -> Double.NEGATIVE_INFINITY } else (v as Number).toDouble()
private fun floatJson(v:Double):Any = when { v.isNaN() -> "NaN";v==Double.POSITIVE_INFINITY -> "∞";v==Double.NEGATIVE_INFINITY -> "-∞";else -> v }
private fun routeDestination(v:JSONObject):RelayValueDestination {
    val address=v.getString("address")
    val kind=if(v.getString("type")=="node") RelayDestinationKind.Node(address) else address.split("@",limit=2).let { RelayDestinationKind.LightningAddress(it[0],it[1]) }
    return RelayValueDestination(kind,v.stringOrNull("name"),specialNumber(v.get("split")),v.getBoolean("fee"),v.stringOrNull("customKey"),v.stringOrNull("customValue"))
}
private fun routeShare(v:JSONObject) = BoostShare(routeDestination(v.getJSONObject("destination")),specialNumber(v.get("percent")),v.getLong("msat"))
private fun shareJson(s:BoostShare) = obj("destination" to destinationJson(s.destination),"percent" to floatJson(s.percent),"msat" to s.msat)
private fun routeRowJson(r:BoostRouteRow) = obj("share" to shareJson(r.share),"name" to r.name,"full_address" to r.fullAddress,"short_address" to r.shortAddress,"type_text" to r.typeText,"shares_text" to r.sharesText,"fee" to r.fee,"fraction" to floatJson(r.fraction),"percentage_text" to r.percentageText,"sats_text" to r.satsText,"fee_text" to r.feeText)
private fun routesStep(e:JSONObject):Any {
    val r=boostRoutes(e.getJSONArray("shares").objects().map(::routeShare), "en")
    return obj("groups" to r.groups.map { obj("title" to it.title,"empty_text" to it.emptyText,"rows" to it.rows.map(::routeRowJson)) },"segments" to r.segments.map { obj("name" to it.name,"rows" to it.rows.map(::routeRowJson),"is_other" to it.isOther,"fraction" to floatJson(it.fraction),"fee" to it.fee) },"names_line" to r.namesLine,"accessibility_name" to r.accessibilityName)
}
// The table stores each expected row in one location. Each list compares each row field.
private fun routesExpected(e:JSONObject,expected:JSONObject):JSONObject {
    val shares=e.getJSONArray("shares")
    val rows=expected.getJSONArray("rows").objects().map { r -> JSONObject(r.toString()).apply { put("share",shares.getJSONObject(r.getInt("share"))) } }
    return JSONObject(expected.toString()).apply {
        remove("rows")
        for(list in listOf("groups","segments")) {
            for(item in getJSONArray(list).objects()) {
                val ids=item.getJSONArray("rows")
                item.put("rows",JSONArray((0 until ids.length()).map { rows[ids.getInt(it)] }))
            }
        }
    }
}
private fun sheetStep(e:JSONObject):Any? = when(e.getString("op")) {
    "routing_fee" -> { val d=routeDestination(e.getJSONObject("destination"));val a=e.getJSONArray("msats");boostRoutingFeeSats((0 until a.length()).map { BoostPart(d,a.getLong(it)) }) }
    "preview","estimate" -> {
        val p=boostManualPreview(e.getLong("amount_sats"),e.getJSONArray("destinations").objects().map(::routeDestination))
        if(e.getString("op")=="estimate") boostRoutingFeeEstimate(p, "en") else obj("shares" to p.shares.map(::shareJson),"routing_fee_sats" to p.routingFeeSats)
    }
    "send_button" -> boostSendButton(boostManualPreview(e.getLong("amount_sats"), emptyList()), "en")
    "payments_footer" -> {
        val t=track(e.optJSONObject("track"))?.let { ManualBoostTarget.Station(it) } ?: ManualBoostTarget.OnDemand(e.getString("title"),"",payload(e.getJSONObject("payload"))!!)
        boostPaymentsFooter(t,boostManualPreview(e.getLong("amount_sats"), emptyList()), "en")
    }
    "auto_boost_settings_value" -> boostAutoBoostSettingsValue(e.getBoolean("enabled"),e.getLong("amount_sats"), "en")
    "override_title" -> boostOverrideTitle(target(e.getJSONObject("target")), "en")
    "override_value" -> boostOverrideValue(e.optJSONObject("choice")?.let(::choice), "en")
    "auto_boost_footer" -> boostAutoBoostFooter("en")
    "history_footer" -> boostHistoryFooter("en")
    "amount_range_text" -> boostAmountRangeText("en")
    "sats_label" -> boostSatsLabel(e.getLong("msat"), "en")
    "count_text" -> boostCountText(e.getLong("count"),CountUnit.valueOf(e.getString("unit").uppercase()),"en")
    else -> error("Unknown sheet operation")
}

private fun trackValueStep(e:JSONObject):Any? {
    if (e.getString("op") == "permitted") {
        val group = if (e.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC
        val feed = e.getString("feed_guid")
        val medium = e.stringOrNull("private_medium")
        val songs = e.boolOrNull("has_songs")
        val withoutSongs = e.getBoolean("episodes_without_songs")
        return e.boolOrNull("is_known_song")?.let {
            boostOnDemandPermitted(feed, group, medium, songs, withoutSongs, it)
        } ?: boostOnDemandPermitted(feed, group, medium, songs, withoutSongs)
    }
    if(e.getString("op")=="url") return boostTrackValueUrl(e.getString("base"),e.getString("feed_guid"),e.getString("track_guid"),if(e.optString("group")=="podcast") MediumGroup.PODCAST else MediumGroup.MUSIC)
    val v=boostReadTrackValue(e.getString("bytes").toByteArray(Charsets.UTF_8),e.getString("play_id")) ?: return null
    val p=v.play
    return obj("play" to obj("title" to p.title,"feed_guid" to p.feedGuid,"item_guid" to p.itemGuid,"feed_title" to p.feedTitle,"play_id" to p.playId,"destinations" to JSONArray(p.destinations.map(::destinationJson))),
        "payload" to v.payload?.let(::payloadJson),"has_value" to v.hasValue,"has_songs" to v.hasSongs)
}
fun main(args:Array<String>) {
    episodeSongCases(args[0])
    for(subject in listOf("trigger","heart","split","plan","override","limit","song-record","pairing","status-text","record","lightning-address","settings","payer","history","routes","sheet","track-value","play-values")) {
        val cases=JSONObject(File(args[0],"$subject-cases.json").readText()).getJSONArray("cases").objects()
        for(c in cases) {
            val state=State()
            for((i,step) in c.getJSONArray("steps").objects().withIndex()) {
                val event=step.getJSONObject("event")
                val actual=if(subject=="track-value") trackValueStep(event) else if(subject=="routes") routesStep(event) else if(subject=="sheet") sheetStep(event) else if(subject=="history") historyStep(event) else if(subject=="payer") payerStep(event) else if(subject=="settings") settingsStep(event) else state.apply(event);val expected=if(subject=="routes") routesExpected(event,step.getJSONObject("expected")) else step.get("expected")
                check(equal(actual,expected)) { "$subject ${c.getString("name")} step $i: actual $actual, expected $expected" }
            }
        }
        println("Kotlin boost: ${cases.size} cases of $subject passed")
    }
}

private fun episodeSongResponse(event: JSONObject): ByteArray {
    fun track(input: Any?): Any? {
        if (input !is JSONObject) return input
        return JSONObject(input.toString()).apply {
            if (!has("explicit")) put("explicit", false)
            if (!has("created_at")) put("created_at", 0)
            if (!has("updated_at")) put("updated_at", 0)
        }
    }
    event.stringOrNull("raw")?.let { return it.toByteArray() }
    val batch = event.optJSONArray("batch")
    val body = if (batch != null) {
        val rows = (0 until batch.length()).map {
            val row = batch.getJSONArray(it)
            obj("feed_guid" to row.get(0), "track_guid" to row.get(1), "track" to track(row.opt(2)), "superseded_by" to row.opt(3))
        }
        obj("data" to JSONArray(rows), "pagination" to obj("has_more" to false), "meta" to obj("api_version" to "v1", "node_pubkey" to "node"))
    } else if (event.has("body")) {
        event.get("body")
    } else {
        obj("data" to track(event.opt("track")), "superseded_by" to event.opt("superseded_by"))
    }
    return body.toString().toByteArray()
}

private fun episodeBoostStep(songs: EpisodeSongs, event: JSONObject): Any {
    return when (val boost = songs.boost(event.getDouble("position"), "play", event.optString("language", "en"))) {
        is EpisodeBoost.Reading -> "reading"
        is EpisodeBoost.Failed -> "failed"
        is EpisodeBoost.Ready -> {
            val target = boost.target as? ManualBoostTarget.OnDemand ?: return obj("title" to null, "note" to boost.note)
            val payload = target.payload
            val amount = event.optLong("amount_sats", 1_000)
            val preview = boostManualPreview(amount, payload.destinations, payload.episodePart)
            if (event.getString("op") == "boost_preview") {
                val language = event.optString("language", "en")
                check(preview.unpaidSats + preview.sentSats == preview.amountSats)
                return obj("amount_sats" to preview.amountSats, "unpaid_sats" to preview.unpaidSats,
                    "sent_sats" to preview.sentSats, "unpaid_part" to boostUnpaidPart(preview, language),
                    "send_button" to boostSendButton(preview, language),
                    "payments_footer" to boostPaymentsFooter(target, preview, language))
            }
            val shares = boostShares(amount, payload.destinations, payload.episodePart)
            check(preview.shares == shares)
            val parts = (boostDecideManual(amount, target, BoostPairing()) as BoostDecision.Pay).parts
            check(parts == boostParts(amount, payload.destinations, payload.episodePart))
            val moment = PlayMoment(payload.eventGuid, "episode", 10.0, 10.0)
            val limit = SpendingLimit(DailyLimit.NoLimit, 0, "day")
            val automatic = boostDecideOnDemand(true, AutoBoostAmount.Amount(amount), payload, emptyList(), limit, "day", moment, 0, null)
            check(parts == (automatic as BoostDecision.Pay).parts)
            val context = BoostContext(BoostAction.BOOST, "uuid", boost.show, null, null, null)
            val sender = BoostSender(null, null, "Rainbrook", null)
            val record = JSONObject(boostRecordJson(parts[0], payload, amount, sender, context))
            obj("title" to payload.title, "note" to boost.note,
                "shares" to shares.map { listOf(it.destination.name, it.percent, it.msat) },
                "parts" to parts.map { it.msat }, "fee" to preview.routingFeeSats,
                "record" to listOf("episode", "podcast", "guid", "episode_guid").map { record.opt(it) })
        }
    }
}

private fun episodeSongStep(songs: EpisodeSongs, event: JSONObject): Any? {
    val now = event.optLong("now_ms", 0).toULong()
    fun request() = event.getLong("request").toULong()
    fun position() = event.getDouble("position")
    val language = event.optString("language", "en")
    val duration = if (event.has("duration")) event.getDouble("duration") else null
    val input = when (event.getString("op")) {
        "options" -> {
            val capabilities = if (event.getBoolean("track_batch")) listOf("track_batch") else emptyList()
            EpisodeSongsEvent.NodeOptions(nodeOptions(200u, obj("capabilities" to JSONArray(capabilities)).toString().toByteArray()))
        }
        "open" -> EpisodeSongsEvent.Open
        "position" -> EpisodeSongsEvent.Position(position())
        "sheet" -> EpisodeSongsEvent.SheetOpened(position())
        "response" -> EpisodeSongsEvent.Response(request(), event.getInt("status").toUShort(), event.stringOrNull("retry_after"), episodeSongResponse(event), now)
        "network_failed" -> EpisodeSongsEvent.NetworkFailed(request())
        "clock" -> EpisodeSongsEvent.Clock(now)
        "resume" -> EpisodeSongsEvent.AppResumed(now)
        "pause" -> EpisodeSongsEvent.AppPaused
        "songs" -> return songs.songs(language).map { listOf(it.split.toLong(), it.start, it.state.name.lowercase(), it.title, it.artist, it.imageUrl, it.isTitleUnknown) }
        "ranges" -> return songs.ranges().map { obj("split" to it.split.toLong(), "start" to it.start, "end" to it.end) }
        "transport" -> return listOf(songs.previous(position()), songs.next(position(), duration))
        "current" -> return listOf(songs.currentIndex(position())?.toLong(), songs.buttonText(position(), language))
        "marks" -> return songs.marks(duration)
        "shown" -> return songs.shownSong(position())?.let { listOf(it.title, it.artist, it.imageUrl) }
        "boost", "boost_preview" -> return episodeBoostStep(songs, event)
        "song_payment" -> return when (val payment = songs.songPayment(event.getLong("split").toUInt(), "visit")) {
            is EpisodeSongPayment.Reading -> "reading"
            is EpisodeSongPayment.Unknown -> "unknown"
            is EpisodeSongPayment.Failed -> "failed"
            is EpisodeSongPayment.Known -> obj("state" to "known", "title" to payment.payload.title,
                "event_guid" to payment.payload.eventGuid, "block_guid" to payment.payload.blockGuid,
                "show" to showJson(payment.show), "song_percentage" to payment.payload.episodePart!!.songPercentage)
        }
        else -> error("Unknown episode song operation")
    }
    return songs.update(input).map {
        when (it) {
            is ListEffect.Send -> {
                val body = it.body?.let(::JSONObject)
                val fields = if (event.optBoolean("batch_summary")) {
                    val tracks = body!!.getJSONArray("tracks")
                    listOf(tracks.length(), tracks.get(0), tracks.get(tracks.length() - 1))
                } else body
                obj("request" to it.request.toLong(), "url" to it.url, "body" to fields)
            }
            is ListEffect.WakeAt -> obj("wake_at" to it.atMs.toLong())
        }
    }
}

private fun episodeSongCases(root: String) {
    val cases = JSONObject(File(root, "episode-songs-cases.json").readText()).getJSONArray("cases").objects()
    for (case in cases) {
        check(case.getString("owner").isNotEmpty())
        val value = boostReadTrackValue(obj("data" to case.getJSONObject("episode")).toString().toByteArray(), "play")!!
        value.splits += (0 until case.optInt("extra_songs")).map {
            EpisodeSplit(it.toDouble(), null, 100.0, EpisodeSplitTarget.Remote("album", "song-$it"))
        }
        val songs = newEpisodeSongs("https://node.example", value)
        for ((index, step) in case.getJSONArray("steps").objects().withIndex()) {
            val actual = songs?.let { episodeSongStep(it, step.getJSONObject("event")) }
            val expected = step.get("expected")
            check(equal(actual, expected)) { "${case.getString("name")} step $index: actual $actual, expected $expected" }
        }
    }
    println("Kotlin boost: ${cases.size} cases of episode-songs passed")
}
