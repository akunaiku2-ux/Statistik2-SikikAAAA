package id.statforge.common

import id.statforge.engine.api.ContractJson
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

/** User-safe failure text. Technical diagnostics are deliberately never exposed by this type. */
data class HumanFailure(
    val code: String,
    val message: String,
    val actions: List<FailureAction>,
)

data class FailureAction(val id: String, val label: String, val payloadJson: String?)

object EngineFailureMapper {
    fun map(errorJson: String, languageTag: String): HumanFailure {
        val root = ContractJson.objectOrNull(errorJson)
        val indonesian = languageTag.startsWith("id", ignoreCase = true)
        val code = root?.get("code")?.jsonPrimitive?.contentOrNullSafe().orEmpty().ifBlank { "E_INTERNAL" }
        val messageKey = if (indonesian) "message_id" else "message_en"
        val message = root?.get(messageKey)?.jsonPrimitive?.contentOrNullSafe()
            ?: root?.get(if (indonesian) "message_en" else "message_id")?.jsonPrimitive?.contentOrNullSafe()
            ?: if (indonesian) "Analisis belum dapat diselesaikan. Periksa pilihan Anda dan coba lagi." else "The analysis could not be completed. Review your selections and try again."
        val actions = root?.get("suggested_actions")?.let { element ->
            runCatching {
                element.jsonArray.mapNotNull { action ->
                    val obj = action.jsonObject
                    val id = obj["action_id"]?.jsonPrimitive?.contentOrNullSafe() ?: return@mapNotNull null
                    val label = obj[if (indonesian) "label_id" else "label_en"]?.jsonPrimitive?.contentOrNullSafe()
                        ?: obj["label_en"]?.jsonPrimitive?.contentOrNullSafe()
                        ?: return@mapNotNull null
                    FailureAction(id, label, obj["payload"]?.toString())
                }
            }.getOrDefault(emptyList())
        }.orEmpty()
        return HumanFailure(code, message, actions)
    }

    private fun kotlinx.serialization.json.JsonPrimitive.contentOrNullSafe(): String? =
        runCatching { content }.getOrNull()
}
