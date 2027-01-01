// Runs api/cases/search-list-cases.json through the Kotlin binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0125 §How This Decision Is Checked).
// ffi/tests/kotlin/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that its "owner" names.

package musicindex.ffi.kotlin.api

import java.io.File
import musicindex.ffi.kotlin.menus.*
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

private fun readCandidates(value: JSONObject, url: String): List<MediaCandidate> {
    val candidates = value.optJSONArray("candidates")
    if (candidates == null || candidates.length() == 0) {
        return mediaCandidates(ItemMedia(MediaEnclosureInput(url, null), emptyList()), null)
    }
    return (0 until candidates.length()).map { index ->
        val candidate = candidates.getJSONObject(index)
        val kind = when (candidate.getString("kind")) {
            "defaultAlternate" -> MediaCandidateKind.DEFAULT_ALTERNATE
            "enclosure" -> MediaCandidateKind.ENCLOSURE
            "alternate" -> MediaCandidateKind.ALTERNATE
            else -> error("Unknown media candidate kind.")
        }
        val sources = candidate.getJSONArray("sources")
        MediaCandidate(kind, if (candidate.isNull("mimeType")) null else candidate.getString("mimeType"),
            (0 until sources.length()).map { sources.getString(it) },
            candidate.optString("title").takeUnless { candidate.isNull("title") },
            if (candidate.isNull("bitrate")) null else candidate.getLong("bitrate"),
            if (candidate.isNull("height")) null else candidate.getLong("height"),
            candidate.optString("lang").takeUnless { candidate.isNull("lang") },
            candidate.optString("codecs").takeUnless { candidate.isNull("codecs") },
            candidate.optString("rel").takeUnless { candidate.isNull("rel") })
    }
}

private fun obj(vararg pairs: Pair<String, Any?>): JSONObject = JSONObject().apply {
    pairs.forEach { (key, value) -> put(key, value ?: JSONObject.NULL) }
}
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONObject.text(key: String) = getString(key)
private fun JSONObject.flag(key: String) = optBoolean(key, false)
private fun JSONObject.checkKeys(vararg keys: String): JSONObject = apply {
    val unknown = keySet() - keys.toSet()
    check(unknown.isEmpty()) { "Unknown case fields $unknown." }
}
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
    "artists" to SearchListScope.ARTISTS, "backstage" to SearchListScope.BACKSTAGE,
    "podcasts" to SearchListScope.PODCASTS,
)
private fun scope(name: String) = scopes.first { it.first == name }.second

private val sorts = listOf(
    "relevance" to ListSort.RELEVANCE, "a_to_z" to ListSort.A_TO_Z, "z_to_a" to ListSort.Z_TO_A,
    "newest" to ListSort.NEWEST, "oldest" to ListSort.OLDEST, "page_order" to ListSort.PAGE_ORDER,
)
private fun event(value: JSONObject): SearchListEvent = when (value.checkKeys(
    "type", "text", "scope", "request", "status", "retry_after", "body", "body_text", "now_ms", "sort", "capabilities",
).text("type")) {
    "filter" -> SearchListEvent.Filter(
        if (value.isNull("text")) null
        else ListFilter(value.optBoolean("show_explicit"), value.text("text"), filterFields(value.getJSONObject("capabilities"))),
    )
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
private fun effect(effect: ListEffect): JSONObject = when (effect) {
    is ListEffect.Send -> obj("type" to "send", "request" to effect.request.toLong(), "url" to effect.url).also {
        effect.body?.let { body -> it.put("body", JSONObject(body)) }
    }
    is ListEffect.WakeAt -> obj("type" to "wake_at", "at_ms" to effect.atMs.toLong())
}
private fun state(state: ListState): Any = when (state) {
    is ListState.Idle -> "idle"
    is ListState.Loading -> "loading"
    is ListState.Paused -> "paused:${state.untilMs}"
    is ListState.Failed -> obj("type" to "failed", "text" to state.text, "failure" to state.failure.name.lowercase())
}
private fun row(row: SearchListRow): JSONObject {
    val target = when (val t = row.target) {
        is SearchListRowTarget.Release -> obj("kind" to "release", "feed_guid" to t.feedGuid, "title" to t.title)
        is SearchListRowTarget.Playlist -> obj("kind" to "playlist", "feed_guid" to t.feedGuid, "title" to t.title)
        is SearchListRowTarget.Curator -> obj("kind" to "curator", "feed_guid" to t.feedGuid, "name" to t.name)
        is SearchListRowTarget.ArtistPublisher ->
            obj("kind" to "artist_publisher", "feed_guid" to t.feedGuid, "name" to t.name)
        is SearchListRowTarget.ArtistName -> obj("kind" to "artist_name", "artist_key" to t.artistKey, "name" to t.name)
        is SearchListRowTarget.Show -> obj("kind" to "show", "feed_guid" to t.feedGuid, "title" to t.title)
        is SearchListRowTarget.Track -> obj("kind" to "track", "feed_guid" to t.feedGuid, "track_guid" to t.trackGuid, "title" to t.title)
        is SearchListRowTarget.Episode ->
            obj("kind" to "episode", "feed_guid" to t.feedGuid, "track_guid" to t.trackGuid, "title" to t.title)
        is SearchListRowTarget.Search -> error("unexpected search target")
    }
    return obj(
        "entity" to row.entity.name.lowercase(), "entity_id" to row.entityId, "feed_guid" to row.feedGuid,
        "title" to row.title, "dot" to row.dot.name.lowercase(), "image_url" to row.imageUrl, "target" to target,
        "cover_image_urls" to JSONArray(row.coverImageUrls),
        "link_state" to row.linkState?.name?.lowercase(),
    )
}
private fun actualView(view: SearchListView): JSONObject {
    val expectedScopeTitles = if (view.scopes.any { it.scope == SearchListScope.PODCASTS }) {
        listOf("All", "Releases", "Tracks", "Artists", "Backstage", "Podcasts")
    } else {
        listOf("All", "Releases", "Tracks", "Artists", "Backstage")
    }
    val actualScopeTitles = listOf("All") + view.scopes.map { searchScopeTitle(it.scope, language = "en") }
    check(actualScopeTitles == expectedScopeTitles) {
        "musicindex ADR 0158 R-AGREED-3 item 7: search scopes must be All, Releases, Tracks, Artists, Backstage, Podcasts. Change SearchScope::ALL in api/src/search_list.rs."
    }
    val result = JSONObject()
    for ((key, value) in scopes) {
        val scope = view.scopes.firstOrNull { it.scope == value }
        if (scope == null) {
            check(key == "podcasts") { "each music scope is in the view" }
            continue
        }
        result.put(key, obj(
            "rows" to JSONArray(scope.rows.map { it.id }), "state" to state(scope.state),
            "has_more" to scope.hasMore, "can_load_more" to scope.canLoadMore,
            "note" to scope.note?.let { obj("title" to it.title, "text" to it.text) },
        ))
    }
    val all = obj(
        "releases" to JSONArray(view.all.releases.map { it.id }), "tracks" to JSONArray(view.all.tracks.map { it.id }),
        "publishers" to JSONArray(view.all.publishers.map { it.id }),
        "podcasts" to view.all.podcasts?.let { rows -> JSONArray(rows.map { it.id }) },
        "note" to view.all.note?.let { obj("title" to it.title, "text" to it.text) },
    )
    return obj("scopes" to result, "publishers" to JSONArray(view.publishers.map { it.id }), "all" to all,
        "sort" to sorts.first { it.second == view.sort }.first)
}
private fun expectedView(step: JSONObject, podcasts: Boolean): JSONObject {
    val result = JSONObject()
    val given = step.getJSONObject("view").checkKeys(*scopes.map { it.first }.toTypedArray())
    val showsPodcasts = podcasts && !(given.has("podcasts") && given.isNull("podcasts"))
    for ((key, _) in scopes) {
        if (key == "podcasts" && !showsPodcasts) continue
        val scope = obj("rows" to JSONArray(), "state" to "idle", "has_more" to false, "can_load_more" to false,
            "note" to null)
        val values = given.optJSONObject(key) ?: JSONObject()
        for (name in values.keySet()) {
            check(scope.has(name)) { "unknown scope key $name" }
            scope.put(name, values.get(name))
        }
        result.put(key, scope)
    }
    val all = obj("releases" to JSONArray(), "tracks" to JSONArray(), "publishers" to JSONArray(),
        "podcasts" to if (showsPodcasts) JSONArray() else null, "note" to null)
    val givenAll = step.optJSONObject("all") ?: JSONObject()
    for (name in givenAll.keySet()) {
        check(all.has(name)) { "unknown all key $name" }
        all.put(name, givenAll.get(name))
    }
    return obj("scopes" to result, "publishers" to (step.optJSONArray("publishers") ?: JSONArray()), "all" to all,
        "sort" to step.optString("sort", "relevance"))
}

fun main(args: Array<String>) {
    check(args.size == 20) { "Give the twenty API case files." }
    check(scopes.map { searchScopeTitle(it.second, language = "en") } ==
        listOf("Releases", "Tracks", "Artists", "Backstage", "Podcasts"))
    val tabs = browseTabs()
    check(tabs == listOf(BrowseTab.RELEASES, BrowseTab.ARTISTS, BrowseTab.TRACKS, BrowseTab.PODCASTS, BrowseTab.BACKSTAGE))
    check(tabs.map { browseTabTitle(it, language = "en") } == listOf("Releases", "Artists", "Tracks", "Podcasts", "Backstage"))
    val searchCaseFile = File(args[0])
    runRowLines(searchCaseFile.resolveSibling("row-lines-cases.json"))
    runStoredGroups(searchCaseFile.resolveSibling("stored-group-cases.json"))
    runPlayFeed(searchCaseFile.resolveSibling("play-feed-cases.json"))
    runInfoMenu(searchCaseFile.resolveSibling("info-menu-cases.json"))
    runPlayerLines(searchCaseFile.resolveSibling("player-line-cases.json"))
    runReportCases(searchCaseFile.resolveSibling("report-cases.json"))
    val file = JSONObject(searchCaseFile.readText())
    val baseUrl = file.text("base_url")
    val cases = file.getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty" }
    val differences = mutableListOf<String>()
    var stepCount = 0
    for (c in cases) {
        c.checkKeys("name", "owner", "source", "base_url", "options", "steps", "expected_rows", "language")
        for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
        val label = "${c.text("owner")}: ${c.text("name")}"
        val given = (c.optJSONObject("options") ?: JSONObject()).checkKeys(
            "send_exclusions_only", "search_medium", "search_role_filter",
            "playlist_links", "podcasts", "search_agreed_role_other_than",
        )
        val plan = SearchPlanOptions(given.flag("send_exclusions_only"), given.flag("search_medium"),
            given.flag("search_role_filter"))
        // A case with no option podcasts uses the default of the binding.
        val options = if (given.has("podcasts")) {
            SearchListOptions(plan, given.flag("playlist_links"), given.flag("podcasts"), given.flag("search_agreed_role_other_than"))
        } else {
            SearchListOptions(plan, given.flag("playlist_links"), searchAgreedRoleOtherThan = given.flag("search_agreed_role_other_than"))
        }
        val expectedRows = c.optJSONObject("expected_rows") ?: JSONObject()
        val rowsSeen = mutableSetOf<String>()
        val list = SearchList(if (c.has("base_url")) c.text("base_url") else baseUrl, options)
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            step.checkKeys("event", "effects", "view", "needs", "publishers", "all", "sort", "menus")
            stepCount += 1
            val effects = JSONArray(list.update(event(step.getJSONObject("event"))).map { effect(it) })
            if (json(effects) != json(step.getJSONArray("effects"))) {
                differences += "$label step $index: effects $effects differ from ${step.getJSONArray("effects")}"
            }
            for (check in step.optJSONArray("needs")?.objects().orEmpty()) {
                check.checkKeys("edge", "scope", "row", "rows", "expected")
                check(check.text("edge") == "end")
                val actual = list.needsMore(scope(check.text("scope")), check.optString("row").takeUnless { check.isNull("row") },
                    check.getLong("rows").toUInt())
                check(actual == check.getBoolean("expected")) { "$label step $index: needs $check" }
            }
            val view = list.view(language = c.optString("language", "en"))
            step.optJSONObject("menus")?.let { menus ->
                val releases = view.scopes.first { it.scope == SearchListScope.RELEASES }
                check(json(releases.menu?.let(::listMenuJSON)) == json(menus.get("releases"))) { "$label step $index: Releases menu" }
                check(json(view.all.menu?.let(::listMenuJSON)) == json(menus.get("all"))) { "$label step $index: All menu" }
            }
            val actual = actualView(view)
            val expected = expectedView(step, options.podcasts)
            if (json(actual) != json(expected)) {
                differences += "$label step $index: view $actual differs from $expected"
            }
            val allRows = view.all.releases + view.all.tracks + view.all.publishers + view.all.podcasts.orEmpty()
            for (shown in view.scopes.flatMap { it.rows } + view.publishers + allRows) {
                if (!expectedRows.has(shown.id)) continue
                rowsSeen += shown.id
                val expectedRow = expectedRows.getJSONObject(shown.id)
                if (!expectedRow.has("cover_image_urls")) expectedRow.put("cover_image_urls", JSONArray())
                val actualRow = row(shown)
                if (expectedRow.has("lines")) actualRow.put("lines", JSONArray(shown.lines.map(::rowLineJSON)))
                if (json(actualRow) != json(expectedRow)) {
                    differences += "$label step $index: row $actualRow differs from $expectedRow"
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
    args.drop(1).dropLast(1).forEach { runListCases(it) }
    runFilterCases(args.last())

}


private fun body(value: JSONObject): ByteArray =
    if (value.has("body")) value.get("body").toString().toByteArray() else value.text("body_text").toByteArray()
private fun nodeView(value: NodeOptions) = obj(
    "list" to obj(
        "send_exclusions_only" to value.list.plan.sendExclusionsOnly,
        "search_medium" to value.list.plan.searchMedium,
        "search_role_filter" to value.list.plan.searchRoleFilter,
        "search_agreed_role_other_than" to value.list.searchAgreedRoleOtherThan,
        "playlist_links" to value.list.playlistLinks,
    ), "track_batch" to value.trackBatch, "link_facts" to value.linkFacts,
    "artist_newest" to value.artistNewest,
    "sort" to value.sort,
    "recent_tracks" to value.recentTracks, "host_list" to value.hostList,
    "browse_agreed_role_other_than" to value.browseAgreedRoleOtherThan,
)
private fun nodeReadEvent(value: JSONObject): NodeOptionsEvent {
    value.checkKeys("type", "request", "status", "retry_after", "body", "body_text", "now_ms")
    return when (value.text("type")) {
        "open" -> NodeOptionsEvent.Open
        "refresh" -> NodeOptionsEvent.Refresh
        "response" -> NodeOptionsEvent.Response(value.getLong("request").toULong(), value.getInt("status").toUShort(),
            if (value.isNull("retry_after")) null else value.text("retry_after"), body(value), value.getLong("now_ms").toULong())
        "network_failed" -> NodeOptionsEvent.NetworkFailed(value.getLong("request").toULong())
        "clock" -> NodeOptionsEvent.Clock(value.getLong("now_ms").toULong())
        "app_paused" -> NodeOptionsEvent.AppPaused
        "app_resumed" -> NodeOptionsEvent.AppResumed(value.getLong("now_ms").toULong())
        "closed" -> NodeOptionsEvent.Closed
        else -> error("Unknown node options event.")
    }
}
private fun nodeReadView(view: NodeOptionsView): JSONObject {
    val shownState = when (val value = view.state) {
        NodeOptionsState.Idle -> "idle"
        NodeOptionsState.Loading -> "loading"
        NodeOptionsState.Known -> "known"
        is NodeOptionsState.Failed -> state(ListState.Failed(value.text, value.failure))
    }
    val options = view.options?.let { value ->
        nodeView(value).apply {
            getJSONObject("list").put("podcasts", value.list.podcasts)
            put("filter_fields", obj("search" to JSONObject(value.filterFields.search),
                "lists" to JSONObject(value.filterFields.lists)))
        }
    }
    return obj("state" to shownState, "options" to options, "is_reading" to view.isReading)
}
private fun runNodeReadCase(test: JSONObject, base: String): Int {
    test.checkKeys("name", "owner", "source", "model", "steps")
    val read = NodeOptionsRead(base)
    val steps = test.getJSONArray("steps").objects()
    for ((index, step) in steps.withIndex()) {
        step.checkKeys("event", "effects", "view")
        val effects = JSONArray(read.update(nodeReadEvent(step.getJSONObject("event"))).map(::effect))
        val view = nodeReadView(read.view(language = "en"))
        check(json(effects) == json(step.getJSONArray("effects"))) {
            "${test.text("name")} step $index: effects $effects"
        }
        check(json(view) == json(step.getJSONObject("view"))) {
            "${test.text("name")} step $index: view $view"
        }
    }
    return steps.size
}
private fun listCaseFilter(value: JSONObject): ListFilter? =
    if (value.isNull("text")) null
    else ListFilter(value.optBoolean("show_explicit"), value.text("text"), filterFields(value.getJSONObject("capabilities")))
private fun recentEvent(value: JSONObject): RecentFeedsEvent = when (value.text("type")) {
    "node_options" -> RecentFeedsEvent.NodeOptions(nodeOptions(200u, body(value)))
    "lists" -> RecentFeedsEvent.Lists(listSelections(value))
    "filter" -> RecentFeedsEvent.Filter(listCaseFilter(value))
    "open" -> value.getJSONObject("query").let { query -> RecentFeedsEvent.Open(RecentFeedsQuery(
        if (query.isNull("artist_key")) null else query.text("artist_key"),
        if (query.isNull("medium")) null else query.text("medium"),
        if (query.isNull("limit")) null else query.getInt("limit").toUInt(),
        if (query.isNull("group")) null else if (query.text("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC,
        if (query.isNull("releases")) null else ReleaseFilter.valueOf(query.text("releases").uppercase()),
    )) }
    "load_more" -> RecentFeedsEvent.LoadMore
    "response" -> RecentFeedsEvent.Response(value.getLong("request").toULong(), value.getInt("status").toUShort(),
        if (value.isNull("retry_after")) null else value.text("retry_after"), body(value), value.getLong("now_ms").toULong())
    "network_failed" -> RecentFeedsEvent.NetworkFailed(value.getLong("request").toULong())
    "clock" -> RecentFeedsEvent.Clock(value.getLong("now_ms").toULong())
    "closed" -> RecentFeedsEvent.Closed
    "app_paused" -> RecentFeedsEvent.AppPaused
    "app_resumed" -> RecentFeedsEvent.AppResumed(value.getLong("now_ms").toULong())
    else -> error("unknown event")
}
private fun namesEvent(value: JSONObject): ArtistNamesEvent = when (value.text("type")) {
    "filter" -> ArtistNamesEvent.Filter(listCaseFilter(value))
    "open" -> ArtistNamesEvent.Open(value.text("prefix"))
    "response" -> ArtistNamesEvent.Response(value.getLong("request").toULong(), value.getInt("status").toUShort(),
        if (value.isNull("retry_after")) null else value.text("retry_after"), body(value), value.getLong("now_ms").toULong())
    "network_failed" -> ArtistNamesEvent.NetworkFailed(value.getLong("request").toULong())
    "clock" -> ArtistNamesEvent.Clock(value.getLong("now_ms").toULong())
    "closed" -> ArtistNamesEvent.Closed
    "app_paused" -> ArtistNamesEvent.AppPaused
    "app_resumed" -> ArtistNamesEvent.AppResumed(value.getLong("now_ms").toULong())
    else -> error("unknown event")
}
private val browseSorts = listOf("a_to_z" to ListSort.A_TO_Z, "z_to_a" to ListSort.Z_TO_A, "newest" to ListSort.NEWEST, "oldest" to ListSort.OLDEST)
private fun browseEvent(value: JSONObject): ArtistBrowseEvent = when (value.checkKeys(
    "type", "text", "capabilities", "saved_json", "browse_layout", "letter", "request", "status", "retry_after", "body", "body_text", "now_ms", "show_explicit",
).text("type")) {
    "filter" -> ArtistBrowseEvent.Filter(listCaseFilter(value))
    "open" -> ArtistBrowseEvent.Open
    "lists" -> ArtistBrowseEvent.Lists(listSelections(value))
    "jump" -> ArtistBrowseEvent.Jump(value.text("letter"))
    "load_more" -> ArtistBrowseEvent.LoadMore
    "load_earlier" -> ArtistBrowseEvent.LoadEarlier
    "response" -> ArtistBrowseEvent.Response(value.getLong("request").toULong(), value.getInt("status").toUShort(),
        if (value.isNull("retry_after")) null else value.text("retry_after"), body(value), value.getLong("now_ms").toULong())
    "network_failed" -> ArtistBrowseEvent.NetworkFailed(value.getLong("request").toULong())
    "clock" -> ArtistBrowseEvent.Clock(value.getLong("now_ms").toULong())
    "closed" -> ArtistBrowseEvent.Closed
    "app_paused" -> ArtistBrowseEvent.AppPaused
    "app_resumed" -> ArtistBrowseEvent.AppResumed(value.getLong("now_ms").toULong())
    else -> error("unknown event")
}
private fun tracksEvent(value: JSONObject): RecentTracksEvent = when (value.text("type")) {
    "filter" -> RecentTracksEvent.Filter(
        if (value.isNull("text")) null
        else ListFilter(value.optBoolean("show_explicit"), value.text("text"), filterFields(value.getJSONObject("capabilities"))),
    )
    "open" -> RecentTracksEvent.Open
    "load_more" -> RecentTracksEvent.LoadMore
    "response" -> RecentTracksEvent.Response(value.getLong("request").toULong(), value.getInt("status").toUShort(),
        if (value.isNull("retry_after")) null else value.text("retry_after"), body(value), value.getLong("now_ms").toULong())
    "network_failed" -> RecentTracksEvent.NetworkFailed(value.getLong("request").toULong())
    "clock" -> RecentTracksEvent.Clock(value.getLong("now_ms").toULong())
    "closed" -> RecentTracksEvent.Closed
    "app_paused" -> RecentTracksEvent.AppPaused
    "app_resumed" -> RecentTracksEvent.AppResumed(value.getLong("now_ms").toULong())
    else -> error("unknown event")
}
private fun addRowLines(actual: JSONObject, expected: JSONObject?, lines: List<List<RowLine>>) {
    val expectedRows = expected?.optJSONArray("rows") ?: return
    val actualRows = actual.getJSONArray("rows")
    for ((index, rowLines) in lines.withIndex()) {
        if (expectedRows.optJSONObject(index)?.has("lines") == true) {
            actualRows.getJSONObject(index).put("lines", JSONArray(rowLines.map(::rowLineJSON)))
        }
    }
}
private fun tracksView(view: RecentTracksView) = obj(
    "filter" to filterState(view.filter), "rows" to JSONArray(view.rows.map { row ->
        val target = row.target as SearchListRowTarget.Release
        obj(
            "id" to row.id, "feed_guid" to row.feedGuid, "track_guid" to row.trackGuid, "title" to row.title,
            "image_url" to row.imageUrl,
            "target" to obj("kind" to "release", "feed_guid" to target.feedGuid, "title" to target.title),
        )
    }), "state" to state(view.state), "has_more" to view.hasMore, "can_load_more" to view.canLoadMore,
)
private fun browseTarget(target: SearchListRowTarget) = when (target) {
    is SearchListRowTarget.Curator ->
        obj("kind" to "curator", "feed_guid" to target.feedGuid, "name" to target.name)
    is SearchListRowTarget.ArtistPublisher ->
        obj("kind" to "artist_publisher", "feed_guid" to target.feedGuid, "name" to target.name)
    is SearchListRowTarget.ArtistName ->
        obj("kind" to "artist_name", "artist_key" to target.artistKey, "name" to target.name)
    else -> error("unexpected artist target")
}
private fun browseView(view: ArtistBrowseView) = obj(
    "filter" to filterState(view.filter), "sort" to browseSorts.first { it.second == view.sort }.first,
    "rows" to JSONArray(view.rows.map { row -> obj(
        "id" to row.id, "name" to row.name, "image_url" to row.imageUrl, "dot" to row.dot.name.lowercase(),
        "cover_image_urls" to JSONArray(row.coverImageUrls),
        "heading" to row.heading, "target" to browseTarget(row.target),
        "link_state" to row.linkState?.name?.lowercase(),
    ) }), "state" to state(view.state), "has_more" to view.hasMore, "can_load_more" to view.canLoadMore,
    "earlier_state" to state(view.earlierState), "has_earlier" to view.hasEarlier, "can_load_earlier" to view.canLoadEarlier,
    "groups" to JSONArray(view.groups.map { obj("id" to it.id, "letter" to it.letter, "first_row" to it.firstRow.toLong(), "rows" to it.rows.toLong()) }),
    "shows_letter_rail" to view.showsLetterRail,
    "jump" to view.jump?.let { obj("number" to it.number.toLong(), "row_id" to it.rowId) },
)
private fun sectionJSON(section: ReleaseSection) = obj(
    "kind" to section.kind.name.lowercase(), "title" to section.title, "count" to section.count?.toLong(),
    "rows" to JSONArray(section.rows.map { it.toLong() }),
)
private fun singlesTarget(target: SearchListRowTarget) = when (target) {
    is SearchListRowTarget.ArtistPublisher -> obj("feed_guid" to target.feedGuid, "name" to target.name)
    is SearchListRowTarget.ArtistName -> obj("artist_key" to target.artistKey, "name" to target.name)
    is SearchListRowTarget.Search -> obj("query" to target.query)
    else -> error("Expected an artist or search target.")
}
private fun recentItem(item: RecentFeedItem) = when (item) {
    is RecentFeedItem.Release -> obj("row" to item.row.toLong())
    is RecentFeedItem.Singles -> item.group.let { group -> obj(
        "id" to group.id, "artist" to group.artist, "rows" to JSONArray(group.rows.map { it.toLong() }),
        "newest_date" to group.newestDate, "oldest_date" to group.oldestDate, "open" to group.open,
        "count_text" to group.countText, "cover_image_urls" to JSONArray(group.coverImageUrls),
        "target" to singlesTarget(group.target),
    ) }
}
private fun singlesPageJSON(page: SinglesPage) = obj(
    "artist" to page.artist, "newest_date" to page.newestDate, "oldest_date" to page.oldestDate,
    "rows" to JSONArray(page.rows.map { it.id }), "play_label" to page.playLabel, "all_label" to page.allLabel,
    "all_target" to singlesTarget(page.allTarget),
)
private fun checkSingles(step: JSONObject, list: RecentFeedsList, view: RecentFeedsView,
                         language: String, keptPage: SinglesPage?): SinglesPage? {
    var kept = keptPage
    for (item in step.optJSONArray("pages")?.objects().orEmpty()) {
        val page = list.singlesPage(item.text("id"),
            if (item.isNull("count")) null else item.getInt("count").toUInt(), language)
        check(json(page?.let(::singlesPageJSON)) == json(item.get("expected"))) { "$item" }
        item.optJSONObject("arrangement")?.let { expected ->
            val arrangement = singlesPageList(page!!, listSelections(item), language)
            check(json(arrangementJSON(arrangement)) == json(expected)) { "$item" }
        }
        if (item.optBoolean("keep")) kept = page
    }
    if (step.has("kept_page")) check(json(singlesPageJSON(kept!!)) == json(step.get("kept_page")))
    for (item in step.optJSONArray("group_labels")?.objects().orEmpty()) {
        val group = view.items.filterIsInstance<RecentFeedItem.Singles>().first { it.group.id == item.text("id") }.group
        check(singlesGroupLabel(group, item.text("dates"), language) == item.text("expected"))
    }
    return kept
}
private fun spanDay(day: JSONObject) = SpanDay(
    day.getInt("year"), day.getInt("month").toUInt(), day.getInt("day").toUInt(),
    day.text("month_day_text"), day.text("date_text"),
)
private fun recentView(view: RecentFeedsView, expected: JSONObject?) = obj(
    "rows" to JSONArray(view.rows.mapIndexed { index, row -> obj(
        "id" to row.id, "feed_guid" to row.feedGuid, "title" to row.title,
        "image_url" to row.imageUrl, "release_date" to row.releaseDate,
        "confirmed_publisher" to link(row.confirmedPublisher), "unconfirmed_publisher" to link(row.unconfirmedPublisher),
    ).apply {
        val expectedRow = expected?.optJSONArray("rows")?.optJSONObject(index)
        if (expectedRow?.has("newest_item_at") == true) put("newest_item_at", row.newestItemAt ?: JSONObject.NULL)
        if (expectedRow?.has("kind") == true) put("kind", row.kind?.name?.lowercase() ?: JSONObject.NULL)
    } }), "state" to state(view.state), "has_more" to view.hasMore, "can_load_more" to view.canLoadMore,
).apply {
    if (expected?.has("row_ids") == true) {
        remove("rows")
        put("row_ids", JSONArray(view.rows.map { it.id }))
    }
    if (expected?.has("filter_no_row") == true) put("filter_no_row", view.filter == FilterState.NoRow)
    if (expected?.has("layout") == true) put("layout", phoneLayouts.entries.first { it.value == view.layout }.key)
    if (expected?.has("menu") == true) put("menu", view.menu?.let(::listMenuJSON) ?: JSONObject.NULL)
    if (expected?.has("items") == true) put("items", JSONArray(view.items.map(::recentItem)))
    if (expected?.has("release_filters") == true) put("release_filters", JSONArray(view.releaseFilters.map {
        obj("filter" to it.filter.name.lowercase(), "label" to it.label, "selected" to it.selected)
    }))
    if (expected?.has("sections") == true) put("sections", JSONArray(view.sections.map(::sectionJSON)))
    // A view with no note leaves out the key.
    view.note?.let { put("note", it) }
}
private fun link(link: PublisherLink?): Any? = link?.let {
    obj("feed_guid" to it.feedGuid, "title" to it.title, "role" to it.role, "role_agreement" to it.roleAgreement,
        "is_explicit" to it.isExplicit)
}
private fun namesView(view: ArtistNamesView) = obj(
    "rows" to JSONArray(view.rows.map { row -> obj(
        "id" to row.id, "name" to row.name, "feed_guid" to row.feedGuid, "image_url" to row.imageUrl,
    ) }), "state" to state(view.state),
)
private fun runListCases(path: String) {
    if (path.contains("phone-lists-cases")) { runPhoneLists(path); return }
    if (path.contains("artwork-cases")) { runArtworkCases(path); return }
    if (path.contains("feed-page")) runLibraryTracks(File(File(path).parentFile, "library-track-cases.json").path)
    if (path.contains("playlists-cases")) { runPlaylists028(path); return }
    if (path.contains("private-feed-cases")) { runPrivate028(path); return }
    if (path.contains("start-time-cases")) { runStartTimeCases(path); return }
    if (path.contains("pill-cases")) { runPillCases(path); return }
    if (path.contains("letter-rail")) { runRailCases(path); return }
    if (path.contains("station-cases")) { runStationCases(path); return }
    if (path.contains("page-header")) { runPageHeader(path); return }
    if (path.contains("information-cases")) { runInformation(path); return }
    if (path.contains("page-actions")) { runPageActions(path); return }
    val file = JSONObject(File(path).readText())
    val base = file.text("base_url")
    val cases = file.getJSONArray("cases").objects()
    var count = 0
    for (span in file.optJSONArray("span_cases")?.objects().orEmpty()) {
        val oldest = spanDay(span.getJSONObject("oldest"))
        val newest = spanDay(span.getJSONObject("newest"))
        check(singlesSpanText(oldest, newest, span.text("language")) == span.text("expected"))
    }
    for (c in cases) {
        if (path.contains("node-options") && c.optString("model") == "node_options_read") {
            count += runNodeReadCase(c, base)
            continue
        }
        if (path.contains("artist-browse")) {
            c.checkKeys("name", "owner", "source", "steps", "group", "artist_newest", "browse_agreed_role_other_than", "sort")
        } else if (path.contains("node-options")) {
            c.checkKeys("name", "owner", "source", "steps")
        }
        val recent = RecentFeedsList(base)
        var keptSinglesPage: SinglesPage? = null
        val names = when (c.optString("list", "artists")) {
            "artists" -> ArtistNamesList(base)
            "releases" -> ArtistNamesList.releases(base)
            "hosts" -> ArtistNamesList.hosts(base)
            else -> error("Unknown names list.")
        }
        val tracks = RecentTracksList(base)
        val live = LiveTabList(base)
        val feed = FeedPage(base)
        val browseOptions = nodeOptions(0u, byteArrayOf()).copy(
            sort = c.optBoolean("sort", true),
            artistNewest = c.flag("artist_newest"),
            browseAgreedRoleOtherThan = c.flag("browse_agreed_role_other_than"),
        )
        val browse = when (c.optString("group", "artists")) {
            "artists" -> ArtistBrowseList(base, browseOptions)
            "backstage" -> ArtistBrowseList.backstage(base, browseOptions)
            else -> error("Unknown browse group.")
        }
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            val event = step.getJSONObject("event")
            val expectedView = step.optJSONObject("view")
            val effects: JSONArray
            val actual: JSONObject
            if (path.contains("feed-page")) {
                effects = JSONArray(feed.update(feedEvent(event)).map { effect(it) })
                val page = feed.view(language = "en")
                for (expected in step.optJSONArray("page_buttons")?.objects().orEmpty()) {
                    val language = expected.text("language")
                    val view = feed.view(language)
                    val reason = expected.get("reason") as? String
                    val button = pageButton(PageButtonState.Release(LibraryItemState.NotInLibrary,
                        PageLibrary(false, view.canAddRelease), view.addReleaseReason, 0u), language)
                    check(view.addReleaseReason == reason && button.reason == reason
                        && button.hint == expected.get("hint") as? String
                        && button.action == PageButtonAction.valueOf(expected.text("action").uppercase())) {
                        "feed page button: $expected"
                    }
                }
                actual = feedView(page)
                addRowLines(actual, step.optJSONObject("expect") ?: expectedView, page.rows.map { it.lines })
                if (step.has("expect") || expectedView?.has("has_live_item") == true) {
                    actual.put("has_live_item", page.hasLiveItem)
                }
                if ((step.optJSONObject("expect") ?: expectedView)?.has("live_row") == true) {
                    actual.put("live_row", page.liveRow?.let(::feedLiveRow) ?: JSONObject.NULL)
                }
                step.optJSONObject("expect")?.let { expected ->
                    actual.put("explicit", explicitFeedView(page))
                    if (expected.has("episodes")) actual.put("episodes", page.episodes?.let(::arrangementJSON) ?: JSONObject.NULL)
                    if (expected.has("section_lists")) actual.put("section_lists", JSONArray(page.works!!.sections.map(::sectionControls)))
                    if (expected.has("artist_play")) {
                        val releases = page.works!!.listed.map { row ->
                            ArtistRelease(row.newestItemAt, listOf(headerItem(obj(
                                "feed_guid" to row.feedGuid, "track_guid" to row.feedGuid, "title" to row.title,
                                "audio_url" to "https://audio.example/track.mp3",
                            ))))
                        }
                        actual.put("artist_play", JSONArray(artistPlayItems(releases).map { it.trackGuid }))
                    }
                }
            } else if (path.contains("node-options")) {
                step.checkKeys("event", "effects", "view")
                event.checkKeys("type", "status", "body", "body_text")
                effects = JSONArray()
                actual = nodeView(nodeOptions(event.getInt("status").toUShort(), body(event))).put("url", nodeOptionsUrl(base))
            } else if (path.contains("artist-browse")) {
                step.checkKeys("event", "effects", "view", "needs")
                effects = JSONArray(browse.update(browseEvent(event)).map { effect(it) })
                val view = browse.view(language = "en")
                actual = browseView(view)
                addRowLines(actual, expectedView, view.rows.map { it.lines })
                if (expectedView?.has("row_ids") == true) {
                    actual.remove("rows")
                    actual.put("row_ids", JSONArray(view.rows.map { it.id }))
                }
                if (expectedView?.has("layout") == true) actual.put("layout", phoneLayouts.entries.first { it.value == view.layout }.key)
                if (expectedView?.has("menu") == true) actual.put("menu", view.menu?.let(::listMenuJSON) ?: JSONObject.NULL)
                if (expectedView?.has("explicit_unknown") == true) actual.put("explicit_unknown", view.explicitUnknown)
                if (expectedView?.has("marks") == true) actual.put("marks", JSONArray(view.rows.map { it.isExplicit }))
            } else if (path.contains("recent-tracks")) {
                effects = JSONArray(tracks.update(tracksEvent(event)).map { effect(it) })
                val view = tracks.view(language = "en")
                actual = tracksView(view)
                addRowLines(actual, expectedView, view.rows.map { it.lines })
            } else if (path.contains("recent-feeds")) {
                effects = JSONArray(recent.update(recentEvent(event)).map { effect(it) })
                val language = step.optString("language", "en")
                val view = recent.view(language)
                keptSinglesPage = checkSingles(step, recent, view, language, keptSinglesPage)
                actual = recentView(view, expectedView)
                addRowLines(actual, expectedView, view.rows.map { it.lines })
                if (expectedView?.has("section_lists") == true) actual.put("section_lists", JSONArray(view.sections.map(::sectionControls)))
                if (expectedView?.has("marks") == true) actual.put("marks", JSONArray(view.rows.map { it.isExplicit }))
                if (expectedView?.has("explicit_unknown") == true) actual.put("explicit_unknown", view.explicitUnknown)
            } else if (path.contains("live-tab")) {
                effects = JSONArray(live.update(liveEvent(event)).map { effect(it) })
                actual = liveView(live.view(language = "en"))
            } else {
                effects = JSONArray(names.update(namesEvent(event)).map { effect(it) })
                val view = names.view(language = "en")
                actual = namesView(view)
                if (expectedView?.has("explicit_unknown") == true) actual.put("explicit_unknown", view.explicitUnknown)
                if (expectedView?.has("marks") == true) actual.put("marks", JSONArray(view.rows.map { it.isExplicit }))
            }
            check(json(effects) == json(step.getJSONArray("effects"))) {
                "$path ${c.text("name")} step $index: effects $effects"
            }
            if (step.has("expect")) { checkSubset(actual, step.get("expect")) } else {
            val expected = step.getJSONObject("view")
            if (path.contains("live-tab") && !expected.has("filter")) expected.put("filter", "off")
            if (path.contains("artist-browse")) {
                for (row in expected.optJSONArray("rows")?.objects().orEmpty()) {
                    if (!row.has("cover_image_urls")) row.put("cover_image_urls", JSONArray())
                }
            } else if (path.contains("node-options")) {
                val list = expected.getJSONObject("list")
                if (!list.has("search_agreed_role_other_than")) list.put("search_agreed_role_other_than", false)
                if (!expected.has("browse_agreed_role_other_than")) expected.put("browse_agreed_role_other_than", false)
            }
            check(json(actual) == json(expected)) {
                "$path ${c.text("name")} step $index: view $actual"
            }
            }
            for (check in step.optJSONArray("needs")?.objects().orEmpty()) {
                val row = check.optString("row").takeUnless { check.isNull("row") }
                val actual = if (path.contains("artist-browse")) {
                    check.checkKeys("edge", "row", "expected")
                    when (check.text("edge")) {
                        "start" -> browse.needsEarlier(row)
                        "end" -> browse.needsMore(row)
                        else -> error("unknown edge")
                    }
                } else {
                    check(check.text("edge") == "end")
                    if (path.contains("recent-tracks")) tracks.needsMore(row) else recent.needsMore(row)
                }
                check(actual == check.getBoolean("expected")) { "$path step $index: needs $check" }
            }
            count += 1
        }
    }
    println("Kotlin binding: ${cases.size} cases ($count steps) of $path pass.")
}

private fun liveEvent(value: JSONObject): LiveTabEvent {
    val now = value.optLong("now_ms", 0).toULong()
    val unix = value.optLong("unix_secs", 0)
    fun strings(key: String) = value.getJSONArray(key).let { rows -> (0 until rows.length()).map { rows.getString(it) } }
    return when (value.text("type")) {
        "segment" -> LiveTabEvent.Segment(liveSegment(value.text("segment")), now, unix)
        "stations" -> LiveTabEvent.Stations(strings("feed_guids"))
        "filter" -> LiveTabEvent.Filter(if (value.isNull("text")) null else ListFilter(value.optBoolean("show_explicit"), value.text("text"), filterFields(value.optJSONObject("capabilities") ?: JSONObject())))
        "open" -> LiveTabEvent.Open(strings("feeds"), now, unix)
        "follows" -> LiveTabEvent.Follows(strings("feeds"), now, unix)
        "response" -> LiveTabEvent.Response(value.getLong("request").toULong(), value.getInt("status").toUShort(),
            if (value.isNull("retry_after")) null else value.text("retry_after"), body(value), now)
        "network_failed" -> LiveTabEvent.NetworkFailed(value.getLong("request").toULong())
        "clock" -> LiveTabEvent.Clock(now, unix)
        "app_resumed" -> LiveTabEvent.AppResumed(now, unix)
        "app_paused" -> LiveTabEvent.AppPaused
        "closed" -> LiveTabEvent.Closed
        else -> error("unknown event")
    }
}
private fun liveRow(row: LiveTabRow): JSONObject = obj(
    "group" to if (row.group == MediumGroup.MUSIC) "music" else "podcast", "status" to row.status, "added" to row.added,
    "id" to row.id, "section" to when (row.section) {
        LiveTabSection.LIVE_NOW -> "live_now"
        LiveTabSection.STARTING_SOON -> "starting_soon"
        LiveTabSection.RECENTLY_LIVE -> "recently_live"
    }, "feed_guid" to row.feedGuid, "title" to row.title, "feed_title" to row.feedTitle,
    "image_url" to row.imageUrl, "scheduled_start" to row.scheduledStart, "scheduled_end" to row.scheduledEnd,
    "stream_url" to row.streamUrl, "candidates" to candidatesJson(row.candidates), "shows_live_dot" to row.showsLiveDot, "can_play" to row.canPlay,
    "live_values" to JSONArray(row.liveValues.map { obj("uri" to it.uri, "protocol" to it.protocol) }),
)
private fun liveView(view: LiveTabView) = obj(
    "segments" to JSONArray(view.segments.map { liveSegmentText(it) }), "segment" to liveSegmentText(view.segment),
    "music" to catalogView(view.music), "podcasts" to catalogView(view.podcasts), "filter" to filterState(view.filter),
    "live_now" to JSONArray(view.liveNow.map { liveRow(it) }),
    "starting_soon" to JSONArray(view.startingSoon.map { liveRow(it) }),
    "recently_live" to JSONArray(view.recentlyLive.map { liveRow(it) }),
    "state" to state(view.state), "read_at_ms" to view.readAtMs?.toLong(),
)

private fun filterState(value: FilterState): String = when (value) {
    FilterState.Off -> "off"
    FilterState.Full -> "full"
    is FilterState.Partial -> "partial"
    FilterState.NoRow -> "no_row"
    is FilterState.TooManyExclusions -> "too_many_exclusions"
}
private fun filterRoute(key: String): ListRoute = when (key) {
    "feeds/recent" -> ListRoute.FEEDS_RECENT
    "feeds/by-name" -> ListRoute.FEEDS_BY_NAME
    "feeds/playlist-publishers" -> ListRoute.PLAYLIST_PUBLISHERS
    "artist-names" -> ListRoute.ARTIST_NAMES
    "live-items" -> ListRoute.LIVE_ITEMS
    "recent-tracks" -> ListRoute.RECENT_TRACKS
    else -> error("route")
}
private fun filterFields(value: JSONObject) = nodeOptions(200u, value.toString().toByteArray()).filterFields
private fun runFilterCases(path: String) {
    val file = JSONObject(File(path).readText())
    val fields = filterFields(file.getJSONObject("capabilities"))
    for (item in file.getJSONArray("param_cases").objects()) {
        val supported = item.optJSONObject("capabilities")?.let { filterFields(it) } ?: fields
        val result = listFilterParams(ListFilter(item.optBoolean("show_explicit"), item.text("text"), supported), filterRoute(item.text("route")),
            if (item.isNull("medium")) null else item.text("medium"), "en")
        check(filterState(result.state) == item.text("state")) { "filter state: $item" }
        check(json(JSONArray(result.params.map { listOf(it.name, it.value) })) == json(item.getJSONArray("params"))) { "filter params: $item" }
        val missing = (result.state as? FilterState.Partial)?.missing ?: emptyList()
        check(json(JSONArray(missing)) == json(item.getJSONArray("missing"))) { "filter missing: $item" }
        (result.state as? FilterState.Partial)?.let {
            check(it.note.startsWith("This list does not apply ") && it.note.endsWith(" of the saved filter"))
        }
    }
    val staleBody = """{"data":[],"pagination":{"has_more":false,"cursor":null}}""".toByteArray()
    for (item in file.getJSONArray("list_cases").objects()) {
        val recent = RecentFeedsList("https://node.example")
        val names = if (item.text("list") == "release_names") ArtistNamesList.releases("https://node.example")
            else ArtistNamesList("https://node.example")
        val browse = ArtistBrowseList.backstage("https://node.example", nodeOptions(0u, byteArrayOf()))
        val tracks = RecentTracksList("https://node.example")
        val live = LiveTabList("https://node.example")
        live.update(LiveTabEvent.Segment(LiveSegment.MY_STATIONS,0u,0))
        val search = SearchList("https://node.example", SearchListOptions(SearchPlanOptions(false, false, false), false, item.optBoolean("podcasts")))
        val supported = item.optJSONObject("capabilities")?.let(::filterFields) ?: fields
        for (step in item.getJSONArray("steps").objects()) {
            val event = step.getJSONObject("event")
            val kind = event.text("type")
            val filter = ListFilter(event.optBoolean("show_explicit"), event.optString("text", ""), supported)
            val request = event.optLong("request", 0).toULong()
            val responseBody = event.optJSONObject("body")?.toString()?.toByteArray() ?: staleBody
            val status: UShort = if (kind == "stale") 429u else 200u
            val expectedRows = step.getInt("rows")
            val effects: List<ListEffect>
            val applied: FilterState
            fun checkExplicit(unknown: Boolean, marks: List<Boolean>) {
                if (step.has("explicit_unknown")) check(unknown == step.getBoolean("explicit_unknown")) { "$step" }
                step.optJSONArray("marks")?.let { expected ->
                    check(marks == (0 until expected.length()).map(expected::getBoolean)) { "$step" }
                }
            }
            when (item.text("list")) {
                "recent" -> {
                    val action = when (kind) {
                        "load_more" -> RecentFeedsEvent.LoadMore
                        "open" -> RecentFeedsEvent.Open(RecentFeedsQuery(null, event.optString("medium").takeIf { it.isNotEmpty() }, null))
                        "filter" -> RecentFeedsEvent.Filter(filter)
                        else -> RecentFeedsEvent.Response(request, status, null, responseBody, 0u)
                    }
                    effects = recent.update(action)
                    val view = recent.view(language = "en")
                    check(view.rows.size == expectedRows)
                    checkExplicit(view.explicitUnknown, view.rows.map { it.isExplicit })
                    applied = view.filter
                }
                "names", "release_names" -> {
                    val action = when (kind) {
                        "open" -> ArtistNamesEvent.Open("rain")
                        "filter" -> ArtistNamesEvent.Filter(filter)
                        else -> ArtistNamesEvent.Response(request, status, null, responseBody, 0u)
                    }
                    effects = names.update(action)
                    val view = names.view(language = "en")
                    check(view.rows.size == expectedRows)
                    checkExplicit(view.explicitUnknown, view.rows.map { it.isExplicit })
                    applied = view.filter
                }
                "live" -> {
                    val action = when (kind) {
                        "open" -> LiveTabEvent.Open(listOf("feed"), 0u, 0)
                        "filter" -> LiveTabEvent.Filter(filter)
                        else -> LiveTabEvent.Response(request, status, null, responseBody, 0u)
                    }
                    effects = live.update(action)
                    val view = live.view(language = "en")
                    val rows = view.liveNow + view.startingSoon + view.recentlyLive
                    check(rows.size == expectedRows)
                    checkExplicit(view.explicitUnknown, rows.map { it.isExplicit })
                    applied = view.filter
                }
                "browse" -> {
                    val action = when (kind) {
                        "open" -> ArtistBrowseEvent.Open
                        "load_more" -> ArtistBrowseEvent.LoadMore
                        "filter" -> ArtistBrowseEvent.Filter(filter)
                        else -> ArtistBrowseEvent.Response(request, status, null, responseBody, 0u)
                    }
                    effects = browse.update(action)
                    val view = browse.view(language = "en")
                    check(view.rows.size == expectedRows)
                    checkExplicit(view.explicitUnknown, view.rows.map { it.isExplicit })
                    applied = view.filter
                }
                "tracks" -> {
                    val action = when (kind) {
                        "open" -> RecentTracksEvent.Open
                        "load_more" -> RecentTracksEvent.LoadMore
                        "filter" -> RecentTracksEvent.Filter(filter)
                        else -> RecentTracksEvent.Response(request, status, null, responseBody, 0u)
                    }
                    effects = tracks.update(action)
                    val view = tracks.view(language = "en")
                    check(view.rows.size == expectedRows)
                    checkExplicit(view.explicitUnknown, view.rows.map { it.isExplicit })
                    applied = view.filter
                }
                else -> {
                    val action = when (kind) {
                        "open" -> SearchListEvent.Open(event.optString("text", if (item.text("list") == "search_empty") "" else "rain"))
                        "filter" -> SearchListEvent.Filter(filter)
                        else -> SearchListEvent.Response(request, status, null, responseBody, 0u)
                    }
                    effects = search.update(action)
                    val view = search.view(language = "en")
                    check(view.scopes.sumOf { it.rows.size } == expectedRows)
                    val rows = view.scopes.flatMap { it.rows } + view.publishers + view.all.releases +
                        view.all.tracks + view.all.publishers + view.all.podcasts.orEmpty()
                    checkExplicit(view.explicitUnknown, rows.map { it.isExplicit })
                    step.optJSONArray("search_unknown")?.let { expected ->
                        check(view.scopes.map { it.explicitUnknown } + view.all.explicitUnknown ==
                            (0 until expected.length()).map(expected::getBoolean))
                    }
                    step.optJSONArray("scope_filters")?.let { states ->
                        check(view.scopes.map { filterState(it.filter) } == (0 until states.length()).map { states.getString(it) })
                    }
                    if (filterState(view.filter) in listOf("no_row", "too_many_exclusions")) {
                        check(view.scopes.all { state(it.state) == "idle" })
                    }
                    applied = view.filter
                }
            }
            val sent = JSONArray(effects.map { when (it) {
                is ListEffect.Send -> obj("request" to it.request.toLong(), "url" to it.url)
                is ListEffect.WakeAt -> obj("wake" to it.atMs.toLong())
            } })
            check(json(sent) == json(step.getJSONArray("sends"))) { "saved filter effects: $sent" }
            check(filterState(applied) == step.text("state")) { "saved filter state: $step" }
        }
    }
    println("Kotlin binding: list-filter-cases.json passes.")
}


private fun pageDownloadState(state: JSONObject): LibraryItemState = when (state.text("type")) {
    "not_in_library" -> LibraryItemState.NotInLibrary
    "in_library" -> LibraryItemState.InLibrary
    "queued" -> LibraryItemState.Queued
    "downloading" -> LibraryItemState.Downloading(state.getDouble("fraction"))
    "partly" -> LibraryItemState.Partly(state.getLong("downloaded").toUInt(), state.getLong("of").toUInt())
    "downloaded" -> LibraryItemState.Downloaded
    "failed" -> LibraryItemState.Failed
    else -> error("Unknown download state.")
}

private fun runPageActions(path: String) {
    val file = JSONObject(File(path).readText())
    val cases = file.getJSONArray("cases").objects()
    for (c in cases) {
        for (key in listOf("owner", "source")) check(c.text(key).isNotEmpty())
        val downloads = c.optJSONObject("downloads")?.let {
            val states = it.getJSONArray("states")
            PageDownloads(it.getBoolean("complete"), (0 until states.length()).map { index ->
                val track = states.optJSONObject(index)
                val block = track?.optString("play_block")?.takeIf { it.isNotEmpty() }?.let { PlayBlock.valueOf(it.uppercase()) }
                val state = if (track?.has("state") == true) track.optJSONObject("state") else track
                PageTrackDownload(state?.let(::pageDownloadState), block)
            })
        }
        val actual = pageActions(PageKind.valueOf(c.text("kind").uppercase()),
            if (c.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC, c.flag("can_play"), c.flag("has_funding"), c.optBoolean("has_information"),
            c.getLong("track_count").toUInt(), c.optBoolean("complete_tracks", true), downloads,
            c.optJSONObject("library")?.let(::pageLibrary),
            c.getBoolean("private_feed"), language = c.optString("language", "en"))
        val expected = obj("play" to c.get("play"), "right" to c.get("right"), "menu" to c.get("menu"),
            "download_word" to c.get("download_word"), "remove_downloads_word" to c.get("remove_downloads_word"))
        check(actual.information == c.optBoolean("information")) { "Information button: $c" }
        check(actual.stopDownloadsWord == c.opt("stop_downloads_word") as? String) { "Stop downloads word: $c" }
        check(json(actionsJSON(actual)) == json(expected)) { "page actions: $c" }
    }
    val buttonCases = file.getJSONArray("page_button_cases").objects()
    for (c in buttonCases) {
        val input = c.getJSONObject("state")
        val state = when (input.text("type")) {
            "release" -> PageButtonState.Release(pageDownloadState(input.getJSONObject("state")),
                pageLibrary(input.getJSONObject("library")), input.opt("add_reason") as? String, input.getLong("track_count").toUInt())
            "follow" -> PageButtonState.Follow(input.getBoolean("following"))
            else -> error("Unknown page button state.")
        }
        val actual = pageButton(state, c.text("language"))
        val action = PageButtonAction.valueOf(c.text("action").uppercase())
        val hint = if (c.get("hint") == JSONObject.NULL) null else c.text("hint")
        check(actual.action == action && actual.hint == hint && actual.reason == c.get("reason") as? String) {
            "page button: $c"
        }
    }
    for (c in file.getJSONArray("follow_word_cases").objects()) {
        check(pageFollowWord(c.flag("following"), language = "en") == c.text("word")) { "follow word: $c" }
    }
    // A show and an episode open in the group podcast (musicindex ADR 0149 R-PODSEARCH-1 item 5).
    check(rowTargetPageOpen(SearchListRowTarget.Show("s", "Show"))
        == FeedPageEvent.Open(FeedPageKind.RELEASE, "s", null, MediumGroup.PODCAST))
    check(rowTargetPageOpen(SearchListRowTarget.Episode("s", "e", "Episode"))
        == FeedPageEvent.Open(FeedPageKind.RELEASE, "s", "e", MediumGroup.PODCAST))
    check(rowTargetPageOpen(SearchListRowTarget.Release("r", "Album"))
        == FeedPageEvent.Open(FeedPageKind.RELEASE, "r", null, MediumGroup.MUSIC))
    check(rowTargetPageOpen(SearchListRowTarget.Search("Band")) == null)
    val reverseCases = file.getJSONArray("reverse_cases").objects()
    check(reverseCases.isNotEmpty())
    for (c in reverseCases) {
        for (key in listOf("owner", "source")) check(c.text(key).isNotEmpty())
        val kind = PageKind.valueOf(c.text("kind").uppercase())
        val count = c.getLong("track_count").toUInt()
        val reversed = c.flag("reversed")
        val order = pageTrackOrder(kind, count, reversed).map { it.toLong() }
        val item = pageReverseItem(kind, count, reversed, language = "en")?.let {
            obj("title" to it.title, "accessible_name" to it.accessibleName, "is_on" to it.isOn)
        }
        check(canMoveRows(kind, reversed) == c.flag("can_move")) { "page move: $c" }
        check(pageHasReverse(kind, count) == !c.isNull("item")) { "page reverse: $c" }
        check(json(obj("order" to order, "item" to item)) == json(obj("order" to c.get("order"), "item" to c.get("item")))) { "page reverse: $c" }
    }
    println("Kotlin binding: ${cases.size} page action cases, ${buttonCases.size} page button cases and ${reverseCases.size} reverse cases pass.")
}
private fun feedEvent(value: JSONObject): FeedPageEvent = when (value.text("type")) {
    "lists" -> FeedPageEvent.Lists(listSelections(value))
    "explicit_items" -> {
        val tracks = value.getJSONObject("tracks")
        FeedPageEvent.ExplicitItems(value.flag("show"), SavedItems(
            value.getJSONArray("feed_guids").strings(),
            tracks.keySet().associateWith { tracks.getJSONArray(it).strings() },
        ))
    }
    "node_options" -> FeedPageEvent.NodeOptions(nodeOptions(200u, body(value)))
    // An open case with no group key is in the group music.
    "open" -> FeedPageEvent.Open(feedKind(value.text("kind")), value.text("feed_guid"),
        if (value.isNull("track_guid")) null else value.text("track_guid"),
        if (value.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC)
    "response" -> FeedPageEvent.Response(value.getLong("request").toULong(), value.getInt("status").toUShort(),
        if (value.isNull("retry_after")) null else value.text("retry_after"), body(value), value.getLong("now_ms").toULong(), value.optLong("unix_secs"))
    "network_failed" -> FeedPageEvent.NetworkFailed(value.getLong("request").toULong())
    "clock" -> FeedPageEvent.Clock(value.getLong("now_ms").toULong(), value.optLong("unix_secs"))
    "app_resumed" -> FeedPageEvent.AppResumed(value.getLong("now_ms").toULong(), value.optLong("unix_secs"))
    "app_paused" -> FeedPageEvent.AppPaused
    "closed" -> FeedPageEvent.Closed
    else -> error("unknown feed event")
}
private fun feedLiveRow(row: FeedLiveRow): JSONObject = obj(
    "state" to stationRowState(row.state), "live_item_guid" to row.liveItemGuid, "title" to row.title,
    "candidates" to candidatesJson(row.candidates),
    "play_item" to row.playItem?.let { item ->
        liveRow(item).put("versions", candidatesJson(item.versions)).put("is_explicit", item.isExplicit)
    },
)
private fun feedKind(name: String): FeedPageKind = when (name) {
    "artist" -> FeedPageKind.ARTIST_PUBLISHER
    else -> FeedPageKind.valueOf(name.uppercase())
}
private fun feedKindText(kind: FeedPageKind): String = when (kind) {
    FeedPageKind.ARTIST_PUBLISHER -> "artist"
    else -> kind.name.lowercase()
}
internal fun rowLineJSON(line: RowLine): JSONObject = obj(
    "dot" to line.dot?.let { obj("color" to it.color.name.lowercase(), "hollow" to it.hollow) },
    "parts" to JSONArray(line.parts.map { part ->
        when (part) {
            is RowPart.Type -> obj("type" to "type", "word" to part.word)
            is RowPart.Date -> obj("type" to "date", "unix_secs" to part.unixSecs, "part" to part.part.name.lowercase())
            is RowPart.State -> obj("type" to "state", "word" to part.word)
            is RowPart.Credit -> obj("type" to "credit", "text" to part.text, "fallback" to part.fallback)
            is RowPart.FeedName -> obj("type" to "feed_name", "text" to part.text)
            is RowPart.ItemTitle -> obj("type" to "item_title", "text" to part.text)
            is RowPart.Count -> obj("type" to "count", "kind" to part.kind.name.lowercase(),
                "value" to part.value.jsonNumber(), "text" to part.text)
            is RowPart.Duration -> obj("type" to "duration", "secs" to part.secs)
            is RowPart.TimeLeft -> obj("type" to "time_left", "text" to part.text)
            is RowPart.Played -> obj("type" to "played", "word" to part.word)
            is RowPart.DateRange -> obj("type" to "date_range", "oldest" to part.oldest, "newest" to part.newest)
            is RowPart.LiveNow -> obj("type" to "live_now", "word" to part.word)
            is RowPart.StartTime -> obj("type" to "start_time", "unix_secs" to part.unixSecs)
            is RowPart.NewItem -> obj("type" to "new_item", "text" to part.text)
        }
    }),
)
private fun workJSON(w: PageWork): JSONObject = obj(
    "feed_guid" to w.feedGuid, "title" to w.title, "title_is_fallback" to w.titleIsFallback, "image_url" to w.imageUrl,
    "kind" to w.kind?.name?.lowercase(),
    "newest_item_at" to w.newestItemAt, "state" to w.state.name.lowercase(),
    "line" to w.line?.let(::rowLineJSON), "target" to feedTarget(w.target),
)
private fun feedTarget(value: SearchListRowTarget): JSONObject = when (value) {
    is SearchListRowTarget.Release -> obj("kind" to "release", "feed_guid" to value.feedGuid, "title" to value.title)
    is SearchListRowTarget.Show -> obj("kind" to "show", "feed_guid" to value.feedGuid, "title" to value.title)
    is SearchListRowTarget.Track -> obj("kind" to "track", "feed_guid" to value.feedGuid,
        "track_guid" to value.trackGuid, "title" to value.title)
    is SearchListRowTarget.Episode -> obj("kind" to "episode", "feed_guid" to value.feedGuid,
        "track_guid" to value.trackGuid, "title" to value.title)
    is SearchListRowTarget.Playlist -> obj("kind" to "playlist", "feed_guid" to value.feedGuid, "title" to value.title)
    is SearchListRowTarget.ArtistPublisher -> obj("kind" to "artist_publisher", "feed_guid" to value.feedGuid, "name" to value.name)
    is SearchListRowTarget.ArtistName -> obj("kind" to "artist_name", "artist_key" to value.artistKey, "name" to value.name)
    is SearchListRowTarget.Curator -> obj("kind" to "curator", "feed_guid" to value.feedGuid, "name" to value.name)
    is SearchListRowTarget.Search -> obj("kind" to "search", "query" to value.query)
}
private fun pageLibrary(input: JSONObject) =
    PageLibrary(input.getBoolean("in_library"), input.getBoolean("can_add"))

private fun feedView(view: FeedPageView): JSONObject = obj(
    "kind" to view.kind?.let { feedKindText(it) }, "state" to state(view.state), "can_play" to view.canPlay,
    "works" to view.works?.let { w -> obj("listed" to JSONArray(w.listed.map { workJSON(it) }), "claims" to JSONArray(w.claims.map { workJSON(it) }), "sections" to JSONArray(w.sections.map(::sectionJSON))) },
    "can_add_release" to view.canAddRelease,
    "footer" to view.footer?.let { obj("date" to it.date, "total" to it.total) },
    "release" to view.release?.let { releaseJSON(it) },
    "header" to view.header?.let { h -> obj(
        "kind" to h.kind.name.lowercase(), "title" to h.title, "type_word" to h.typeWord, "image_url" to h.imageUrl,
        "subtitle" to h.subtitle?.let { s -> obj("text" to s.text, "is_fallback" to s.isFallback, "link" to s.link?.let { feedTarget(it) }, "state" to s.state?.name?.lowercase()) },
        "funding_links" to JSONArray(h.fundingLinks.map { obj("url" to it.url, "label" to it.label, "shown_text" to it.shownText) }),
        "actions" to actionsJSON(h.actions), "metadata_line" to h.metadataLine?.let { lineJSON(it) }, "description" to h.description,
    ) }, "rows" to JSONArray(view.rows.map { r -> obj(
        "id" to r.id.toLong(), "title" to r.title, "title_is_fallback" to r.titleIsFallback, "artist" to r.artist,
        "image_url" to r.imageUrl, "pending" to r.pending, "queue_index" to r.queueIndex?.toLong(),
        "item" to r.item?.let { i -> obj(
            "feed_guid" to i.feedGuid, "track_guid" to i.trackGuid, "title" to i.title, "artist" to i.artist,
            "duration_secs" to i.durationSecs, "image_url" to i.imageUrl, "audio_url" to i.audioUrl, "candidates" to candidatesJson(i.candidates),
        ) },
    ) }),
)

private fun explicitFeedView(view: FeedPageView): JSONObject = obj(
    "release_add" to view.release?.let { release ->
        try {
            val saved = libraryAddItems(LibraryAddTarget.ReleaseFeed(release.feedGuid, view.group), view)
            (saved as? LibraryAddItems.Release)?.let {
                obj("tracks" to JSONArray(it.release.tracks.map { track -> listOf(track.trackGuid, track.isExplicit) }))
            }
        } catch (_: LibraryAddException.HiddenTracks) {
            obj("error" to "hidden_tracks")
        } catch (_: LibraryAddException) {
            null
        }
    },
    "row_blocks" to JSONArray(view.rows.map { it.playBlock?.name?.lowercase() ?: JSONObject.NULL }),
    "queue_at_rows" to JSONArray(view.rows.map { pageQueue(view.rows, it.id)?.start?.toLong() ?: JSONObject.NULL }),
    "withheld" to view.isWithheld,
    "note" to view.explicitNote,
    "unknown" to view.explicitUnknown,
    "hidden_count" to view.hiddenCount.toLong(),
    "header_mark" to view.header?.isExplicit,
    "release_mark" to view.release?.isExplicit,
    "has_information" to (view.header?.information != null),
    "row_marks" to JSONArray(view.rows.map { it.isExplicit }),
    "item_marks" to JSONArray(view.rows.mapNotNull { it.item?.isExplicit }),
    "queue" to pageQueue(view.rows, null)?.let { JSONArray(it.items.map { item -> item.trackGuid }) },
)

private fun releaseJSON(r: FeedPageRelease): JSONObject = obj(
    "feed_guid" to r.feedGuid,
    "title" to r.title,
    "release_date" to r.releaseDate,
    "image_url" to r.imageUrl,
    "release_kind" to r.releaseKind,
    "track_count" to r.trackCount.toLong(),
    "type_word" to r.typeWord,
    "release_artist" to r.releaseArtist,
    "release_artist_source" to r.releaseArtistSource,
    "publishers" to JSONArray(r.publishers.map { p -> obj(
        "feed_guid" to p.feedGuid,
        "remote_feed_title" to p.remoteFeedTitle,
        "remote_release_artist" to p.remoteReleaseArtist,
        "remote_release_artist_source" to p.remoteReleaseArtistSource,
        "two_way_validated" to p.twoWayValidated,
        "role_agreement" to p.roleAgreement,
        "publisher_rel" to p.publisherRel,
        "music_rel" to p.musicRel
    ) }),
)
private fun publisherInput(p: JSONObject) = ReleasePublisherLink(
    feedGuid = p.text("feed_guid"),
    remoteFeedTitle = if (p.isNull("remote_feed_title")) null else p.text("remote_feed_title"),
    remoteReleaseArtist = if (p.isNull("remote_release_artist")) null else p.text("remote_release_artist"),
    remoteReleaseArtistSource = if (p.isNull("remote_release_artist_source")) null else p.text("remote_release_artist_source"),
    twoWayValidated = p.flag("two_way_validated"),
    roleAgreement = if (p.isNull("role_agreement")) null else p.text("role_agreement"),
    publisherRel = if (p.isNull("publisher_rel")) null else p.text("publisher_rel"),
    musicRel = if (p.isNull("music_rel")) null else p.text("music_rel")
)
private fun runLibraryTracks(path: String) {
    val cases = JSONObject(File(path).readText()).getJSONArray("cases").objects()
    for (c in cases) {
        for (key in listOf("owner", "source")) check(c.text(key).isNotEmpty())
        val i = c.getJSONObject("item")
        val r = c.getJSONObject("release")
        val item = FeedPageItem(
            isExplicit = false,
            group = MediumGroup.MUSIC,
            feedGuid = i.text("feed_guid"),
            trackGuid = i.text("track_guid"),
            title = i.text("title"),
            artist = if (i.isNull("artist")) null else i.text("artist"),
            imageUrl = if (i.isNull("image_url")) null else i.text("image_url"),
            audioUrl = i.text("audio_url"),
            candidates = readCandidates(i, i.text("audio_url")), versions = emptyList(),
            durationSecs = if (i.isNull("duration_secs")) null else i.getLong("duration_secs")
        )
        val release = FeedPageRelease(
            isExplicit = false,
            feedGuid = r.text("feed_guid"),
            title = r.text("title"),
            releaseDate = if (r.isNull("release_date")) null else r.getLong("release_date"),
            imageUrl = if (r.isNull("image_url")) null else r.text("image_url"),
            releaseKind = if (r.isNull("release_kind")) null else r.text("release_kind"),
            trackCount = r.getLong("track_count").toULong(),
            typeWord = if (r.isNull("type_word")) null else r.text("type_word"),
            releaseArtist = if (r.isNull("release_artist")) null else r.text("release_artist"),
            releaseArtistSource = if (r.isNull("release_artist_source")) null else r.text("release_artist_source"),
            publishers = r.getJSONArray("publishers").objects().map { publisherInput(it) }
        )
        val result = feedPageLibraryTrack(item, release)
        val actual = obj(
            "feed_guid" to result.feedGuid,
            "track_guid" to result.trackGuid,
            "title" to result.title,
            "artist" to result.artist,
            "image_url" to result.imageUrl,
            "audio_url" to result.audioUrl,
            "candidates" to candidatesJson(result.candidates),
            "duration_secs" to result.durationSecs
        )
        check(json(actual) == json(c.getJSONObject("expected"))) { "Library track: $c" }
    }
    println("Kotlin binding: ${cases.size} Library track cases pass.")
}

// Rainbrook ADR 0050 items 22, 23, 26, 27 and 29.
private fun runRailCases(path: String) {
    val file = JSONObject(File(path).readText())
    for (key in listOf("letters", "at", "marked", "step")) {
        val cases = file.getJSONArray(key).objects()
        check(cases.isNotEmpty())
        for (c in cases) {
            val reverse = c.optBoolean("reverse")
            val actual: Any? = when (key) {
                "letters" -> JSONArray(railLetters(c.getLong("positions").toUInt(), reverse))
                "at" -> railLetterAt(when (c.get("fraction")) {
                    "nan" -> Double.NaN
                    "infinity" -> Double.POSITIVE_INFINITY
                    "-infinity" -> Double.NEGATIVE_INFINITY
                    else -> c.getDouble("fraction")
                }, reverse)
                "marked" -> railMarkedLetter(c.text("letter"), c.getLong("positions").toUInt(), reverse)
                else -> railLetterStep(c.text("letter"), c.getInt("offset"), reverse)
            }
            check(json(actual) == json(c.get("expected"))) { "${c.text("owner")}: ${c.text("name")}" }
        }
    }
    println("Kotlin binding: letter-rail-cases.json passes.")
}

// musicindex ADR 0174 R-NOTICE-2 and R-NOTICE-4.
private fun JSONObject.unsigned(key: String) = get(key).toString().toULong()
private fun ULong.jsonNumber() = java.math.BigInteger(toString())
private fun undoPillTime(value: JSONObject): UndoPillTime = when (value.text("type")) {
    "usual" -> UndoPillTime.Usual
    "at_least" -> UndoPillTime.AtLeast(value.unsigned("ms"))
    "until_next_action" -> UndoPillTime.UntilNextAction
    else -> error("Unknown pill time")
}
private fun pillEvent(value: JSONObject): PillEvent = when (value.text("type")) {
    "removed" -> {
        val removal = value.getJSONObject("removal")
        PillEvent.Removed(value.unsigned("undo"),
            Removal(RemovedItem.valueOf(removal.text("item").uppercase()), removal.text("title"),
                    removal.getLong("count").toUInt()),
            undoPillTime(value.getJSONObject("time")), value.unsigned("now_ms"))
    }
    "added" -> {
        val addition = value.getJSONObject("addition")
        val target = addition.getJSONObject("to")
        val to = when (target.text("type")) {
            "library_tracks" -> AddedTo.LibraryTracks
            "library_releases" -> AddedTo.LibraryReleases
            "downloads" -> AddedTo.Downloads
            "playlist" -> AddedTo.Playlist(target.text("title"))
            "up_next" -> AddedTo.UpNext(UpNextPlace.valueOf(target.text("place").uppercase()))
            "up_next_album" -> AddedTo.UpNextAlbum(target.text("title"))
            else -> error("Unknown addition destination")
        }
        PillEvent.Added(value.unsigned("undo"),
            Addition(to, addition.getLong("selected").toUInt(), addition.getLong("added").toUInt()),
            undoPillTime(value.getJSONObject("time")), value.unsigned("now_ms"))
    }
    "clock" -> PillEvent.Clock(value.unsigned("now_ms"))
    "action" -> PillEvent.Action
    "undo" -> PillEvent.Undo(value.unsigned("undo"), value.unsigned("now_ms"))
    "background" -> PillEvent.Background
    else -> error("unknown pill event")
}
private fun runPillCases(path: String) {
    val cases = JSONObject(File(path).readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty())
    for (c in cases) {
        for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
        val language = c.optString("language", "en")
        val model = PillModel()
        check(model.view(language = language).pill == null && model.view(language = language).undo == null)
        val steps = c.getJSONArray("steps").objects()
        check(steps.isNotEmpty())
        for ((index, step) in steps.withIndex()) {
            val result = JSONArray(model.update(pillEvent(step.getJSONObject("event"))).map { effect ->
                when (effect) {
                    is UndoEnd.PutBack -> obj("type" to "put_back", "undo" to effect.undo.jsonNumber())
                    is UndoEnd.Discard -> obj("type" to "discard", "undo" to effect.undo.jsonNumber())
                    is UndoEnd.KeepAddition -> obj("type" to "keep_addition", "undo" to effect.undo.jsonNumber())
                }
            })
            val view = model.view(language = language)
            val actual = obj("pill" to view.pill?.let { pill -> obj(
                "number" to pill.number.jsonNumber(), "text" to pill.text,
                "undo" to pill.undo?.jsonNumber(), "undo_word" to pill.undoWord,
                "ends_at_ms" to pill.endsAtMs?.jsonNumber(),
            ) }, "undo" to view.undo?.jsonNumber())
            val label = "${c.text("name")} step $index"
            check(json(result) == json(step.get("result"))) { "$label: result $result" }
            check(json(actual) == json(step.getJSONObject("view"))) { "$label: view $actual" }
        }
        model.close()
    }
    println("Kotlin binding: ${cases.size} pill cases pass.")
}

private fun runStartTimeCases(path: String) {
    val cases = JSONObject(File(path).readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty())
    for (c in cases) {
        val language = c.text("language")
        val label = c.optString("text")
        if (label == "stream" || label == "live_now") {
            val actual = if (label == "live_now") stationLiveNowText(language) else stationStreamText(language)
            check(actual == c.text("expected")) { "${c.text("name")}: $actual" }
            continue
        }
        val input = c.getJSONObject("start")
        val start = StartTime(
            startUnix = input.getLong("start_unix"), nowUnix = input.getLong("now_unix"),
            startOffsetSeconds = input.getInt("start_offset_seconds"),
            nowOffsetSeconds = input.getInt("now_offset_seconds"),
            clock = input.text("clock"), date = input.text("date"))
        val actual = if (c.optString("text") == "next") {
            stationNextText(start = start, language = language)
        } else {
            startTimeText(start = start, language = language)
        }
        check(actual == c.text("expected")) { "${c.text("name")}: $actual" }
    }
    println("Kotlin binding: ${cases.size} start time cases pass.")
}

private fun liveSegment(text: String) = when (text) {
    "my_stations" -> LiveSegment.MY_STATIONS; "music" -> LiveSegment.MUSIC; "podcasts" -> LiveSegment.PODCASTS; else -> error("segment")
}
private fun liveSegmentText(value: LiveSegment) = when (value) {
    LiveSegment.MY_STATIONS -> "my_stations"; LiveSegment.MUSIC -> "music"; LiveSegment.PODCASTS -> "podcasts"
}
private fun catalogView(view: LiveSegmentView) = obj(
    "filter" to filterState(view.filter), "missing" to JSONArray((view.filter as? FilterState.Partial)?.missing.orEmpty()),
    "live_now" to JSONArray(view.liveNow.map { liveRow(it) }), "starting_soon" to JSONArray(view.startingSoon.map { liveRow(it) }),
    "state" to state(view.state), "read_at_ms" to view.readAtMs?.toLong(),
).apply {
    // A view with no note leaves out the key.
    view.note?.let { put("note", it) }
}
private fun checkSubset(actual: Any?, expected: Any?, context: String = "case") {
    when (expected) {
        is JSONObject -> { check(actual is JSONObject) { "$context: expected object, got $actual" }; for (key in expected.keySet()) { check(actual.has(key)) { "$context: missing $key" }; checkSubset(actual.get(key), expected.get(key), "$context.$key") } }
        is JSONArray -> { check(actual is JSONArray && actual.length() == expected.length()) { "$context: array $actual" }; for (i in 0 until expected.length()) checkSubset(actual.get(i), expected.get(i), "$context[$i]") }
        else -> check(actual.toString() == expected.toString()) { "$context: $actual != $expected" }
    }
}
private fun stationState(value: StationState): JSONObject = when (value) {
    StationState.Unread -> obj("type" to "unread")
    StationState.Loading -> obj("type" to "loading")
    StationState.OffAir -> obj("type" to "off_air")
    is StationState.Failed -> obj("type" to "failed", "text" to value.text, "failure" to value.failure.name.lowercase())
    is StationState.Ready -> obj("type" to "ready", "live_item_guid" to value.liveItemGuid, "status" to value.status)
}
private fun stationValues(values: List<LiveValueTag>) = JSONArray(values.map { obj("uri" to it.uri, "protocol" to it.protocol) })
private fun stationRowState(state: StationRowState?) = when (state) {
    StationRowState.LiveNow -> obj("type" to "live_now")
    is StationRowState.Next -> obj("type" to "next", "start_unix" to state.startUnix)
    StationRowState.Stream -> obj("type" to "stream")
    StationRowState.OffAir -> obj("type" to "off_air")
    null -> null
}
private fun stationView(value: StationListView) = obj(
    "selected" to value.selected, "feed_guids" to JSONArray(value.feedGuids), "is_full" to value.isFull,
    "rows" to JSONArray(value.rows.map { r -> obj(
        "id" to r.id, "kind" to when (val k = r.kind) {
            StationKind.Typed -> obj("type" to "typed")
            is StationKind.Feed -> obj("type" to "feed", "group" to if (k.group == MediumGroup.MUSIC) "music" else "podcast", "feed_guid" to k.feedGuid)
        }, "name" to r.name, "image_url" to r.imageUrl, "state" to stationState(r.state), "candidates" to candidatesJson(r.candidates),
        "row_state" to stationRowState(r.rowState), "live_item_guid" to r.liveItemGuid, "versions" to candidatesJson(r.versions),
        "live_values" to stationValues(r.liveValues), "stream" to r.stream, "alternate_stream" to r.alternateStream,
        "track_info" to r.trackInfo, "can_play" to r.canPlay, "shows_live_dot" to r.showsLiveDot,
    ) }),
)
private fun storedStation(value: Station): JSONObject {
    val result = obj("id" to value.id)
    when (val s = value.source) {
        is StationSource.Feed -> { result.put("kind","feed").put("feedGuid",s.feedGuid).put("group",if(s.group == MediumGroup.MUSIC) "music" else "podcast").put("liveItemGuid",s.liveItemGuid).put("title",s.title); s.imageUrl?.let { result.put("imageUrl",it) } }
        is StationSource.Typed -> {
            result.put("name", s.name).put("stream", s.stream)
            s.alternateStream?.let { result.put("alternateStream", it) }
            s.trackInfo?.let { result.put("trackInfo", it) }
            s.selectedBandwidth?.let { result.put("selectedBandwidth", it) }
            s.selectedStream?.let { result.put("selectedStream", it.name.lowercase()) }
        }
    }
    return result
}
private fun stationResult(value: StationResult) = obj(
    "changed" to value.changed, "error" to value.error?.let { stationErrorText(it, language = "en") },
    "deletion" to value.deletion?.let { obj("station" to storedStation(it.station),"index" to it.index.toLong(),"was_selected" to it.wasSelected) },
    "play" to value.play?.let { obj("id" to it.id,"candidates" to candidatesJson(it.candidates),"live_values" to stationValues(it.liveValues),"track_info" to it.trackInfo,"selected_bandwidth" to it.selectedBandwidth) },
    "effects" to JSONArray(value.effects.map { effect(it) }),
)
private fun stationEvent(v: JSONObject, deletion: StationDeletion?): StationEvent {
    val id=v.optString("id",""); val now=v.optLong("now_ms",0).toULong()
    val unixSecs = v.optLong("unix_secs", 0)
    fun t(key: String)=v.optString(key,"")
    return when (v.text("type")) {
        "add_feed" -> StationEvent.AddFeed(id,t("feed_guid"),if(t("group")=="podcast") MediumGroup.PODCAST else MediumGroup.MUSIC,t("live_item_guid"),t("title"),if(v.isNull("image_url")) null else t("image_url"))
        "add_typed" -> StationEvent.AddTyped(id,t("name"),t("stream"),t("alternate_stream"),t("track_info"))
        "update_typed" -> StationEvent.UpdateTyped(id,t("name"),t("stream"),t("alternate_stream"),t("track_info"))
        "delete" -> StationEvent.Delete(id); "select" -> StationEvent.Select(id); "restore" -> StationEvent.Restore(deletion!!)
        "select_quality" -> StationEvent.SelectQuality(id, if (v.isNull("bandwidth")) null else v.getLong("bandwidth"))
        "select_stream" -> StationEvent.SelectStream(id,
            readCandidates(obj("candidates" to JSONArray().put(v.getJSONObject("candidate"))), "").single())
        "open" -> StationEvent.Open(now, unixSecs); "play" -> StationEvent.Play(id, now, unixSecs); "clock" -> StationEvent.Clock(now, unixSecs); "close" -> StationEvent.Close
        "network_failed" -> StationEvent.NetworkFailed(v.getLong("request").toULong())
        "response" -> StationEvent.Response(v.getLong("request").toULong(),v.getInt("status").toUShort(),if(v.isNull("retry_after")) null else t("retry_after"),body(v),now)
        else -> error("station event")
    }
}
private fun runStationCases(path: String) {
    val file=JSONObject(File(path).readText());val cases=file.getJSONArray("cases").objects()
    for (c in cases) {
        val stored=if(c.has("json")) c.getString("json") else (c.optJSONArray("stored") ?: JSONArray()).toString()
        var list=try { StationList.read(file.text("base_url"),stored,if(c.isNull("selected")) null else c.text("selected"), language = "en") }
        catch(e: StationReadException) { check(c.flag("read_error")) { "${c.text("name")}: $e" };continue }
        check(!c.flag("read_error"))
        if(c.has("view")) checkSubset(stationView(list.view(language = "en")),c.get("view"),c.text("name"))
        var deletion: StationDeletion?=null;val deletions=mutableMapOf<String,StationDeletion>()
        for((i,step) in c.getJSONArray("steps").objects().withIndex()) {
            if (step.flag("reload")) {
                list = StationList.read(file.text("base_url"), list.toJson(), list.view("en").selected, "en")
            }
            val event=step.getJSONObject("event");val used=deletions[event.optString("deletion")] ?: deletion
            if (step.has("feed_station_check")) {
                val feed = event.getJSONObject("body").getJSONObject("data")
                val state = feedStationState(step.text("feed_station_check"), feed.toString().toByteArray())
                val expected = step.getJSONObject("expect").getJSONObject("result").getJSONObject("play")
                check(json(candidatesJson(state.candidates)) == json(expected.getJSONArray("candidates")))
            }
            val result=list.update(stationEvent(event,used))
            if(result.deletion!=null) deletion=result.deletion
            if(step.has("save_deletion")) deletions[step.getString("save_deletion")]=result.deletion!!
            val expected=step.getJSONObject("expect")
            if(expected.has("stored")) check(json(JSONArray(list.toJson()))==json(expected.getJSONArray("stored"))) { "${c.text("name")} step $i: stored array" }
            checkSubset(obj("result" to stationResult(result),"view" to stationView(list.view(language = "en")),"stored" to JSONArray(list.toJson())),step.get("expect"),"${c.text("name")} step $i")
        }
    }
    println("Kotlin binding: ${cases.size} station cases pass.")
}

// Shared playlist and private feed cases (api task 028).
private fun fixture028(name: String) = File("api/cases/library/$name").readBytes()
private fun library028(name: String = "iphone-library-current.json") = LibraryModel().also { it.update(LibraryEvent.Load(fixture028(name),null)) }
private fun runPlaylists028(path: String) {
    val file=JSONObject(File(path).readText());val track=library028().view(language = "en").allTracks[0]
    for(c in file.getJSONArray("cases").objects()) {
        val model=PlaylistsModel()
        when(c.getString("kind")) {
            "events" -> {
                var snapshot=model.snapshot()
                for(step in c.getJSONArray("steps").objects()) {
                    val e=step.getJSONObject("event");val expected=step.getJSONObject("expect")
                    fun entries()=e.getJSONArray("entries").strings().map { PersonalPlaylistEntry(it,track) }
                    val effects=when(e.getString("type")) {
                        "display_order" -> {
                            val reversed = e.flag("reversed")
                            val before = model.view()
                            val items = before.playlists.single().entries
                            val order = pageTrackOrder(PageKind.PERSONAL_PLAYLIST, items.size.toUInt(), reversed)
                            check(order.map { items[it.toInt()].id } == expected.getJSONArray("shown").strings())
                            check(canMoveRows(PageKind.PERSONAL_PLAYLIST, reversed) == expected.flag("can_move"))
                            check(model.view() == before)
                            continue
                        }
                        "snapshot" -> { snapshot=model.snapshot();emptyList() }
                        "restore" -> model.restore(snapshot)
                        "create" -> model.update(PlaylistsEvent.Create(e.getString("id"),e.getString("name"),entries(),e.getLong("now_ms").toULong()))
                        "add" -> model.update(PlaylistsEvent.Add(e.getString("playlist_id"),entries()))
                        "move" -> model.update(PlaylistsEvent.Move(e.getString("playlist_id"),(0 until e.getJSONArray("from").length()).map { e.getJSONArray("from").getInt(it).toUInt() },e.getInt("to").toUInt()))
                        "remove" -> model.update(PlaylistsEvent.Remove(e.getString("playlist_id"),e.getJSONArray("entry_ids").strings()))
                        else -> model.update(PlaylistsEvent.Delete(e.getString("playlist_id")))
                    }
                    val view=model.view()
                    check(effects.size==expected.getInt("saves")) { c.getString("name") }
                    check(view.playlists.map { it.id }==expected.getJSONArray("ids").strings())
                    if(expected.has("entries")) check(view.playlists.map { p->p.entries.map { it.id } }==(0 until expected.getJSONArray("entries").length()).map { expected.getJSONArray("entries").getJSONArray(it).strings() })
                    if(e.optString("id")=="p") check(view.playlists[0].name=="Example" && view.playlists[0].created==1800000000L)
                }
            }
            "load" -> for(data in listOf(null,"{".toByteArray(),"null".toByteArray())) { check(model.update(PlaylistsEvent.Load(data)).isEmpty());check(model.view().playlists.isEmpty()) }
            "fixture" -> {
                val data=fixture028(c.getString("fixture"));model.update(PlaylistsEvent.Load(data))
                model.update(PlaylistsEvent.Create("temporary","Temporary",emptyList(),0u))
                val saved=model.update(PlaylistsEvent.Delete("temporary")).single() as PlaylistsEffect.SavePlaylists
                val expected = JSONObject(String(data))
                expected.getJSONArray("playlists").getJSONObject(0).getJSONArray("entries")
                    .getJSONObject(0).getJSONObject("track").put("candidates", c.getJSONArray("stored_candidates"))
                check(json(expected)==json(JSONObject(String(saved.json))))
            }
            "explicit_entry" -> {
                val marked = track.copy(isExplicit = c.getBoolean("is_explicit"))
                val saved = model.update(PlaylistsEvent.Create("explicit", "Explicit tracks",
                    listOf(PersonalPlaylistEntry("entry", marked)), 0uL)).single() as PlaylistsEffect.SavePlaylists
                val restored = PlaylistsModel()
                restored.update(PlaylistsEvent.Load(saved.json))
                check(restored.view().playlists.single().entries.single().track.isExplicit == marked.isExplicit)
            }
            "sections" -> {
                val state=when(c.getString("state")) { "off"->FilterState.Off;"full"->FilterState.Full;"partial"->FilterState.Partial(emptyList(),"note");"no_row"->FilterState.NoRow;else->FilterState.TooManyExclusions("note") }
                val view=LibraryModel().view(language = "en").copy(publicFilter=state)
                val sections=playlistsSections(model.snapshot(),view,ListSort.NEWEST).sections.map { when(it) { PlaylistsSection.YOURS->"Yours";PlaylistsSection.CURATORS->"Curators";PlaylistsSection.PUBLIC_LIST->"PublicList" } }
                check(sections==c.getJSONArray("expect").strings());check(playlistsSectionTitle(PlaylistsSection.YOURS, language = "en")=="Your playlists")
            }
            "sort" -> {
                for((id,name,ms) in listOf(Triple("a","Song 10",2000uL),Triple("b","Song 2",1000uL),Triple("c","Z",3000uL))) model.update(PlaylistsEvent.Create(id,name,emptyList(),ms))
                val sort = phoneSorts.getValue(c.text("sort"))
                check(playlistsSections(model.snapshot(),LibraryModel().view(language = "en"),sort).personal.map { it.id }==c.getJSONArray("expect").strings())
            }
            else -> error("unknown playlist case")
        }
    }
    println("Kotlin binding: playlist cases pass.")
}
private fun source028(c: JSONObject): PrivateFeedSource {
    val s=c.getJSONObject("feed_source")
    return PrivateFeedSource(s.getString("url"),s.optString("etag"),s.optString("lastModified"),s.getDouble("lastFetch"),PrivateFeedFetchResult.ADDED)
}
private fun runPrivate028(path: String) {
    val file=JSONObject(File(path).readText())
    for(c in file.getJSONArray("cases").objects()) {
        when(c.getString("kind")) {
            "fetch" -> {
                val step=if(c.getBoolean("adding")) privateFeedAdd(c.getString("url"),c.getLong("now_ms").toULong()) else privateFeedRefresh(source028(c),c.getLong("now_ms").toULong())
                val expected=c.getJSONObject("expect")
                val outcome=when(step) {
                    is PrivateFeedStep.Done -> step.outcome
                    is PrivateFeedStep.Request -> {
                        if(expected.getString("step")=="request") {
                            check(step.request.headers.map { listOf(it.name,it.value) }==(0 until expected.getJSONArray("headers").length()).map { expected.getJSONArray("headers").getJSONArray(it).strings() });continue
                        }
                        val r=c.getJSONObject("response")
                        val response=if(r.optBoolean("network")) PrivateFeedResponse.NetworkFailed else PrivateFeedResponse.Http(r.getInt("status").toUShort(),if(r.isNull("etag")) null else r.getString("etag"),if(r.isNull("last_modified")) null else r.getString("last_modified"),if(r.has("bytes")) ByteArray(r.getJSONArray("bytes").length()) { r.getJSONArray("bytes").getInt(it).toByte() } else r.getString("body").toByteArray())
                        privateFeedFinish(step.request,response)
                    }
                }
                val error=when(outcome.error) { null->null;PrivateFeedFetchError.UNREADABLE->"Unreadable";PrivateFeedFetchError.NO_MEDIUM->"NoMedium";PrivateFeedFetchError.NO_AUDIO_ENCLOSURE->"NoAudioEnclosure";PrivateFeedFetchError.NETWORK->"Network";PrivateFeedFetchError.STATUS->"Status" }
                expected.optString("text").takeIf { it.isNotEmpty() }?.let { check(privateFeedErrorText(outcome.error!!, language = "en")==it) { c.getString("name") } }
                check(error==if(expected.isNull("error")) null else expected.getString("error")) { c.getString("name") }
                check(outcome.skipped==expected.getBoolean("skipped"))
                val result=when(outcome.source.lastResult) { PrivateFeedFetchResult.ADDED->"added";PrivateFeedFetchResult.CHANGED->"changed";PrivateFeedFetchResult.NOT_MODIFIED->"notModified";PrivateFeedFetchResult.FAILED->"failed";null->null }
                check(result==expected.getString("result"))
                if(expected.has("has_feed")) check((outcome.feed!=null)==expected.getBoolean("has_feed"))
                if(expected.has("etag")) check(outcome.source.etag==expected.getString("etag"))
            }
            "fixture" -> {
                val data=fixture028(c.getString("fixture"));val model=library028(c.getString("fixture"))
                val dummy=library028().view(language = "en").allTracks[0].copy(trackGuid="temporary")
                model.update(LibraryEvent.AddTrack(dummy))
                val saved=model.update(LibraryEvent.RemoveTrack("temporary")).single() as LibraryEffect.SaveLibrary
                val expected = JSONObject(String(data))
                expected.getJSONArray("releases").getJSONObject(0).getJSONArray("tracks")
                    .getJSONObject(0).put("candidates", c.getJSONArray("stored_candidates"))
                check(json(expected)==json(JSONObject(String(saved.json))))
            }
            "library" -> libraryCase028(c)
            "artist_rows" -> {
                val feed=parsePrivateFeed(c.getString("xml"),"https://example.org/private.xml")
                val source=PrivateFeedSource(feed.url,null,null,null,null)
                val expected=c.getJSONArray("tracks")
                val model=LibraryModel()
                model.update(LibraryEvent.AddPrivateFeed(feed,source,"r",(0 until expected.length()).map { it.toString() }))
                val release = model.view(language = "en").releases[0]
                check(release.isExplicit == c.optBoolean("release_explicit")) { c.getString("name") }
                val tracks = release.tracks
                check(tracks.size==expected.length()) { c.getString("name") }
                tracks.forEachIndexed { i, track ->
                    val row=expected.getJSONObject(i)
                    check(track.isExplicit == row.optBoolean("explicit")) { c.getString("name") }
                    val artist = row.getString("artist")
                    check(track.artist == artist) { c.getString("name") }
                    check(track.releaseTitle == row.text("release_title")) { c.getString("name") }
                    val lines = rowLines(RowList.LibraryTracks, RowItem(kind = RowItemKind.TRACK, credit = track.artist), "en")
                    val credit = RowPart.Credit(artist.ifEmpty { "Unknown artist" }, artist.isEmpty())
                    check(lines.flatMap { it.parts } == listOf(credit)) { c.getString("name") }
                }
            }
            "private_key" -> check(isPrivateKey(c.getString("key"))==c.getBoolean("expect")) { c.getString("name") }
            "value_rows" -> {
                val view=library028("iphone-library-private.json").view(language = "en");var track=view.allTracks[0]
                val release = view.releases[0]
                for (key in listOf("private", "public")) {
                    val expected = c.getJSONObject("rows").getJSONObject(key)
                    val items = library028(expected.text("fixture")).view(language = "en")
                    val releaseItem = items.releases[0]
                    val trackItem = releaseItem.tracks[0]
                    val releaseRow = privateReleaseRow(releaseItem, "en")
                    val trackRow = privateTrackRow(trackItem, "en")
                    check(releaseRow.isPrivate == expected.flag("is_private")) { "$key release mark" }
                    check(trackRow.isPrivate == expected.flag("is_private")) { "$key track mark" }
                    check(releaseRow.title == expected.text("release_title")) { "$key release title" }
                    check(trackRow.title == expected.text("track_title")) { "$key track title" }
                    check(trackItem.releaseTitle == expected.text("release_title")) { "$key track release title" }
                }
                val show = RowItem(kind = RowItemKind.SHOW, credit = release.artist)
                check(rowLines(RowList.LibraryShows, show, "en").isEmpty())
                val episode = RowItem(kind = RowItemKind.EPISODE, feedTitle = track.releaseTitle)
                check(rowLines(RowList.LibraryEpisodes, episode, "en").flatMap { it.parts } == listOf(RowPart.FeedName("Example show")))
                val play=privateValuePlay(track,"play")!!
                check(play.destinations.size==1 && play.feedGuid=="" && play.itemGuid=="example-item")
                val payload=privateValuePayload(track,"play")!!;check(payload.feedGuid==null && payload.itemGuid=="example-item")
                track=track.copy(valueBlocks="""[{"valueType":"other","recipients":[]}]""")
                check(privateValuePayload(track,"play")==null);track=track.copy(source=null);check(privateValuePlay(track,"play")==null)
            }
            else -> error("unknown private case")
        }
    }
    check(storedTypeWordText(typeWord = "Album", language = "en") == "Album")
    check(storedTypeWordText(typeWord = "Custom", language = "en") == "Custom")
    check(privateFeedRowMark(language = "en")=="Private" && privateFeedAlertTitle(language = "en")=="Rainbrook cannot add this feed")
    println("Kotlin binding: private feed cases pass.")
}
private fun libraryCase028(c: JSONObject) {
    val feed=parsePrivateFeed(c.getString("xml"),"https://example.org/private.xml")
    val source=PrivateFeedSource(feed.url,null,null,800000000.0,PrivateFeedFetchResult.ADDED);val model=LibraryModel()
    check(model.update(LibraryEvent.AddPrivateFeed(feed,source,"r",emptyList())).isEmpty())
    check(model.update(LibraryEvent.AddPrivateFeed(feed,source,"r",listOf("one"))).size==1)
    check(json(candidatesJson(model.view(language = "en").releases[0].tracks[0].candidates)) == json(c.getJSONArray("candidates")))
    var old=model.view(language = "en").releases[0];val removed=old.tracks[0].copy(trackGuid="removed",match="removed");val downloaded=removed.copy(trackGuid="downloaded",match="downloaded")
    old=old.copy(tracks=old.tracks+listOf(removed,downloaded));model.update(LibraryEvent.AddRelease(old))
    val saved=model.update(LibraryEvent.AddTrack(library028().view(language = "en").allTracks[0])).single() as LibraryEffect.SaveLibrary
    val stored=JSONObject(String(saved.json));stored.put("singleTracks",stored.getJSONArray("releases").getJSONObject(0).getJSONArray("tracks"))
    model.update(LibraryEvent.Load(stored.toString().toByteArray(),null))
    val outcome=PrivateFeedOutcome(source,parsePrivateFeed(c.getString("refresh_xml"),feed.url),null,false)
    check(model.update(LibraryEvent.ApplyPrivateFeed("private:r",outcome,listOf("downloaded"),listOf("unused","new"))).size==1)
    val view=model.view(language = "en");check(view.releases[0].tracks.map { it.trackGuid }==listOf("private:one","private:new","downloaded") && view.singleTracks.isEmpty() && view.privateFeeds.size==1)
    check(model.update(LibraryEvent.ApplyPrivateFeed("private:r",outcome,emptyList(),emptyList())).isEmpty());check(model.view(language = "en")==view)
    val skipped=outcome.copy(skipped=true,source=source.copy(etag="ignored"))
    check(model.update(LibraryEvent.ApplyPrivateFeed("private:r",skipped,emptyList(),emptyList())).isEmpty())
    val failed=outcome.copy(feed=null,error=PrivateFeedFetchError.NETWORK,source=source.copy(lastResult=PrivateFeedFetchResult.FAILED))
    check(model.update(LibraryEvent.ApplyPrivateFeed("private:r",failed,emptyList(),emptyList())).size==1)
    check(model.view(language = "en").privateFeeds[0].source.lastResult==PrivateFeedFetchResult.FAILED)
    check(model.view(language = "en").releases[0].tracks.map { it.trackGuid }==view.releases[0].tracks.map { it.trackGuid })

    check(model.update(LibraryEvent.ApplyPrivateFeed("missing",outcome,emptyList(),emptyList())).isEmpty())
}

private fun JSONArray.strings() = (0 until length()).map { getString(it) }

private fun actionsJSON(actions: PageActions): JSONObject = obj(
    "play" to actions.play.name.lowercase(), "right" to actions.right?.name?.lowercase(),
    "menu" to JSONArray(actions.menu.map { it.name.lowercase() }),
    "download_word" to actions.downloadWord, "remove_downloads_word" to actions.removeDownloadsWord,
)
private fun headerItem(i: JSONObject) = FeedPageItem(
    false,
    MediumGroup.MUSIC,
    i.text("feed_guid"), i.text("track_guid"), i.text("title"),
    if (i.isNull("artist")) null else i.text("artist"),
    if (i.isNull("image_url")) null else i.text("image_url"), i.text("audio_url"), readCandidates(i, i.text("audio_url")), emptyList(),
    if (i.isNull("duration_secs")) null else i.getLong("duration_secs"),
)
private fun lineJSON(line: PageMetadataLine): JSONObject = obj(
    "words" to line.words,
    "date" to line.date?.let { d ->
        obj("updated" to d.updated, "unix_secs" to d.unixSecs, "part" to if (d.part == PageDatePart.YEAR) "year" else "month_year")
    },
)
private fun lineFrom(o: JSONObject): PageMetadataLine = PageMetadataLine(
    o.text("words"),
    if (o.isNull("date")) null else o.getJSONObject("date").let { d ->
        PageLineDate(d.getBoolean("updated"), d.getLong("unix_secs"),
            if (d.text("part") == "year") PageDatePart.YEAR else PageDatePart.MONTH_YEAR)
    },
)
private fun runPageHeader(path: String) {
    val file = JSONObject(File(path).readText())
    for (function in file.keySet()) {
        for (c in file.getJSONArray(function).objects()) {
            for (key in listOf("owner", "source")) check(c.text(key).isNotEmpty())
            fun integer(key: String): Long? = if (c.isNull(key)) null else c.getLong(key)
            val actual: Any? = when (function) {
                "page_metadata_text" -> pageMetadataText(lineFrom(c.getJSONObject("line")), if (c.isNull("date_text")) null else c.text("date_text"), language = "en")
                "release_metadata_line" -> releaseMetadataLine(if (c.isNull("type_word")) null else c.text("type_word"), integer("release_date"))?.let { lineJSON(it) }
                "artist_metadata_line" -> lineJSON(artistMetadataLine(integer("releases"), language = "en"))
                "playlist_metadata_line" -> lineJSON(playlistMetadataLine(integer("updated"), language = "en"))
                "page_total_text" -> {
                    val durations = c.getJSONArray("durations").let { a -> (0 until a.length()).map { if (a.isNull(it)) null else a.getLong(it) } }
                    // A case with no group uses the default of the binding.
                    if (c.has("group")) {
                        pageTotalText(durations, if (c.getString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC, language = "en")
                    } else {
                        pageTotalText(durations, language = "en")
                    }
                }
                "plain_description" -> plainDescription(if (c.isNull("text")) null else c.text("text"))
                "shuffle_order" -> {
                    val keys = c.optJSONArray("keys")?.objects()?.map { key ->
                        ShuffleKey(artist = if (key.isNull("artist")) null else key.getString("artist"),
                            release = key.getString("release"))
                    } ?: List(c.getInt("count")) { ShuffleKey(release = "release") }
                    val seed = c.getLong("seed").toULong()
                    val order = shuffleOrder(keys, seed)
                    check(order == shuffleOrder(keys, seed))
                    check(order.sorted() == (0u until keys.size.toUInt()).toList())
                    JSONArray(order.map { it.toLong() })
                }
                "page_queue" -> {
                    val rows = c.getJSONArray("rows").objects().map { row ->
                        val item = if (row.isNull("track_guid")) null else {
                            val guid = row.getString("track_guid")
                            FeedPageItem(false, MediumGroup.MUSIC, "feed", guid, guid, null, null,
                                "https://example.org/audio.mp3", emptyList(), emptyList(), null)
                        }
                        val block = row.optString("play_block").takeIf { !row.isNull("play_block") }
                            ?.let { PlayBlock.valueOf(it.uppercase()) }
                        FeedPageRow(block, false, row.getLong("id").toULong(), item?.feedGuid, item?.trackGuid,
                            "", false, null,
                            null, false, item, if (row.isNull("queue_index")) null else row.getLong("queue_index").toULong())
                    }
                    pageQueue(rows, integer("row_id")?.toULong())?.let { queue ->
                        obj("track_guids" to JSONArray(queue.items.map { it.trackGuid }), "start" to queue.start.toLong())
                    }
                }
                "artist_play_items" -> JSONArray(artistPlayItems(c.getJSONArray("releases").objects().map { r ->
                    ArtistRelease(if (r.isNull("release_date")) null else r.getLong("release_date"), r.getJSONArray("items").objects().map { headerItem(it) })
                }).map { it.trackGuid })
                else -> error("unknown page header function")
            }
            check(json(actual) == json(c.get("expected"))) { "page header: $function $c, got $actual" }
        }
    }
    println("Kotlin binding: page-header-cases.json passes.")
}

private fun runStoredGroups(file: File) {
    val cases = JSONObject(file.readText())
    val queueCases = cases.getJSONArray("queue").objects()
    val libraryCases = cases.getJSONArray("library").objects()

    fun expectedGroup(case: JSONObject): MediumGroup = when (case.text("group")) {
        "music" -> MediumGroup.MUSIC
        "podcast" -> MediumGroup.PODCAST
        else -> error(case.text("name"))
    }

    fun checkWritten(data: ByteArray, collection: String, case: JSONObject) {
        val record = JSONObject(String(data)).getJSONArray(collection).getJSONObject(0)
        val writesGroup = case.getBoolean("writes_group")
        check(record.has("isExplicit") == case.getJSONObject("stored").optBoolean("isExplicit"))
        check(record.has("group") == writesGroup) { case.text("name") }
        if (writesGroup) check(record.getString("group") == case.text("group")) { case.text("name") }
    }

    for (case in queueCases) {
        val stored = obj(
            "context" to JSONArray().put(case.getJSONObject("stored")),
            "contextID" to 0,
            "upNext" to JSONArray(),
            "historyEntries" to JSONArray(),
            "resumeSeconds" to 0.0,
        )
        val queue = PlaybackQueue.read(stored.toString().toByteArray())
        check(queue.view().context.single().group == expectedGroup(case)) { case.text("name") }
        val written = queue.toJson()
        val restored = PlaybackQueue.read(written)
        check(restored.view().context.single().isExplicit == case.getJSONObject("stored").optBoolean("isExplicit"))
        check(restored.toJson().contentEquals(written))
        if (case.has("legacy_bytes")) {
            val bytes = case.getString("legacy_bytes").toByteArray()
            check(PlaybackQueue.read(bytes).toJson().contentEquals(bytes))
        }
        checkWritten(written, "context", case)
    }

    for (case in libraryCases) {
        val collection = case.text("collection")
        val stored = obj("releases" to JSONArray(), "singleTracks" to JSONArray())
            .put(collection, JSONArray().put(case.getJSONObject("stored")))
        val model = LibraryModel()
        model.update(LibraryEvent.Load(stored.toString().toByteArray(), null))
        val view = model.view(language = "en")
        val event = if (collection == "releases") {
            val release = view.releases.single()
            check(release.group == expectedGroup(case)) { case.text("name") }
            check(release.isExplicit == case.getJSONObject("stored").optBoolean("isExplicit"))
            if (case.has("type_word")) check(release.typeWord == case.getString("type_word")) { case.text("name") }
            LibraryEvent.AddRelease(release)
        } else {
            val track = view.singleTracks.single()
            check(track.group == expectedGroup(case)) { case.text("name") }
            check(track.isExplicit == case.getJSONObject("stored").optBoolean("isExplicit"))
            if (case.has("type_word")) check(track.typeWord == case.getString("type_word")) { case.text("name") }
            LibraryEvent.AddTrack(track)
        }
        val saved = LibraryModel().update(event).single() as LibraryEffect.SaveLibrary
        checkWritten(saved.json, collection, case)
    }
    val savedCase = cases.getJSONObject("saved_items")
    val model = LibraryModel()
    model.update(LibraryEvent.Load(savedCase.getJSONObject("library").toString().toByteArray(),
        savedCase.getJSONObject("follows").toString().toByteArray()))
    val saved = model.savedItems()
    val tracks = savedCase.getJSONObject("tracks")
    check(saved.feedGuids == savedCase.getJSONArray("feed_guids").strings())
    check(saved.tracks == tracks.keySet().associateWith { tracks.getJSONArray(it).strings() })
    println("Kotlin binding: ${queueCases.size + libraryCases.size} cases of stored-group-cases.json pass.")
}

// Runs api/cases/play-feed-cases.json (api task 058).
private fun runPlayFeed(file: File) {
    val cases = JSONObject(file.readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty" }
    for (c in cases) {
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            val event = step.getJSONObject("event")
            val actual: Any? = when (event.text("op")) {
                "url" -> playFeedUrl(event.text("base"), event.text("feed_guid"),
                    if (event.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC)
                "read" -> readPlayFeed(event.text("bytes").toByteArray(Charsets.UTF_8))?.let {
                    obj("title" to it.title, "website_url" to it.websiteUrl, "npub" to it.npub, "feed_url" to it.feedUrl)
                }
                else -> error("Unknown op ${event.text("op")}")
            }
            check(json(actual) == json(step.get("expected"))) {
                "play-feed ${c.text("name")} step $index: actual $actual, expected ${step.get("expected")}"
            }
        }
    }
    println("Kotlin binding: ${cases.size} cases of play-feed-cases.json pass.")
}

/** Runs the player line cases through the Kotlin binding. */
private fun runPlayerLines(file: File) {
    val cases = JSONObject(file.readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty." }
    fun groupText(value: MediumGroup) = if (value == MediumGroup.PODCAST) "podcast" else "music"
    fun routeJson(route: LibraryArtistRoute): JSONObject = when (route) {
        is LibraryArtistRoute.Name -> obj("Name" to obj("key" to route.key, "name" to route.name))
        is LibraryArtistRoute.Publisher ->
            obj("Publisher" to obj("feed_guid" to route.feedGuid, "name" to route.name))
    }
    fun targetJson(target: SearchListRowTarget): JSONObject {
        if (target is SearchListRowTarget.ArtistName) {
            return obj("type" to "artist_name", "artist_key" to target.artistKey, "name" to target.name)
        }
        val value = feedTarget(target)
        return value.put("type", value.remove("kind"))
    }
    for (c in cases) {
        val name = c.text("name")
        val queue = c.optJSONObject("queue")?.let {
            QueueItem(false, if (it.text("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC,
                "id", it.text("feed_guid"), it.text("track_guid"), it.text("title"), null, null, "",
                emptyList(), emptyList(), null)
        }
        val payload = c.optJSONObject("payload")?.let {
            checkNotNull(decodeLiveValue(it.toString().toByteArray())) { "No payload in $name." }
        }
        val song = playerSongFeed(queue, payload)
        val actualSong = song?.let { obj("feed_guid" to it.feedGuid, "group" to groupText(it.group)) }
        check(json(actualSong) == json(c.get("expected_song"))) { "Song feed differs in $name." }

        val track = playerSongTrack(queue, payload)
        check(json(track) == json(c.get("expected_track"))) { "Track GUID differs in $name." }

        val feed = c.optJSONObject("feed_body")?.let { readPlayFeed(it.toString().toByteArray()) }
        if (c.has("expected_feed")) {
            val actualFeed = feed?.let {
                val artist = it.artist?.let { obj("route" to routeJson(it.route), "names" to JSONArray(it.names)) }
                obj("title" to it.title, "website_url" to it.websiteUrl, "npub" to it.npub,
                    "feed_url" to it.feedUrl, "feed_guid" to it.feedGuid, "artist" to artist)
            }
            check(json(actualFeed) == json(c.get("expected_feed"))) { "Feed answer differs in $name." }
        }
        val lines = playerLines(PlayerLinesInput(song, c.text("title"), c.text("artist_text"),
            c.getBoolean("is_live_stream"), feed, track))
        val release = lines.release?.let {
            obj("feed_guid" to it.feedGuid, "title" to it.title, "group" to groupText(it.group))
        }
        val actual = obj("title" to lines.title?.let(::targetJson), "title_accent" to lines.titleAccent,
            "artist" to lines.artist?.let(::targetJson), "artist_accent" to lines.artistAccent,
            "release" to release, "release_accent" to lines.releaseAccent, "show_title" to lines.showTitle)
        check(json(actual) == json(c.get("expected_lines"))) { "Player lines differ in $name." }
    }
    println("Kotlin binding passes ${cases.size} player line cases.")
}

/** Runs api/cases/artwork-cases.json (api task 069). */
private fun runArtworkCases(path: String) {
    val cases = JSONObject(File(path).readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty." }
    for (c in cases) {
        val coverValues = c.getJSONArray("covers")
        val covers = (0 until coverValues.length()).map { index ->
            if (coverValues.isNull(index)) null else coverValues.getString(index)
        }
        val ownImage = if (c.isNull("own_image")) null else c.text("own_image")
        val actual = when (val artwork = entityArtwork(ownImage, covers)) {
            is EntityArtwork.Image -> obj("type" to "image", "url" to artwork.url)
            is EntityArtwork.Mosaic -> obj("type" to "mosaic", "cells" to JSONArray(artwork.cells))
            EntityArtwork.Placeholder -> obj("type" to "placeholder")
        }
        check(json(actual) == json(c.getJSONObject("expected"))) {
            "Artwork case ${c.text("name")} gives $actual."
        }
    }
    println("Kotlin binding has ${cases.size} passing artwork cases.")
}

/** Runs api/cases/info-menu-cases.json (api tasks 059, 060, 062 and 063). */
private fun runInfoMenu(file: File) {
    val cases = JSONObject(file.readText()).getJSONArray("cases").objects()
    check(cases.isNotEmpty()) { "The case list is empty" }
    fun JSONObject.optional(key: String): String? = if (isNull(key)) null else getString(key)
    fun group(value: String) = when (value) {
        "music" -> MediumGroup.MUSIC
        "podcast" -> MediumGroup.PODCAST
        else -> error("Unknown group $value")
    }
    fun groupText(value: MediumGroup) = if (value == MediumGroup.PODCAST) "podcast" else "music"
    fun action(value: InfoMenuAction): JSONObject = when (value) {
        is InfoMenuAction.OpenUrl -> obj("kind" to "open_url", "url" to value.url)
        is InfoMenuAction.CopyText -> obj("kind" to "copy_text", "text" to value.text)
        is InfoMenuAction.OpenRelease -> obj("kind" to "open_release", "feed_guid" to value.feedGuid,
            "title" to value.title, "group" to groupText(value.group))
        is InfoMenuAction.EditStation -> obj("kind" to "edit_station")
    }
    fun relayPayload(value: JSONObject) = RelayValuePayload("", "", "", value.optional("feed_guid"),
        value.optional("item_guid"), emptyList(), null, null, value.getBoolean("is_dead_block"), true, null,
        value.optional("group"))
    for (c in cases) {
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            val event = step.getJSONObject("event")
            val actual: Any? = when (event.text("op")) {
                "song" -> {
                    val queue = event.optJSONObject("queue")?.let {
                        QueueItem(false, group(it.text("group")), "id", it.text("feed_guid"), it.text("track_guid"),
                            it.text("title"), null, null, "", emptyList(), emptyList(), null)
                    }
                    val payload = event.optJSONObject("payload")?.let(::relayPayload)
                    trackSongSelect(queue, event.text("title"), payload)?.let {
                        obj("feed_guid" to it.feedGuid, "item_guid" to it.itemGuid, "title" to it.title,
                            "group" to groupText(it.group))
                    }
                }
                "payload_group" -> groupText(relayPayloadGroup(relayPayload(event.getJSONObject("payload"))))
                "menu" -> {
                    val song = event.optJSONObject("song")?.let {
                        TrackSong(it.text("feed_guid"), it.text("item_guid"), it.text("title"), group(it.text("group")))
                    }
                    val feed = event.optJSONObject("feed")?.let {
                        PlayFeed(it.optional("title"), it.optional("website_url"), it.optional("npub"),
                            it.optional("feed_url"))
                    }
                    val links = event.getJSONArray("support_links").objects().map {
                        RelaySupportLink(it.text("url"), it.optional("label"), "")
                    }
                    val station = event.optJSONObject("station")?.let {
                        InfoMenuStation(it.text("name"),
                            if (it.text("kind") == "typed") StationKind.Typed
                            else StationKind.Feed(MediumGroup.MUSIC, "station-feed"),
                            it.optional("stream_url"))
                    }
                    val state = infoMenuState(InfoMenuInput(group(event.optString("group", "music")), song, event.text("track_title"),
                        event.optional("feed_guid"), feed, links, station), language = "en")
                    obj("active" to state.active, "groups" to state.groups.map { group ->
                        obj("title" to group.title, "entries" to group.entries.map {
                            obj("label" to it.label, "action" to action(it.action))
                        })
                    })
                }
                "links" -> {
                    val track = event.optJSONObject("track")?.let { t ->
                        RelayTrackDisplay("", "", null, null, null, null, null,
                            t.getJSONArray("funding").objects().map {
                                RelaySupportLink(it.text("url"), it.optional("label"), it.text("shown_text"))
                            }, null)
                    }
                    infoMenuSupportLinks(event.getBoolean("queue_play"), track, event.getBoolean("value_ended")).map {
                        obj("url" to it.url, "label" to it.label, "shown_text" to it.shownText)
                    }
                }
                else -> error("Unknown op ${event.text("op")}")
            }
            check(json(actual) == json(step.get("expected"))) {
                "info-menu ${c.text("name")} step $index: actual $actual, expected ${step.get("expected")}"
            }
        }
    }
    println("Kotlin binding: ${cases.size} cases of info-menu-cases.json pass.")
}

private fun runReportCases(path: File) {
    for (c in JSONArray(path.readText()).objects()) {
        for (key in listOf("owner", "source")) check(c.text(key).isNotEmpty())
        val language = c.text("language")
        check(reportLabel(language) == c.text("label"))
        check(liveStatement(language) == c.text("live_statement"))
        check(contentConcernLabel(language) == c.text("content_concern_label"))
        val subject = ReportSubject(
            ReportKind.valueOf(c.text("kind").uppercase()), c.text("title"),
            if (c.isNull("feed_guid")) null else c.text("feed_guid"),
            if (c.isNull("track_guid")) null else c.text("track_guid"),
        )
        val message = reportMessage(subject, c.text("app_version"), language)
        val actual = message?.let { obj("subject" to it.subject, "text" to it.text) }
        check(json(actual) == json(c.get("expected"))) { "report message: ${c.text("name")}" }
    }
    println("Kotlin binding: report-cases.json passes.")
}

private fun informationJson(sheet: InformationSheet): JSONObject {
    val links = sheet.links?.let { links ->
        obj("title" to links.title, "labels" to links.rows.map { it.label },
            "urls" to links.rows.map { check(it.url == it.copyText); it.url },
            "support" to links.supportLinks.map { it.shownText })
    }
    val payments = sheet.payments?.let { payments ->
        val blocks = payments.blocks.map { block ->
            listOf(block.label, block.routes.namesLine, block.routes.accessibilityName,
                block.routes.groups.flatMap { it.rows }.map { it.percentageText }, block.emptyText)
        }
        val splits = payments.timeSplits.map { split ->
            val recipients = when (val value = split.recipients) {
                is InformationSplitRecipients.Local -> obj("kind" to "local",
                    "rows" to value.routes.groups.flatMap { it.rows }.map { row ->
                        obj("name" to row.name, "address" to row.fullAddress,
                            "percentage_text" to row.percentageText, "shares_text" to row.sharesText)
                    })
                is InformationSplitRecipients.Remote -> obj("kind" to "remote", "title" to value.title,
                    "artist" to value.artist, "image_url" to value.imageUrl, "percentage_text" to value.percentageText,
                    "remote_start_time" to value.remoteStartTime, "remote_start_text" to value.remoteStartText,
                    "status_text" to value.statusText, "target" to value.target?.let(::feedTarget))
            }
            obj("start_time" to split.startTime, "range_text" to split.rangeText,
                "block_label" to split.blockLabel, "recipients" to recipients)
        }
        obj("title" to payments.title, "note" to payments.note, "from_release" to payments.fromRelease,
            "blocks" to blocks, "splits" to splits)
    }
    val credits = sheet.credits?.rows?.map { row ->
        val marker = when (row.marker) {
            LinkMarker.FILLED -> "Filled"
            LinkMarker.HOLLOW -> "Hollow"
            LinkMarker.HOLLOW_WITH_CLAIM -> "HollowWithClaim"
            LinkMarker.NONE -> "None"
        }
        listOf(row.name, row.roleText, marker, row.target?.let(::feedTarget), row.npubUrl)
    }
    return obj("title" to sheet.title, "subject" to sheet.subjectTitle, "links" to links,
        "payments" to payments, "credits" to credits, "credits_title" to sheet.credits?.title)
}

private fun trackInformationEvent(value: JSONObject): TrackInformationEvent {
    if (value.text("type") == "open") {
        val group = if (value.text("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC
        return TrackInformationEvent.Open(value.text("feed_guid"), value.text("track_guid"), group)
    }
    return when (val event = feedEvent(value)) {
        is FeedPageEvent.NodeOptions -> TrackInformationEvent.NodeOptions(event.options)
        is FeedPageEvent.Response -> TrackInformationEvent.Response(event.request, event.status,
            event.retryAfter, event.body, event.nowMs)
        is FeedPageEvent.NetworkFailed -> TrackInformationEvent.NetworkFailed(event.request)
        is FeedPageEvent.Clock -> TrackInformationEvent.Clock(event.nowMs)
        is FeedPageEvent.AppResumed -> TrackInformationEvent.AppResumed(event.nowMs)
        is FeedPageEvent.AppPaused -> TrackInformationEvent.AppPaused
        is FeedPageEvent.Closed -> TrackInformationEvent.Closed
        else -> error("Unexpected track information event.")
    }
}

private fun checkInformation(expected: Any?, actual: Any?, name: String) {
    if (expected is JSONObject) {
        check(actual is JSONObject) { name }
        for (key in expected.keySet()) checkInformation(expected.get(key), actual.opt(key), name)
    } else {
        check(json(expected) == json(actual)) { "$name: $expected != $actual" }
    }
}

private fun runInformation(path: String) {
    val cases = JSONObject(File(path).readText()).getJSONArray("cases").objects()
    for (c in cases) {
        val name = c.text("name")
        val language = c.text("language")
        FeedPage("https://node.example").use { page ->
            TrackInformation("https://node.example").use { track ->
                for (step in c.getJSONArray("steps").objects()) {
                    val event = step.getJSONObject("event")
                    val effects: List<ListEffect>
                    val actual: JSONObject
                    if (c.text("model") == "page") {
                        effects = page.update(feedEvent(event))
                        val view = page.view(language)
                        val button = view.header?.actions?.information ?: false
                        val sheet = view.header?.information
                        check(button == (sheet != null)) { name }
                        val rows = view.rows.map { row ->
                            obj("feed_guid" to row.feedGuid, "track_guid" to row.trackGuid, "playable" to (row.item != null))
                        }
                        actual = obj("state" to state(view.state), "button" to button,
                            "sheet" to sheet?.let(::informationJson), "rows" to rows,
                            "funding_urls" to view.header?.fundingLinks?.map { it.url })
                    } else {
                        effects = track.update(trackInformationEvent(event))
                        val view = track.view(language)
                        actual = obj("state" to state(view.state), "sheet" to view.sheet?.let(::informationJson),
                            "empty" to view.emptyText, "retry" to view.retryText)
                    }
                    check(json(JSONArray(effects.map(::effect))) == json(step.getJSONArray("effects"))) { name }
                    val expected = step.getJSONObject("view")
                    if (!expected.has("sheet")) expected.put("sheet", JSONObject.NULL)
                    checkInformation(expected, actual, name)
                }
            }
        }
    }
    println("Kotlin binding: ${cases.size} information cases pass.")
}

private val phoneLists = mapOf(
    "AlbumsAndEps" to PhoneList.ALBUMS_AND_EPS, "Singles" to PhoneList.SINGLES,
    "SinglesGroup" to PhoneList.SINGLES_GROUP, "Episodes" to PhoneList.EPISODES,
    "BrowseReleases" to PhoneList.BROWSE_RELEASES, "BrowsePodcasts" to PhoneList.BROWSE_PODCASTS,
    "BrowseArtists" to PhoneList.BROWSE_ARTISTS, "BrowseBackstage" to PhoneList.BROWSE_BACKSTAGE,
)
private fun sectionControls(section: ReleaseSection) = obj(
    "order" to JSONArray(section.rows.map { it.toLong() }),
    "layout" to phoneLayouts.entries.first { it.value == section.layout }.key,
    "menu" to section.menu?.let(::listMenuJSON),
)

private fun arrangementJSON(value: ListArrangement) = obj(
    "order" to JSONArray(value.order.map { it.toLong() }),
    "layout" to phoneLayouts.entries.first { it.value == value.layout }.key,
    "menu" to value.menu?.let(::listMenuJSON),
)

private fun listSelections(value: JSONObject) = readListSelections(
    (value.opt("saved_json") as? String)?.toByteArray(),
    phoneLayouts.getValue(value.optString("browse_layout", "Tiles")),
)

private fun runPhoneLists(path: String) {
    val file = JSONObject(File(path).readText())
    val rows = file.getJSONArray("rows").objects().map { row ->
        ListRowFacts(row.text("name"), if (row.isNull("date")) null else row.getLong("date"))
    }
    for (c in file.getJSONArray("cases").objects()) {
        val browse = phoneLayouts.getValue(c.optString("browse_layout", "Tiles"))
        var selections = listSelections(c)
        c.optJSONObject("changes")?.let { changes ->
            for (key in changes.keySet()) {
                val change = changes.getJSONObject(key)
                val list = phoneLists.getValue(key)
                if (change.has("sort")) selections = selections.selectSort(list, phoneSorts.getValue(change.text("sort")))
                if (change.has("layout")) selections = selections.selectLayout(list, phoneLayouts.getValue(change.text("layout")))
            }
        }
        val restored = readListSelections(selections.write(), browse)
        for (list in phoneLists.values) {
            check(restored.sort(list) == selections.sort(list))
            check(restored.layout(list) == selections.layout(list))
        }
        c.optJSONObject("state")?.let { settings ->
            for (key in settings.keySet()) {
                val selection = settings.getJSONObject(key)
                check(restored.sort(phoneLists.getValue(key)) == phoneSorts.getValue(selection.text("sort")))
                check(restored.layout(phoneLists.getValue(key)) == phoneLayouts.getValue(selection.text("layout")))
            }
        }
        val result = listArrangement(phoneLists.getValue(c.text("list")), rows.take(c.getInt("count")),
            c.optBoolean("complete", true), c.flag("page_order"), restored, c.optString("language", "en"))
        check(json(arrangementJSON(result)) == json(c.getJSONObject("expected"))) { c.text("name") }
    }
    val libraryLists = mapOf("Artists" to LibraryList.ARTISTS, "Releases" to LibraryList.RELEASES,
        "Tracks" to LibraryList.TRACKS, "Playlists" to LibraryList.PLAYLISTS)
    for (c in file.getJSONArray("library_cases").objects()) {
        val state = LibraryMenuState(phoneSorts.getValue(c.text("sort")), listShows.getValue(c.text("show")),
            phoneLayouts.getValue(c.text("layout")), c.getLong("row_count").toUInt(),
            c.getLong("selectable_count").toUInt(), c.flag("selecting"))
        val list = libraryLists.getValue(c.text("list"))
        val menu = libraryListMenu(list, state, c.optString("language", "en"))
        check(json(menu?.let(::listMenuJSON)) == json(c.get("expected"))) { c.text("name") }
        if (c.has("ignored_sort")) {
            val model = LibraryModel()
            model.update(LibraryEvent.Sort(list, state.sort))
            val before = model.view("en").lists.sorts
            check(model.update(LibraryEvent.Sort(list, phoneSorts.getValue(c.text("ignored_sort")))).isEmpty())
            check(model.view("en").lists.sorts == before)
        }
    }
    val defaults = readListSelections(null, ListLayout.TILES).write()
    check(readListSelections(defaults, ListLayout.ROWS).layout(PhoneList.BROWSE_RELEASES) == ListLayout.ROWS)
}

private fun runRowLines(file: File) {
    val lists = mapOf(
        "library_artists" to RowList.LibraryArtists,
        "library_releases" to RowList.LibraryReleases,
        "library_tracks" to RowList.LibraryTracks,
        "library_shows" to RowList.LibraryShows,
        "library_episodes" to RowList.LibraryEpisodes,
        "personal_playlists" to RowList.PersonalPlaylists,
        "library_curators" to RowList.LibraryCurators,
        "library_public_playlists" to RowList.LibraryPublicPlaylists,
        "entity_page_releases" to RowList.EntityPageReleases,
        "curator_page_playlists" to RowList.CuratorPagePlaylists,
        "release_page" to RowList.ReleasePage,
        "show_page" to RowList.ShowPage,
        "playlist_page" to RowList.PlaylistPage,
        "singles_page" to RowList.SinglesPage,
        "search_library" to RowList.SearchLibrary,
        "search_releases" to RowList.SearchReleases,
        "search_tracks" to RowList.SearchTracks,
        "search_artists" to RowList.SearchArtists,
        "search_backstage" to RowList.SearchBackstage,
        "search_podcasts" to RowList.SearchPodcasts,
        "browse_singles_groups" to RowList.BrowseSinglesGroups,
        "browse_tracks" to RowList.BrowseTracks,
        "browse_artists" to RowList.BrowseArtists,
        "browse_backstage" to RowList.BrowseBackstage,
        "browse_podcasts" to RowList.BrowsePodcasts,
        "queue" to RowList.Queue,
        "live_items" to RowList.LiveItems,
        "live_page_row" to RowList.LivePageRow,
    )
    for (entry in JSONObject(file.readText()).getJSONArray("cases").objects()) {
        val list = when (val context = entry.get("list")) {
            is String -> lists.getValue(context)
            is JSONObject -> {
                check(context.text("kind") == "browse_releases")
                RowList.BrowseReleases(context.getBoolean("singles_only"))
            }
            else -> error("Unknown row list.")
        }
        val facts = entry.getJSONObject("item")
        fun text(key: String) = if (facts.isNull(key)) null else facts.getString(key)
        fun number(key: String) = if (facts.isNull(key)) null else facts.getLong(key)
        val dot = facts.optJSONObject("dot")?.let {
            RowLineDot(RowDotColor.valueOf(it.text("color").uppercase()), it.getBoolean("hollow"))
        }
        val live = facts.optJSONObject("live")?.let {
            when (it.text("kind")) {
                "now" -> RowLive.Now
                "starts" -> RowLive.Starts(it.getLong("unix_secs"))
                else -> error("Unknown live state.")
            }
        }
        val listening = facts.optJSONObject("listening")?.let {
            when (it.text("kind")) {
                "not_started" -> RowListening.NotStarted
                "started" -> RowListening.Started(it.getLong("position_secs"))
                "played" -> RowListening.Played
                else -> error("Unknown listening state.")
            }
        }
        val item = RowItem(
            kind = RowItemKind.valueOf(facts.text("kind").uppercase()),
            typeWord = text("type_word"), dot = dot,
            linkState = text("link_state")?.let { LinkState.valueOf(it.uppercase()) },
            credit = text("credit"), creditUnread = facts.flag("credit_unread"),
            feedTitle = text("feed_title"), itemTitle = text("item_title"),
            count = if (facts.isNull("count")) null else facts.get("count").toString().toULong(),
            date = number("date"), oldestDate = number("oldest_date"),
            durationSecs = number("duration_secs"), live = live, listening = listening,
        )
        val actual = rowLines(list, item, entry.text("language")).map(::rowLineJSON)
        check(json(actual) == json(entry.getJSONArray("lines"))) { "${entry.text("name")}: $actual" }
        entry.optJSONObject("look")?.let {
            val progress = if (it.isNull("progress")) null else it.getDouble("progress")
            val expected = RowListeningLook(progress, it.getBoolean("played"))
            val actualLook = rowListeningLook(item)
            check(actualLook == expected) { "${entry.text("name")}: $actualLook" }
        }
    }
    check(rowLines(RowList.Queue, RowItem(kind = RowItemKind.EPISODE), "en").isEmpty())
    println("Kotlin binding: row-lines-cases.json passes.")
}
