// Runs api/cases/search-list-cases.json through the Kotlin binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0125 §How This Decision Is Checked).
// ffi/tests/kotlin/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that its "owner" names.

package musicindex.ffi.kotlin.api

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
private fun JSONObject.flag(key: String) = optBoolean(key, false)
private fun json(value: Any?): Any? = when (value) {
    is JSONObject -> value.keySet().associateWith { json(value.get(it)) }
    is JSONArray -> (0 until value.length()).map { json(value.get(it)) }
    is Collection<*> -> value.map { json(it) }
    is Boolean -> value
    // A Double cannot hold each Long value, so the compare uses BigDecimal.
    is Number -> java.math.BigDecimal(value.toString()).stripTrailingZeros()
    JSONObject.NULL -> null
    else -> value
}

private val scopes = listOf(
    "releases" to SearchListScope.RELEASES, "tracks" to SearchListScope.TRACKS,
    "artists" to SearchListScope.ARTISTS, "labels" to SearchListScope.LABELS,
)
private fun scope(name: String) = scopes.first { it.first == name }.second

private val sorts = listOf(
    "relevance" to SearchListSort.RELEVANCE, "a_to_z" to SearchListSort.A_TO_Z, "z_to_a" to SearchListSort.Z_TO_A,
    "newest" to SearchListSort.NEWEST, "oldest" to SearchListSort.OLDEST,
)
private fun event(value: JSONObject): SearchListEvent = when (value.text("type")) {
    "open" -> SearchListEvent.Open(value.text("text"))
    "load_more" -> SearchListEvent.LoadMore(scope(value.text("scope")))
    "response" -> SearchListEvent.Response(
        value.getLong("request").toULong(), value.getInt("status").toUShort(),
        if (value.isNull("retry_after")) null else value.text("retry_after"),
        if (value.has("body")) value.get("body").toString().toByteArray() else value.text("body_text").toByteArray(),
        value.getLong("now_ms").toULong(),
    )
    "network_failed" -> SearchListEvent.NetworkFailed(value.getLong("request").toULong())
    "clock" -> SearchListEvent.Clock(value.getLong("now_ms").toULong())
    "closed" -> SearchListEvent.Closed
    "app_paused" -> SearchListEvent.AppPaused
    "app_resumed" -> SearchListEvent.AppResumed(value.getLong("now_ms").toULong())
    "sort" -> SearchListEvent.Sort(sorts.first { it.first == value.text("sort") }.second)
    else -> error("unknown event $value")
}
private fun effect(effect: SearchListEffect): JSONObject = when (effect) {
    is SearchListEffect.Send -> obj("type" to "send", "request" to effect.request.toLong(), "url" to effect.url)
    is SearchListEffect.WakeAt -> obj("type" to "wake_at", "at_ms" to effect.atMs.toLong())
}
private fun state(state: SearchListScopeState): String = when (state) {
    is SearchListScopeState.Idle -> "idle"
    is SearchListScopeState.Loading -> "loading"
    is SearchListScopeState.Paused -> "paused:${state.untilMs}"
    is SearchListScopeState.Failed -> "failed:${state.text}"
}
private fun row(row: SearchListRow): JSONObject {
    val target = when (val t = row.target) {
        is SearchListRowTarget.Release -> obj("kind" to "release", "feed_guid" to t.feedGuid, "title" to t.title)
        is SearchListRowTarget.Playlist -> obj("kind" to "playlist", "feed_guid" to t.feedGuid, "title" to t.title)
        is SearchListRowTarget.Curator -> obj("kind" to "curator", "feed_guid" to t.feedGuid, "name" to t.name)
        is SearchListRowTarget.ArtistPublisher ->
            obj("kind" to "artist_publisher", "feed_guid" to t.feedGuid, "name" to t.name)
    }
    return obj(
        "entity" to row.entity.name.lowercase(), "entity_id" to row.entityId, "feed_guid" to row.feedGuid,
        "feed_title" to row.feedTitle, "title" to row.title, "type_word" to row.typeWord,
        "dot" to row.dot.name.lowercase(), "hollow" to row.hollow, "subtitle" to row.subtitle,
        "subtitle_is_fallback" to row.subtitleIsFallback, "image_url" to row.imageUrl, "pub_date" to row.pubDate,
        "duration_secs" to row.durationSecs, "target" to target,
    )
}
private fun actualView(view: SearchListView): JSONObject {
    val result = JSONObject()
    for ((key, value) in scopes) {
        val scope = view.scopes.first { it.scope == value }
        result.put(key, obj(
            "rows" to JSONArray(scope.rows.map { it.id }), "state" to state(scope.state),
            "has_more" to scope.hasMore, "can_load_more" to scope.canLoadMore,
            "note" to scope.note?.let { obj("title" to it.title, "text" to it.text) },
        ))
    }
    val all = obj(
        "releases" to JSONArray(view.all.releases.map { it.id }), "tracks" to JSONArray(view.all.tracks.map { it.id }),
        "publishers" to JSONArray(view.all.publishers.map { it.id }),
        "note" to view.all.note?.let { obj("title" to it.title, "text" to it.text) },
    )
    return obj("scopes" to result, "publishers" to JSONArray(view.publishers.map { it.id }), "all" to all,
        "sort" to sorts.first { it.second == view.sort }.first)
}
private fun expectedView(step: JSONObject): JSONObject {
    val result = JSONObject()
    val given = step.getJSONObject("view")
    for ((key, _) in scopes) {
        val scope = obj("rows" to JSONArray(), "state" to "idle", "has_more" to false, "can_load_more" to false,
            "note" to null)
        val values = given.optJSONObject(key) ?: JSONObject()
        for (name in values.keySet()) {
            check(scope.has(name)) { "unknown scope key $name" }
            scope.put(name, values.get(name))
        }
        result.put(key, scope)
    }
    val all = obj("releases" to JSONArray(), "tracks" to JSONArray(), "publishers" to JSONArray(), "note" to null)
    val givenAll = step.optJSONObject("all") ?: JSONObject()
    for (name in givenAll.keySet()) {
        check(all.has(name)) { "unknown all key $name" }
        all.put(name, givenAll.get(name))
    }
    return obj("scopes" to result, "publishers" to (step.optJSONArray("publishers") ?: JSONArray()), "all" to all,
        "sort" to step.optString("sort", "relevance"))
}

fun main(args: Array<String>) {
    check(args.size == 1) { "Supply api/cases/search-list-cases.json" }
    val file = JSONObject(File(args[0]).readText())
    val baseUrl = file.text("base_url")
    val cases = file.getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty" }
    val differences = mutableListOf<String>()
    var stepCount = 0
    for (c in cases) {
        for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
        val label = "${c.text("owner")}: ${c.text("name")}"
        val given = c.optJSONObject("options") ?: JSONObject()
        val options = SearchListOptions(
            SearchPlanOptions(given.flag("send_exclusions_only"), given.flag("search_medium"),
                given.flag("search_role_filter")),
            given.flag("playlist_links"),
        )
        val expectedRows = c.optJSONObject("expected_rows") ?: JSONObject()
        val rowsSeen = mutableSetOf<String>()
        val list = SearchList(baseUrl, options)
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            stepCount += 1
            val effects = JSONArray(list.update(event(step.getJSONObject("event"))).map { effect(it) })
            if (json(effects) != json(step.getJSONArray("effects"))) {
                differences += "$label step $index: effects $effects differ from ${step.getJSONArray("effects")}"
            }
            val view = list.view()
            val actual = actualView(view)
            val expected = expectedView(step)
            if (json(actual) != json(expected)) {
                differences += "$label step $index: view $actual differs from $expected"
            }
            val allRows = view.all.releases + view.all.tracks + view.all.publishers
            for (shown in view.scopes.flatMap { it.rows } + view.publishers + allRows) {
                if (!expectedRows.has(shown.id)) continue
                rowsSeen += shown.id
                val expectedRow = expectedRows.getJSONObject(shown.id)
                if (json(row(shown)) != json(expectedRow)) {
                    differences += "$label step $index: row ${row(shown)} differs from $expectedRow"
                }
            }
        }
        for (id in expectedRows.keySet()) {
            if (id !in rowsSeen) differences += "$label: the row $id never shows"
        }
    }
    if (differences.isEmpty()) {
        println("Kotlin binding: ${cases.size} cases ($stepCount steps) of search-list-cases.json pass.")
    } else {
        differences.forEach { println(it) }
        exitProcess(1)
    }
}
