package id.statforge.core.designsystem

import androidx.compose.ui.graphics.vector.ImageVector
import id.statforge.core.designsystem.icon.StatForgeIcons

/** Empat workspace adaptif — Charter B.5. Ikon & label dari design system, bukan emoji. */
enum class WorkspaceDestination(
    val route: String,
    val labelId: String,
    val labelEn: String,
    val icon: ImageVector,
) {
    DataStudio("data", "Data", "Data", StatForgeIcons.DataStudio),
    Analyze("analyze", "Analisis", "Analyze", StatForgeIcons.Analyze),
    Canvas("canvas", "Kanvas", "Canvas", StatForgeIcons.Canvas),
    Output("output", "Output", "Output", StatForgeIcons.Output),
    ;

    companion object {
        val ordered: List<WorkspaceDestination> = entries
    }
}
