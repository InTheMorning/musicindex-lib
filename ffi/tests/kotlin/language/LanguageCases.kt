// Runs the credit role cases through the Kotlin binding.
package musicindex.ffi.kotlin.language

import java.io.File
import org.json.JSONObject
import uniffi.musicindex_ffi.creditGroupName
import uniffi.musicindex_ffi.creditRoleName

fun main(args: Array<String>) {
    val file = JSONObject(File(args[0]).readText())
    val roles = file.getJSONArray("role_cases")
    val groups = file.getJSONArray("group_cases")
    val tags = listOf("en", "fr", "fr-CA")
    val owner = "musicindex ADR 0162 R-LANG-10"
    check(roles.length() > 0) { "$owner. Add a credit role case." }
    check(groups.length() > 0) { "$owner. Add a credit group case." }

    for (index in 0 until roles.length()) {
        val item = roles.getJSONObject(index)
        val role = item.getString("role")
        val group = if (item.get("group") == JSONObject.NULL) null else item.getString("group")
        val names = item.getJSONObject("names")
        for (tag in tags) {
            check(creditRoleName(role, group, tag) == names.getString(tag)) {
                "${item.getString("owner")}. Correct the $tag name for $role."
            }
        }
    }

    for (index in 0 until groups.length()) {
        val item = groups.getJSONObject(index)
        val group = item.getString("group")
        val names = item.getJSONObject("names")
        for (tag in tags) {
            check(creditGroupName(group, tag) == names.getString(tag)) {
                "${item.getString("owner")}. Correct the $tag name for $group."
            }
        }
    }

    println("Credit roles: ${roles.length() + groups.length()} cases passed")
}
