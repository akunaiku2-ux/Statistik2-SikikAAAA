package id.statforge.engine.api

/**
 * Bridge Contract v1 (Charter A.7.2) — antarmuka Kotlin murni milik APP.
 * Semua pertukaran nilai adalah String JSON UTF-8 sesuai bentuk data A.7.3.
 * Semua pemanggilan bersifat sinkron; pemanggil WAJIB memakai thread latar.
 */
interface EngineGateway {
    fun engineInfo(): String
    fun listMethods(): String
    fun listSampleDatasets(): String
    fun newSession(): EngineSession
}

interface EngineSession : AutoCloseable {
    fun datasetOpen(path: String, format: String, optionsJson: String): String
    fun loadSampleDataset(sampleId: String): String
    fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String
    fun datasetColumnProfile(datasetId: String, col: Int): String
    fun datasetApply(datasetId: String, opJson: String): String
    fun datasetUndo(datasetId: String): String
    fun datasetRedo(datasetId: String): String
    fun datasetSave(datasetId: String, path: String, format: String): String
    fun validateRequest(requestJson: String): String
    fun runMethod(requestJson: String): EngineJob
    fun runScript(language: String, source: String, datasetId: String?): EngineJob
    fun modelImport(path: String, format: String): String
    fun projectSave(path: String, projectJson: String): String
    fun projectOpen(path: String): String
    fun exportTable(tableJson: String, format: String): String
}

interface EngineJob : AutoCloseable {
    fun poll(): String
    fun cancel()
}

/** Galat mesin; [errorJson] berbentuk `ErrorEnvelope` (Charter A.7.6) — tidak pernah ditampilkan mentah ke UI. */
class EngineException(val errorJson: String) : Exception(errorJson)
