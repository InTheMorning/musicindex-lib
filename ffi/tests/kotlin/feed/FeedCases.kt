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
    "season" to item.season,
    "enclosure" to obj("url" to item.enclosure.url, "mime_type" to item.enclosure.mimeType,
        "bytes" to item.enclosure.bytes),
    "image_url" to item.imageUrl, "value_blocks" to blocks(item.valueBlocks),
)
private fun word(error: PrivateFeedException): String = when (error) {
    is PrivateFeedException.Unreadable -> "unreadable"
    is PrivateFeedException.NoMedium -> "no_medium"
    is PrivateFeedException.NoAudioEnclosure -> "no_audio_enclosure"
}

fun main(args: Array<String>) {
    check(args.size == 1) { "Supply feed/cases/private-feed-cases.json" }
    val cases = JSONObject(File(args[0]).readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty" }
    val differences = mutableListOf<String>()
    for (c in cases) {
        for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
        val label = "${c.text("owner")}: ${c.text("name")}"
        val expected = c.getJSONObject("expected")
        val actual: JSONObject = try {
            val feed = parsePrivateFeed(c.text("feed"), c.text("url"))
            obj("feed" to obj(
                "url" to feed.url, "feed_guid" to feed.feedGuid, "title" to feed.title, "medium" to feed.medium,
                "author" to feed.author, "description" to feed.description, "image_url" to feed.imageUrl,
                "value_blocks" to blocks(feed.valueBlocks), "items" to JSONArray(feed.items.map { item(it) }),
            ))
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
    if (differences.isEmpty()) {
        println("Kotlin binding: ${cases.size} cases of private-feed-cases.json pass.")
    } else {
        differences.forEach { println(it) }
        exitProcess(1)
    }
}
