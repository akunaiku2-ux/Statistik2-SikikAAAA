package id.statforge.feature.analyze

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import id.statforge.core.common.DefaultDispatcherProvider
import id.statforge.core.common.DispatcherProvider
import id.statforge.core.common.ErrorHumanizer
import id.statforge.core.common.HumanError
import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJson
import id.statforge.engine.api.model.MethodCatalog
import id.statforge.engine.api.model.MethodEntry
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * MVI Analyze — katalog prosedur dari `listMethods()` (Charter B.5 poin 2):
 * generik per metode, metode `planned` nonaktif berlabel jujur, tanpa hardcode ID.
 * Pemetaan variabel + Run/progres: fase A3.
 */
class AnalyzeViewModel(
    private val gateway: EngineGateway,
    private val dispatchers: DispatcherProvider = DefaultDispatcherProvider(),
) : ViewModel() {

    data class UiState(
        val loading: Boolean = false,
        val catalog: MethodCatalog? = null,
        val query: String = "",
        val error: HumanError? = null,
    ) {
        /** Urutan tier kontrak A.8: general → econ → causal → sem → script. */
        private val tierOrder = listOf("general", "econ", "causal", "sem", "script")

        fun visibleMethods(): List<MethodEntry> {
            val q = query.trim().lowercase()
            val methods = catalog?.methods ?: emptyList()
            val filtered = if (q.isEmpty()) methods else methods.filter { m ->
                m.id.lowercase().contains(q) ||
                    m.title_id.lowercase().contains(q) ||
                    m.title_en.lowercase().contains(q)
            }
            return filtered.sortedWith(
                compareBy(
                    { m -> tierOrder.indexOf(m.tier).let { i -> if (i < 0) Int.MAX_VALUE else i } },
                    { m -> m.id },
                ),
            )
        }
    }

    sealed interface Intent {
        data object LoadCatalog : Intent
        data class UpdateQuery(val query: String) : Intent
    }

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    fun onIntent(intent: Intent) {
        when (intent) {
            Intent.LoadCatalog -> loadCatalog()
            is Intent.UpdateQuery -> _state.value = _state.value.copy(query = intent.query)
        }
    }

    private fun loadCatalog() {
        viewModelScope.launch(dispatchers.io) {
            _state.value = _state.value.copy(loading = true, error = null)
            try {
                val raw = withContext(dispatchers.default) { gateway.listMethods() }
                _state.value = _state.value.copy(loading = false, catalog = EngineJson.parseCatalog(raw))
            } catch (e: EngineException) {
                _state.value = _state.value.copy(loading = false, error = ErrorHumanizer.humanizeRaw(e.errorJson))
            } catch (e: Exception) {
                _state.value = _state.value.copy(loading = false, error = ErrorHumanizer.humanizeRaw(""))
            }
        }
    }
}
