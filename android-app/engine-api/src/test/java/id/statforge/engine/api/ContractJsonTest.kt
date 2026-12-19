package id.statforge.engine.api

import java.io.FileNotFoundException
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ContractJsonTest {
    @Test
    fun decodesEngineInfoAndIgnoresAdditiveFields() {
        val info = ContractJson.decodeOrNull<EngineInfo>(fixture("engine-info-v1.json"))

        requireNotNull(info)
        assertEquals("1.0", info.contractVersion)
        assertEquals(listOf("general.descriptives.summary"), info.methodsImplemented)
        assertEquals(listOf("general.reg.ols"), info.methodsPlanned)
    }

    @Test
    fun decodesDatasetAndWindowPreservingJsonNullCells() {
        val dataset = ContractJson.decodeOrNull<DatasetInfo>(fixture("dataset-info-v1.json"))
        val rows = ContractJson.decodeOrNull<RowsWindow>(fixture("rows-window-v1.json"))

        requireNotNull(dataset)
        requireNotNull(rows)
        assertEquals("scale", dataset.columns.single().measure)
        assertEquals(2, dataset.rowCount)
        assertEquals("1.25", rows.columns.single().values.first().toString())
        assertEquals("null", rows.columns.single().values.last().toString())
    }

    @Test
    fun decodesProfileJobAndErrorEnvelopesWhileIgnoringUnknownFields() {
        val profile = ContractJson.decodeOrNull<DatasetColumnProfile>(fixture("column-profile-v1.json"))
        val job = ContractJson.decodeOrNull<EngineJobStatus>(fixture("job-status-v1.json"))
        val error = ContractJson.decodeOrNull<EngineErrorPayload>(fixture("engine-error-v1.json"))

        requireNotNull(profile)
        requireNotNull(job)
        requireNotNull(error)
        assertEquals(4, profile.uniqueCount)
        assertEquals(3, profile.sparklineBins.size)
        assertEquals("succeeded", job.state)
        assertEquals(100, job.progress)
        assertEquals("E_ZERO_VARIANCE", error.code)
        assertEquals("private diagnostic only", error.technical)
        assertEquals("drop_zero_variance_column", error.suggestedActions.single().actionId)
    }

    @Test
    fun decodesResultMetadataAndPreservesUnknownBlockShapeForFallback() {
        val result = ContractJson.decodeOrNull<EngineResult>(fixture("result-v1.json"))

        requireNotNull(result)
        assertEquals("general.descriptives.summary", result.methodId)
        assertEquals("new_kind", result.blocks.single()["chart_kind"]?.jsonPrimitive?.content)
        assertTrue(result.blocks.single().containsKey("future_series"))
        assertEquals("Small sample", result.warnings.single().messageEn)
        assertEquals("10.0000/example", result.references.single().doi)
    }

    @Test
    fun unknownDtypeAndMeasureStringsRemainForwardCompatible() {
        val dataset = ContractJson.decodeOrNull<DatasetInfo>(
            """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":0,"columns":[{"index":0,"name":"x","dtype":"future_type","measure":"future_measure"}],"new_field":true}""",
        )

        requireNotNull(dataset)
        assertEquals("future_type", dataset.columns.single().dtype)
        assertEquals("future_measure", dataset.columns.single().measure)
    }

    @Test
    fun malformedOrWrongShapeJsonReturnsNullInsteadOfThrowing() {
        assertNull(ContractJson.decodeOrNull<DatasetInfo>("not-json"))
        assertNull(ContractJson.decodeOrNull<DatasetInfo>("[]"))
        assertNull(ContractJson.objectOrNull("[]"))
        assertNull(ContractJson.arrayOrNull("{}"))
    }

    private fun fixture(name: String): String =
        javaClass.getResource("/contract/$name")?.readText()
            ?: throw FileNotFoundException("Missing contract fixture: $name")
}
