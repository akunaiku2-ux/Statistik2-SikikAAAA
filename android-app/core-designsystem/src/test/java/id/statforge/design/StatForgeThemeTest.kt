package id.statforge.design

import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class StatForgeThemeTest {
    @Test
    fun academicPaletteHasStableLightAndDarkDefaults() {
        val light = resolveStatForgeColorScheme(StatForgeThemeMode.ACADEMIC, darkTheme = false)
        val dark = resolveStatForgeColorScheme(StatForgeThemeMode.ACADEMIC, darkTheme = true)

        assertEquals(Color(0xFF345CA8), light.primary)
        assertEquals(Color(0xFFF9F9FF), light.background)
        assertEquals(Color(0xFF8C3A3A), dark.primary)
        assertEquals(Color(0xFF111318), dark.background)
    }

    @Test
    fun dynamicPaletteUsesProvidedSchemeAndFallsBackToAcademic() {
        val dynamic = lightColorScheme(primary = Color.Magenta)
        val fallback = resolveStatForgeColorScheme(StatForgeThemeMode.DYNAMIC, darkTheme = false)

        assertEquals(dynamic, resolveStatForgeColorScheme(StatForgeThemeMode.DYNAMIC, darkTheme = false, dynamicScheme = dynamic))
        assertEquals(Color(0xFF345CA8), fallback.primary)
    }

    @Test
    fun amoledModeUsesBlackBackgroundAndRaisedSurfaceBoundary() {
        val amoled = resolveStatForgeColorScheme(StatForgeThemeMode.AMOLED, darkTheme = false)

        assertEquals(Color.Black, amoled.background)
        assertEquals(Color.Black, amoled.surface)
        assertNotEquals(Color.Black, amoled.surfaceVariant)
    }

    @Test
    fun numericStyleRequestsTabularFigures() {
        assertEquals("tnum", StatForgeType.numeric.fontFeatureSettings)
    }
}
