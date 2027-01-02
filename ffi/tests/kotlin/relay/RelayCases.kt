// Runs the shared relay cases through the Kotlin binding (musicindex ADR 0117 R-CORE-5).
package musicindex.ffi.kotlin.relay

import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun obj(vararg pairs: Pair<String, Any?>): JSONObject = JSONObject().apply {
    pairs.forEach { (key, value) -> put(key, value ?: JSONObject.NULL) }
}
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONObject.text(key: String) = getString(key)
private fun JSONObject.optional(key: String): String? = if (isNull(key)) null else getString(key)
private fun JSONObject.token() = optLong("token", 0).toULong()
private fun JSONObject.bytes() = text("body").toByteArray(Charsets.UTF_8)
private fun liveSource(value: LiveSource) = when (value) {
    LiveSource.RELAY -> "relay"
    LiveSource.SOCKET_IO -> "socket_io"
}
private fun liveEvent(value: LiveItemEvent?): Any = value?.let {
    val e = it.event
    obj("source" to it.source?.let(::liveSource), "event" to obj(
        "origin" to e.origin, "event_id" to e.eventId,
        "form" to when (e.form) { RelayEventForm.LIVE_ITEMS -> "live_items"; RelayEventForm.EVENT_QUERY -> "event_query"; RelayEventForm.SERVER -> "server" },
        "display_url" to e.displayUrl, "display_events_url" to e.displayEventsUrl,
        "metadata_url" to e.metadataUrl, "value_events_url" to e.valueEventsUrl,
        "socket_io_polling_url" to e.socketIoPollingUrl))
} ?: JSONObject.NULL
private fun readLiveEvent(value: Any?): LiveItemEvent? {
    val v = value as? JSONObject ?: return null
    val e = v.getJSONObject("event")
    return LiveItemEvent(RelayEvent(e.text("origin"), e.text("event_id"),
        when (e.text("form")) { "live_items" -> RelayEventForm.LIVE_ITEMS; "server" -> RelayEventForm.SERVER; else -> RelayEventForm.EVENT_QUERY },
        e.text("display_url"), e.text("display_events_url"), e.text("metadata_url"), e.text("value_events_url"),
        e.text("socket_io_polling_url")), v.optional("source")?.let { if (it == "relay") LiveSource.RELAY else LiveSource.SOCKET_IO })
}
private fun liveDocumentFromCase(d: JSONObject) = LiveItemDocument(d.text("event_id"), d.text("metadata_url"),
    d.text("remote_value_url"), d.text("events_url"), d.text("socket_io_url"),
    d.optional("display_url"), d.optional("display_events_url"))
private fun liveBody(c: JSONObject): ByteArray? = if (!c.isNull("body")) c.bytes() else if (c.isNull("body_bytes")) null else
    c.getJSONArray("body_bytes").let { bytes -> ByteArray(bytes.length()) { bytes.getInt(it).toByte() } }
private fun json(value: Any?): Any? = when (value) {
    is JSONObject -> value.keySet().associateWith { json(value.get(it)) }
    is JSONArray -> (0 until value.length()).map { json(value.get(it)) }
    is Number -> value.toDouble()
    JSONObject.NULL -> null
    else -> value
}
private fun same(actual: Any?, expected: Any?) = json(actual) == json(expected)
private fun status(value: RelayStatus): Any = when (value) {
    RelayStatus.Connecting -> "connecting"
    RelayStatus.Live -> "live"
    is RelayStatus.Waiting -> obj("waiting" to value.seconds.toLong())
    is RelayStatus.Stopped -> obj("stopped" to when (value.value) {
        RelayStopReason.REQUESTED -> "requested"
        RelayStopReason.NOT_FOUND -> "not_found"
        RelayStopReason.NOT_RESERVED -> "not_reserved"
    })
}
private fun readStatus(value: Any): RelayStatus = when (value) {
    "live" -> RelayStatus.Live
    "connecting" -> RelayStatus.Connecting
    is JSONObject -> if (value.has("waiting")) RelayStatus.Waiting(value.getLong("waiting").toUInt()) else
        RelayStatus.Stopped(when (value.text("stopped")) {
            "requested" -> RelayStopReason.REQUESTED
            "not_found" -> RelayStopReason.NOT_FOUND
            "not_reserved" -> RelayStopReason.NOT_RESERVED
            else -> error("Unknown stop reason")
        })
    else -> error("Unknown status")
}
private fun event(value: RelayServerSentEvent) = obj("event" to value.event, "id" to value.id, "data" to value.data)
private fun update(value: RelayUpdate): JSONObject = when (value) {
    is RelayUpdate.Snapshot -> obj("snapshot" to value.value.toString(Charsets.UTF_8))
    is RelayUpdate.Event -> obj("event" to event(value.value))
    is RelayUpdate.Replay -> obj("replay" to event(value.value))
    is RelayUpdate.Status -> obj("status" to status(value.value))
}
private fun destination(value: RelayValueDestination) = obj(
    "kind" to when (val kind = value.kind) {
        is RelayDestinationKind.Node -> obj("node" to kind.pubkey)
        is RelayDestinationKind.LightningAddress -> obj("lnaddress" to obj("name" to kind.name, "host" to kind.host))
    },
    "name" to value.name, "split" to value.split, "fee" to value.fee,
    "custom_key" to value.customKey, "custom_value" to value.customValue,
)
private fun payload(value: RelayValuePayload?): Any = value?.let { p -> obj(
    "title" to p.title, "event_guid" to p.eventGuid, "block_guid" to p.blockGuid,
    "feed_guid" to p.feedGuid, "item_guid" to p.itemGuid, "podcast_name" to p.podcastName,
    "image" to p.image, "is_dead_block" to p.isDeadBlock, "is_payable" to p.isPayable,
    "destinations" to JSONArray(p.destinations.map(::destination)),
).also { result -> p.group?.let { result.put("group", it) } } } ?: JSONObject.NULL
private fun streamInput(v: JSONObject): RelayEventStreamInput = when (v.text("type")) {
    "start" -> RelayEventStreamInput.Start
    "stop" -> RelayEventStreamInput.Stop
    "network_changed" -> RelayEventStreamInput.NetworkChanged
    "snapshot_response" -> RelayEventStreamInput.SnapshotResponse(v.token(), v.getInt("status").toUShort(), v.bytes())
    "snapshot_failed" -> RelayEventStreamInput.SnapshotFailed(v.token())
    "stream_response" -> RelayEventStreamInput.StreamResponse(v.token(), v.getInt("status").toUShort())
    "stream_failed" -> RelayEventStreamInput.StreamFailed(v.token())
    "stream_ended" -> RelayEventStreamInput.StreamEnded(v.token())
    "timer_fired" -> RelayEventStreamInput.TimerFired(v.token())
    "line" -> RelayEventStreamInput.Line(v.token(), v.text("line"))
    else -> error("Unknown stream input")
}
private fun socketInput(v: JSONObject): RelaySocketIoInput = when (v.text("type")) {
    "start" -> RelaySocketIoInput.Start
    "stop" -> RelaySocketIoInput.Stop
    "network_changed" -> RelaySocketIoInput.NetworkChanged
    "http_response" -> RelaySocketIoInput.HttpResponse(v.token(), v.getInt("status").toUShort(), v.bytes())
    "http_failed" -> RelaySocketIoInput.HttpFailed(v.token())
    "timer_fired" -> RelaySocketIoInput.TimerFired(v.token())
    else -> error("Unknown socket input")
}
private fun command(value: RelayEventStreamCommand): JSONObject = when (value) {
    is RelayEventStreamCommand.FetchSnapshot -> obj("fetch_snapshot" to obj("token" to value.token.toLong(), "url" to value.url))
    is RelayEventStreamCommand.OpenStream -> obj("open_stream" to obj("token" to value.token.toLong(), "url" to value.url, "last_event_id" to value.lastEventId))
    is RelayEventStreamCommand.StartTimer -> obj("start_timer" to obj("token" to value.token.toLong(), "seconds" to value.seconds.toLong()))
    is RelayEventStreamCommand.Cancel -> obj("cancel" to value.token.toLong())
    is RelayEventStreamCommand.Update -> obj("update" to update(value.value))
}
private fun command(value: RelaySocketIoCommand): JSONObject = when (value) {
    is RelaySocketIoCommand.Get -> obj("get" to obj("token" to value.token.toLong(), "url" to value.url, "timeout_seconds" to value.timeoutSeconds))
    is RelaySocketIoCommand.Post -> obj("post" to obj("token" to value.token.toLong(), "url" to value.url,
        "body" to value.body.toString(Charsets.UTF_8), "timeout_seconds" to value.timeoutSeconds))
    is RelaySocketIoCommand.StartTimer -> obj("start_timer" to obj("token" to value.token.toLong(), "seconds" to value.seconds.toLong()))
    is RelaySocketIoCommand.Cancel -> obj("cancel" to value.token.toLong())
    is RelaySocketIoCommand.Update -> obj("update" to update(value.value))
}
private fun display(value: RelayTrackDisplay?): Any = value?.let { t -> obj(
    "artist" to t.artist, "title" to t.title,
    "artwork" to when (val a = t.artwork) {
        is RelayArtwork.Relay -> obj("relay" to obj("sha256" to a.sha256, "mime" to a.mime))
        is RelayArtwork.Url -> obj("url" to a.url)
        null -> null
    },
    "value" to t.value?.let { obj("event_guid" to it.eventGuid, "block_guid" to it.blockGuid) },
    "album" to t.album, "song_line" to t.songLine, "play_id" to t.playId,
    "funding" to JSONArray(t.funding.map { obj("url" to it.url, "label" to it.label, "shown_text" to it.shownText) }),
    "pub_date" to t.pubDate?.let { obj("year" to it.year.toLong(), "month" to it.month.toLong(), "day" to it.day.toLong()) },
) } ?: JSONObject.NULL
private fun apply(section: String, c: JSONObject): Any = when (section) {
    "support_links" -> relaySupportLink(c.text("url"), if (c.isNull("label")) null else c.getString("label"))
        ?.let { obj("url" to it.url, "label" to it.label, "shown_text" to it.shownText) } ?: JSONObject.NULL
    "tracks" -> try { display(decodeTrackDisplay(c.bytes())) } catch (_: RelayException.InvalidPayload) { "invalid" }
    "kinds" -> when (decodeTrackDisplay(c.bytes())!!.kind) {
        SpokenPartKind.TALK -> "talk"
        SpokenPartKind.LIVE_SET -> "live_set"
        null -> JSONObject.NULL
    }
    "remote_tracks" -> display(remoteValueTrack(c.bytes()))
    "block_types" -> relayBlockType(c.bytes())?.name?.lowercase() ?: JSONObject.NULL
    "selected_keys" -> {
        val track = decodeTrackDisplay(c.getJSONObject("track").toString().toByteArray())!!
        val type = relayBlockType(obj("type" to c.text("block_type")).toString().toByteArray())!!
        val v = c.getJSONObject("selection")
        relaySongKey(track, type, RelayBlockSelection(v.getBoolean("music"),v.getBoolean("chapter"),v.getBoolean("podcast"),v.getBoolean("other")))
    }
    "default_selection" -> RelayBlockSelection().let {
        obj("music" to it.music, "chapter" to it.chapter, "podcast" to it.podcast, "other" to it.other)
    }
    "delays" -> displayDelayMilliseconds(when (val v = c.get("buffered_ahead")) {
        is Number -> v.toDouble()
        "NaN" -> Double.NaN
        "Infinity" -> Double.POSITIVE_INFINITY
        else -> error("Invalid delay")
    }).toLong()

    "addresses" -> try {
        val e = parseRelayEvent(c.text("uri"))
        obj("origin" to e.origin, "event_id" to e.eventId,
            "form" to when (e.form) { RelayEventForm.LIVE_ITEMS -> "live_items"; RelayEventForm.EVENT_QUERY -> "event_query"; RelayEventForm.SERVER -> "server" },
            "display_url" to e.displayUrl, "display_events_url" to e.displayEventsUrl,
            "metadata_url" to e.metadataUrl, "value_events_url" to e.valueEventsUrl,
            "socket_io_polling_url" to e.socketIoPollingUrl, "artwork_url" to (relayArtworkUrl(e, c.text("sha256")) ?: JSONObject.NULL))
    } catch (e: RelayParseException) {
        obj("error" to when (e) {
            is RelayParseException.Scheme -> "Scheme"
            is RelayParseException.Path -> "Path"
            is RelayParseException.EventId -> "EventId"
        })
    }
    "artwork" -> relayArtworkUrl(parseRelayEvent(c.text("uri")).copy(origin = c.text("origin")), c.text("sha256")) ?: JSONObject.NULL
    "changes" -> {
        val change = relayEventChange(c.optional("current")?.let(::parseRelayEvent), c.optional("new")?.let(::parseRelayEvent),
            c.getBoolean("playback_active"), c.getBoolean("client_exists"))
        obj("clears_relay" to change.clearsRelay, "starts_client" to change.startsClient)
    }
    "live", "metadata" -> try {
        payload(if (section == "live") decodeLiveValue(c.bytes()) else decodeMetadataSnapshot(c.bytes()))
    } catch (e: RelayException.InvalidPayload) { obj("error" to "invalid") }
    "on_demand" -> {
        val routes = c.getJSONArray("routes").objects().mapNotNull { r -> payableDestination(RelayRoute(
            kind = r.text("type"), address = r.text("address"), name = r.optional("name"),
            split = if (r.isNull("split")) null else (r.get("split") as? Number)?.toDouble(),
            fee = r.optBoolean("fee", false), customKey = r.optional("custom_key"), customValue = r.optional("custom_value"),
        )) }
        payload(onDemandPayload(RelayTrackPlay(c.text("title"), c.text("feed_guid"), c.text("item_guid"),
            c.optional("feed_title"), c.text("play_id"), routes)))
    }
    "keys" -> SocketIoSongKeys().use { keys ->
        val steps = c.getJSONArray("steps").objects()
        check(steps.isNotEmpty()) { "The steps are empty" }
        JSONArray(steps.map { step -> when (step.text("type")) {
            "status" -> { keys.status(readStatus(step.get("status"))); JSONObject.NULL }
            "repeated_state" -> { keys.repeatedState(); JSONObject.NULL }
            "new_session" -> { keys.newSession(); JSONObject.NULL }
            "reset" -> { keys.reset(); JSONObject.NULL }
            "key" -> when (val action = keys.key(step.text("key"))) {
                RelaySongKeyAction.None -> "none"
                is RelaySongKeyAction.Give -> obj("give" to action.value)
                is RelaySongKeyAction.Restart -> obj("restart" to action.value)
            }
            else -> error("Unknown song key input")
        } })
    }
    "value_plans" -> JSONArray(planLiveValues(c.getJSONArray("values").objects().map { LiveValueTag(it.text("uri"), it.text("protocol")) }).map { plan -> when (plan) {
        is LiveValuePlan.Document -> obj("url" to plan.url)
        is LiveValuePlan.Event -> obj("event" to liveEvent(plan.event))
    } })
    "rotations" -> LiveValueRotation(c.getInt("value_count").toUInt()).use { rotation ->
        check(rotation.current() == if (c.getInt("value_count") > 0) 0u else null)
        JSONArray(c.getJSONArray("steps").objects().map { step ->
            val input = when (step.text("input")) {
                "connected" -> LiveValueInput.CONNECTED
                "connection_failed" -> LiveValueInput.CONNECTION_FAILED
                "ended" -> LiveValueInput.ENDED
                else -> error("Unknown rotation input")
            }
            val change = rotation.step(input)
            check(rotation.current() == change.current)
            obj("current" to change.current?.toLong(), "changed" to change.changed, "waitSeconds" to change.waitSeconds.toLong())
        })
    }
    "plans" -> when (val plan = planLiveItem(c.getJSONArray("values").objects().map { LiveValueTag(it.text("uri"), it.text("protocol")) })) {
        LiveItemPlan.None -> JSONObject.NULL
        is LiveItemPlan.Event -> obj("event" to liveEvent(plan.value))
        is LiveItemPlan.Document -> obj("url" to plan.url, "fallback" to liveEvent(plan.fallback))
    }
    "events" -> liveEvent(liveItemEvent(liveDocumentFromCase(c.getJSONObject("document"))))
    "resolves" -> liveEvent(resolveLiveItemDocument(c.getInt("status").toUShort(), liveBody(c)!!,
        c.text("document_url"), readLiveEvent(c.opt("fallback"))))
    "reads" -> when (val result = readLiveDocument(c.getInt("status").toUShort(), liveBody(c)!!, c.text("document_url"))) {
        is LiveDocumentResult.Event -> obj("event" to liveEvent(result.event))
        LiveDocumentResult.NoEvent -> "noEvent"
        LiveDocumentResult.Failed -> "failed"
    }
    "backoffs" -> backoffSeconds(c.getLong("attempt").toUInt()).toLong()
    "stops" -> {
        val reason = when (c.text("reason")) {
            "notFound" -> RelayStopReason.NOT_FOUND
            "notReserved" -> RelayStopReason.NOT_RESERVED
            "requested" -> RelayStopReason.REQUESTED
            else -> error("Unknown stop reason")
        }
        when (liveValueInputForStop(reason)) {
            LiveValueInput.ENDED -> "ended"
            null -> JSONObject.NULL
            else -> error("Unexpected stop input")
        }
    }
    "decisions" -> liveSource(decideLiveSource(if (c.isNull("status")) null else c.getInt("status").toUShort(), liveBody(c)))
    "selections" -> selectLiveValue(c.getJSONArray("values").objects().map { LiveValueTag(it.text("uri"), it.text("protocol")) })
        ?.let { obj("uri" to it.uri, "protocol" to when (it.protocol) {
            LiveValueProtocol.MUSIC_INDEX -> "musicindex"
            LiveValueProtocol.SOCKET_IO -> "socket.io"
        }) } ?: JSONObject.NULL
    "documents" -> try {
        val d = parseLiveItemDocument(c.text("body"), c.text("document_url"))
        obj("event_id" to d.eventId, "metadata_url" to d.metadataUrl, "remote_value_url" to d.remoteValueUrl,
            "events_url" to d.eventsUrl, "socket_io_url" to d.socketIoUrl,
            "display_url" to d.displayUrl, "display_events_url" to d.displayEventsUrl)
    } catch (e: LiveItemDocumentException) {
        when (e) {
            is LiveItemDocumentException.DocumentUrl -> obj("error" to "document_url", "field" to null)
            is LiveItemDocumentException.Json -> obj("error" to "json", "field" to null)
            is LiveItemDocumentException.OtherProtocol -> obj("error" to "protocol", "field" to null)
            is LiveItemDocumentException.OtherVersion -> obj("error" to "version", "field" to null)
            is LiveItemDocumentException.Field -> obj("error" to "field", "field" to e.name)
        }
    }
    else -> error("Unknown section: $section")
}

fun main(args: Array<String>) {
    check(args.size == 1) { "Supply the relay case directory" }
    val files = mapOf(
        "track-display-cases.json" to setOf("tracks", "support_links", "kinds"),
        "remote-value-display-cases.json" to setOf("remote_tracks", "block_types", "selected_keys", "default_selection"),
        "display-timing-cases.json" to setOf("delays"),
        "relay-event-cases.json" to setOf("addresses", "artwork"), "relay-event-change-cases.json" to setOf("changes"),
        "live-value-cases.json" to setOf("live", "metadata", "on_demand"), "song-key-cases.json" to setOf("keys"),
        "event-stream-client-cases.json" to setOf("clients"), "socket-io-client-cases.json" to setOf("clients"),
        "live-item-cases.json" to setOf("selections", "documents", "plans", "resolves", "events", "decisions", "value_plans", "rotations",
            "reads", "backoffs", "stops"),
    )
    val differences = mutableListOf<String>()
    for ((file, required) in files.toSortedMap()) {
        val sections = JSONObject(File(args[0], file).readText())
        check(sections.keySet() == required) { "The sections differ: $file" }
        var count = 0
        for (section in sections.keySet().sorted()) {
            val cases = sections.getJSONArray(section).objects()
            check(cases.isNotEmpty()) { "The section is empty: $section" }
            for (c in cases) {
                count++
                for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
                val label = "$file: ${c.text("owner")}: ${c.text("name")}"
                if (section == "clients") {
                    val config = c.getJSONObject("configuration")
                    val stream = if (file == "event-stream-client-cases.json") RelayEventStreamClient(RelayEventStreamConfig(
                        snapshotUrl = config.text("snapshot_url"), streamUrl = config.text("stream_url"),
                        eventName = config.text("event_name"), replayCount = config.getLong("replay_count").toULong(),
                        continueCodes = config.getJSONArray("continue_codes").let { a -> (0 until a.length()).map { a.getString(it) } },
                        watchdogSeconds = config.getLong("watchdog_seconds").toUInt(),
                    )) else null
                    val socket = if (stream == null) RelaySocketIoEventClient(RelaySocketIoConfig(
                        config.text("polling_url"), config.text("namespace"), config.text("event_name"),
                    )) else null
                    try {
                        val steps = c.getJSONArray("steps").objects()
                        check(steps.isNotEmpty()) { "The steps are empty" }
                        val stepDifferences = JSONArray()
                        for ((index, step) in steps.withIndex()) {
                            val input = step.getJSONObject("input")
                            val actual = JSONArray(stream?.handle(streamInput(input))?.map(::command)
                                ?: socket!!.handle(socketInput(input)).map(::command))
                            if (!same(actual, step.get("commands"))) {
                                differences += "$label, step $index: $actual differs from ${step.get("commands")}"
                                stepDifferences.put(obj("input" to input, "expected" to step.get("commands"), "actual" to actual))
                            }
                        }
                        if (!same(stepDifferences, c.get("expected"))) differences += "$label: The expected differences differ"
                    } finally { stream?.close(); socket?.close() }
                } else {
                    val actual = apply(section, c)
                    if (!same(actual, c.get("expected"))) differences += "$label: $actual differs from ${c.get("expected")}"
                }
            }
        }
        println("Kotlin binding: $count cases of $file ${if (differences.isEmpty()) "pass" else "checked"}.")
    }
    if (differences.isNotEmpty()) {
        differences.forEach(::println)
        kotlin.system.exitProcess(1)
    }
}
