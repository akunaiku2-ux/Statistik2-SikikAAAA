package id.statforge.design

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.sp

/** User-selectable palette strategy; academic remains the stable default. */
enum class StatForgeThemeMode {
    ACADEMIC,
    DYNAMIC,
    AMOLED,
}

private val AcademicBlue = Color(0xFF345CA8)
private val AcademicMaroon = Color(0xFF8C3A3A)
private val AcademicMaroonDark = Color(0xFFFFB4A9)

private val AcademicLight = lightColorScheme(
    primary = AcademicBlue,
    onPrimary = Color.White,
    secondary = Color(0xFF52617A),
    onSecondary = Color.White,
    tertiary = Color(0xFF65558F),
    onTertiary = Color.White,
    error = Color(0xFFBA1A1A),
    background = Color(0xFFF9F9FF),
    surface = Color(0xFFF9F9FF),
    surfaceVariant = Color(0xFFE1E2EC),
    onSurface = Color(0xFF191B22),
    onBackground = Color(0xFF191B22),
    outline = Color(0xFF747781),
)

private val AcademicDark = darkColorScheme(
    primary = AcademicMaroonDark,
    onPrimary = Color(0xFF561D21),
    secondary = Color(0xFFBBC7E0),
    onSecondary = Color(0xFF253144),
    tertiary = Color(0xFFD0BCFF),
    onTertiary = Color(0xFF35275E),
    error = Color(0xFFFFB4AB),
    background = Color(0xFF111318),
    surface = Color(0xFF111318),
    surfaceVariant = Color(0xFF444650),
    onSurface = Color(0xFFE2E2E9),
    onBackground = Color(0xFFE2E2E9),
    outline = Color(0xFF8E909A),
)

private val AmoledDark = AcademicDark.copy(
    primary = AcademicMaroonDark,
    onPrimary = Color(0xFF561D21),
    background = Color.Black,
    surface = Color.Black,
    surfaceVariant = Color(0xFF25252B),
    onSurface = Color(0xFFF0EFF7),
    onBackground = Color(0xFFF0EFF7),
    outline = Color(0xFF9999A3),
)

/** Tabular figures for coefficients, standard errors and other aligned statistical values. */
object StatForgeType {
    val numeric: TextStyle = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontSize = 14.sp,
        lineHeight = 20.sp,
        fontFeatureSettings = "tnum",
    )

    val typography: Typography = androidx.compose.material3.Typography().let { base ->
        base.copy(
            bodyMedium = base.bodyMedium.copy(fontFeatureSettings = "tnum"),
            labelMedium = base.labelMedium.copy(fontFeatureSettings = "tnum"),
        )
    }
}

/** Resolve palette independently so mode/fallback rules are testable without a device theme. */
internal fun resolveStatForgeColorScheme(
    mode: StatForgeThemeMode,
    darkTheme: Boolean,
    dynamicScheme: ColorScheme? = null,
): ColorScheme = when (mode) {
    StatForgeThemeMode.ACADEMIC -> if (darkTheme) AcademicDark else AcademicLight
    StatForgeThemeMode.DYNAMIC -> dynamicScheme ?: if (darkTheme) AcademicDark else AcademicLight
    StatForgeThemeMode.AMOLED -> AmoledDark
}

/**
 * StatForge's expressive theme. Dynamic Color is opt-in and falls back to the academic palette
 * below Android 12; AMOLED mode uses black background surfaces while retaining lifted boundaries.
 */
@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun StatForgeTheme(
    mode: StatForgeThemeMode = StatForgeThemeMode.ACADEMIC,
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val dynamicScheme = if (mode == StatForgeThemeMode.DYNAMIC && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    } else {
        null
    }
    MaterialExpressiveTheme(
        colorScheme = resolveStatForgeColorScheme(mode, darkTheme, dynamicScheme),
        typography = StatForgeType.typography,
        content = content,
    )
}
