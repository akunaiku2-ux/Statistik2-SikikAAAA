package id.statforge.feature.datastudio

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import id.statforge.core.designsystem.component.StatForgeSectionCard
import id.statforge.core.designsystem.theme.StatForgeNumberStyle

/**
 * Data Studio — Charter B.5 poin 1 (fase A1: alur sample 1-ketuk + tabel berjendela).
 * Grid virtual penuh, Column Inspector, operasi data: fase A2.
 */
@Composable
fun DataStudioScreen(
    viewModel: DataStudioViewModel,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()

    Column(
        modifier = modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        StatForgeSectionCard(
            title = "Data Studio",
            subtitle = "Muat dataset contoh dengan satu ketukan, lalu jelajahi datanya.",
            chips = listOf("4 sampel bawaan", "paginasi berjendela"),
        )

        if (state.loading) {
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(Modifier.padding(4.dp))
                Text("Memuat dari mesin…", style = MaterialTheme.typography.bodyMedium)
            }
        }

        state.error?.let { error ->
            Surface(shape = MaterialTheme.shapes.medium, color = MaterialTheme.colorScheme.errorContainer) {
                Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(error.message, style = MaterialTheme.typography.bodyMedium)
                    error.actions.forEach { action ->
                        Button(onClick = { viewModel.onIntent(DataStudioViewModel.Intent.DismissError) }) {
                            Text(action.label)
                        }
                    }
                }
            }
        }

        if (state.samples.isNotEmpty() && state.dataset == null) {
            StatForgeSectionCard(title = "Dataset contoh", subtitle = "Ketuk untuk memuat 1-ketuk (B.4 hukum 4)") {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    state.samples.forEach { sample ->
                        Button(onClick = { viewModel.onIntent(DataStudioViewModel.Intent.LoadSample(sample.id)) }) {
                            Column {
                                Text(sample.title_id, style = MaterialTheme.typography.labelLarge)
                                sample.description_id?.takeIf { it.isNotBlank() }?.let { desc ->
                                    Text(desc, style = MaterialTheme.typography.bodySmall)
                                }
                            }
                        }
                    }
                }
            }
        }

        state.dataset?.let { dataset ->
            StatForgeSectionCard(
                title = dataset.name,
                subtitle = "${dataset.n_rows} baris × ${dataset.n_cols} kolom · revisi ${dataset.revision}",
                chips = listOf(dataset.dataset_id),
            )
            state.rows?.let { rows ->
                LazyColumn(Modifier.fillMaxSize()) {
                    items(rows.columns) { col ->
                        Column(Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
                            Text(col.name, style = MaterialTheme.typography.labelLarge)
                            Text(
                                valuesPreview(col.values),
                                style = StatForgeNumberStyle.copy(fontSize = MaterialTheme.typography.bodySmall.fontSize),
                            )
                        }
                    }
                }
            }
        }
    }
}

/** Pratinjau nilai tiap kolom untuk kerangka berjalan; grid virtual 2D penuh di A2. */
private fun valuesPreview(values: List<kotlinx.serialization.json.JsonElement>): String {
    val shown = values.take(6).joinToString(", ") { v ->
        when {
            v is kotlinx.serialization.json.JsonNull -> "—"
            else -> v.toString().trim('"')
        }
    }
    return if (values.size > 6) "$shown, …" else shown
}
