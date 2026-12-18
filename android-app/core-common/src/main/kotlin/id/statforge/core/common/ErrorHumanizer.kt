package id.statforge.core.common

import id.statforge.engine.api.model.ErrorEnvelope
import id.statforge.engine.api.model.SuggestedAction

/**
 * Mapper galat → pesan manusiawi (Charter B.4 hukum 6 & A.7.6):
 * hanya `message_id`/`message_en` + `suggested_actions` yang tampil.
 * `technical` TIDAK PERNAH masuk pesan UI (hanya log/diagnostik pengembang).
 */
data class HumanError(
    val code: String,
    val message: String,
    val actions: List<HumanAction> = emptyList(),
    /** Disimpan terpisah; tidak pernah dirender di layar default. */
    val technical: String? = null,
)

data class HumanAction(
    val actionId: String,
    val label: String,
)

object ErrorHumanizer {

    fun humanize(envelope: ErrorEnvelope, language: String = "id"): HumanError {
        val message = if (language == "en") envelope.message_en else envelope.message_id
        val actions = envelope.suggested_actions.map { a: SuggestedAction ->
            HumanAction(actionId = a.action_id, label = if (language == "en") a.label_en else a.label_id)
        }
        return HumanError(
            code = envelope.code,
            message = message,
            actions = actions,
            technical = envelope.technical,
        )
    }

    fun humanizeRaw(errorJson: String, language: String = "id"): HumanError? = try {
        humanize(id.statforge.engine.api.EngineJson.parseError(errorJson), language)
    } catch (_: Throwable) {
        // Bila bentuk galat tak sesuai kontrak, tetap jangan tampilkan teks mentah.
        HumanError(
            code = "E_INTERNAL",
            message = if (language == "en") "Something went wrong in the analysis engine." else "Terjadi kesalahan pada mesin analisis.",
            actions = emptyList(),
            technical = null,
        )
    }
}
