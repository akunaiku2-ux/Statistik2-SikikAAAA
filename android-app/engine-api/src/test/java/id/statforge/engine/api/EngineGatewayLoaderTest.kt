package id.statforge.engine.api

import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class EngineGatewayLoaderTest {
    @Test
    fun loadsOptionalGatewayByContractClassName() {
        val gateway = EngineGatewayLoader.load(javaClass.classLoader)

        assertTrue(gateway is id.statforge.bridge.NativeEngineGateway)
    }

    @Test
    fun returnsNullWhenOptionalBridgeClassIsAbsent() {
        val classLoader = object : ClassLoader(javaClass.classLoader) {
            override fun loadClass(name: String, resolve: Boolean): Class<*> {
                if (name == BRIDGE_CLASS) throw ClassNotFoundException(name)
                return super.loadClass(name, resolve)
            }
        }

        assertNull(EngineGatewayLoader.load(classLoader))
    }

    private companion object {
        const val BRIDGE_CLASS = "id.statforge.bridge.NativeEngineGateway"
    }
}
