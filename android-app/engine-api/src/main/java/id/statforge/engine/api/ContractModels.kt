package id.statforge.engine.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

/** Typed, additive-friendly views of the v1 JSON values exchanged at the engine boundary. */
@Serializable
data class EngineInfo(
    @SerialName("engine_version") val engineVersion: String,
    @SerialName("contract_version") val contractVersion: String,
    @SerialName("git_sha") val gitSha: String? = null,
    @SerialName("methods_implemented") val methodsImplemented: List<String> = emptyList(),
    @SerialName("methods_planned") val methodsPlanned: List<String> = emptyList(),
)

@Serializable
data class DatasetInfo(
    @SerialName("dataset_id") val datasetId: String,
    val name: String,
    @SerialName("n_rows") val rowCount: Long = 0,
    @SerialName("n_cols") val columnCount: Int = 0,
    val revision: Long = 0,
    @SerialName("can_undo") val canUndo: Boolean = false,
    @SerialName("can_redo") val canRedo: Boolean = false,
    @SerialName("filter_active") val filterActive: Boolean = false,
    @SerialName("weight_col") val weightColumn: JsonElement? = null,
    @SerialName("split_cols") val splitColumns: List<JsonElement> = emptyList(),
    val columns: List<DatasetColumn> = emptyList(),
)

@Serializable
data class DatasetColumn(
    val index: Int,
    val name: String,
    val label: String? = null,
    /** Keep wire values as strings so future additive dtype/measure values remain readable. */
    val dtype: String = "",
    val measure: String = "",
    @SerialName("value_labels") val valueLabels: Map<String, String> = emptyMap(),
    @SerialName("user_missing") val userMissing: List<JsonElement> = emptyList(),
    @SerialName("n_missing") val missingCount: Long = 0,
)

@Serializable
data class RowsWindow(
    @SerialName("dataset_id") val datasetId: String,
    val revision: Long,
    val offset: Long,
    @SerialName("row_count") val rowCount: Long,
    val columns: List<ColumnWindow> = emptyList(),
)

@Serializable
data class ColumnWindow(
    val index: Int,
    val name: String,
    val values: List<JsonElement?> = emptyList(),
    @SerialName("user_missing_flags") val userMissingFlags: List<Boolean> = emptyList(),
)

@Serializable
data class DatasetColumnProfile(
    @SerialName("missing_count") val missingCount: Long = 0,
    @SerialName("n_unique") val uniqueCount: Long = 0,
    val stats: JsonObject = JsonObject(emptyMap()),
    @SerialName("sparkline_bins") val sparklineBins: List<Double?> = emptyList(),
)

@Serializable
data class EngineResult(
    val contract: String,
    @SerialName("method_id") val methodId: String,
    val profile: String? = null,
    val seed: JsonElement? = null,
    @SerialName("engine_version") val engineVersion: String? = null,
    @SerialName("options_effective") val optionsEffective: JsonObject = JsonObject(emptyMap()),
    val warnings: List<EngineWarning> = emptyList(),
    /** Preserve unrecognized result block shapes so callers can fall back to a generic renderer. */
    val blocks: List<JsonObject> = emptyList(),
    val references: List<EngineReference> = emptyList(),
)

@Serializable
data class EngineWarning(
    val code: String,
    @SerialName("message_id") val messageId: String? = null,
    @SerialName("message_en") val messageEn: String? = null,
)

@Serializable
data class EngineReference(
    val id: String,
    @SerialName("citation_text") val citationText: String,
    val doi: String? = null,
    val url: String? = null,
    @SerialName("why_id") val whyId: String? = null,
    @SerialName("why_en") val whyEn: String? = null,
    val verified: Boolean = false,
)

@Serializable
data class EngineErrorPayload(
    val code: String,
    @SerialName("message_id") val messageId: String? = null,
    @SerialName("message_en") val messageEn: String? = null,
    @SerialName("suggested_actions") val suggestedActions: List<SuggestedAction> = emptyList(),
    val details: JsonObject = JsonObject(emptyMap()),
    val technical: String? = null,
)

@Serializable
data class SuggestedAction(
    @SerialName("action_id") val actionId: String? = null,
    @SerialName("label_id") val labelId: String? = null,
    @SerialName("label_en") val labelEn: String? = null,
    val payload: JsonElement? = null,
)

@Serializable
data class EngineJobStatus(
    val state: String,
    val progress: Int? = null,
    val stage: String? = null,
    val result: JsonObject? = null,
    val error: EngineErrorPayload? = null,
)
