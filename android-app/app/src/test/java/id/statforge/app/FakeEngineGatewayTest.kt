package id.statforge.app

import id.statforge.common.EngineCatalog
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class FakeEngineGatewayTest {
    @Test
    fun sampleCatalogLeadsToARealSessionLoadAgainstTestDouble() = runBlocking {
        val gateway = FakeEngineGateway()
        val sample = EngineCatalog.sampleDatasets(gateway.listSampleDatasets(), "id-ID").single()
        assertEquals("Survei Likert", sample.title)

        gateway.newSession().use { session ->
            val loaded = session.loadSampleDataset(sample.id)
            assertTrue(loaded.contains("\"dataset_id\":\"sample-data\""))
            assertTrue(loaded.contains("\"n_rows\":20"))
        }
    }
}
