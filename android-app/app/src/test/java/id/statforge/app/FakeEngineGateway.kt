package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession

/** Test-only bridge double. Never included in the production source set. */
class FakeEngineGateway : EngineGateway {
    override fun engineInfo() = """{"contract_version":"1.0","engine_version":"test"}"""
    override fun listMethods() = """{"contract":"1.0","methods":[]}"""
    override fun listSampleDatasets() = """[{"id":"sample.survey_likert_pls","title_id":"Survei Likert","title_en":"Likert survey","description_id":"Fixture","description_en":"Fixture","suitable_for":[]}]"""
    override fun newSession(): EngineSession = FakeEngineSession()
}

private class FakeEngineSession : EngineSession {
    private var closed = false

    override fun datasetOpen(path: String, format: String, optionsJson: String) = datasetInfo("opened")
    override fun loadSampleDataset(sampleId: String): String {
        check(!closed)
        require(sampleId == "sample.survey_likert_pls")
        return datasetInfo("sample-data")
    }
    override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray) = """{"dataset_id":"$datasetId","offset":$offset,"row_count":0,"columns":[]}"""
    override fun datasetColumnProfile(datasetId: String, col: Int) = """{"missing_count":0,"n_unique":0,"sparkline_bins":[]}"""
    override fun datasetApply(datasetId: String, opJson: String) = datasetInfo(datasetId)
    override fun datasetUndo(datasetId: String) = datasetInfo(datasetId)
    override fun datasetRedo(datasetId: String) = datasetInfo(datasetId)
    override fun datasetSave(datasetId: String, path: String, format: String) = """{"saved":true}"""
    override fun validateRequest(requestJson: String) = """{"ok":true,"issues":[]}"""
    override fun runMethod(requestJson: String): EngineJob = FakeEngineJob()
    override fun runScript(language: String, source: String, datasetId: String?): EngineJob = FakeEngineJob()
    override fun modelImport(path: String, format: String) = """{"constructs":[],"paths":[]}"""
    override fun projectSave(path: String, projectJson: String) = """{"saved":true}"""
    override fun projectOpen(path: String) = "{}"
    override fun exportTable(tableJson: String, format: String) = ""
    override fun close() { closed = true }

    private fun datasetInfo(id: String) =
        """{"dataset_id":"$id","name":"Fixture survey","n_rows":20,"n_cols":3,"revision":0,"can_undo":false,"can_redo":false,"filter_active":false,"weight_col":null,"split_cols":[],"columns":[]}"""
}

private class FakeEngineJob : EngineJob {
    override fun poll() = """{"state":"succeeded","progress":100,"stage":"done","result":{}}"""
    override fun cancel() = Unit
    override fun close() = Unit
}
