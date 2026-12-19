package id.statforge.common

import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertSame
import org.junit.Test

class EngineDispatchersTest {
    @Test
    fun dispatchersCanBeInjectedForDeterministicCallers() {
        val dispatcher = Dispatchers.Unconfined
        val configured = EngineDispatchers(io = dispatcher, computation = dispatcher)

        assertSame(dispatcher, configured.io)
        assertSame(dispatcher, configured.computation)
    }
}
