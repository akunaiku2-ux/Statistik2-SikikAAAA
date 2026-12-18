package id.statforge.engine.api

/**
 * Charter A.7.2: memuat gateway mesin asli lewat refleksi terhadap
 * `id.statforge.bridge.NativeEngineGateway` (konstruktor tanpa argumen),
 * milik modul PLATFORM `engine-bridge`. Mengembalikan `null` bila bridge
 * tidak ada pada build ini — UI lalu menampilkan layar jujur
 * "mesin statistik belum terpasang" (fallback Charter B.7), tanpa data palsu.
 */
object EngineGatewayLoader {
    const val BRIDGE_CLASS = "id.statforge.bridge.NativeEngineGateway"

    fun load(): EngineGateway? = try {
        val cls = Class.forName(BRIDGE_CLASS)
        val instance = cls.getDeclaredConstructor().newInstance()
        instance as? EngineGateway
    } catch (_: Throwable) {
        null
    }
}
