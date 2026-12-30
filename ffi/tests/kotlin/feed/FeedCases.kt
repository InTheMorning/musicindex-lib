// Runs feed/cases/private-feed-cases.json through the Kotlin binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0124 R-PRIVATE-1 item 4).
// ffi/tests/kotlin/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that its "owner" names.

package musicindex.ffi.kotlin.feed

import java.io.File
import kotlin.system.exitProcess
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*


private fun candidateJson(candidate: MediaCandidate): JSONObject = JSONObject()
    .put("kind", when (candidate.kind) {
        MediaCandidateKind.DEFAULT_ALTERNATE -> "defaultAlternate"
        MediaCandidateKind.ENCLOSURE -> "enclosure"
        MediaCandidateKind.ALTERNATE -> "alternate"
    })
    .put("mimeType", candidate.mimeType ?: JSONObject.NULL)
    .put("sources", JSONArray(candidate.sources))

private fun candidatesJson(candidates: List<MediaCandidate>) = JSONArray(candidates.map(::candidateJson))

private fun obj(vararg pairs: Pair<String, Any?>): JSONObject = JSONObject().apply {
    pairs.forEach { (key, value) -> put(key, value ?: JSONObject.NULL) }
}
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONObject.text(key: String) = getString(key)
private fun json(value: Any?): Any? = when (value) {
    is JSONObject -> value.keySet().associateWith { json(value.get(it)) }
    is JSONArray -> (0 until value.length()).map { json(value.get(it)) }
    is Collection<*> -> value.map { json(it) }
    is Boolean -> value
    is Number -> value.toDouble()
    JSONObject.NULL -> null
    else -> value
}

private fun blocks(blocks: List<PrivateFeedValueBlock>) = JSONArray(blocks.map { block ->
    obj("value_type" to block.valueType, "method" to block.method,
        "recipients" to JSONArray(block.recipients.map {
            obj("name" to it.name, "route_type" to it.routeType, "address" to it.address,
                "custom_key" to it.customKey, "custom_value" to it.customValue, "split" to it.split,
                "fee" to it.fee)
        }))
})
private fun item(item: PrivateFeedItem) = obj(
    "guid" to item.guid, "title" to item.title, "author" to item.author, "description" to item.description,
    "pub_date" to item.pubDate, "duration_secs" to item.durationSecs, "track_number" to item.trackNumber,
    "season" to item.season, "has_songs" to item.hasSongs,
    "enclosure" to obj("url" to item.enclosure.url, "mime_type" to item.enclosure.mimeType, "candidates" to candidatesJson(item.enclosure.candidates),
        "bytes" to item.enclosure.bytes),
    "image_url" to item.imageUrl, "value_blocks" to blocks(item.valueBlocks),
).apply { if (item.isExplicit) put("is_explicit", true) }
private fun word(error: PrivateFeedException): String = when (error) {
    is PrivateFeedException.Unreadable -> "unreadable"
    is PrivateFeedException.NoMedium -> "no_medium"
    is PrivateFeedException.NoAudioEnclosure -> "no_audio_enclosure"
}

private fun JSONArray.strings() = (0 until length()).map { getString(it) }
private fun JSONObject.optionalText(key: String) = if (isNull(key)) null else text(key)

private fun JSONObject.optionalLong(key: String) = if (isNull(key)) null else getLong(key)

private fun readMedia(value: JSONObject): ItemMedia {
    val enclosure = value.optJSONObject("enclosure")?.let {
        MediaEnclosureInput(it.text("url"), it.optionalText("mime_type"))
    }
    val alternates = value.getJSONArray("alternates").objects().map {
        MediaAlternateInput(it.optionalText("mime_type"), it.getJSONArray("sources").strings(),
            it.optionalText("title"), it.optionalLong("bitrate"), it.optionalLong("height"),
            it.optionalText("lang"), it.optionalText("codecs"), it.optionalText("rel"), it.getBoolean("default"))
    }
    return ItemMedia(enclosure, alternates)
}

private fun readCandidate(value: JSONObject) = MediaCandidate(
    when (val type = value.text("kind")) {
        "default_alternate" -> MediaCandidateKind.DEFAULT_ALTERNATE
        "enclosure" -> MediaCandidateKind.ENCLOSURE
        "alternate" -> MediaCandidateKind.ALTERNATE
        else -> error("Unknown media candidate type $type.")
    },
    value.optionalText("mime_type"),
    value.getJSONArray("sources").strings(),
    value.optionalText("title"), value.optionalLong("bitrate"), value.optionalLong("height"),
    value.optionalText("lang"), value.optionalText("codecs"), value.optionalText("rel"),
)

private fun writeCandidate(candidate: MediaCandidate) = obj(
    "kind" to when (candidate.kind) {
        MediaCandidateKind.DEFAULT_ALTERNATE -> "default_alternate"
        MediaCandidateKind.ENCLOSURE -> "enclosure"
        MediaCandidateKind.ALTERNATE -> "alternate"
    },
    "mime_type" to candidate.mimeType,
    "sources" to JSONArray(candidate.sources),
).apply {
    candidate.title?.let { put("title", it) }
    candidate.bitrate?.let { put("bitrate", it) }
    candidate.height?.let { put("height", it) }
    candidate.lang?.let { put("lang", it) }
    candidate.codecs?.let { put("codecs", it) }
    candidate.rel?.let { put("rel", it) }
}

private fun readFailure(value: JSONObject): SourceFailure = when (val type = value.text("kind")) {
    "http" -> SourceFailure.Http(value.getInt("status").toUShort())
    "transport" -> SourceFailure.Transport
    "refused" -> SourceFailure.Refused
    "undecodable" -> SourceFailure.Undecodable
    "no_audio" -> SourceFailure.NoAudio
    else -> error("Unknown `SourceFailure` type $type.")
}

private fun readInput(value: JSONObject): SourceInput = when (val type = value.text("kind")) {
    "start" -> SourceInput.Start
    "failed" -> SourceInput.Failed(readFailure(value.getJSONObject("failure")))
    "audio_started" -> SourceInput.AudioStarted
    "try_same_source" -> SourceInput.TrySameSource
    "recovery_ended" -> SourceInput.RecoveryEnded
    else -> error("Unknown `SourceInput` type $type.")
}

private fun writeFailure(value: SourceFailure): JSONObject = when (value) {
    is SourceFailure.Http -> obj("kind" to "http", "status" to value.status.toInt())
    SourceFailure.Transport -> obj("kind" to "transport")
    SourceFailure.Refused -> obj("kind" to "refused")
    SourceFailure.Undecodable -> obj("kind" to "undecodable")
    SourceFailure.NoAudio -> obj("kind" to "no_audio")
}

private fun writeAction(value: SourceAction): JSONObject = when (value) {
    is SourceAction.Try -> {
        check(value.noAudioSeconds == noAudioSeconds())
        obj("kind" to "try", "candidate" to value.candidate.toLong(), "source" to value.source.toLong(),
            "url" to value.url, "mime_type" to value.mimeType, "no_audio_seconds" to value.noAudioSeconds.toLong(), "media_kind" to value.mediaKind.name.lowercase())
    }
    is SourceAction.LoadError -> obj("kind" to "load_error", "last" to value.last?.let(::writeFailure))
    SourceAction.Keep -> obj("kind" to "keep")
}

private fun label(value: JSONObject): String {
    for (key in listOf("name", "owner", "source")) check(value.text(key).isNotEmpty())
    return "${value.text("owner")}: ${value.text("name")}"
}

fun main(args: Array<String>) {
    check(args.size == 3) { "Supply `private-feed-cases.json`, `media-source-cases.json` and `cover-address-cases.json`." }
    val cases = JSONObject(File(args[0]).readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty" }
    val differences = mutableListOf<String>()
    for (c in cases) {
        val label = label(c)
        val expected = c.getJSONObject("expected")
        val actual: JSONObject = try {
            val feed = parsePrivateFeed(c.text("feed"), c.text("url"))
            val value = obj(
                "url" to feed.url, "feed_guid" to feed.feedGuid, "title" to feed.title, "medium" to feed.medium,
                "author" to feed.author, "description" to feed.description, "image_url" to feed.imageUrl,
                "value_blocks" to blocks(feed.valueBlocks), "items" to JSONArray(feed.items.map { item(it) }),
            )
            if (feed.isExplicit) value.put("is_explicit", true)
            obj("feed" to value)
        } catch (e: PrivateFeedException) {
            if (e is PrivateFeedException.Unreadable && e.detail.isEmpty()) {
                obj("error" to "unreadable with no detail")
            } else {
                obj("error" to word(e))
            }
        }
        if (json(actual) != json(expected)) {
            differences += "$label: $actual differs from $expected"
        }
    }
    val mediaFile = JSONObject(File(args[1]).readText())
    val candidateCases = mediaFile.getJSONArray("candidates").objects()
    val trialCases = mediaFile.getJSONArray("trials").objects()
    check(candidateCases.isNotEmpty() && trialCases.isNotEmpty())
    for (c in candidateCases) {
        val name = label(c)
        val playableTypes = c.optJSONArray("playable_types")?.strings()
        val candidates = mediaCandidates(readMedia(c.getJSONObject("item")), playableTypes)
        val actual = JSONArray(candidates.map(::writeCandidate))
        val expected = c.getJSONArray("expected")
        if (json(actual) != json(expected)) {
            differences += "$name Actual $actual. Expected $expected."
        }
    }
    for (c in mediaFile.getJSONArray("versions").objects()) {
        val item = readMedia(c.getJSONObject("item"))
        val playableTypes = c.getJSONArray("playable_types").strings()
        val candidates = JSONArray(mediaCandidates(item, playableTypes).map(::writeCandidate))
        val versions = JSONArray(mediaVersions(item, playableTypes).map(::writeCandidate))
        if (json(candidates) != json(c.getJSONArray("candidates")) || json(versions) != json(c.getJSONArray("expected"))) {
            differences += "${label(c)} Candidates: $candidates. Versions: $versions."
        }
    }
    val filterCases = mediaFile.getJSONArray("filters").objects()
    check(filterCases.isNotEmpty())
    for (c in filterCases) {
        val name = label(c)
        val candidates = filterCandidates(
            c.getJSONArray("candidates").objects().map(::readCandidate),
            c.getJSONArray("playable_types").strings(),
        )
        val actual = JSONArray(candidates.map(::writeCandidate))
        val expected = c.getJSONArray("expected")
        if (json(actual) != json(expected)) {
            differences += "$name Actual $actual. Expected $expected."
        }
    }
    for (c in trialCases) {
        val name = label(c)
        val candidates = c.getJSONArray("candidates").objects().map(::readCandidate)
        val trial = SourceTrial(c.optJSONObject("selected")?.let {
            selectedCandidates(candidates, readCandidate(it))
        } ?: candidates)
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            val action = trial.step(readInput(step.getJSONObject("input")))
            val actual = writeAction(action)
            val expected = step.getJSONObject("expected")
            if (json(actual) != json(expected)) {
                differences += "$name Step ${index + 1}. Actual $actual. Expected $expected."
            }
        }
    }
    val coverCases = JSONObject(File(args[2]).readText()).getJSONArray("cases").objects()
    check(coverCases.isNotEmpty())
    check(defaultCoverBase() == "https://musicindex.org/art")
    for (c in coverCases) {
        val name = c.text("name")
        val coverUrl = c.text("cover_url")
        val side = when (c.getInt("side")) {
            192 -> CoverSide.PX192
            512 -> CoverSide.PX512
            else -> error("Invalid case side.")
        }
        val actual = try {
            obj("address" to coverAddress(c.text("base"), coverUrl, side))
        } catch (_: CoverAddressException.Base) {
            obj("error" to "base")
        }
        val address = c.optionalText("address")
        val expected = if (address != null) {
            val key = address.substringBeforeLast('/').substringAfterLast('/')
            val actualKey = coverKey(coverUrl)
            if (actualKey != key) differences += "$name. Actual key $actualKey. Expected $key."
            obj("address" to address)
        } else {
            obj("error" to c.text("error"))
        }
        if (json(actual) != json(expected)) {
            differences += "$name. Actual $actual. Expected $expected."
        }
    }
    if (differences.isEmpty()) {
        println("Kotlin binding: ${cases.size} cases of private-feed-cases.json pass.")
        println("Kotlin binding: ${candidateCases.size + filterCases.size + trialCases.size} cases of media-source-cases.json pass.")
        println("Kotlin binding has ${coverCases.size} passing cover address cases.")
    } else {
        differences.forEach { println(it) }
        exitProcess(1)
    }
}
