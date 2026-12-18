package id.statforge.engine.api.model

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject

/** Request analisis — Charter A.7.3. */
@Serializable
data class AnalysisRequest(
    val contract: String = "1.0",
    val method_id: String,
    val dataset_id: String,
    val profile: String = "neutral", // neutral|spss|stata|eviews|smartpls
    val roles: Map<String, List<String>> = emptyMap(),
    val options: JsonObject = JsonObject(emptyMap()),
    val seed: Long = 0,
    val model: SemModel? = null,
) {
    /** Serialisasi sesuai A.7.3: seluruh field kontrak selalu hadir (encodeDefaults=true via EngineJson). */
    fun toJsonString(): String =
        id.statforge.engine.api.EngineJson.json.encodeToString(serializer(), this)
}

/** Model SEM untuk Model Canvas — Charter A.7.3 (request.model). */
@Serializable
data class SemModel(
    val constructs: List<SemConstruct> = emptyList(),
    val paths: List<SemPath> = emptyList(),
    val moderations: List<SemModeration> = emptyList(),
    val layout: Map<String, SemPoint> = emptyMap(),
)

@Serializable
data class SemConstruct(
    val id: String,
    val name: String,
    val mode: String = "reflective", // reflective|formative|composite
    val indicators: List<String> = emptyList(),
    val higher_order: SemHigherOrder? = null,
)

@Serializable
data class SemHigherOrder(
    val lower: List<String>,
    val approach: String = "repeated_indicators", // repeated_indicators|two_stage
)

@Serializable
data class SemPath(val from: String, val to: String)

@Serializable
data class SemModeration(
    val moderator: String,
    val path_from: String,
    val path_to: String,
    val approach: String = "two_stage", // two_stage|product
)

@Serializable
data class SemPoint(val x: Double, val y: Double)
