package id.statforge.app

import android.app.Application
import id.statforge.core.common.DefaultDispatcherProvider
import id.statforge.core.common.DispatcherProvider
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineGatewayLoader

/**
 * Kontainer DI ringan (Charter B.2): gateway mesin dimuat sekali lewat refleksi
 * [EngineGatewayLoader]; bila bridge tidak ada → null → layar jujur.
 */
class StatForgeApplication : Application() {

    lateinit var container: AppContainer
        private set

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(dispatchers = DefaultDispatcherProvider(), gateway = EngineGatewayLoader.load())
    }
}

class AppContainer(
    val dispatchers: DispatcherProvider,
    /** Null = mesin belum terpasang pada build ini (fallback Charter B.7). */
    val gateway: EngineGateway?,
) {
    /** Uji coba pemuatan ulang (aksi nyata pada layar jujur, bukan tombol mati). */
    fun reloadEngine(): EngineGateway? = EngineGatewayLoader.load()
}
