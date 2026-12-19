package id.statforge.common

import id.statforge.engine.api.ContractJson
import id.statforge.engine.api.EngineErrorPayload

/** User-safe failure text. Technical diagnostics are deliberately never exposed by this type. */
data class HumanFailure(
    val code: String,
    val message: String,
    val actions: List<FailureAction>,
)

data class FailureAction(val id: String, val label: String, val payloadJson: String?)

object EngineFailureMapper {
    fun map(
        errorJson: String,
        languageTag: String,
        fallbackMessage: String? = null,
    ): HumanFailure {
        val error = ContractJson.decodeOrNull<EngineErrorPayload>(errorJson)
        val indonesian = languageTag.startsWith("id", ignoreCase = true)
        val code = error?.code.orEmpty().ifBlank { "E_INTERNAL" }
        val localizedMessage = if (indonesian) {
            error?.messageId?.takeIf { it.isNotBlank() } ?: error?.messageEn
        } else {
            error?.messageEn?.takeIf { it.isNotBlank() } ?: error?.messageId
        }
        val message = localizedMessage?.takeIf { it.isNotBlank() }
            ?: fallbackMessage?.takeIf { it.isNotBlank() }
            ?: if (indonesian) {
                "Analisis belum dapat diselesaikan. Periksa pilihan Anda dan coba lagi."
            } else {
                "The analysis could not be completed. Review your selections and try again."
            }
        val actions = error?.suggestedActions.orEmpty().mapNotNull { action ->
            val label = if (indonesian) {
                action.labelId?.takeIf { it.isNotBlank() } ?: action.labelEn
            } else {
                action.labelEn?.takeIf(String::isNotBlank) ?: action.labelId
            } ?: return@mapNotNull null
            val actionId = action.actionId?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
            FailureAction(actionId, label, action.payload?.toString())
        }
        return HumanFailure(code, message, actions)
    }
}
