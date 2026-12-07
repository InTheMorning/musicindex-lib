// Runs nwc/cases/nwc-cases.json through the Kotlin binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0123 R-NWC-2).
// ffi/tests/kotlin/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that its "owner" names.
//
// The runner cannot decrypt a request event, so it does not compare the "content"
// of a request. The Rust test compares it.

package musicindex.ffi.kotlin.nwc

import java.io.File
import kotlin.system.exitProcess
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun obj(vararg pairs: Pair<String, Any?>): JSONObject = JSONObject().apply {
    pairs.forEach { (key, value) -> put(key, value ?: JSONObject.NULL) }
}
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONArray.strings() = (0 until length()).map { getString(it) }
private fun JSONObject.text(key: String) = getString(key)
private fun json(value: Any?): Any? = when (value) {
    is JSONObject -> value.keySet().associateWith { json(value.get(it)) }
    is JSONArray -> (0 until value.length()).map { json(value.get(it)) }
    is Collection<*> -> value.map { json(it) }
    is Number -> value.toDouble()
    JSONObject.NULL -> null
    else -> value
}

private fun word(error: NwcException): String = when (error) {
    is NwcException.Scheme -> "scheme"
    is NwcException.PublicKey -> "public_key"
    is NwcException.Relay -> "relay"
    is NwcException.Secret -> "secret"
    is NwcException.InvalidEvent -> "invalid_event"
    is NwcException.UnsupportedEncryption -> "unsupported_encryption"
    is NwcException.Unsupported -> "unsupported"
    is NwcException.Encrypt -> "encrypt"
}
private fun word(cipher: NwcCipher): String = when (cipher) {
    NwcCipher.NIP44_V2 -> "nip44_v2"
    NwcCipher.NIP04 -> "nip04"
}
private fun info(value: JSONObject) = NwcWalletInfo(
    methods = value.getJSONArray("methods").strings(),
    cipher = if (value.text("cipher") == "nip44_v2") NwcCipher.NIP44_V2 else NwcCipher.NIP04,
)
private fun request(value: JSONObject): NwcRequest = when (value.text("method")) {
    "get_info" -> NwcRequest.GetInfo
    "pay_invoice" -> NwcRequest.PayInvoice(value.text("invoice"))
    else -> NwcRequest.PayKeysend(
        amountMsat = value.getLong("amount_msat").toULong(),
        pubkey = value.text("pubkey"),
        tlvRecords = value.getJSONArray("tlv_records").objects().map {
            NwcTlvRecord(tlvType = it.getLong("type").toULong(), value = it.text("value"))
        },
    )
}
private val eventId = Regex("[0-9a-f]{64}")

fun main(args: Array<String>) {
    check(args.size == 1) { "Supply nwc/cases/nwc-cases.json" }
    val sections = JSONObject(File(args[0]).readText())
    check(sections.keySet() == setOf("uris", "wallet_infos", "requests", "responses")) { "The sections differ" }
    val differences = mutableListOf<String>()
    var count = 0
    for (section in sections.keySet().sorted()) {
        val cases = sections.getJSONArray(section).objects()
        check(cases.isNotEmpty()) { "The section is empty: $section" }
        for (c in cases) {
            count++
            for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
            val label = "${c.text("owner")}: ${c.text("name")}"
            val expected = JSONObject(c.getJSONObject("expected").toString())
            val actual: JSONObject = try {
                when (section) {
                    "uris" -> {
                        val connection = parseNwcUri(c.text("uri"))
                        if (parseNwcUri(connection.uri) != connection) {
                            differences += "$label: the canonical URI does not give an equal value"
                        }
                        obj("wallet_public_key" to connection.walletPublicKey, "relays" to JSONArray(connection.relays),
                            "lud16" to connection.lud16, "uri" to connection.uri)
                    }
                    "wallet_infos" -> {
                        val found = nwcWalletInfo(c.text("uri"), c.text("event"))
                        obj("methods" to JSONArray(found.methods), "cipher" to word(found.cipher))
                    }
                    "requests" -> {
                        expected.remove("content")
                        val made = nwcRequestEvent(
                            c.text("uri"), info(c.getJSONObject("info")), request(c.getJSONObject("request")),
                            c.getLong("created_at").toULong(),
                        )
                        val event = JSONObject(made.eventJson)
                        if (event.text("id") != made.eventId || !eventId.matches(made.eventId)) {
                            differences += "$label: the event id ${made.eventId} is not the id of the event"
                        }
                        obj("kind" to event.get("kind"), "pubkey" to event.get("pubkey"), "tags" to event.get("tags"),
                            "created_at" to event.get("created_at"))
                    }
                    else -> when (val found = nwcResponse(c.text("uri"), info(c.getJSONObject("info")),
                        c.text("request_event_id"), c.text("event"))) {
                        is NwcResponse.NotForRequest -> obj("outcome" to "not_for_request")
                        is NwcResponse.Success -> obj("outcome" to "success", "alias" to found.alias,
                            "methods" to JSONArray(found.methods))
                        is NwcResponse.WalletError -> obj("outcome" to "wallet_error", "code" to found.code,
                            "message" to found.message)
                        is NwcResponse.InvalidResponse -> obj("outcome" to "invalid_response")
                    }
                }
            } catch (e: NwcException) {
                obj("error" to word(e))
            }
            if (json(actual) != json(expected)) {
                differences += "$label: $actual differs from $expected"
            }
        }
    }
    if (differences.isEmpty()) {
        println("Kotlin binding: $count cases of nwc-cases.json pass.")
    } else {
        differences.forEach { println(it) }
        exitProcess(1)
    }
}
