package id.statforge.engine.api.model

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

/** Katalog metode — Charter A.7.4. APP tidak meng-hardcode ID; ia membaca katalog. */
@Serializable
data class MethodCatalog(
    val contract: String = "1.0",
    val methods: List<MethodEntry> = emptyList(),
)

@Serializable
data class MethodEntry(
    val id: String,
    val tier: String, // general|econ|causal|sem|script
    val family: String,
    val title_id: String,
    val title_en: String,
    val description_id: String? = null,
    val description_en: String? = null,
    val status: String, // implemented|planned
    val profiles_supported: List<String> = emptyList(),
    val slots: List<MethodSlot> = emptyList(),
    val options: List<MethodOption> = emptyList(),
    val supports_canvas: Boolean = false,
) {
    val isImplemented: Boolean get() = status == "implemented"
}

@Serializable
data class MethodSlot(
    val key: String,
    val label_id: String,
    val label_en: String,
    val accepts: SlotAccepts? = null,
    val min: Int = 0,
    val max: Int = 0,
    val required: Boolean = false,
)

@Serializable
data class SlotAccepts(
    val measures: List<String> = emptyList(),
    val dtypes: List<String> = emptyList(),
)

@Serializable
data class MethodOption(
    val key: String,
    val type: String, // bool|int|float|enum|string
    val default: JsonElement? = null,
    val default_by_profile: Map<String, JsonElement>? = null,
    val advanced: Boolean = false,
    val choices: List<String>? = null,
    val min: Double? = null,
    val max: Double? = null,
    val label_id: String,
    val label_en: String,
)

/** Sample dataset tertanam — id tetap (A.7.7). */
@Serializable
data class SampleDatasetMeta(
    val id: String,
    val title_id: String,
    val title_en: String,
    val description_id: String? = null,
    val description_en: String? = null,
    val suitable_for: List<String> = emptyList(),
)
