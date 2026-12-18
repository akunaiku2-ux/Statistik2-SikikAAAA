package id.statforge.core.designsystem.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

/**
 * StatForgeTheme — Material 3 Expressive (Charter B.3).
 *
 * API M3 Expressive yang dipakai di sini adalah TARGET verifikasi ADR APP-0001 §4:
 * `MaterialExpressiveTheme` + `MotionScheme.expressive()` divalidasi oleh kompilasi nyata
 * terhadap material3 dari Compose BOM 2026.12.00 (versi terverifikasi dari registry).
 *
 * Empat mode mengikuti pola jangkar desain Orion-Store: Light, Dark, Pure Black AMOLED,
 * plus Dynamic Color (Material You) pada Android 12+.
 */

// Palet akademik — seed WCAG AA (design-language.md §3).
private val InkBlue = Color(0xFF345CA8) // biru tinta akademik (seed light)
private val DeepMaroon = Color(0xFF8C3A3A) // maroon jurnal (seed dark)
private val PureBlack = Color(0xFF000000) // AMOLED
private val SemanticGreen = Color(0xFF1E7D46) // p < 0.05
private val SemanticAmber = Color(0xFF9A6A00) // 0.05 <= p < 0.10

/** Semantik statistik: warna punya makna, bukan hiasan (design-language.md §3.4). */
data class StatForgeSemanticColors(
    val significant: Color,
    val attention: Color,
    val notSignificant: Color,
)

val StatForgeSemantic = StatForgeSemanticColors(
    significant = SemanticGreen,
    attention = SemanticAmber,
    notSignificant = Color(0xFF6F747B),
)

private val LightColors = lightColorScheme(
    primary = InkBlue,
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFDCE3F7),
    onPrimaryContainer = Color(0xFF0A2148),
    secondary = Color(0xFF4C5B76),
    tertiary = DeepMaroon,
    surface = Color(0xFFF9F9F4),
    surfaceContainerLow = Color(0xFFF3F3ED),
    surfaceContainer = Color(0xFFEDEDE7),
)

private val DarkColors = darkColorScheme(
    primary = Color(0xFFB3C4F2),
    onPrimary = Color(0xFF0A2148),
    primaryContainer = Color(0xFF2B4787),
    onPrimaryContainer = Color(0xFFDCE3F7),
    secondary = Color(0xFFB9C4DB),
    tertiary = Color(0xFFEFB2B2),
    surface = Color(0xFF121316),
    surfaceContainerLow = Color(0xFF1A1C20),
    surfaceContainer = Color(0xFF1E2024),
)

/** Pure Black AMOLED — panel murni #000000 (B.3). */
private val AmoledColors = DarkColors.copy(
    surface = PureBlack,
    surfaceContainerLow = PureBlack,
    surfaceContainer = Color(0xFF0A0A0A),
)

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun StatForgeTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    amoled: Boolean = false,
    dynamicColor: Boolean = true,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val colorScheme = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S ->
            if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        darkTheme && amoled -> AmoledColors
        darkTheme -> DarkColors
        else -> LightColors
    }
    MaterialExpressiveTheme(
        colorScheme = colorScheme,
        motionScheme = MotionScheme.expressive(),
        typography = StatForgeTypography,
        shapes = StatForgeShapes,
        content = content,
    )
}
