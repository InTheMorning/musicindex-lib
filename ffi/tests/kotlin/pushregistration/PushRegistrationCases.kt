package musicindex.ffi.kotlin.pushregistration

import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun JSONArray.objects() = (0 until length()).map(::getJSONObject)

private fun JSONObject.stringOrNull(key: String) = if (isNull(key)) null else getString(key)

private fun obj(vararg pairs: Pair<String, Any?>) = JSONObject().apply {
    pairs.forEach { (key, value) -> put(key, value ?: JSONObject.NULL) }
}

private fun address(value: JSONObject): DeviceAddress = when (value.getString("type")) {
    "apns" -> DeviceAddress.Apns(value.getString("token"), value.getString("environment") == "sandbox")
    "webpush" -> DeviceAddress.WebPush(value.getString("endpoint"), value.getString("p256dh"), value.getString("auth"))
    else -> error("Invalid case address.")
}

private fun target(value: JSONObject): PushTarget {
    val feeds = value.getJSONArray("feed_guids")
    return PushTarget(
        value.stringOrNull("base"), value.optJSONObject("address")?.let(::address),
        (0 until feeds.length()).map(feeds::getString), value.getBoolean("feeds_known"),
    )
}

private fun event(value: JSONObject): PushRegistrationEvent {
    val now = value.getLong("now_ms").toULong()
    val unix = value.getLong("unix_secs")
    return when (value.getString("type")) {
        "start" -> PushRegistrationEvent.Start(value.optJSONObject("target")?.let(::target), now, unix)
        "clock" -> PushRegistrationEvent.Clock(now, unix)
        "target" -> PushRegistrationEvent.Target(target(value.getJSONObject("target")), now, unix)
        "code" -> PushRegistrationEvent.Code(value.getString("id"), value.getString("code"), now, unix)
        "response" -> {
            val body = if (value.isNull("body")) "" else value.get("body").toString()
            PushRegistrationEvent.Response(
                value.getLong("request").toULong(), value.getInt("status").toUShort(),
                value.stringOrNull("retry_after"), body.toByteArray(), now, unix,
            )
        }
        "network_failed" -> PushRegistrationEvent.NetworkFailed(value.getLong("request").toULong(), now, unix)
        else -> error("Invalid case event.")
    }
}

private fun effect(value: PushRegistrationEffect): JSONObject = when (value) {
    is PushRegistrationEffect.Send -> obj(
        "type" to "send", "request" to value.request.toLong(), "method" to value.method.name, "url" to value.url,
        "body" to value.body?.let(::JSONObject), "bearer" to value.bearer,
    )
    is PushRegistrationEffect.WakeAt -> obj("type" to "wake_at", "at_ms" to value.atMs.toLong())
    is PushRegistrationEffect.Save -> obj("type" to "save", "json" to value.json?.let(::JSONObject))
}

private fun view(value: PushRegistrationView) = obj(
    "state" to value.state.name.lowercase(), "node_has_push" to value.nodeHasPush,
    "left_out" to value.leftOut.toLong(), "max_feeds" to value.maxFeeds?.toLong(), "vapid_key" to value.vapidKey,
)

private fun message(value: PushMessage?): Any = when (value) {
    null -> JSONObject.NULL
    is PushMessage.Code -> obj("type" to "code", "id" to value.id, "code" to value.code)
    is PushMessage.Live -> obj(
        "type" to "live", "feed_guid" to value.feedGuid, "live_item_guid" to value.liveItemGuid,
        "feed_title" to value.feedTitle, "live_item_title" to value.liveItemTitle,
    )
}

fun main(args: Array<String>) {
    val file = JSONObject(File(args[0]).readText())
    val cases = file.getJSONArray("cases").objects()
    for (item in cases) {
        val name = item.getString("name")
        val choice = item.getJSONObject("platform")
        val platform = if (choice.getString("type") == "apple") {
            PushPlatform.Apple(choice.getString("bundle_id"))
        } else PushPlatform.Android
        val model = try {
            if (item.has("stored")) PushRegistration.read(platform, item.get("stored").toString())
            else PushRegistration(platform)
        } catch (error: PushReadException.Invalid) {
            check(item.optBoolean("read_error")) { name }
            continue
        }
        model.use {
            check(!item.optBoolean("read_error")) { name }
            for ((index, step) in item.getJSONArray("steps").objects().withIndex()) {
                val label = "$name, step $index"
                val actual = JSONArray(model.update(event(step.getJSONObject("event"))).map(::effect))
                check(actual.similar(step.getJSONArray("effects"))) { label }
                step.optJSONObject("view")?.let { expected ->
                    check(view(model.view()).similar(expected)) { label }
                }
            }
        }
    }
    val messages = file.getJSONArray("messages").objects()
    for (item in messages) {
        val result = message(pushMessage(item.getString("text").toByteArray()))
        check(obj("message" to result).similar(obj("message" to item.get("message")))) {
            item.getString("name")
        }
    }
    println("Push registration cases passed (${cases.size} cases and ${messages.size} messages).")
}
