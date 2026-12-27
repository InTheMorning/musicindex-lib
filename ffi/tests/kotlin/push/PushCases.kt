package musicindex.ffi.kotlin.push

import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun JSONArray.objects() = (0 until length()).map(::getJSONObject)

private fun group(text: String) = when (text) {
    "music" -> MediumGroup.MUSIC
    "podcast" -> MediumGroup.PODCAST
    else -> error("Unknown medium group.")
}

private fun feed(value: JSONObject) = PushFeed(value.getString("feed_guid"), group(value.getString("group")))

private fun event(value: JSONObject, stations: List<PushFeed>): PushEvent = when (value.getString("type")) {
    "inputs" -> PushEvent.Inputs(PushInputs(
        nodeHasPush = value.getBoolean("node_has_push"),
        isAllowed = value.getBoolean("is_allowed"),
        showExplicit = value.getBoolean("show_explicit"),
        stationFeeds = value.optJSONArray("station_feeds")?.objects()?.map(::feed) ?: stations,
        artistFeeds = value.getJSONArray("artist_feeds").objects().map {
            LibraryPushFeed(it.getString("feed_guid"), if (it.isNull("explicit")) null else it.getBoolean("explicit"),
                group(it.getString("group")))
        },
        artistFeedsKnown = value.getBoolean("artist_feeds_known"),
    ))
    "set_stations" -> PushEvent.SetStations(value.getBoolean("on"))
    "set_artists" -> PushEvent.SetArtists(value.getBoolean("on"))
    "set_bell" -> PushEvent.SetBell(
        value.getString("feed_guid"), value.getBoolean("on"), group(value.getString("group")), value.getString("title"),
    )
    "remove_bell" -> PushEvent.RemoveBell(value.getString("feed_guid"))
    "undo_bell" -> PushEvent.UndoBell(value.getString("feed_guid"))
    else -> error("Unknown push event.")
}

private fun checkModel(model: PushChoices, expected: JSONObject, name: String) {
    val view = expected.getJSONObject("view")
    check(model.view() == PushView(
        nodeHasPush = view.getBoolean("node_has_push"),
        stationsOn = view.getBoolean("stations_on"),
        artistsOn = view.getBoolean("artists_on"),
        notifiedFeeds = view.getJSONArray("notified_feeds").objects().map(::feed),
        feedsKnown = view.getBoolean("feeds_known"),
        bells = view.getJSONArray("bells").objects().map {
            PushBell(it.getString("feed_guid"), group(it.getString("group")), it.getString("title"))
        },
    )) { name }
    val bells = expected.getJSONObject("bells")
    for (guid in bells.keys()) {
        check(model.bell(guid) == if (bells.isNull(guid)) null else bells.getBoolean(guid)) { "$name. Bell $guid." }
    }
    val groups = expected.getJSONObject("groups")
    for (guid in groups.keys()) {
        check(model.group(guid) == if (groups.isNull(guid)) null else group(groups.getString(guid))) { "$name. Group $guid." }
    }
    check(model.toJson() == expected.getString("json")) { name }
}

fun main(args: Array<String>) {
    val file = JSONObject(File(args[0]).readText())
    val cases = file.getJSONArray("cases").objects()
    val labels = file.getJSONArray("labels").objects()
    for (label in labels) {
        val text = pushBellLabel(label.getString("title"), label.getString("language"))
        check(text == label.getString("expected")) { text }
        val remove = pushBellRemoveLabel(label.getString("title"), label.getString("language"))
        check(remove == label.getString("remove")) { remove }
    }
    for (item in cases) {
        val name = item.getString("name")
        val model = try {
            if (item.has("stored")) PushChoices.read(item.getString("stored")) else PushChoices()
        } catch (error: PushReadException.Invalid) {
            check(item.optBoolean("read_error")) { name }
            continue
        }
        model.use {
            check(!item.optBoolean("read_error")) { name }
            val stations = if (item.has("stations")) {
                StationList.read("https://node.example", item.getString("stations"), null, "en").use {
                    pushStationFeeds(it.view("en").rows)
                }
            } else emptyList()
            checkModel(model, item.getJSONObject("initial"), name)
            for ((index, step) in item.getJSONArray("steps").objects().withIndex()) {
                val label = "$name, step $index"
                check(model.update(event(step.getJSONObject("event"), stations)) == step.getBoolean("save")) { label }
                checkModel(model, step, label)
                if (step.optBoolean("read_saved")) {
                    PushChoices.read(model.toJson()).use { checkModel(it, step, label) }
                }
            }
        }
    }
    println("Push cases passed (${cases.size} cases and ${labels.size} labels).")
}
