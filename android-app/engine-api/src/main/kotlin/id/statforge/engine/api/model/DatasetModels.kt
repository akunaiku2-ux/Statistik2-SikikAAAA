package id.statforge.engine.api.model

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

/** DatasetInfo — Charter A.7.3. Field tak dikenal diabaikan (forward-compatible, A.10). */
@Serializable
data class DatasetInfo(
    val dataset_id: String,
    val name: String,
    val n_rows: Long,
    val n_cols: Int,
    val revision: Long,
    val can_undo: Boolean = false,
    val can_redo: Boolean = false,
    val filter_active: Boolean = false,
    val weight_col: String? = null,
    val split_cols: List<String> = emptyList(),
    val columns: List<ColumnMeta> = emptyList(),
)

@Serializable
data class ColumnMeta(
    val index: Int,
    val name: String,
    val label: String? = null,
    val dtype: String, // f64|i64|str|bool|date|datetime
    val measure: String? = null, // nominal|ordinal|scale
    val value_labels: Map<String, String> = emptyMap(),
    val user_missing: List<String> = emptyList(),
    val n_missing: Int = 0,
)

/** Rows window — paginasi berjendela (A.7.3); sel hilang sistem = null. */
@Serializable
data class RowsWindow(
    val dataset_id: String,
    val revision: Long,
    val offset: Long,
    val row_count: Int,
    val columns: List<ColumnWindow> = emptyList(),
)

/** Nilai sel disimpan sebagai [JsonElement] agar bertipe namun tetap generik. */
@Serializable
data class ColumnWindow(
    val index: Int,
    val name: String,
    val values: List<JsonElement> = emptyList(),
    val user_missing_flags: List<Boolean> = emptyList(),
)

/** Profil kolom dari datasetColumnProfile (A.7.1). */
@Serializable
data class ColumnProfile(
    val dataset_id: String,
    val col: Int,
    val missing_count: Int = 0,
    val n_unique: Int = 0,
    val stats: Map<String, JsonElement> = emptyMap(),
    val sparkline_bins: List<JsonElement> = emptyList(),
)
