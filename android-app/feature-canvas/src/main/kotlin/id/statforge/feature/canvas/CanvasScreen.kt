package id.statforge.feature.canvas

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp

/**
 * Model Canvas — fase A1: pratinjau interaktif nyata (pan + dot-grid + dua konstruk
 * berlabel + panah berarah) sebagai fondasi A5, DILABELI JELAS "belum terhubung mesin"
 * agar tidak mengesankan hasil hitung palsu (Charter A.9 zero-fake-data).
 * Fitur penuh B.5 poin 3 (konstruk tonal, Bezier, auto-layout, badge β/p/R²): fase A5.
 */
@Composable
fun CanvasScreen(modifier: Modifier = Modifier) {
    var panX by remember { mutableFloatStateOf(0f) }
    var panY by remember { mutableFloatStateOf(0f) }

    Column(modifier = modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text("Model Canvas", style = MaterialTheme.typography.titleLarge)
        Text(
            "Pratinjau interaktif: geser untuk menjelajah kanvas. Konstruksi SEM lengkap " +
                "(konstruk tonal, kurva Bezier, auto-layout, badge β/p/R²) aktif pada fase A5.",
            style = MaterialTheme.typography.bodyMedium,
        )

        val gridColor = MaterialTheme.colorScheme.surfaceContainerHighest
        val nodeFill = MaterialTheme.colorScheme.primaryContainer
        val nodeStroke = MaterialTheme.colorScheme.primary
        val labelColorInt = MaterialTheme.colorScheme.onPrimaryContainer.toArgb()
        val arrowColor = MaterialTheme.colorScheme.onSurface

        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .pointerInput(Unit) {
                    detectDragGestures { change, dragAmount ->
                        change.consume()
                        panX += dragAmount.x
                        panY += dragAmount.y
                    }
                },
        ) {
            val step = 32.dp.toPx()

            // Dot grid mengikuti pan (design-language.md §8: kanvas dot-grid).
            var x = panX % step
            if (x < 0) x += step
            while (x < size.width) {
                var y = panY % step
                if (y < 0) y += step
                while (y < size.height) {
                    drawCircle(gridColor, radius = 1.5.dp.toPx(), center = Offset(x, y))
                    y += step
                }
                x += step
            }

            // Dua konstruk contoh + panah (ilustrasi antarmuka, BUKAN hasil hitung).
            val nodeA = Offset(panX + 80.dp.toPx(), panY + 120.dp.toPx())
            val nodeB = Offset(panX + 260.dp.toPx(), panY + 60.dp.toPx())
            val w = 120.dp.toPx()
            val h = 56.dp.toPx()
            val corner = CornerRadius(16.dp.toPx())

            drawRoundRect(color = nodeFill, topLeft = nodeA, size = Size(w, h), cornerRadius = corner)
            drawRoundRect(color = nodeStroke, topLeft = nodeA, size = Size(w, h), cornerRadius = corner, style = Stroke(width = 2.dp.toPx()))
            drawRoundRect(color = nodeFill, topLeft = nodeB, size = Size(w, h), cornerRadius = corner)
            drawRoundRect(color = nodeStroke, topLeft = nodeB, size = Size(w, h), cornerRadius = corner, style = Stroke(width = 2.dp.toPx()))

            // Panah berarah A → B (predikat jalur struktural).
            val from = Offset(nodeA.x + w, nodeA.y + h / 2f)
            val to = Offset(nodeB.x, nodeB.y + h / 2f)
            drawLine(arrowColor, from, to, strokeWidth = 2.dp.toPx())
            val head = 10.dp.toPx()
            drawLine(arrowColor, to, Offset(to.x - head, to.y - head / 2f), strokeWidth = 2.dp.toPx())
            drawLine(arrowColor, to, Offset(to.x - head, to.y + head / 2f), strokeWidth = 2.dp.toPx())

            fun nodeLabel(text: String, at: Offset) {
                val paint = android.graphics.Paint().apply {
                    color = labelColorInt
                    textSize = 14.dp.toPx()
                    isAntiAlias = true
                }
                drawContext.canvas.nativeCanvas.drawText(text, at.x + 12.dp.toPx(), at.y + h / 2f + 5.dp.toPx(), paint)
            }
            nodeLabel("Motivasi", nodeA)
            nodeLabel("Kepuasan", nodeB)
        }
    }
}
