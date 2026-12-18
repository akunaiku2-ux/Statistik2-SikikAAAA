package id.statforge.feature.analyze

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import id.statforge.core.designsystem.component.StatForgeSectionCard

/**
 * Analyze & Console — katalog generik dari katalog mesin (A1: daftar + pencarian + badge jujur).
 * Pemetaan variabel generik, Type Guard, profil, Run: fase A3.
 */
@Composable
fun AnalyzeScreen(
    viewModel: AnalyzeViewModel,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()

    Column(
        modifier = modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        StatForgeSectionCard(
            title = "Analyze",
            subtitle = "Katalog prosedur dibaca langsung dari mesin — metode baru dari CORE otomatis muncul.",
        )

        OutlinedTextField(
            value = state.query,
            onValueChange = { viewModel.onIntent(AnalyzeViewModel.Intent.UpdateQuery(it)) },
            label = { Text("Cari metode…") },
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
        )

        if (state.loading) {
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(Modifier.padding(4.dp))
                Text("Membaca katalog mesin…", style = MaterialTheme.typography.bodyMedium)
            }
        }

        state.error?.let { error ->
            Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.errorContainer)) {
                Text(error.message, Modifier.padding(12.dp), style = MaterialTheme.typography.bodyMedium)
            }
        }

        val visible = state.visibleMethods()
        val grouped = visible.groupBy { it.tier }
        LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            grouped.forEach { (tier, methods) ->
                item(key = "tier-$tier") {
                    Text(
                        tierLabel(tier),
                        style = MaterialTheme.typography.titleMedium,
                        modifier = Modifier.padding(top = 8.dp),
                    )
                }
                items(methods, key = { it.id }) { method ->
                    Card(
                        colors = CardDefaults.cardColors(
                            containerColor = if (method.isImplemented) {
                                MaterialTheme.colorScheme.surfaceContainerLow
                            } else {
                                MaterialTheme.colorScheme.surfaceContainer
                            },
                        ),
                    ) {
                        Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(method.title_id, style = MaterialTheme.typography.titleMedium)
                            Text(method.id, style = MaterialTheme.typography.bodySmall)
                            Text(method.description_id ?: "", style = MaterialTheme.typography.bodyMedium)
                            if (!method.isImplemented) {
                                Text(
                                    "Segera hadir — metode belum diimplementasikan mesin (status: planned)",
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.tertiary,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun tierLabel(tier: String): String = when (tier) {
    "general" -> "Statistik umum"
    "econ" -> "Ekonometrika"
    "causal" -> "Inferensi kausal"
    "sem" -> "SEM (PLS / CB)"
    "script" -> "Konsol skrip"
    else -> tier
}
