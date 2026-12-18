package id.statforge.feature.analyze

import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession

/**
 * Double tes — Charter B.2: fake HANYA di source set tes. Salinan disengaja dari
 * feature-data-studio/src/test (aturan Charter melarang fake di src/main).
 */
class FakeEngineGateway : EngineGateway {

    override fun engineInfo(): String =
        """{"engine_version":"fake-test","contract_version":"1.0","git_sha":"fixture",
           "methods_implemented":["general.ttest.independent"],"methods_planned":["sem.cb.cbsem_ml"]}"""

    override fun listMethods(): String = """
        {"contract":"1.0","methods":[
          {"id":"general.anova.oneway","tier":"general","family":"anova",
           "title_id":"ANOVA Satu Arah","title_en":"One-way ANOVA","status":"implemented",
           "profiles_supported":["spss"],"supports_canvas":false},
          {"id":"general.ttest.independent","tier":"general","family":"ttest",
           "title_id":"Uji-t Independen","title_en":"Independent t-test","status":"implemented",
           "profiles_supported":["spss","stata"],"supports_canvas":false},
          {"id":"sem.cb.cbsem_ml","tier":"sem","family":"cb",
           "title_id":"CB-SEM (ML)","title_en":"CB-SEM (ML)","status":"planned",
           "profiles_supported":[],"supports_canvas":true},
          {"id":"sem.pls.pls_sem","tier":"sem","family":"pls",
           "title_id":"PLS-SEM","title_en":"PLS-SEM","status":"implemented",
           "profiles_supported":["smartpls"],"supports_canvas":true}
        ]}
    """

    override fun listSampleDatasets(): String = "[]"

    override fun newSession(): EngineSession = object : EngineSession {
        private fun err() = """
            {"code":"E_METHOD_NOT_IMPLEMENTED","message_id":"Metode belum tersedia pada mesin ini.",
             "message_en":"Method is not available in this engine build.","suggested_actions":[],
             "details":{},"technical":"fixture error"}
        """

        override fun datasetOpen(path: String, format: String, optionsJson: String): String = throw EngineException(err())
        override fun loadSampleDataset(sampleId: String): String = throw EngineException(err())
        override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String = throw EngineException(err())
        override fun datasetColumnProfile(datasetId: String, col: Int): String = throw EngineException(err())
        override fun datasetApply(datasetId: String, opJson: String): String = throw EngineException(err())
        override fun datasetUndo(datasetId: String): String = throw EngineException(err())
        override fun datasetRedo(datasetId: String): String = throw EngineException(err())
        override fun datasetSave(datasetId: String, path: String, format: String): String = throw EngineException(err())
        override fun validateRequest(requestJson: String): String = """{"ok":true,"issues":[]}"""
        override fun runMethod(requestJson: String): EngineJob = throw EngineException(err())
        override fun runScript(language: String, source: String, datasetId: String?): EngineJob = throw EngineException(err())
        override fun modelImport(path: String, format: String): String = throw EngineException(err())
        override fun projectSave(path: String, projectJson: String): String = throw EngineException(err())
        override fun projectOpen(path: String): String = throw EngineException(err())
        override fun exportTable(tableJson: String, format: String): String = throw EngineException(err())
        override fun close() = Unit
    }
}
