package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject

/** Lenient forward-compatible decoder: unknown fields are ignored by the v1 clients. */
object ContractJson {
    val parser: Json = Json {
        ignoreUnknownKeys = true
        is lenient = true
        coerceInputValues = true
    }

    fun objectOrNull(raw: String): JsonObject? = runCatching {
        parser.parseToJsonElement(raw).jsonObject
    }.getOrNull()

    fun arrayOrNull(raw: String): JsonArray? = runCatching {
        parser.parseToJsonElement(raw).jsonArray
    }.getOrNull()
}
