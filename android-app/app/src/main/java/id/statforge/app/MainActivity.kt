package id.statforge.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import id.statforge.common.EngineDispatchers
import id.statforge.common.EngineRepository
import id.statforge.common.SampleDataset
import id.statforge.common.mapEngineFailure
import id.statforge.design.StatForgeTheme
import id.statforge.engine.api.ContractJson
import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineGatewayLoader
import id.statforge.engine.api.EngineSession
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.jsonPrimitive
import java.util.Locale

private enum class Workspace(val title: String, val shortTitle: String, val description: String) {
    DATA("Data Studio", "Data", "Buka dan siapkan dataset untuk analisis."),
    ANALYZE("Analyze & Console", "Analisis", "Jelajahi prosedur statistik dari katalog mesin."),
    CANVAS("Model Canvas", "Canvas", "Rancang hubungan konstruk untuk model SEM."),
    OUTPUT("Output Studio", "Output", "Tinjau tabel, grafik, dan referensi hasil."),
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { StatForgeApp(gateway = EngineGatewayLoader.load()) }
    }
}

@Composable
private fun StatForgeApp(gateway: EngineGateway?) {
    var selected by rememberSaveable { mutableStateOf(Workspace.DATA) }
    BackHandler(enabled = selected != Workspace.DATA) { selected = Workspace.DATA }
    StatForgeTheme {
        Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
            BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
                val expanded = maxWidth >= 600.dp
                Scaffold(
                    modifier = Modifier.windowInsetsPadding(WindowInsets.safeDrawing),
                    bottomBar = {
                        if (!expanded) {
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
                        }
                    },
                ) { padding ->
                    Row(
                        modifier = Modifier.fillMaxSize().padding(padding),
                    ) {
                        if (expanded) {
                            NavigationRail {
                                Workspace.entries.forEach { workspace ->
                                    NavigationRailItem(
                                        selected = selected == workspace,
                                        onClick = { selected = workspace },
                                        icon = { Text(workspace.shortTitle.take(1)) },
                                        label = { Text(workspace.shortTitle) },
                                    )
                                }
                            }
                        }
                        Column(
                            modifier = Modifier.weight(1f).fillMaxSize().padding(horizontal = 24.dp, vertical = 20.dp),
                            verticalArrangement = Arrangement.spacedBy(16.dp),
                        ) {
                            Text("StatForge", style = MaterialTheme.typography.headlineMedium)
                            Text(selected.title, style = MaterialTheme.typography.titleLarge)
                            Text(selected.description, style = MaterialTheme.typography.bodyLarge)
                            if (gateway == null) {
                                EngineMissingNotice()
                            } else if (selected == Workspace.DATA) {
                                DataStudioStarter(gateway)
                            } else {
                                Text(
                                    "Workspace ini siap menerima katalog dan hasil dari mesin. Pilih Data untuk membuka dataset ketika gateway tersedia.",
                                    style = MaterialTheme.typography.bodyMedium,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun DataStudioStarter(gateway: EngineGateway) {
    val languageTag = remember { Locale.getDefault().toLanguageTag() }
    val context = LocalContext.current
    val dispatchers = remember { EngineDispatchers() }
    val scope = rememberCoroutineScope()
    var samples by remember(gateway) { mutableStateOf<List<SampleDataset>>(emptyList()) }
    var session by remember(gateway) { mutableStateOf<EngineSession?>(null) }
    var loadingCatalog by remember(gateway) { mutableStateOf(true) }
    var loadingSample by remember { mutableStateOf(false) }
    var notice by remember { mutableStateOf<String?>(null) }
    var loadedInfo by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(gateway) {
        try {
            val loadedSession = withContext(dispatchers.io) { gateway.newSession() }
            session = loadedSession
            samples = EngineRepository(gateway, dispatchers).samples(languageTag)
        } catch (failure: EngineException) {
            notice = context.mapEngineFailure(failure.errorJson, languageTag).message
        } catch (_: Exception) {
            notice = if (languageTag.startsWith("id")) {
                "Katalog dataset belum dapat dimuat. Silakan coba lagi."
            } else {
                "The dataset catalog could not be loaded. Please try again."
            }
        } finally {
            loadingCatalog = false
        }
    }

    DisposableEffect(session) {
        onDispose { session?.close() }
    }

    Text("Dataset contoh", style = MaterialTheme.typography.titleMedium)
    if (loadingCatalog) {
        CircularProgressIndicator()
    } else if (samples.isEmpty() && notice == null) {
        Text(
            if (languageTag.startsWith("id")) "Mesin belum menyediakan dataset contoh." else "The engine has no sample datasets available yet.",
            style = MaterialTheme.typography.bodyMedium,
        )
    } else {
        LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            items(samples, key = SampleDataset::id) { sample ->
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(sample.title, style = MaterialTheme.typography.titleSmall)
                    if (sample.description.isNotBlank()) {
                        Text(sample.description, style = MaterialTheme.typography.bodySmall)
                    }
                    Text(
                        if (sample.suitableFor.isEmpty()) "" else "Cocok untuk: ${sample.suitableFor.joinToString()}",
                        style = MaterialTheme.typography.labelSmall,
                    )
                    Button(
                        enabled = session != null && !loadingSample,
                        onClick = {
                            val activeSession = session ?: return@Button
                            loadingSample = true
                            notice = null
                            loadedInfo = null
                            scope.launch {
                                try {
                                    val rawInfo = withContext(dispatchers.io) {
                                        activeSession.loadSampleDataset(sample.id)
                                    }
                                    val info = ContractJson.objectOrNull(rawInfo)
                                    val name = info?.get("name")?.jsonPrimitive?.content
                                    val rowCount = info?.get("n_rows")?.jsonPrimitive?.content
                                    loadedInfo = if (name != null && rowCount != null) {
                                        "$name · $rowCount baris"
                                    } else {
                                        if (languageTag.startsWith("id")) "Dataset berhasil dibuka." else "Dataset opened."
                                    }
                                } catch (failure: EngineException) {
                                    notice = context.mapEngineFailure(failure.errorJson, languageTag).message
                                } catch (_: Exception) {
                                    notice = if (languageTag.startsWith("id")) {
                                        "Dataset tidak dapat dibuka. Periksa koneksi mesin lalu coba lagi."
                                    } else {
                                        "The dataset could not be opened. Check the engine and try again."
                                    }
                                } finally {
                                    loadingSample = false
                                }
                            }
                        },
                    ) {
                        Text(if (loadingSample) "Memuat…" else "Buka dataset")
                    }
                }
            }
        }
    }
    notice?.let { Text(it, color = MaterialTheme.colorScheme.error) }
    loadedInfo?.let { Text(it, style = MaterialTheme.typography.titleSmall) }
}

@Composable
private fun EngineMissingNotice() {
    Column(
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
