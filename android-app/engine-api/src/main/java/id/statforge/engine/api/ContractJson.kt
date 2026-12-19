package id.statforge.engine.api

import kotlinx.serialization.decodeFromString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject

/** Lenient forward-compatible JSON codec for the v1 bridge boundary. */
object ContractJson {
    val parser: Json = Json {
        ignoreUnknownKeys = true
        isLenient = true
        coerceInputValues = true
        explicitNulls = false
    }

    /** Decode a typed contract value; malformed input or a mismatched shape yields null. */
    inline fun <reified T> decodeOrNull(raw: String): T? = runCatching {
        parser.decodeFromString<T>(raw)
    }.getOrNull()

    fun objectOrNull(raw: String): JsonObject? = runCatching {
        parser.parseToJsonElement(raw).jsonObject
    }.getOrNull()

    fun arrayOrNull(raw: String): JsonArray? = runCatching {
        parser.parseToJsonElement(raw).jsonArray
    }.getOrNull()
}
