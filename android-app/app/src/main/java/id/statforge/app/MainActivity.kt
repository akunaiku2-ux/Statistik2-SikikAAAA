package id.statforge.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.EngineGatewayLoader

private enum class Workspace(val title: String, val shortTitle: String, val description: String) {
    DATA("Data Studio", "Data", "Buka dan siapkan dataset untuk analisis."),
    ANALYZE("Analyze & Console", "Analisis", "Jelajahi prosedur statistik dari katalog mesin."),
    CANVAS("Model Canvas", "Canvas", "Rancang hubungan konstruk untuk model SEM."),
    OUTPUT("Output Studio", "Output", "Tinjau tabel, grafik, dan referensi hasil."),
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val gateway = EngineGatewayLoader.load()
        setContent { StatForgeApp(engineAvailable = gateway != null) }
    }
}

@Composable
private fun StatForgeApp(engineAvailable: Boolean) {
    var selected by rememberSaveable { mutableStateOf(Workspace.DATA) }
    MaterialTheme {
        Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
            Scaffold(
                modifier = Modifier.windowInsetsPadding(WindowInsets.safeDrawing),
                bottomBar = {
                    NavigationBar {
                        Workspace.entries.forEach { workspace ->
                            NavigationBarItem(
                                selected = selected == workspace,
                                onClick = { selected = workspace },
                                icon = { Text(workspace.shortTitle.take(1)) },
                                label = { Text(workspace.shortTitle) },
                            )
                        }
                    }
                },
            ) { padding ->
                Column(
                    modifier = Modifier.fillMaxSize().padding(padding).padding(horizontal = 24.dp, vertical = 20.dp),
                    verticalArrangement = Arrangement.spacedBy(20.dp),
                ) {
                    Text("StatForge", style = MaterialTheme.typography.headlineMedium)
                    Text(selected.title, style = MaterialTheme.typography.titleLarge)
                    Text(selected.description, style = MaterialTheme.typography.bodyLarge)
                    if (!engineAvailable) EngineMissingNotice()
                }
            }
        }
    }
}

@Composable
private fun EngineMissingNotice() {
    Column(
        horizontalAlignment = Alignment.Start,
        verticalArrangement = Arrangement.spacedBy(8.dp),
        modifier = Modifier.padding(top = 12.dp),
    ) {
        Text("Mesin statistik belum terpasang pada build ini", style = MaterialTheme.typography.titleMedium)
        Text(
            "Antarmuka tetap tersedia, tetapi analisis dan data hanya akan ditampilkan setelah EngineGateway terhubung. Tidak ada hasil contoh palsu.",
            style = MaterialTheme.typography.bodyMedium,
        )
    }
}
