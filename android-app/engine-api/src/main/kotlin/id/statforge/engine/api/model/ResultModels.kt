package id.statforge.engine.api.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

/**
 * Blok hasil — Charter A.7.3. Blok/field tak dikenal diabaikan dengan anggun (A.10):
 * [UnknownBlock] menampung blok dengan `type` yang belum dikenal renderer.
 */
@Serializable
sealed class ResultBlock {
    abstract val id: String
}

@Serializable
@SerialName("table")
data class TableBlock(
    override val id: String,
    val title: String,
    val columns: List<TableColumn> = emptyList(),
    val rows: List<List<JsonElement>> = emptyList(),
    val notes: List<String> = emptyList(),
) : ResultBlock()

@Serializable
data class TableColumn(
    val key: String,
    val label: String,
    val align: String = "text", // left|right|center
    val format: String = "text", // num|int|p|text
    val decimals: Int = 2,
)

@Serializable
@SerialName("chart")
data class ChartBlock(
    override val id: String,
    val chart_kind: String,
    val title: String? = null,
    val x_axis: AxisSpec? = null,
    val y_axis: AxisSpec? = null,
    val series: List<ChartSeries> = emptyList(),
    val annotations: List<JsonElement> = emptyList(),
) : ResultBlock()

@Serializable
data class AxisSpec(val label: String? = null)

@Serializable
data class ChartSeries(
    val name: String,
    val kind: String = "line", // line|points|band|bars|step
    val x: List<JsonElement> = emptyList(),
    val y: List<JsonElement> = emptyList(),
    val lo: List<JsonElement> = emptyList(),
    val hi: List<JsonElement> = emptyList(),
)

@Serializable
@SerialName("text")
data class TextBlock(
    override val id: String,
    val markdown: String,
) : ResultBlock()

@Serializable
@SerialName("model_result")
data class ModelResultBlock(
    override val id: String,
    val node_stats: Map<String, JsonObject> = emptyMap(),
    val edge_stats: Map<String, JsonObject> = emptyMap(),
    val flags: JsonObject? = null,
) : ResultBlock()

/** Blok dengan `chart_kind`/`type` yang belum dikenal — dirender oleh renderer generic (A.10). */
@Serializable
@SerialName("unknown")
data class UnknownBlock(
    override val id: String,
    val original_type: String,
) : ResultBlock()

/** Result penuh — blocks mentah berbentuk JsonObject; gunakan EngineJson.decodeBlocks untuk versi bertipe. */
@Serializable
data class EngineResult(
    val contract: String = "1.0",
    val method_id: String,
    val profile: String = "neutral",
    val seed: Long? = null,
    val engine_version: String? = null,
    val options_effective: JsonElement? = null,
    val warnings: List<ResultWarning> = emptyList(),
    val blocks: List<JsonObject> = emptyList(),
    val references: List<ResultReference> = emptyList(),
)

@Serializable
data class ResultWarning(
    val code: String,
    val message_id: String,
    val message_en: String,
)

@Serializable
data class ResultReference(
    val id: String,
    val citation_text: String,
    val doi: String? = null,
    val url: String? = null,
    val why_id: String,
    val why_en: String,
    val verified: Boolean = false,
)
