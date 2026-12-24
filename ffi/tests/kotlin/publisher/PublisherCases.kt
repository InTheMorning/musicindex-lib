// Runs publisher/cases/publisher-cases.json through the Kotlin binding of
// musicindex-ffi (musicindex ADR 0117 R-CORE-5 item 2).
// ffi/tests/kotlin/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that its "owner" names.

package musicindex.ffi.kotlin.publisher

import java.io.File
import kotlin.system.exitProcess
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONArray.strings() = (0 until length()).map { getString(it) }
private fun JSONObject.stringOrNull(key: String) = if (isNull(key)) null else getString(key)
private fun JSONObject.longOrNull(key: String) = if (isNull(key)) null else getLong(key)
private fun JSONObject.stringsOrNull(key: String) = if (isNull(key)) null else getJSONArray(key).strings()

private fun word(role: PublisherRole): String = when (role) {
    PublisherRole.ARTIST -> "artist"
    PublisherRole.LABEL -> "label"
    PublisherRole.HOSTING -> "hosting"
    PublisherRole.CURATOR -> "curator"
    PublisherRole.PRODUCER -> "producer"
    PublisherRole.HOST -> "host"
    PublisherRole.AUTHOR -> "author"
    PublisherRole.NETWORK -> "network"
    PublisherRole.SPONSOR -> "sponsor"
}
private fun word(kind: PublisherKindWord): String = when (kind) {
    PublisherKindWord.ARTIST -> "artist"
    PublisherKindWord.LABEL -> "label"
    PublisherKindWord.FEED -> "feed"
    PublisherKindWord.UNVERIFIED -> "unverified"
}
private fun word(group: ArtistListGroup): String = when (group) {
    ArtistListGroup.STATED -> "stated"
    ArtistListGroup.INFERRED -> "inferred"
    ArtistListGroup.NAMES -> "names"
}
private fun word(found: PublisherCreditMatch): String = when (found) {
    PublisherCreditMatch.SAME -> "same"
    PublisherCreditMatch.WITH -> "with"
}

private fun word(dot: RowDotColor): String = when (dot) {
    RowDotColor.NEUTRAL -> "neutral"
    RowDotColor.FEED -> "feed"
    RowDotColor.PLAYLIST -> "playlist"
    RowDotColor.TRACK -> "track"
    RowDotColor.ARTIST -> "artist"
    RowDotColor.LABEL -> "label"
    RowDotColor.HOSTING -> "hosting"
    RowDotColor.CURATOR -> "curator"
    RowDotColor.PRODUCER -> "producer"
    RowDotColor.HOST -> "host"
    RowDotColor.AUTHOR -> "author"
    RowDotColor.NETWORK -> "network"
    RowDotColor.SPONSOR -> "sponsor"
}

private fun facts(row: JSONObject) = PublisherFacts(
    title = row.stringOrNull("title") ?: "",
    releaseArtist = row.stringOrNull("release_artist"),
    releaseArtistSource = row.stringOrNull("release_artist_source"),
    twoWayLinkCount = row.longOrNull("two_way_link_count"),
    twoWayPlaylistLinkCount = row.longOrNull("two_way_playlist_link_count"),
    oneWayLinkCount = row.longOrNull("one_way_link_count"),
    agreedRoles = row.stringsOrNull("agreed_roles"),
    confirmedReleaseArtists = row.stringsOrNull("confirmed_release_artists"),
    firstNamedCount = row.longOrNull("first_named_count"),
)

private data class KindExpected(
    val kind: String?, val roles: List<String>, val otherRoles: List<String>, val inferred: Boolean, val group: String?,
)
private data class CuratorExpected(
    val feedGuid: String, val label: String, val role: String?, val dot: String, val countText: String?,
    val roles: List<String>,
)
private data class CreditExpected(val text: String, val fallback: Boolean)
private data class TypeWordExpected(val word: String?, val dot: String, val hollow: Boolean, val state: String?)
private fun credit(json: JSONObject) = CreditExpected(json.getString("text"), json.getBoolean("fallback"))
private data class ReleaseName(val key: String, val text: String)
private data class LinkStateExpected(
    val state: String?, val label: String?, val helpText: String?, val marker: String?,
    val rowText: String?, val onEntityPage: Boolean?, val entityPage: String?, val search: String?,
)
private fun link(it: JSONObject) = ReleasePublisherLink(
    feedGuid = it.getString("feed_guid"), remoteFeedTitle = it.stringOrNull("remote_feed_title"),
    remoteReleaseArtist = it.stringOrNull("remote_release_artist"),
    remoteReleaseArtistSource = it.stringOrNull("remote_release_artist_source"),
    twoWayValidated = it.getBoolean("two_way_validated"), roleAgreement = it.stringOrNull("role_agreement"),
    publisherRel = it.stringOrNull("publisher_rel"), musicRel = it.stringOrNull("music_rel"),
)
private data class ReleaseExpected(val publishers: List<String>?, val name: ReleaseName?, val noArtist: Boolean?)

fun main(args: Array<String>) {
    val file = JSONObject(File(args[0]).readText())
    val differences = mutableListOf<String>()
    var count = 0
    for (item in file.getJSONArray("names").objects()) {
        count += 1
        val actual = publisherCreditMatch(
            credit = item.getString("credit"), title = item.getString("title"),
            releaseArtist = item.stringOrNull("release_artist"),
            releaseArtistSource = item.stringOrNull("release_artist_source"),
        )?.let { word(it) }
        val expected = item.stringOrNull("expected")
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("kinds").objects()) {
        count += 1
        val rowKind = when (item.getString("row_kind")) {
            "name" -> ArtistNameKind.NAME
            "publisher" -> ArtistNameKind.PUBLISHER
            else -> ArtistNameKind.OTHER
        }
        val rowFacts = facts(item.getJSONObject("row"))
        val playlistLinks = item.getBoolean("playlist_links")
        val group = artistGroup(rowKind = rowKind, facts = rowFacts, playlistLinks = playlistLinks)?.let { word(it) }
        val json = item.getJSONObject("expected")
        val expected = KindExpected(
            json.stringOrNull("kind"), json.getJSONArray("roles").strings(), json.stringsOrNull("other_roles").orEmpty(),
            json.getBoolean("inferred"), json.stringOrNull("group"),
        )
        if (group != expected.group) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: group $group is not ${expected.group}"
        }
        if (rowKind != ArtistNameKind.PUBLISHER) continue
        val kind = publisherKind(facts = rowFacts, playlistLinks = playlistLinks)
        val actual = KindExpected(
            kind?.kind?.let { word(it) }, kind?.roles?.map { word(it) }.orEmpty(), kind?.otherRoles.orEmpty(),
            kind?.inferred ?: false, group,
        )
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("curators").objects()) {
        count += 1
        val rows = curatorRows(
            route = item.getJSONArray("route").objects().map {
                CuratorRouteItem(
                    feedGuid = it.getString("feed_guid"), title = it.getString("title"),
                    agreedRoles = it.stringsOrNull("agreed_roles"),
                    twoWayPlaylistLinkCount = it.longOrNull("two_way_playlist_link_count"),
                    newestPlaylistAt = it.longOrNull("newest_playlist_at"),
                )
            },
            links = item.getJSONArray("links").objects().map {
                CuratorPlaylistLink(it.getString("feed_guid"), it.stringOrNull("role"), it.stringOrNull("role_agreement"))
            },
            order = if (item.getString("order") == "title") CuratorOrder.TITLE else CuratorOrder.NEWEST,
            reversed = item.getBoolean("reversed"),
            language = "en"
        )
        val actual = rows.map {
            CuratorExpected(it.feedGuid, it.label.text, it.label.role?.let { role -> word(role) }, word(it.label.dot), it.countText, it.roles.map { role -> word(role) })
        }
        val expected = item.getJSONArray("expected").objects().map {
            CuratorExpected(
                it.getString("feed_guid"), it.getString("label"), it.stringOrNull("role"), it.getString("dot"),
                it.stringOrNull("count_text"), it.getJSONArray("roles").strings(),
            )
        }
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("role_labels").objects()) {
        count += 1
        val label = publisherRoleLabel(roles = item.getJSONArray("roles").strings(), language = "en")
        if (label.text != item.getString("text") || label.role?.let { word(it) } != item.stringOrNull("role")
            || word(label.dot) != item.getString("dot")
        ) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $label is not ${item.getString("text")}"
        }
    }
    for (item in file.getJSONArray("release_artists").objects()) {
        count += 1
        val row = releaseArtistRow(
            releaseArtist = item.stringOrNull("release_artist"),
            releaseArtistSource = item.stringOrNull("release_artist_source"),
            links = item.getJSONArray("rows").objects().map {
                ReleasePublisherLink(
                    feedGuid = it.getString("feed_guid"), remoteFeedTitle = it.stringOrNull("remote_feed_title"),
                    remoteReleaseArtist = it.stringOrNull("remote_release_artist"),
                    remoteReleaseArtistSource = it.stringOrNull("remote_release_artist_source"),
                    twoWayValidated = it.getBoolean("two_way_validated"), roleAgreement = it.stringOrNull("role_agreement"),
                    publisherRel = it.stringOrNull("publisher_rel"), musicRel = it.stringOrNull("music_rel"),
                )
            },
        )
        val actual = when (row) {
            is ReleaseArtistRow.Publishers -> ReleaseExpected(row.feedGuids, null, null)
            is ReleaseArtistRow.Name -> ReleaseExpected(null, ReleaseName(row.key, row.text), null)
            ReleaseArtistRow.NoArtist -> ReleaseExpected(null, null, true)
        }
        val json = item.getJSONObject("expected")
        val expected = ReleaseExpected(
            json.stringsOrNull("publishers"),
            json.optJSONObject("name")?.let { ReleaseName(it.getString("key"), it.getString("text")) },
            if (json.isNull("no_artist")) null else json.getBoolean("no_artist"),
        )
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("track_credit_lines").objects()) {
        count += 1
        val line = trackCreditLine(medium = item.stringOrNull("medium"), trackArtist = item.stringOrNull("track_artist"), language = "en")
        val actual = line?.let { CreditExpected(it.text, it.fallback) }
        val expected = item.optJSONObject("expected")?.let(::credit)
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("release_credit_lines").objects()) {
        count += 1
        val line = releaseCreditLine(
            medium = item.stringOrNull("medium"),
            releaseArtist = item.stringOrNull("release_artist"),
            releaseArtistSource = item.stringOrNull("release_artist_source"),
            language = "en"
        )
        val actual = line?.let { CreditExpected(it.text, it.fallback) }
        val expected = item.optJSONObject("expected")?.let(::credit)
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("search_row_type_words").objects()) {
        count += 1
        val entity = when (item.getString("entity")) {
            "track" -> SearchRowEntity.TRACK
            "publisher" -> SearchRowEntity.PUBLISHER
            else -> SearchRowEntity.FEED
        }
        val found = searchRowTypeWord(
            row = SearchRowFacts(
                entity = entity, medium = item.stringOrNull("medium"), releaseKind = item.stringOrNull("release_kind"),
                episodeCount = item.longOrNull("episode_count"), publisher = facts(item.getJSONObject("row")),
            ),
            playlistLinks = item.getBoolean("playlist_links"),
            language = "en"
        )
        val actual = TypeWordExpected(found.word, word(found.dot), found.hollow, found.state?.name?.lowercase())
        val json = item.getJSONObject("expected")
        val expected = TypeWordExpected(json.stringOrNull("word"), json.getString("dot"), json.getBoolean("hollow"), json.stringOrNull("state"))
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }

    for (item in file.getJSONArray("release_type_words").objects()) {
        count += 1
        val actual = releaseTypeWord(
            medium = item.stringOrNull("medium"),
            releaseKind = item.stringOrNull("release_kind"),
            trackCount = item.longOrNull("track_count"),
            language = "en"
        )
        val expected = item.stringOrNull("expected")
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("item_type_words").objects()) {
        count += 1
        val actual = itemTypeWord(medium = item.stringOrNull("medium"), language = "en")
        val expected = item.getString("expected")
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("link_states").objects()) {
        count += 1
        val row = item.optJSONObject("link")?.let(::link)
        val tap = linkTap(link = row, name = item.getString("link_name"))
        val state = linkState(link = row)
        val view = state?.let { linkStateView(state = it, language = "en") }
        val actual = LinkStateExpected(
            state = when (state) {
                LinkState.CONFIRMED -> "confirmed"
                LinkState.ROLE_FROM_RELEASE -> "role_from_release"
                LinkState.CLAIM -> "claim"
                LinkState.NAME -> "name"
                null -> null
            },
            label = view?.label, helpText = view?.helpText,
            marker = when (view?.marker) {
                LinkMarker.FILLED -> "filled"
                LinkMarker.HOLLOW -> "hollow"
                LinkMarker.HOLLOW_WITH_CLAIM -> "hollow_with_claim"
                LinkMarker.NONE -> "none"
                null -> null
            },
            rowText = state?.let { linkRowText(state = it, roleWord = item.getString("role_word"), language = "en") },
            onEntityPage = view?.onEntityPage,
            entityPage = (tap as? LinkTap.EntityPage)?.feedGuid,
            search = (tap as? LinkTap.Search)?.name,
        )
        val json = item.getJSONObject("expected")
        val tapJson = json.getJSONObject("tap")
        val expected = LinkStateExpected(
            json.stringOrNull("state"), json.optString("label").ifEmpty { null },
            json.optString("help_text").ifEmpty { null }, json.optString("marker").ifEmpty { null },
            if (json.has("row_text")) json.getString("row_text") else null,
            if (json.has("on_entity_page")) json.getBoolean("on_entity_page") else null,
            tapJson.optString("entity_page").ifEmpty { null }, tapJson.optString("search").ifEmpty { null },
        )
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    for (item in file.getJSONArray("entity_page_works").objects()) {
        count += 1
        val works = entityPageWorks(links = item.getJSONArray("rows").objects().map(::link))
        val json = item.getJSONObject("expected")
        val actual = works.listed to works.claims
        val expected = json.getJSONArray("listed").strings() to json.getJSONArray("claims").strings()
        if (actual != expected) {
            differences += "${item.getString("owner")}: ${item.getString("name")}: $actual is not $expected"
        }
    }
    if (differences.isEmpty()) {
        println("Kotlin binding: $count cases of publisher-cases.json pass.")
    } else {
        differences.forEach { println(it) }
        exitProcess(1)
    }
}
