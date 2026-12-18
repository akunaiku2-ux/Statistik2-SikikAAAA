package id.statforge.feature.datastudio

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import id.statforge.core.common.DefaultDispatcherProvider
import id.statforge.core.common.DispatcherProvider
import id.statforge.core.common.ErrorHumanizer
import id.statforge.core.common.HumanError
import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJson
import id.statforge.engine.api.model.DatasetInfo
import id.statforge.engine.api.model.RowsWindow
import id.statforge.engine.api.model.SampleDatasetMeta
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * MVI Data Studio — alur nyata 1-ketuk sample dataset (Charter B.4 hukum 1 & 4):
 * listSampleDatasets → loadSampleDataset → datasetRows (paginasi berjendela A.7.3).
 * Semua panggilan sinkron di thread latar (B.2). Tidak ada data palsu.
 */
class DataStudioViewModel(
    private val gateway: EngineGateway,
    private val dispatchers: DispatcherProvider = DefaultDispatcherProvider(),
) : ViewModel() {

    data class UiState(
        val loading: Boolean = false,
        val samples: List<SampleDatasetMeta> = emptyList(),
        val dataset: DatasetInfo? = null,
        val rows: RowsWindow? = null,
        val error: HumanError? = null,
    )

    sealed interface Intent {
        data object LoadSamples : Intent
        data class LoadSample(val id: String) : Intent
        data object DismissError : Intent
    }

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    /** Sesi aktif ditutup bersama VM agar resource mesin lepas (EngineSession : AutoCloseable). */
    private var session: AutoCloseable? = null

    fun onIntent(intent: Intent) {
        when (intent) {
            Intent.LoadSamples -> loadSamples()
            is Intent.LoadSample -> loadSample(intent.id)
            Intent.DismissError -> _state.value = _state.value.copy(error = null)
        }
    }

    private fun loadSamples() {
        viewModelScope.launch(dispatchers.io) {
            _state.value = _state.value.copy(loading = true, error = null)
            try {
                val raw = withContext(dispatchers.default) { gateway.listSampleDatasets() }
                _state.value = _state.value.copy(loading = false, samples = EngineJson.parseSampleDatasets(raw))
            } catch (e: EngineException) {
                _state.value = _state.value.copy(loading = false, error = ErrorHumanizer.humanizeRaw(e.errorJson))
            } catch (e: Exception) {
                _state.value = _state.value.copy(loading = false, error = ErrorHumanizer.humanizeRaw(""))
            }
        }
    }

    private fun loadSample(id: String) {
        viewModelScope.launch(dispatchers.io) {
            _state.value = _state.value.copy(loading = true, error = null)
            try {
                val info: DatasetInfo
                val rows: RowsWindow
                withContext(dispatchers.default) {
                    session?.close()
                    val s = gateway.newSession()
                    session = s
                    info = EngineJson.parseDatasetInfo(s.loadSampleDataset(id))
                    rows = EngineJson.parseRowsWindow(s.datasetRows(info.dataset_id, 0, 200, IntArray(0)))
                }
                _state.value = _state.value.copy(loading = false, dataset = info, rows = rows)
            } catch (e: EngineException) {
                _state.value = _state.value.copy(loading = false, error = ErrorHumanizer.humanizeRaw(e.errorJson))
            } catch (e: Exception) {
                _state.value = _state.value.copy(loading = false, error = ErrorHumanizer.humanizeRaw(""))
            }
        }
    }

    override fun onCleared() {
        session?.close()
        session = null
        super.onCleared()
    }
}
