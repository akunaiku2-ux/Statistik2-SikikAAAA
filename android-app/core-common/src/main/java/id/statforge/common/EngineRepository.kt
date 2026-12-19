package id.statforge.common

import id.statforge.engine.api.EngineGateway
import kotlinx.coroutines.withContext

/** Keeps synchronous UniFFI calls off the main thread and provides typed catalog entry points. */
class EngineRepository(
    private val gateway: EngineGateway,
    private val dispatchers: EngineDispatchers = EngineDispatchers(),
) {
    suspend fun samples(languageTag: String): List<SampleDataset> = withContext(dispatchers.io) {
        EngineCatalog.sampleDatasets(gateway.listSampleDatasets(), languageTag)
    }

    suspend fun methods(languageTag: String): List<CatalogMethod> = withContext(dispatchers.io) {
        EngineCatalog.methods(gateway.listMethods(), languageTag)
    }
}
