// Runs the node cases through the Kotlin binding.
package musicindex.ffi.kotlin.node

import java.io.File
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun JSONObject.cases(key: String): List<JSONObject> {
    val array = getJSONArray(key)
    return (0 until array.length()).map { array.getJSONObject(it) }
}

private fun JSONObject.text(key: String): String? = if (isNull(key)) null else getString(key)

private fun bases(index: String, imageCache: String?, lyrics: String?, relay: String?, push: String?) = mapOf(
    "index" to index, "image_cache" to imageCache, "lyrics" to lyrics, "relay" to relay, "push" to push,
)

private fun JSONObject.bases() = bases(getString("index"), text("image_cache"), text("lyrics"), text("relay"), text("push"))

private fun Service.code() = when (this) {
    Service.INDEX -> "index"
    Service.IMAGE_CACHE -> "image_cache"
    Service.LYRICS -> "lyrics"
    Service.RELAY -> "relay"
    Service.PUSH -> "push"
}

private fun NodeAddressException.code() = when (this) {
    is NodeAddressException.Scheme -> "scheme"
    is NodeAddressException.Form -> "form"
    is NodeAddressException.NotPrivate -> "not_private"
}

private fun ServiceListException.details(key: String = "error") = when (this) {
    is ServiceListException.Json -> mapOf(key to "json")
    is ServiceListException.Version -> mapOf(key to "version")
    is ServiceListException.MissingIndex -> mapOf(key to "missing_index")
    is ServiceListException.Base -> mapOf(
        key to "base", "service" to service.code(), "address_error" to error.code(),
    )
}

private fun ServicesException.details() = when (this) {
    is ServicesException.Node -> mapOf("error" to "node", "address_error" to error.code())
    is ServicesException.Override -> mapOf(
        "error" to "override", "service" to service.code(), "address_error" to error.code(),
    )
    is ServicesException.List -> mapOf("error" to "list") + error.details("list_error")
    is ServicesException.Request -> mapOf("error" to "request")
}

private fun JSONObject.errorDetails() = listOf("error", "service", "address_error", "list_error")
    .filter { has(it) }
    .associateWith { getString(it) }

private fun checkAddress(case: JSONObject, suffix: String, run: () -> String) {
    val actual = try {
        mapOf("base" to run())
    } catch (error: NodeAddressException) {
        mapOf("error" to error.code())
    }
    val expected = case.text("base")?.let { mapOf("base" to it + suffix) } ?: case.errorDetails()
    check(actual == expected) { "Expected $expected but got $actual for $case." }
}

fun main(args: Array<String>) {
    val file = JSONObject(File(args[0]).readText())
    val addresses = file.cases("address_cases")
    val lists = file.cases("list_cases")
    val serviceCases = file.cases("services_cases")

    for (case in addresses) {
        val text = case.getString("text")
        checkAddress(case, "") { checkNodeAddress(text) }
        checkAddress(case, "/.well-known/musicindex.json") { serviceListUrl(text) }
    }

    for (case in lists) {
        val actual = try {
            val list = parseServiceList(case.getString("body").encodeToByteArray())
            bases(list.index, list.imageCache, list.lyrics, list.relay, list.push)
        } catch (error: ServiceListException) {
            error.details()
        }
        val expected = case.optJSONObject("list")?.bases() ?: case.errorDetails()
        check(actual == expected) { "Expected $expected but got $actual for $case." }
    }

    for (case in serviceCases) {
        val response = when (val value = case.get("response")) {
            is JSONObject -> ListResponse.Body(value.getString("body").encodeToByteArray())
            "not_found" -> ListResponse.NotFound
            "failed" -> ListResponse.Failed
            else -> error("Unknown list response $value.")
        }
        val input = case.getJSONObject("overrides")
        val overrides = Overrides(input.text("index"), input.text("image_cache"), input.text("lyrics"), input.text("relay"))
        val actual = try {
            val services = nodeServices(case.getString("node"), response, overrides)
            bases(services.index, services.imageCache, services.lyrics, services.relay, services.push)
        } catch (error: ServicesException) {
            error.details()
        }
        val expected = case.optJSONObject("services")?.bases() ?: case.errorDetails()
        check(actual == expected) { "Expected $expected but got $actual for $case." }
    }

    check(defaultNode() == "https://musicindex.org")
    check(isPrivateAddress("fd12::5"))
    check(!isPrivateAddress("::ffff:192.168.1.20"))
    check(!isPrivateAddress("localhost"))
    println("Node: ${addresses.size + lists.size + serviceCases.size} cases passed")
}
