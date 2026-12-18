package id.statforge.core.designsystem.icon

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

/**
 * Ikon workspace StatForge — digambar sendiri sebagai ImageVector (bukan emoji, bukan gradien
 * neon; design-language.md §10). Lebih ramping daripada material-icons-extended dan bebas dari
 * masalah resolusi variabel KMP material-icons-core (lihat ADR APP-0001).
 */
public object StatForgeIcons {

    private val stroke = SolidColor(Color(0xFF000000))

    /** Tabel data (Data Studio). */
    public val DataStudio: ImageVector by lazy {
        ImageVector.Builder(
            name = "StatForgeDataStudio",
            defaultWidth = 24.dp, defaultHeight = 24.dp,
            viewportWidth = 24f, viewportHeight = 24f,
        ).apply {
            path(
                stroke = stroke, strokeLineWidth = 1.8f,
                strokeLineCap = StrokeCap.Round, strokeLineJoin = StrokeJoin.Round,
            ) {
                // Bingkai tabel
                moveTo(3f, 5f); horizontalLineTo(21f); verticalLineTo(19f); horizontalLineTo(3f); close()
                // Baris header
                moveTo(3f, 9f); horizontalLineTo(21f)
                // Pemisah kolom
                moveTo(9f, 9f); verticalLineTo(19f)
                moveTo(15f, 9f); verticalLineTo(19f)
            }
        }.build()
    }

    /** Grafik batang (Analyze). */
    public val Analyze: ImageVector by lazy {
        ImageVector.Builder(
            name = "StatForgeAnalyze",
            defaultWidth = 24.dp, defaultHeight = 24.dp,
            viewportWidth = 24f, viewportHeight = 24f,
        ).apply {
            path(
                fill = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
            ) {
                moveTo(4f, 20f); verticalLineTo(12f); horizontalLineTo(8f); verticalLineTo(20f); close()
                moveTo(10f, 20f); verticalLineTo(4f); horizontalLineTo(14f); verticalLineTo(20f); close()
                moveTo(16f, 20f); verticalLineTo(9f); horizontalLineTo(20f); verticalLineTo(20f); close()
            }
        }.build()
    }

    /** Pohon konstruk (Model Canvas). */
    public val Canvas: ImageVector by lazy {
        ImageVector.Builder(
            name = "StatForgeCanvas",
            defaultWidth = 24.dp, defaultHeight = 24.dp,
            viewportWidth = 24f, viewportHeight = 24f,
        ).apply {
            path(
                stroke = stroke, strokeLineWidth = 1.8f,
                strokeLineCap = StrokeCap.Round, strokeLineJoin = StrokeJoin.Round,
            ) {
                // Node atas
                moveTo(9f, 3f); horizontalLineTo(15f); verticalLineTo(7f); horizontalLineTo(9f); close()
                // Node bawah kiri & kanan
                moveTo(3f, 17f); horizontalLineTo(9f); verticalLineTo(21f); horizontalLineTo(3f); close()
                moveTo(15f, 17f); horizontalLineTo(21f); verticalLineTo(21f); horizontalLineTo(15f); close()
                // Jalur
                moveTo(12f, 7f); verticalLineTo(10f)
                moveTo(12f, 10f); horizontalLineTo(6f); verticalLineTo(17f)
                moveTo(12f, 10f); horizontalLineTo(18f); verticalLineTo(17f)
            }
        }.build()
    }

    /** Dokumen hasil (Output Studio). */
    public val Output: ImageVector by lazy {
        ImageVector.Builder(
            name = "StatForgeOutput",
            defaultWidth = 24.dp, defaultHeight = 24.dp,
            viewportWidth = 24f, viewportHeight = 24f,
        ).apply {
            path(
                stroke = stroke, strokeLineWidth = 1.8f,
                strokeLineCap = StrokeCap.Round, strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(6f, 3f); horizontalLineTo(14f); horizontalLineTo(18f); verticalLineTo(21f); horizontalLineTo(6f); close()
                moveTo(14f, 3f); verticalLineTo(7f); horizontalLineTo(18f)
                // Garis teks
                moveTo(9f, 12f); horizontalLineTo(15f)
                moveTo(9f, 15f); horizontalLineTo(15f)
                moveTo(9f, 18f); horizontalLineTo(12f)
            }
        }.build()
    }

    /** Coba lagi (layar jujur). */
    public val Retry: ImageVector by lazy {
        ImageVector.Builder(
            name = "StatForgeRetry",
            defaultWidth = 24.dp, defaultHeight = 24.dp,
            viewportWidth = 24f, viewportHeight = 24f,
        ).apply {
            path(
                stroke = stroke, strokeLineWidth = 2f,
                strokeLineCap = StrokeCap.Round, strokeLineJoin = StrokeJoin.Round,
            ) {
                // Busur refresh sederhana
                moveTo(18f, 12f)
                curveTo(18f, 15.31f, 15.31f, 18f, 12f, 18f)
                curveTo(8.69f, 18f, 6f, 15.31f, 6f, 12f)
                curveTo(6f, 8.69f, 8.69f, 6f, 12f, 6f)
                curveTo(14.5f, 6f, 16.63f, 7.53f, 17.5f, 9.7f)
                // Ujung panah
                moveTo(17.5f, 4.5f); verticalLineTo(9.7f); horizontalLineTo(12.3f)
            }
        }.build()
    }
}
