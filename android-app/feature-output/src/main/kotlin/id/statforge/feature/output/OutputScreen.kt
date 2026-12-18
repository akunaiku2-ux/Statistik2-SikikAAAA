package id.statforge.feature.output

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import id.statforge.core.designsystem.component.HonestEmptyState

/**
 * Output Studio — fase A1: keadaan kosong jujur (tanpa data palsu).
 * Kartu hasil editorial, tabel APA tnum, sitasi, grafik interaktif, ekspor: fase A4.
 */
@Composable
fun OutputScreen(modifier: Modifier = Modifier) {
    Column(modifier = modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Output Studio", style = MaterialTheme.typography.titleLarge)
        HonestEmptyState(
            title = "Belum ada hasil",
            body = "Hasil analisis akan muncul di sini setelah Anda menjalankan metode pada workspace " +
                "Analyze. Setiap angka berasal langsung dari mesin — tidak ada nilai contoh yang " +
                "ditampilkan sebagai hasil.",
        )
    }
}
