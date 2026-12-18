pluginManagement {
    repositories {
        google {
            content {
                includeGroupByRegex("com\\.android.*")
                includeGroupByRegex("com\\.google.*")
                includeGroupByRegex("androidx.*")
            }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode = RepositoriesMode.FAIL_ON_PROJECT_REPOS
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "StatForge"

// Modul milik AGEN-2 APP (Charter B.2).
include(":app")
include(":engine-api")
include(":core-designsystem")
include(":core-common")
include(":feature-data-studio")
include(":feature-analyze")
include(":feature-canvas")
include(":feature-output")

// Charter A.7.2/B.2: modul PLATFORM `engine-bridge` di-include HANYA bila direktorinya ada.
// Bila tidak ada, aplikasi tetap berjalan dan menampilkan layar jujur "mesin belum terpasang".
val engineBridgeDir = rootDir.resolve("engine-bridge")
if (engineBridgeDir.resolve("build.gradle.kts").exists()) {
    include(":engine-bridge")
}
