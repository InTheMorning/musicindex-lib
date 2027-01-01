package musicindex.ffi.kotlin.menus

import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

internal val phoneSorts = mapOf(
    "Newest" to ListSort.NEWEST, "Oldest" to ListSort.OLDEST, "AToZ" to ListSort.A_TO_Z, "ZToA" to ListSort.Z_TO_A,
    "Relevance" to ListSort.RELEVANCE, "PageOrder" to ListSort.PAGE_ORDER, "PageOrderReversed" to ListSort.PAGE_ORDER_REVERSED,
)
internal val phoneLayouts = mapOf("Rows" to ListLayout.ROWS, "Tiles" to ListLayout.TILES)

internal val listShows = mapOf(
    "AllReleases" to ListShow.ALL_RELEASES, "DownloadedOnly" to ListShow.DOWNLOADED_ONLY,
    "PrivateFeedsOnly" to ListShow.PRIVATE_FEEDS_ONLY,
)

internal fun listMenuJSON(menu: ListMenu): JSONObject = JSONObject()
    .put("groups", JSONArray(menu.groups.map { group ->
        JSONObject().put("title", group.title ?: JSONObject.NULL)
            .put("entries", JSONArray(group.entries.map { entry ->
                val choice = JSONObject()
                when (val value = entry.choice) {
                    is ListMenuChoice.Sort -> choice.put("type", "sort")
                        .put("sort", phoneSorts.entries.first { it.value == value.sort }.key)
                    is ListMenuChoice.Show -> choice.put("type", "show")
                        .put("show", listShows.entries.first { it.value == value.show }.key)
                    is ListMenuChoice.View -> choice.put("type", "view")
                        .put("layout", phoneLayouts.entries.first { it.value == value.layout }.key)
                    ListMenuChoice.Shuffle -> choice.put("type", "shuffle")
                    ListMenuChoice.Clear -> choice.put("type", "clear")
                    ListMenuChoice.Select -> choice.put("type", "select")
                }
                JSONObject().put("choice", choice).put("label", entry.label).put("checked", entry.checked)
            }))
    }))
    .put("filter_active", menu.filterActive)
    .put("accessible_name", menu.accessibleName)
