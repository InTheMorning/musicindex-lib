// Runs the moodbar tests through Kotlin (musicindex ADR 0117 R-CORE-5).
package musicindex.ffi.kotlin.moodbar

import java.io.File
import java.nio.ByteBuffer
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.Moodbar
import uniffi.musicindex_ffi.MoodbarException
import uniffi.musicindex_ffi.MoodbarPart
import uniffi.musicindex_ffi.MoodbarRange
import uniffi.musicindex_ffi.moodbarStepsPerSecond

private fun drain(bar: Moodbar, audio: ByteArray, short: Int = Int.MAX_VALUE) {
    val buffer = ByteBuffer.allocateDirect(minOf(65_536, audio.size, short))
    repeat(audio.size + 1) {
        val read = bar.nextRead() ?: return
        check(read == bar.nextRead())
        val start = read.start.toInt()
        val length = (read.end - read.start).toInt()
        check(length in 1..65_536)
        try {
            buffer.clear()
            buffer.put(audio, start, minOf(length, short))
            buffer.flip()
            bar.give(read.start, buffer)
        } catch (_: MoodbarException) {
            check(bar.nextRead() == null)
            return
        }
        check(bar.nextRead() != read)
    }
    error("Read limit.")
}

private fun loadNeeded(bar: Moodbar, audio: ByteArray) {
    repeat(audio.size + 1) {
        val range = bar.neededRanges().firstOrNull()
        if (range == null) {
            check(bar.isComplete() || bar.error() != null)
            return
        }
        check(range.start < range.end && range.end <= audio.size.toULong())
        bar.addLoaded(range.start, range.end)
        drain(bar, audio)
    }
    error("Needed range limit.")
}

private fun word(record: ByteArray, index: Int, width: Int = 4): ULong =
    (index until index + width).fold(0uL) { value, i ->
        (value shl 8) or record[i].toUByte().toULong()
    }

private fun levels(record: ByteArray): Map<UInt, List<Byte>> {
    val restart = record[5].toInt() == 2
    var offset = if (restart) 54 else 18
    val groups = if (restart && word(record, 50) != 0uL) 2 else 1
    val result = mutableMapOf<UInt, List<Byte>>()
    repeat(groups) {
        val count = word(record, offset).toInt()
        offset += 4
        repeat(count) {
            val first = word(record, offset).toUInt()
            val length = word(record, offset + 4).toUInt()
            offset += 8
            for (step in first until first + length) {
                check(result.put(step, record.copyOfRange(offset, offset + 3).toList()) == null)
                offset += 3
            }
        }
    }
    check(offset + 4 == record.size)
    return result
}

private fun sameParts(left: List<MoodbarPart>, right: List<MoodbarPart>): Boolean =
    left.size == right.size && left.zip(right).all { (a, b) ->
        a.firstStep == b.firstStep && a.rgb.contentEquals(b.rgb)
    }

private fun errorName(error: MoodbarException): String = when (error) {
    is MoodbarException.UnknownFormat -> "UnknownFormat"
    is MoodbarException.Unsupported -> "Unsupported"
    is MoodbarException.Damaged -> "Damaged"
}

private fun run(test: JSONObject, input: ByteArray): Moodbar {
    var audio = input
    var bar = Moodbar(audio.size.toULong(), null)
    var saved = emptyList<MoodbarPart>()
    var restart: ULong? = null
    val operations = test.getJSONArray("operations")
    for (i in 0 until operations.length()) {
        val op = operations.getJSONArray(i)
        when (op.getString(0)) {
            "add" -> {
                val start = if (op.optString(1) == "restart") checkNotNull(restart) else op.getLong(1).toULong()
                bar.addLoaded(start, op.getLong(2).toULong())
            }
            "remove" -> bar.removeLoaded(op.getLong(1).toULong(), op.getLong(2).toULong())
            "read" -> drain(bar, audio, op.optInt(1, Int.MAX_VALUE))
            "cut" -> {
                audio = audio.copyOf(op.getInt(1))
                bar.destroy()
                bar = Moodbar(audio.size.toULong(), null)
            }
            "save" -> saved = bar.parts()
            "has_colors" -> check(bar.parts().isNotEmpty())
            "check_saved" -> check(sameParts(bar.parts(), saved))
            "restore" -> {
                val record = bar.record()
                restart = if (record[5].toInt() == 2) word(record, 18, 8) else null
                restart?.let { check(it > 0uL) }
                bar.destroy()
                bar = Moodbar(audio.size.toULong(), record)
            }
            "no_read" -> check(bar.nextRead() == null)
            "needed" -> {
                val expected = (1 until op.length()).map {
                    val range = op.getJSONArray(it)
                    MoodbarRange(range.getLong(0).toULong(), range.getLong(1).toULong())
                }
                check(bar.neededRanges() == expected)
            }
            "load_needed" -> loadNeeded(bar, audio)
            "incomplete" -> check(!bar.isComplete())
            "replace" -> {
                val start = op.getInt(1)
                val bytes = op.getJSONArray(2)
                for (j in 0 until bytes.length()) audio[start + j] = bytes.getInt(j).toByte()
            }
            else -> error("Unknown operation ${op.getString(0)}.")
        }
    }
    return bar
}

private fun checkBands(bands: JSONArray, parts: List<MoodbarPart>, name: String) {
    check(parts.size == 1 && parts[0].firstStep == 0u) { name }
    for (i in 0 until bands.length()) {
        val band = bands.getJSONArray(i)
        for (step in band.getInt(0) until band.getInt(1)) {
            for (color in 0..2) {
                val value = parts[0].rgb[step * 3 + color].toUByte().toInt()
                check(if (color == band.getInt(2)) value >= 200 else value <= 40) { name }
            }
        }
    }
}

fun main(args: Array<String>) {
    val file = File(args[0])
    val audioDir = File(file.parentFile, "audio")
    val cases = JSONArray(file.readText())
    val results = mutableMapOf<String, Pair<List<MoodbarPart>, ByteArray>>()
    check(moodbarStepsPerSecond() == 20u)
    for (i in 0 until cases.length()) {
        val test = cases.getJSONObject(i)
        val name = test.getString("name")
        check(test.getString("owner").startsWith("musicindex ADR 0176 "))
        val audio = File(audioDir, test.getString("audio")).readBytes()
        val bar = run(test, audio)
        try {
            val expected = test.getJSONObject("expected")
            if (expected.has("error")) {
                check(bar.error()?.let(::errorName) == expected.getString("error")) { name }
                check(bar.parts().isEmpty() && bar.nextRead() == null && bar.neededRanges().isEmpty()) { name }
                continue
            }
            check(bar.error() == null && bar.isComplete() == expected.getBoolean("complete")) { name }
            if (bar.isComplete()) check(bar.neededRanges().isEmpty()) { name }
            val parts = bar.parts()
            val record = bar.record()
            expected.optJSONArray("bands")?.let { checkBands(it, parts, name) }
            if (expected.has("equal")) {
                val (originalParts, originalRecord) = results.getValue(expected.getString("equal"))
                check(sameParts(parts, originalParts) && record.contentEquals(originalRecord)) { name }
            }
            if (expected.has("subset")) {
                val full = levels(results.getValue(expected.getString("subset")).second)
                val partial = levels(record)
                val gap = expected.getJSONArray("gap_steps")
                val first = gap.getInt(0).toUInt()
                val end = gap.getInt(1).toUInt()
                check(partial.keys.none { it in first until end } && partial.keys.any { it < first }) { name }
                check(partial.keys.any { it >= end } == expected.getBoolean("after_gap")) { name }
                check(partial.all { (step, level) -> full[step] == level }) { name }
            }
            results[name] = parts to record
        } finally {
            bar.destroy()
        }
    }
    println("Kotlin moodbar cases: ${cases.length()} passed.")
}
