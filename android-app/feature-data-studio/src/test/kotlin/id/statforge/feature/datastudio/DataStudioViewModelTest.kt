package id.statforge.feature.datastudio

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/**
 * Alur nyata end-to-end terhadap EngineGateway dengan fake di source set tes
 * (Charter B.8 A1): LoadSamples → LoadSample → datasetInfo + rows tampil.
 */
@OptIn(ExperimentalCoroutinesApi::class)
class DataStudioViewModelTest {

    private val testDispatcher = StandardTestDispatcher()

    @Before
    fun setUp() {
        Dispatchers.setMain(testDispatcher)
    }

    @After
    fun tearDown() {
        Dispatchers.resetMain()
    }

    @Test
    fun `daftar 4 sampel bawaan termuat 1-ketuk`() = runTest(testDispatcher) {
        val vm = DataStudioViewModel(FakeEngineGateway(), dispatchers = id.statforge.core.common.TestDispatcherProvider(testDispatcher))
        vm.onIntent(DataStudioViewModel.Intent.LoadSamples)
        advanceUntilIdle()

        val samples = vm.state.value.samples
        assertEquals(4, samples.size)
        assertTrue(samples.any { it.id == "sample.survey_likert_pls" })
        assertTrue(samples.all { it.id.startsWith("sample.") })
    }

    @Test
    fun `alur 3-ketukan ke data pertama - sampel termuat dengan baris`() = runTest(testDispatcher) {
        val vm = DataStudioViewModel(FakeEngineGateway(), dispatchers = id.statforge.core.common.TestDispatcherProvider(testDispatcher))
        vm.onIntent(DataStudioViewModel.Intent.LoadSamples)
        advanceUntilIdle()

        vm.onIntent(DataStudioViewModel.Intent.LoadSample("sample.survey_likert_pls"))
        advanceUntilIdle()

        val state = vm.state.value
        assertNotNull(state.dataset)
        assertEquals("Survei Likert (contoh)", state.dataset?.name)
        assertEquals(8L, state.dataset?.n_rows)
        assertEquals(4, state.dataset?.n_cols)
        assertNotNull(state.rows)
        assertEquals(8, state.rows?.row_count)
        assertEquals(4, state.rows?.columns?.size)
        org.junit.Assert.assertNull(state.error)
    }

    @Test
    fun `galat mesin dipetakan manusiawi tanpa teks mentah`() = runTest(testDispatcher) {
        val vm = DataStudioViewModel(FakeEngineGateway(), dispatchers = id.statforge.core.common.TestDispatcherProvider(testDispatcher))
        vm.onIntent(DataStudioViewModel.Intent.LoadSample("sample.tidak_ada"))
        advanceUntilIdle()

        val error = vm.state.value.error
        assertNotNull(error)
        assertEquals("E_METHOD_NOT_IMPLEMENTED", error?.code)
        assertTrue(error?.message?.contains("fixture") != true)
        assertTrue(error?.message?.contains("panicked") != true)
    }
}
