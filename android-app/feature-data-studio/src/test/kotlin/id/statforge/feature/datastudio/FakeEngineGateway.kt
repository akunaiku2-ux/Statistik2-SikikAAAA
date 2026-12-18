package id.statforge.feature.datastudio

import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession

/**
 * Double tes — Charter B.2: fake HANYA boleh hidup di source set tes (src/test),
 * memantulkan bentuk JSON A.7.3 dari fixture kecil buatan sendiri. Salinan disengaja
 * di beberapa modul (aturan Charter melarang fake di src/main).
 */
class FakeEngineGateway : EngineGateway {

    companion object Fixtures {
        const val ENGINE_INFO = """
            {"engine_version":"fake-test","contract_version":"1.0","git_sha":"fixture",
             "methods_implemented":["general.ttest.independent"],"methods_planned":["sem.cb.cbsem_ml"]}
        """

        const val SAMPLE_DATASETS = """
            [
              {"id":"sample.survey_likert_pls","title_id":"Survei Likert (PLS)","title_en":"Likert survey (PLS)",
               "description_id":"Data survei simulasi untuk PLS-SEM.","description_en":"Simulated survey data for PLS-SEM.",
               "suitable_for":["sem.pls.pls_sem","general.corr.pearson"]},
              {"id":"sample.panel_econ_did","title_id":"Panel Ekonomi (DiD)","title_en":"Economic panel (DiD)",
               "description_id":"Panel dua periode untuk difference-in-differences.","description_en":"Two-period panel for difference-in-differences.",
               "suitable_for":["causal.did.callaway_santanna"]},
              {"id":"sample.timeseries_finance","title_id":"Deret Waktu Keuangan","title_en":"Financial time series",
               "description_id":"Deret harga harian untuk ekonometrika.","description_en":"Daily prices for econometrics.",
               "suitable_for":["econ.ts.arima"]},
              {"id":"sample.clinical_experiment","title_id":"Eksperimen Klinis","title_en":"Clinical experiment",
               "description_id":"Dua kelompok perlakuan-kontrol.","description_en":"Two-arm treatment-control.",
               "suitable_for":["general.ttest.independent","general.anova.oneway"]}
            ]
        """

        const val METHOD_CATALOG = """
            {"contract":"1.0","methods":[
              {"id":"general.ttest.independent","tier":"general","family":"ttest",
               "title_id":"Uji-t Independen","title_en":"Independent t-test",
               "description_id":"Membandingkan rata-rata dua kelompok.","description_en":"Compares two group means.",
               "status":"implemented","profiles_supported":["spss","stata"],
               "slots":[{"key":"dependent","label_id":"Variabel dependen","label_en":"Dependent variable",
                         "accepts":{"measures":["scale"],"dtypes":["f64"]},"min":1,"max":1,"required":true},
                        {"key":"grouping","label_id":"Variabel kelompok","label_en":"Grouping variable",
                         "accepts":{"measures":["nominal"],"dtypes":["str"]},"min":1,"max":1,"required":true}],
               "options":[{"key":"var_equal","type":"bool","default":true,"advanced":false,
                           "label_id":"Varian dianggap sama","label_en":"Equal variances assumed"}],
               "supports_canvas":false},
              {"id":"general.anova.oneway","tier":"general","family":"anova",
               "title_id":"ANOVA Satu Arah","title_en":"One-way ANOVA",
               "description_id":"Membandingkan rata-rata lebih dari dua kelompok.","description_en":"Compares means across groups.",
               "status":"implemented","profiles_supported":["spss"],"supports_canvas":false},
              {"id":"sem.pls.pls_sem","tier":"sem","family":"pls",
               "title_id":"PLS-SEM","title_en":"PLS-SEM",
               "description_id":"Pemodelan persamaan struktural varians.","description_en":"Variance-based SEM.",
               "status":"implemented","profiles_supported":["smartpls"],"supports_canvas":true},
              {"id":"sem.cb.cbsem_ml","tier":"sem","family":"cb",
               "title_id":"CB-SEM (ML)","title_en":"CB-SEM (ML)",
               "description_id":"Pemodelan persamaan struktural kovarians.","description_en":"Covariance-based SEM.",
               "status":"planned","profiles_supported":[],"supports_canvas":true}
            ]}
        """

        const val SAMPLE_INFO = """
            {"dataset_id":"ds_sample_survey","name":"Survei Likert (contoh)","n_rows":8,"n_cols":4,"revision":1,
             "can_undo":false,"can_redo":false,"filter_active":false,"weight_col":null,"split_cols":[],
             "columns":[
               {"index":0,"name":"responden","label":"ID responden","dtype":"i64","measure":"scale",
                "value_labels":{},"user_missing":[],"n_missing":0},
               {"index":1,"name":"gender","label":"Gender","dtype":"str","measure":"nominal",
                "value_labels":{"F":"Perempuan","M":"Laki-laki"},"user_missing":[],"n_missing":0},
               {"index":2,"name":"usia","label":"Usia (tahun)","dtype":"i64","measure":"scale",
                "value_labels":{},"user_missing":[],"n_missing":0},
               {"index":3,"name":"skor_kepuasan","label":"Skor kepuasan","dtype":"f64","measure":"scale",
                "value_labels":{},"user_missing":[],"n_missing":1}
             ]}
        """

        const val SAMPLE_ROWS = """
            {"dataset_id":"ds_sample_survey","revision":1,"offset":0,"row_count":8,
             "columns":[
               {"index":0,"name":"responden","values":[1,2,3,4,5,6,7,8]},
               {"index":1,"name":"gender","values":["F","M","F","M","F","M","F","M"]},
               {"index":2,"name":"usia","values":[21,34,45,28,19,52,31,40]},
               {"index":3,"name":"skor_kepuasan","values":[4.5,3.2,4.8,2.9,null,3.7,4.1,3.9]}
             ]}
        """

        const val ERROR_NOT_IMPLEMENTED = """
            {"code":"E_METHOD_NOT_IMPLEMENTED","message_id":"Metode belum tersedia pada mesin ini.",
             "message_en":"Method is not available in this engine build.",
             "suggested_actions":[],"details":{},"technical":"fixture error"}
        """
    }

    override fun engineInfo(): String = ENGINE_INFO

    override fun listMethods(): String = METHOD_CATALOG

    override fun listSampleDatasets(): String = SAMPLE_DATASETS

    override fun newSession(): EngineSession = FakeEngineSession()

    class FakeEngineSession : EngineSession {
        override fun datasetOpen(path: String, format: String, optionsJson: String): String =
            throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun loadSampleDataset(sampleId: String): String =
            if (sampleId == "sample.survey_likert_pls") SAMPLE_INFO else throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String =
            if (datasetId == "ds_sample_survey") SAMPLE_ROWS else throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun datasetColumnProfile(datasetId: String, col: Int): String =
            throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun datasetApply(datasetId: String, opJson: String): String =
            throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun datasetUndo(datasetId: String): String = throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun datasetRedo(datasetId: String): String = throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun datasetSave(datasetId: String, path: String, format: String): String =
            throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun validateRequest(requestJson: String): String = """{"ok":true,"issues":[]}"""

        override fun runMethod(requestJson: String): EngineJob = throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun runScript(language: String, source: String, datasetId: String?): EngineJob =
            throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun modelImport(path: String, format: String): String = throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun projectSave(path: String, projectJson: String): String = throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun projectOpen(path: String): String = throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun exportTable(tableJson: String, format: String): String = throw EngineException(ERROR_NOT_IMPLEMENTED)

        override fun close() = Unit
    }
}
