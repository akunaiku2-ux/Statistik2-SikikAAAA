package id.statforge.engine.api

import id.statforge.engine.api.model.AnalysisRequest
import id.statforge.engine.api.model.ChartBlock
import id.statforge.engine.api.model.DatasetInfo
import id.statforge.engine.api.model.EngineInfo
import id.statforge.engine.api.model.EngineResult
import id.statforge.engine.api.model.ErrorEnvelope
import id.statforge.engine.api.model.JobPoll
import id.statforge.engine.api.model.MethodCatalog
import id.statforge.engine.api.model.ModelResultBlock
import id.statforge.engine.api.model.ResultBlock
import id.statforge.engine.api.model.RowsWindow
import id.statforge.engine.api.model.SampleDatasetMeta
import id.statforge.engine.api.model.TableBlock
import id.statforge.engine.api.model.TextBlock
import id.statforge.engine.api.model.UnknownBlock
import id.statforge.engine.api.model.ValidationReport
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive

/**
 * Parser JSON bertipe untuk Bridge Contract v1.
 *
 * Konfigurasi forward-compatible (Charter A.10): field tak dikenal DIABAIKAN,
 * null eksplisit diterima. Blok dengan `type` tak dikenal jatuh ke [UnknownBlock]
 * agar tidak pernah crash saat CORE menambah blok baru.
 */
object EngineJson {

    val json: Json = Json {
        ignoreUnknownKeys = true
        explicitNulls = false
        classDiscriminator = "type"
        encodeDefaults = true
    }

    fun parseDatasetInfo(raw: String): DatasetInfo = json.decodeFromString(DatasetInfo.serializer(), raw)

    fun parseRowsWindow(raw: String): RowsWindow = json.decodeFromString(RowsWindow.serializer(), raw)

    fun parseCatalog(raw: String): MethodCatalog = json.decodeFromString(MethodCatalog.serializer(), raw)

    fun parseSampleDatasets(raw: String): List<SampleDatasetMeta> =
        json.decodeFromString(ListSerializer(SampleDatasetMeta.serializer()), raw)

    fun parseResult(raw: String): EngineResult = json.decodeFromString(EngineResult.serializer(), raw)

    fun parseError(raw: String): ErrorEnvelope = json.decodeFromString(ErrorEnvelope.serializer(), raw)

    fun parsePoll(raw: String): JobPoll = json.decodeFromString(JobPoll.serializer(), raw)

    fun parseValidation(raw: String): ValidationReport = json.decodeFromString(ValidationReport.serializer(), raw)

    fun parseEngineInfo(raw: String): EngineInfo = json.decodeFromString(EngineInfo.serializer(), raw)

    fun parseRequest(raw: String): AnalysisRequest = json.decodeFromString(AnalysisRequest.serializer(), raw)

    /**
     * Dekode daftar blok mentah menjadi blok bertipe. Blok dengan `type` tak dikenal
     * dikembalikan sebagai [UnknownBlock] (fallback renderer generic — B.5/A.10).
     */
    fun decodeBlocks(blocks: List<JsonObject>): List<ResultBlock> = blocks.map { obj ->
        val type = obj["type"]?.jsonPrimitive?.contentOrNull
        val decoded = when (type) {
            "table" -> runCatching { json.decodeFromJsonElement(TableBlock.serializer(), obj) }.getOrNull()
            "text" -> runCatching { json.decodeFromJsonElement(TextBlock.serializer(), obj) }.getOrNull()
            "chart" -> runCatching { json.decodeFromJsonElement(ChartBlock.serializer(), obj) }.getOrNull()
            "model_result" -> runCatching { json.decodeFromJsonElement(ModelResultBlock.serializer(), obj) }.getOrNull()
            else -> null
        }
        decoded ?: UnknownBlock(
            id = obj["id"]?.jsonPrimitive?.contentOrNull.orEmpty(),
            original_type = type.orEmpty(),
        )
    }
}
