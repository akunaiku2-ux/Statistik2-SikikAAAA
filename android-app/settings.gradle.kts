pluginManagement {
    repositories { google(); mavenCentral(); gradlePluginPortal() }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories { google(); mavenCentral() }
}
rootProject.name = "StatForge"
include(":app", ":engine-api", ":core-designsystem", ":core-common", ":feature-data-studio", ":feature-analyze", ":feature-canvas", ":feature-output")
if (file("engine-bridge/build.gradle.kts").exists()) include(":engine-bridge")
