package id.statforge.common

import id.statforge.engine.api.ContractJson
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive

/** Small tolerant view models for the v1 catalog; unknown fields remain forward-compatible. */
data class SampleDataset(
    val id: String,
    val title: String,
    val description: String,
    val suitableFor: List<String>,
)

data class CatalogMethod(
    val id: String,
    val tier: String,
    val family: String,
    val title: String,
    val description: String,
    val status: MethodStatus,
    val slots: List<MethodSlot>,
)

data class MethodSlot(
    val key: String,
    val label: String,
    val minimum: Int,
    val maximum: Int,
)

enum class MethodStatus { IMPLEMENTED, PLANNED, UNKNOWN }

object EngineCatalog {
    fun sampleDatasets(raw: String, languageTag: String): List<SampleDataset> {
        val rows = ContractJson.arrayOrNull(raw)
            ?: ContractJson.objectOrNull(raw)?.array("datasets")
            ?: return emptyList()
        return rows.mapNotNull { row ->
            val item = row as? JsonObject ?: return@mapNotNull null
            val id = item.string("id") ?: return@mapNotNull null
            SampleDataset(
                id = id,
                title = item.localized("title", languageTag) ?: id,
                description = item.localized("description", languageTag).orEmpty(),
                suitableFor = item.array("suitable_for")?.mapNotNull { it.jsonPrimitive.contentOrNull }.orEmpty(),
            )
        }
    }

    fun methods(raw: String, languageTag: String): List<CatalogMethod> {
        val rows = ContractJson.objectOrNull(raw)?.array("methods") ?: return emptyList()
        return rows.mapNotNull { row ->
            val item = row as? JsonObject ?: return@mapNotNull null
            val id = item.string("id") ?: return@mapNotNull null
            val status = when (item.string("status")) {
                "implemented" -> MethodStatus.IMPLEMENTED
                "planned" -> MethodStatus.PLANNED
                else -> MethodStatus.UNKNOWN
            }
            CatalogMethod(
                id = id,
                tier = item.string("tier").orEmpty(),
                family = item.string("family").orEmpty(),
                title = item.localized("title", languageTag) ?: id,
                description = item.localized("description", languageTag).orEmpty(),
                status = status,
                slots = item.array("slots").orEmpty().mapNotNull { value ->
                    val slot = value as? JsonObject ?: return@mapNotNull null
                    val key = slot.string("key") ?: return@mapNotNull null
                    MethodSlot(
                        key = key,
                        label = slot.localized("label", languageTag) ?: key,
                        minimum = slot.int("min") ?: 0,
                        maximum = slot.int("max") ?: 1,
                    )
                },
            )
        }
    }

    private fun JsonObject.string(key: String): String? = this[key]?.jsonPrimitive?.contentOrNull
    private fun JsonObject.int(key: String): Int? = this[key]?.jsonPrimitive?.contentOrNull?.toIntOrNull()
    private fun JsonObject.array(key: String): JsonArray? = this[key] as? JsonArray
    private fun JsonObject.localized(stem: String, languageTag: String): String? {
        val suffix = if (languageTag.startsWith("id", ignoreCase = true)) "_id" else "_en"
        return string("$stem$suffix") ?: string("${stem}_en")
    }
}
