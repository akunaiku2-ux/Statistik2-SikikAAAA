package id.statforge.app

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import id.statforge.core.designsystem.WorkspaceDestination
import id.statforge.feature.analyze.AnalyzeScreen
import id.statforge.feature.analyze.AnalyzeViewModel
import id.statforge.feature.canvas.CanvasScreen
import id.statforge.feature.datastudio.DataStudioScreen
import id.statforge.feature.datastudio.DataStudioViewModel
import id.statforge.feature.output.OutputScreen

/**
 * Scaffolding adaptif 4 workspace (Charter B.5):
 * - HP: NavigationBar (pill) di bawah;
 * - tablet/DeX (lebar ≥ 840dp, breakpoint M3): NavigationRail di sisi kiri.
 *
 * CATATAN WindowSizeClass (ADR APP-0001 §5): artifact material3-window-size-class 1.5.0 masih ada,
 * namun API `calculateWindowSizeClass` berubah status tanpa dokumentasi stabil pada tanggal
 * verifikasi; A1 memakai perhitungan breakpoint M3 resmi (600/840dp) yang deterministik —
 * migrasi ke API resmi saat terverifikasi (fase A6).
 *
 * Bila mesin tidak terpasang (gateway == null, fallback B.7), seluruh layar digantikan
 * [EngineMissingScreen] yang jujur — bukan data palsu.
 */
@Composable
fun StatForgeApp(container: AppContainer) {
    val gateway = container.gateway
    if (gateway == null) {
        EngineMissingScreen(onRetry = { container.reloadEngine() != null })
        return
    }

    val navController = rememberNavController()
    var selected by remember { mutableIntStateOf(0) }

    fun navigateTo(index: Int, dest: WorkspaceDestination) {
        selected = index
        navController.navigate(dest.route) { launchSingleTop = true }
    }

    BoxWithConstraints(Modifier.fillMaxSize()) {
        if (maxWidth >= 840.dp) {
            Row(Modifier.fillMaxSize()) {
                NavigationRail {
                    WorkspaceDestination.ordered.forEachIndexed { index, dest ->
                        NavigationRailItem(
                            selected = selected == index,
                            onClick = { navigateTo(index, dest) },
                            icon = { Icon(dest.icon, contentDescription = null) },
                            label = { Text(workspaceLabel(dest)) },
                        )
                    }
                }
                StatForgeNavGraph(container, navController, Modifier.fillMaxSize())
            }
        } else {
            Scaffold(
                bottomBar = {
                    NavigationBar {
                        WorkspaceDestination.ordered.forEachIndexed { index, dest ->
                            NavigationBarItem(
                                selected = selected == index,
                                onClick = { navigateTo(index, dest) },
                                icon = { Icon(dest.icon, contentDescription = null) },
                                label = { Text(workspaceLabel(dest)) },
                            )
                        }
                    }
                },
            ) { padding ->
                StatForgeNavGraph(container, navController, Modifier.fillMaxSize().padding(padding))
            }
        }
    }
}

@Composable
private fun StatForgeNavGraph(
    container: AppContainer,
    navController: NavHostController,
    modifier: Modifier = Modifier,
) {
    NavHost(
        navController = navController,
        startDestination = WorkspaceDestination.DataStudio.route,
        modifier = modifier,
    ) {
        composable(WorkspaceDestination.DataStudio.route) {
            val vm: DataStudioViewModel = viewModel(
                factory = viewModelFactory {
                    initializer { DataStudioViewModel(requireNotNull(container.gateway), container.dispatchers) }
                },
            )
            DataStudioScreen(viewModel = vm)
        }
        composable(WorkspaceDestination.Analyze.route) {
            val vm: AnalyzeViewModel = viewModel(
                factory = viewModelFactory {
                    initializer { AnalyzeViewModel(requireNotNull(container.gateway), container.dispatchers) }
                },
            )
            AnalyzeScreen(viewModel = vm)
        }
        composable(WorkspaceDestination.Canvas.route) { CanvasScreen() }
        composable(WorkspaceDestination.Output.route) { OutputScreen() }
    }
}

@Composable
private fun workspaceLabel(dest: WorkspaceDestination): String = when (dest) {
    WorkspaceDestination.DataStudio -> stringResource(R.string.workspace_data)
    WorkspaceDestination.Analyze -> stringResource(R.string.workspace_analyze)
    WorkspaceDestination.Canvas -> stringResource(R.string.workspace_canvas)
    WorkspaceDestination.Output -> stringResource(R.string.workspace_output)
}
