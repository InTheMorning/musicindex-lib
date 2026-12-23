// Runs value/cases/amounts.json, value/cases/percentages-cases.json and
// value/tests/short_address.json through the Kotlin binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2).
// ffi/tests/kotlin/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with its owning ADR (musicindex ADR 0075, ADR 0076 and ADR 0114).

package musicindex.ffi.kotlin.value

import java.io.File
import kotlin.system.exitProcess
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONArray.ulongs() = (0 until length()).map { get(it).toString().toULong() }
private fun entries(array: JSONArray) = array.objects().map {
    ValueEntry(share = it.getString("share"), fee = it.getBoolean("fee"))
}

private fun parts(json: JSONObject) = ValueParts(
    app = json.getJSONArray("app").ulongs(),
    episode = json.getJSONArray("episode").ulongs(),
    songs = json.getJSONArray("songs").let { array ->
        (0 until array.length()).map { array.getJSONArray(it).ulongs() }
    },
)

private fun errorWord(error: ValueAmountException): String = when (error) {
    is ValueAmountException.AppPercent -> "app_percent"
    is ValueAmountException.RemotePercentage -> "remote_percentage"
}

fun main(args: Array<String>) {
    val cases = JSONObject(File(args[0]).readText()).getJSONArray("cases").objects()
    val differences = mutableListOf<String>()
    for (item in cases) {
        val payment = ValuePayment(
            amountMsat = item.get("amount_msat").toString().toULong(),
            appPercents = item.getJSONArray("app_percents").let { array ->
                (0 until array.length()).map { array.getDouble(it) }
            },
            episode = entries(item.getJSONArray("episode")),
            songs = item.getJSONArray("songs").objects().map {
                ValueSongBlock(
                    remotePercentage = if (it.isNull("remote_percentage")) null else it.getDouble("remote_percentage"),
                    entries = entries(it.getJSONArray("entries")),
                )
            },
        )
        val (actual, matches) = try {
            val result = splitAmount(payment = payment)
            val matches = !item.isNull("parts_msat") && item.isNull("error") &&
                result == parts(item.getJSONObject("parts_msat"))
            result.toString() to matches
        } catch (error: ValueAmountException) {
            val word = errorWord(error)
            word to (!item.isNull("error") && item.getString("error") == word)
        }
        if (!matches) differences += "${item.getString("name")}\n  binding: $actual"
    }

    val percentageCases = JSONObject(File(args[2]).readText()).getJSONArray("percentages_cases").objects()
    for (item in percentageCases) {
        val shares = item.getJSONArray("shares").let { array ->
            (0 until array.length()).map { array.getString(it) }
        }
        val expected = item.getJSONArray("percentages").let { array ->
            (0 until array.length()).map { index ->
                if (array.isNull(index)) null else array.getDouble(index)
            }
        }
        val actual = percentages(shares = shares)
        val matches = actual.size == expected.size && actual.indices.all { index ->
            val got = actual[index]
            val want = expected[index]
            when {
                got == null && want == null -> true
                got != null && want != null -> kotlin.math.abs(got - want) < 1e-9
                else -> false
            }
        }
        if (!matches) {
            differences += "${item.getString("name")}\n  musicindex ADR 0075 R-VALUE-5\n  binding: $actual"
        }
    }

    // These whole-sat values are from value/tests/amounts.rs.
    for ((msat, sats) in listOf(0uL to 0uL, 999uL to 0uL, 1_000uL to 1uL, 42_750uL to 42uL, 812_250uL to 812uL)) {
        if (wholeSats(msat = msat) != sats) {
            differences += "wholeSats($msat)\n  binding: ${wholeSats(msat = msat)}"
        }
    }

    val vectors = JSONArray(File(args[1]).readText()).objects()
    for (vector in vectors) {
        val short = shortAddress(text = vector.getString("input"))
        if (short != vector.getString("expected")) {
            differences += "shortAddress(${vector.getString("input")})\n  binding: $short"
        }
    }

    val total = cases.size + percentageCases.size + vectors.size
    if (cases.isEmpty() || percentageCases.isEmpty() || vectors.isEmpty() || differences.isNotEmpty()) {
        println("musicindex ADR 0117 R-CORE-5: ${differences.size} of $total cases differ in Kotlin.")
        println(differences.joinToString("\n"))
        exitProcess(1)
    }
    println("Kotlin binding: amounts ${cases.size}, percentages ${percentageCases.size}, addresses ${vectors.size} pass.")
}
