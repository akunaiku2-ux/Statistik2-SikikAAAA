package id.statforge.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import id.statforge.core.designsystem.theme.StatForgeTheme

/** Activity tunggal — edge-to-edge + Predictive Back (Charter B.2). */
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            StatForgeTheme {
                val app = application as StatForgeApplication
                StatForgeApp(container = app.container)
            }
        }
    }
}
