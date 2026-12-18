package id.statforge.core.designsystem.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight

/**
 * Tipografi StatForge (design-language.md §2):
 * - Skala M3 standar; titleLarge hanya untuk nama metode statistik;
 * - angka tabel/hasil memakai Roboto Mono + `fontFeatureSettings = "tnum"`
 *   (hukum anti-slop B.3: angka statistik harus sejajar vertikal).
 */
private val Tnum = TextStyle(
    fontFamily = FontFamily.Monospace,
    fontFeatureSettings = "tnum",
)

val StatForgeTypography = Typography().let { base ->
    base.copy(
        titleLarge = base.titleLarge.copy(fontWeight = FontWeight.SemiBold),
        titleMedium = base.titleMedium.copy(fontWeight = FontWeight.SemiBold),
    )
}

/** Gaya teks angka untuk sel tabel & badge hasil — WAJIB pada semua tabel hasil (A.7.3/B.5). */
val StatForgeNumberStyle: TextStyle = Tnum
