// Runs search/cases/query-text-cases.json, search/cases/order-key-vectors.json and
// search/cases/library-match-cases.json through the Kotlin binding of musicindex-ffi (musicindex ADR 0117 R-CORE-5 item 2).
// ffi/tests/kotlin/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate or binding, or change the case with its owning ADR.
// The owners are musicindex ADR 0049, ADR 0118 and Stophammer ADR 0090.
//
// This test runs each case section that the binding exposes. Rust tests run the other sections.

package musicindex.ffi.kotlin.search

import java.io.File
import kotlin.system.exitProcess
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONArray.strings() = (0 until length()).map { getString(it) }
private fun JSONObject.stringOrNull(key: String) = if (isNull(key)) null else getString(key)
private fun JSONObject.longOrNull(key: String) = if (isNull(key)) null else getLong(key)
private fun options(json: JSONObject?) = SearchPlanOptions(
    sendExclusionsOnly = json?.optBoolean("send_exclusions_only", false) ?: false,
    searchMedium = json?.optBoolean("search_medium", false) ?: false,
    searchRoleFilter = json?.optBoolean("search_role_filter", false) ?: false,
)

private fun library(word: String): SearchLibrary = when (word) {
    "present" -> SearchLibrary.PRESENT
    "absent" -> SearchLibrary.ABSENT
    else -> error("A case has no library: $word")
}

private fun entity(word: String): SearchEntity = when (word) {
    "feed" -> SearchEntity.FEED
    "track" -> SearchEntity.TRACK
    "publisher" -> SearchEntity.PUBLISHER
    else -> error("A case has no entity: $word")
}

private data class RequestJSON(val q: String?, val params: List<List<String>>)
private data class PlanJSON(
    val feed: RequestJSON?, val track: RequestJSON?, val publisher: RequestJSON?,
    val skip: String?, val tokens: List<String>?,
)
private data class EditJSON(val before: String, val text: String)
private data class RowJSON(val field: String, val value: String?)
private data class NamesJSON(val field: String, val prefix: String)
private data class NoteJSON(val title: String, val text: String)

private fun request(json: JSONObject?) = json?.let {
    val params = it.getJSONArray("params")
    RequestJSON(it.stringOrNull("q"), (0 until params.length()).map { index -> params.getJSONArray(index).strings() })
}
private fun request(value: SearchRequest?) = value?.let {
    RequestJSON(it.q, it.params.map { param -> listOf(param.name, param.value) })
}
private fun plan(json: JSONObject) = PlanJSON(
    request(json.optJSONObject("feed")), request(json.optJSONObject("track")),
    request(json.optJSONObject("publisher")), json.stringOrNull("skip"), json.optJSONArray("tokens")?.strings(),
)
private fun plan(value: SearchPlan): PlanJSON = when (value) {
    is SearchPlan.Send -> PlanJSON(request(value.feed), request(value.track), request(value.publisher), null, null)
    is SearchPlan.Skip -> {
        val word = when (value.skip) {
            SearchSkip.NoIndexPart -> "no_index_part"
            SearchSkip.ExclusionsOnly -> "exclusions_only"
            SearchSkip.LibraryOnly -> "library_only"
            SearchSkip.Conflict -> "conflict"
            is SearchSkip.Unsupported -> "unsupported"
            SearchSkip.RoleUnavailable -> "role_unavailable"
            SearchSkip.TooManyExclusions -> "too_many_exclusions"
        }
        PlanJSON(null, null, null, word, (value.skip as? SearchSkip.Unsupported)?.tokens)
    }
}
private fun note(json: JSONObject?) = json?.let { NoteJSON(it.getString("title"), it.getString("text")) }
private fun note(value: SearchNote?) = value?.let { NoteJSON(it.title, it.text) }

// Kotlin string indices and binding ranges use UTF-16 code units.
// An invalid range gives a marker, so the case shows a difference.
private fun units(text: String, start: UInt, end: UInt): String =
    if (start > end || end.toLong() > text.length.toLong()) "<range $start..<$end is not in the text>"
    else text.substring(start.toInt(), end.toInt())

private fun windowEntry(json: JSONObject): WindowGroupEntry = WindowGroupEntry(
    groupKey = json.stringOrNull("group_key"),
    kind = when (val kind = json.stringOrNull("kind")) {
        "album" -> ReleaseKind.ALBUM
        "ep" -> ReleaseKind.EP
        "single" -> ReleaseKind.SINGLE
        null -> null
        else -> error("Unknown release kind $kind.")
    },
    date = json.longOrNull("date"),
    orderDate = json.longOrNull("order_date"),
)

private fun windowList(json: JSONObject): WindowGroupList = WindowGroupList(
    items = json.getJSONArray("items").objects().map { item ->
        val group = item.optJSONObject("group")
        if (group == null) {
            WindowGroupItem.Plain(position = item.getInt("position").toUInt())
        } else {
            val members = group.getJSONArray("members")
            WindowGroupItem.Group(group = SinglesWindowGroup(
                members = List(members.length()) { members.getInt(it).toUInt() },
                anchorDate = group.getLong("anchor_date"),
                oldestDate = group.getLong("oldest_date"),
                windowStart = group.getLong("window_start"),
                open = group.getBoolean("open"),
            ))
        }
    },
    anyOpen = json.getBoolean("any_open"),
)

fun main(args: Array<String>) {
    val file = JSONObject(File(args[0]).readText())
    val vectors = JSONObject(File(args[1]).readText()).getJSONArray("vectors").objects()
    val matchFile = JSONObject(File(args[2]).readText())
    val matchItems = matchFile.getJSONArray("items").objects().map {
        SearchLibraryItem(
            id = it.getString("id"),
            title = it.getString("title"),
            artist = it.getString("artist"),
            releaseTitle = it.getString("release_title"),
        )
    }
    val matches = matchFile.getJSONArray("cases").objects()
    val cases = file.getJSONArray("cases").objects()
    val cursors = file.getJSONArray("cursor_cases").objects()
    val applies = file.getJSONArray("apply_cases").objects()
    val notes = file.getJSONArray("note_cases").objects()
    val scopes = file.getJSONArray("scope_note_cases").objects()
    val examples = file.getJSONArray("example_cases").objects()
    val differences = mutableListOf<String>()

    for (item in cases) {
        val text = item.getString("text")
        val actual = plan(searchPlan(text = text, options = options(item.optJSONObject("options"))))
        if (actual != plan(item.getJSONObject("plan"))) differences += "plan of $text\n  binding: $actual"
    }
    for (item in cursors) {
        val text = item.getString("text")
        val before = item.getString("before")
        val result = fieldListRows(
            text = text, cursor = before.length.toUInt(), library = library(item.getString("library")),
            options = options(item.optJSONObject("options")), language = "en",
        )
        val edit = result.edit?.let { EditJSON(units(text, 0u, it.start), units(text, it.start, it.end)) }
        val expectedEdit = item.optJSONObject("edit")?.let { EditJSON(it.getString("before"), it.getString("text")) }
        val rows = result.rows.map {
            when (it) {
                is SearchFieldListRow.Field -> RowJSON(it.field.token, null)
                is SearchFieldListRow.Value -> RowJSON(it.token, it.value.word)
            }
        }
        val expectedRows = item.getJSONArray("rows").objects().map { RowJSON(it.getString("field"), it.stringOrNull("value")) }
        val names = result.names?.let { NamesJSON(it.token, it.prefix) }
        val expectedNames = item.optJSONObject("names")?.let { NamesJSON(it.getString("field"), it.getString("prefix")) }
        if (edit != expectedEdit || rows != expectedRows || names != expectedNames || result.error != item.stringOrNull("error")) {
            differences += "field list of $text at $before\n  binding: $result"
        }
    }
    // A field row or a value row comes from the field list of the same text, as in
    // an app. The read back of each name is in the Rust runner, where the parser is.
    for (item in applies) {
        val text = item.getString("text")
        val before = item.getString("before")
        val cursor = before.length.toUInt()
        val given = item.getJSONObject("choice")
        val choice = if (given.has("name")) {
            SearchFieldChoice.Name(given.getString("name"))
        } else {
            val field = given.getString("field")
            val value = given.stringOrNull("value")
            val row = fieldListRows(text = text, cursor = cursor, library = SearchLibrary.PRESENT, options = options(null), language = "en")
                .rows.firstOrNull {
                    when (it) {
                        is SearchFieldListRow.Field -> value == null && it.field.token == field
                        is SearchFieldListRow.Value -> it.token == field && it.value.word == value
                    }
                }
            if (row == null) {
                differences += "apply of $text: the field list has no row $given"
                continue
            }
            SearchFieldChoice.Row(row)
        }
        val result = applyFieldRow(text = text, cursor = cursor, choice = choice)
        val edit = result?.let { EditJSON(units(it.text, 0u, it.cursor), it.text) }
        val expectedEdit = item.optJSONObject("edit")?.let { EditJSON(it.getString("before"), it.getString("text")) }
        if (edit != expectedEdit) differences += "apply of $text at $before\n  binding: $result"
    }
    for (item in notes) {
        val text = item.getString("text")
        val actual = note(searchNote(
            text = text, options = options(item.optJSONObject("options")), library = library(item.getString("library")), language = "en",
        ))
        if (actual != note(item.optJSONObject("note"))) differences += "note of $text\n  binding: $actual"
    }
    for (item in scopes) {
        val text = item.getString("text")
        val entityWord = item.getString("entity")
        val actual = note(scopeNote(
            text = text, options = options(item.optJSONObject("options")), entity = entity(entityWord), language = "en",
        ))
        if (actual != note(item.optJSONObject("note"))) {
            differences += "scope note of $text for $entityWord\n  binding: $actual"
        }
    }
    for (item in examples) {
        val given = options(item.getJSONObject("options"))
        val actual = exampleQueries(options = given)
        if (actual != item.getJSONArray("examples").strings()) differences += "examples of $given\n  binding: $actual"
    }
    for (vector in vectors) {
        val sort = sortKey(text = vector.getString("input"))
        val order = orderKey(text = vector.getString("input"))
        if (sort != vector.getString("sort_key") || order != vector.getString("order_key")) {
            differences += "keys of ${vector.getString("note")}\n  binding: $sort and $order"
        }
    }
    for (item in matches) {
        val text = item.getString("text")
        val ids = libraryMatch(text = text, items = matchItems)
        if (ids != item.getJSONArray("ids").strings()) differences += "library match of $text\n  binding: $ids"
    }
    val saved = JSONObject(File(args[3]).readText())
    val savedChecks = saved.getJSONArray("check_cases").objects()
    for (item in savedChecks) {
        val result = savedFilterCheck(item.getString("text"), "en")
        if (result.errors != item.getJSONArray("errors").strings() || result.warnings != item.getJSONArray("warnings").strings()) {
            differences += "saved filter check of $item: $result"
        }
    }
    check(savedChecks.isNotEmpty())
    val windowFile = JSONObject(File(args[4]).readText())
    check(windowExtraPageCap() == windowFile.getInt("extra_page_cap").toUInt())
    val windowCases = windowFile.getJSONArray("cases").objects()
    for (item in windowCases) {
        val given = item.getJSONObject("options")
        val options = WindowGroupOptions(
            days = given.longOrNull("days")?.toUInt(),
            newestFirst = given.getBoolean("newest_first"),
            listEnd = given.getBoolean("list_end"),
        )
        val result = windowGroups(item.getJSONArray("entries").objects().map(::windowEntry), options)
        val expected = item.optJSONObject("expected")?.let(::windowList)
        if (result != expected) {
            differences += "Window case ${item.getString("name")} gives $result."
        }
    }
    val sections = listOf(
        cases.size, cursors.size, applies.size, notes.size, scopes.size, examples.size, vectors.size, matches.size,
        windowCases.size,
    )
    val total = sections.sum() + savedChecks.size
    if (sections.contains(0) || differences.isNotEmpty()) {
        println("musicindex ADR 0117 R-CORE-5: ${differences.size} of $total search cases differ in Kotlin.")
        println(differences.joinToString("\n"))
        exitProcess(1)
    }
    println("$total search cases pass in the Kotlin binding.")
}
