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
private fun nwcError(word: String): NwcException = when (word) {
    "scheme" -> NwcException.Scheme()
    "public_key" -> NwcException.PublicKey()
    "relay" -> NwcException.Relay()
    "secret" -> NwcException.Secret()
    "invalid_event" -> NwcException.InvalidEvent()
    "unsupported_encryption" -> NwcException.UnsupportedEncryption()
    "unsupported" -> NwcException.Unsupported()
    "encrypt" -> NwcException.Encrypt()
    else -> error("Unknown error $word")
}
private fun testFailure(c: JSONObject): NwcTestFailure = when (c.text("failure")) {
    "no_info_event" -> NwcTestFailure.NoInfoEvent
    "unsupported_encryption" -> NwcTestFailure.UnsupportedEncryption
    "relay_rejected" -> NwcTestFailure.RelayRejected
    "wallet_error" -> NwcTestFailure.WalletError(c.text("code"))
    "invalid_response" -> NwcTestFailure.InvalidResponse
    "timeout" -> NwcTestFailure.Timeout
    "relay_connection" -> NwcTestFailure.RelayConnection
    else -> error("Unknown failure ${c.text("failure")}")
}
private fun walletText(c: JSONObject): Any? = when (c.text("text")) {
    "connected" -> nwcConnectedText(if (c.isNull("alias")) null else c.text("alias"), c.getLong("method_count").toUInt(), language = "en")
    "keysend_warning" -> nwcKeysendWarning(c.getJSONArray("methods").strings(), language = "en")
    "storage_failure" -> nwcStorageFailureText(language = "en")
    "not_a_wallet_connection" -> nwcNotAWalletConnectionText(language = "en")
    "test_failure" -> nwcTestFailureText(testFailure(c), language = "en")
    else -> error("Unknown text ${c.text("text")}")
}

private fun sessionInput(v: JSONObject): NwcSessionInput {
    val now = v.getLong("now_ms").toULong()
    return when (v.text("type")) {
        "start" -> NwcSessionInput.Start(now)
        "opened" -> NwcSessionInput.Opened(now)
        "received" -> NwcSessionInput.Received(v.text("text"), now)
        "connection_failed" -> NwcSessionInput.ConnectionFailed(now)
        "wake" -> NwcSessionInput.Wake(now)
        "request_made" -> {
            val r = v.getJSONObject("result")
            val result = if (r.has("error")) NwcRequestResult.Failure(nwcError(r.text("error"))) else {
                val event = r.getJSONObject("event")
                NwcRequestResult.Success(NwcRequestEvent(event.text("event_id"), event.text("event_json")))
            }
            NwcSessionInput.RequestMade(v.getLong("number").toULong(), result, now)
        }
        else -> error("Unknown input")
    }
}
private fun failureJSON(f: NwcTestFailure): JSONObject = when (f) {
    NwcTestFailure.NoInfoEvent -> obj("failure" to "no_info_event")
    NwcTestFailure.UnsupportedEncryption -> obj("failure" to "unsupported_encryption")
    NwcTestFailure.RelayRejected -> obj("failure" to "relay_rejected")
    is NwcTestFailure.WalletError -> obj("failure" to "wallet_error", "code" to f.code)
    NwcTestFailure.InvalidResponse -> obj("failure" to "invalid_response")
    NwcTestFailure.Timeout -> obj("failure" to "timeout")
    NwcTestFailure.RelayConnection -> obj("failure" to "relay_connection")
}
private fun paymentJSON(o: NwcPaymentOutcome): JSONObject = when (o) {
    NwcPaymentOutcome.Paid -> obj("type" to "paid")
    NwcPaymentOutcome.Unsupported -> obj("type" to "unsupported")
    is NwcPaymentOutcome.WalletError -> obj("type" to "wallet_error", "code" to o.code, "message" to o.message)
    NwcPaymentOutcome.Timeout -> obj("type" to "timeout")
    NwcPaymentOutcome.InvalidResponse -> obj("type" to "invalid_response")
    NwcPaymentOutcome.NotSent -> obj("type" to "not_sent")
}
private fun requestJSON(r: NwcRequest): JSONObject = when (r) {
    NwcRequest.GetInfo -> obj("method" to "get_info")
    is NwcRequest.PayInvoice -> obj("method" to "pay_invoice", "invoice" to r.invoice)
    is NwcRequest.PayKeysend -> obj("method" to "pay_keysend", "amount_msat" to r.amountMsat.toLong(),
        "pubkey" to r.pubkey, "tlv_records" to JSONArray(r.tlvRecords.map { obj("type" to it.tlvType.toLong(), "value" to it.value) }))
}
private fun effectJSON(e: NwcSessionEffect): JSONObject = when (e) {
    is NwcSessionEffect.Open -> obj("type" to "open", "relay" to e.relay)
    is NwcSessionEffect.Send -> obj("type" to "send", "text" to e.text)
    is NwcSessionEffect.MakeRequest -> obj("type" to "make_request", "number" to e.number.toLong(),
        "request" to requestJSON(e.request), "info" to obj("methods" to JSONArray(e.info.methods), "cipher" to word(e.info.cipher)))
    is NwcSessionEffect.WakeAt -> obj("type" to "wake_at", "at_ms" to e.atMs.toLong())
    NwcSessionEffect.Close -> obj("type" to "close")
    is NwcSessionEffect.TestFinished -> obj("type" to "test_finished", "result" to when (val r = e.result) {
        is NwcTestResult.Success -> obj("type" to "success", "alias" to r.alias, "methods" to JSONArray(r.methods), "cipher" to word(r.cipher))
        is NwcTestResult.Failure -> obj("type" to "failure", "failure" to failureJSON(r.failure))
    })
    is NwcSessionEffect.PaymentsFinished -> obj("type" to "payments_finished", "result" to when (val r = e.result) {
        is NwcPaymentsResult.Success -> obj("type" to "success", "outcomes" to JSONArray(r.outcomes.map(::paymentJSON)))
        is NwcPaymentsResult.Failure -> obj("type" to "failure", "failure" to failureJSON(r.failure))
    })
}
private fun sessionCase(c: JSONObject, label: String, differences: MutableList<String>) {
    val session = if (c.text("kind") == "test") NwcSession.test(c.text("uri")) else
        NwcSession.pay(c.text("uri"), c.getJSONArray("payments").objects().map(::request))
    session.use {
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            val actual = JSONArray(it.step(sessionInput(step.getJSONObject("input"))).map(::effectJSON))
            if (json(actual) != json(step.get("effects"))) {
                differences += "$label step $index: $actual differs from ${step.get("effects")}"
            }
        }
    }
}

fun main(args: Array<String>) {
    check(args.size == 1) { "Supply nwc/cases/nwc-cases.json" }
    val sections = JSONObject(File(args[0]).readText())
    check(
        sections.keySet() == setOf(
            "uris", "wallet_infos", "requests", "responses", "wallet_summaries", "error_texts", "wallet_texts", "relay_messages", "sessions",
        ),
    ) { "The sections differ" }
    val differences = mutableListOf<String>()
    var count = 0
    println("Kotlin binding: ${sections.getJSONArray("sessions").length()} session cases.")
    for (section in sections.keySet().sorted().filter { it != "relay_messages" }) {
        val cases = sections.getJSONArray(section).objects()
        check(cases.isNotEmpty()) { "The section is empty: $section" }
        for (c in cases) {
            count++
            for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
            val label = "${c.text("owner")}: ${c.text("name")}"
            if (section == "sessions") {
                sessionCase(c, label, differences)
                continue
            }
            val given = c.get("expected")
            val expected = if (given is JSONObject) JSONObject(given.toString()) else given
            val actual: Any? = try {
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
                        (expected as JSONObject).remove("content")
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
                    "wallet_summaries" -> {
                        val summary = nwcWalletSummary(c.text("uri"))
                        obj("relay_host" to summary.relayHost, "wallet_key_prefix" to summary.walletKeyPrefix,
                            "lud16" to summary.lud16)
                    }
                    "error_texts" -> nwcErrorText(nwcError(c.text("error")), language = "en")
                    "wallet_texts" -> walletText(c)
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
