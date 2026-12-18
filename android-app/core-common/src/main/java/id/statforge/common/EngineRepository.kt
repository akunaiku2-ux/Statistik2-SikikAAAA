package id.statforge.common

import id.statforge.engine.api.EngineGateway
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Keeps synchronous UniFFI calls off the main thread and provides typed catalog entry points. */
class EngineRepository(private val gateway: EngineGateway) {
    suspend fun samples(languageTag: String): List<SampleDataset> = withContext(Dispatchers.IO) {
        EngineCatalog.sampleDatasets(gateway.listSampleDatasets(), languageTag)
    }

    suspend fun methods(languageTag: String): List<CatalogMethod> = withContext(Dispatchers.IO) {
        EngineCatalog.methods(gateway.listMethods(), languageTag)
    }

}
