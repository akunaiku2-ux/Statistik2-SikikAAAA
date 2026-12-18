package id.statforge.core.common

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.test.TestDispatcher

/**
 * Penyedia dispatcher untuk tes — salinan disengaja per modul (source set tes
 * tidak dibagikan antar modul; Charter melarang fake di src/main).
 */
class TestDispatcherProvider(private val dispatcher: TestDispatcher) : DispatcherProvider {
    override val main: CoroutineDispatcher = dispatcher
    override val default: CoroutineDispatcher = dispatcher
    override val io: CoroutineDispatcher = dispatcher
}
