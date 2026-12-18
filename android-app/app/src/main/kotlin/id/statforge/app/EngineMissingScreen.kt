package id.statforge.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import id.statforge.core.designsystem.component.HonestEmptyState

/**
 * Layar jujur "mesin belum terpasang" — fallback Charter B.7/B.2:
 * tanpa satu pun data palsu; tombol "Coba lagi" adalah aksi NYATA (memuat ulang refleksi
 * `id.statforge.bridge.NativeEngineGateway`), bukan tombol mati (Charter B.9.1).
 */
@Composable
fun EngineMissingScreen(
    onRetry: () -> Boolean,
    modifier: Modifier = Modifier,
) {
    var attempts by remember { mutableIntStateOf(0) }
    var lastFound by remember { mutableIntStateOf(0) }

    Column(
        modifier = modifier.fillMaxSize().padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        HonestEmptyState(
            title = stringResource(R.string.engine_missing_title),
            body = stringResource(R.string.engine_missing_body),
        ) {
            Button(
                onClick = {
                    attempts += 1
                    if (onRetry()) lastFound = attempts
                },
            ) {
                Text(stringResource(R.string.engine_missing_retry))
            }
            if (lastFound > 0) {
                Text(stringResource(R.string.engine_missing_found), style = MaterialTheme.typography.bodyMedium)
            }
            Text(
                stringResource(R.string.engine_missing_hint),
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
}
