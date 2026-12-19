package id.statforge.bridge

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession

/** Test-only reflection target; the production bridge remains PLATFORM-owned and optional. */
class NativeEngineGateway : EngineGateway {
    override fun engineInfo(): String = "{}"
    override fun listMethods(): String = "{}"
    override fun listSampleDatasets(): String = "[]"
    override fun newSession(): EngineSession = TestSession()
}

private class TestSession : EngineSession {
    override fun datasetOpen(path: String, format: String, optionsJson: String): String = "{}"
    override fun loadSampleDataset(sampleId: String): String = "{}"
    override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String = "{}"
    override fun datasetColumnProfile(datasetId: String, col: Int): String = "{}"
    override fun datasetApply(datasetId: String, opJson: String): String = "{}"
    override fun datasetUndo(datasetId: String): String = "{}"
    override fun datasetRedo(datasetId: String): String = "{}"
    override fun datasetSave(datasetId: String, path: String, format: String): String = "{}"
    override fun validateRequest(requestJson: String): String = "{}"
    override fun runMethod(requestJson: String): EngineJob = TestJob()
    override fun runScript(language: String, source: String, datasetId: String?): EngineJob = TestJob()
    override fun modelImport(path: String, format: String): String = "{}"
    override fun projectSave(path: String, projectJson: String): String = "{}"
    override fun projectOpen(path: String): String = "{}"
    override fun exportTable(tableJson: String, format: String): String = "{}"
    override fun close() = Unit
}

private class TestJob : EngineJob {
    override fun poll(): String = "{}"
    override fun cancel() = Unit
    override fun close() = Unit
}
