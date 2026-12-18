package id.statforge.engine.api.model

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject

/** Galat manusiawi — Charter A.7.6. `technical` tidak pernah tampil di UI default. */
@Serializable
data class ErrorEnvelope(
    val code: String,
    val message_id: String,
    val message_en: String,
    val suggested_actions: List<SuggestedAction> = emptyList(),
    val details: JsonObject? = null,
    val technical: String? = null,
)

@Serializable
data class SuggestedAction(
    val action_id: String,
    val label_id: String,
    val label_en: String,
    val payload: JsonObject? = null,
)

/** Smart Variable Type Guard — Charter A.7.5. */
@Serializable
data class ValidationReport(
    val ok: Boolean = true,
    val issues: List<ValidationIssue> = emptyList(),
)

@Serializable
data class ValidationIssue(
    val severity: String, // error|warning|info
    val slot: String? = null,
    val column: String? = null,
    val code: String,
    val message_id: String,
    val message_en: String,
    val fix: SuggestedFix? = null,
)

@Serializable
data class SuggestedFix(
    val action_id: String,
    val label_id: String,
    val label_en: String,
    val payload: JsonObject? = null,
)

/** Status poll Job — Charter A.7.1 (poll() 10–20 Hz). */
@Serializable
data class JobPoll(
    val state: String, // queued|running|succeeded|failed|cancelled
    val progress: Int = 0,
    val stage: String? = null,
    val result: JsonObject? = null,
    val error: JsonObject? = null,
)

/** Informasi mesin — engine_info() (A.7.1). */
@Serializable
data class EngineInfo(
    val engine_version: String,
    val contract_version: String = "1.0",
    val git_sha: String? = null,
    val methods_implemented: List<String> = emptyList(),
    val methods_planned: List<String> = emptyList(),
)
