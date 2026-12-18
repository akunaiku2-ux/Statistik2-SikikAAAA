package id.statforge.feature.analyze

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class AnalyzeViewModelTest {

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
    fun `katalog dimuat dan metode planned ditandai jujur`() = runTest(testDispatcher) {
        val vm = AnalyzeViewModel(FakeEngineGateway(), dispatchers = id.statforge.core.common.TestDispatcherProvider(testDispatcher))
        vm.onIntent(AnalyzeViewModel.Intent.LoadCatalog)
        advanceUntilIdle()

        val visible = vm.state.value.visibleMethods()
        assertEquals(4, visible.size)
        // Urutan tier: general sebelum sem
        assertTrue(visible.first().tier == "general")
        val planned = visible.first { it.id == "sem.cb.cbsem_ml" }
        assertEquals("planned", planned.status)
        assertTrue(!planned.isImplemented)
    }

    @Test
    fun `pencarian menyaring katalog tanpa mengubah sumber`() = runTest(testDispatcher) {
        val vm = AnalyzeViewModel(FakeEngineGateway(), dispatchers = id.statforge.core.common.TestDispatcherProvider(testDispatcher))
        vm.onIntent(AnalyzeViewModel.Intent.LoadCatalog)
        advanceUntilIdle()

        vm.onIntent(AnalyzeViewModel.Intent.UpdateQuery("pls"))
        val filtered = vm.state.value.visibleMethods()
        assertEquals(1, filtered.size)
        assertEquals("sem.pls.pls_sem", filtered.first().id)
    }
}
