import com.github.jk1.license.filter.DependencyFilter
import com.github.jk1.license.filter.SpdxLicenseBundleNormalizer
import com.github.jk1.license.render.JsonReportRenderer
import com.github.jk1.license.render.ReportRenderer
import org.gradle.api.tasks.Exec

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.dependency.license.report)
}

android {
    namespace = "id.statforge.app"
    compileSdk = providers.gradleProperty("statforge.compileSdk").get().toInt()
    defaultConfig {
        applicationId = "id.statforge.app"
        minSdk = providers.gradleProperty("statforge.minSdk").get().toInt()
        targetSdk = providers.gradleProperty("statforge.targetSdk").get().toInt()
        versionCode = 1
        versionName = "0.1.0"
    }
    buildFeatures { compose = true }
}

dependencies {
    implementation(project(":engine-api"))
    implementation(project(":core-designsystem"))
    implementation(project(":core-common"))
    implementation(project(":feature-data-studio"))
    implementation(project(":feature-analyze"))
    implementation(project(":feature-canvas"))
    implementation(project(":feature-output"))
    if (findProject(":engine-bridge") != null) implementation(project(":engine-bridge"))
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.ui.tooling.preview)
    implementation(libs.compose.material3)
    implementation(libs.compose.material.icons)
    implementation(libs.activity.compose)
    implementation(libs.navigation.compose)
    implementation(libs.material3.window.size)
    implementation(libs.kotlinx.coroutines.android)
    debugImplementation(libs.compose.ui.tooling)
    testImplementation(libs.junit)
    androidTestImplementation(platform(libs.compose.bom))
    androidTestImplementation(libs.compose.ui.test.junit4)
}

licenseReport {
    outputDir = layout.buildDirectory.dir("outputs").get().asFile.absolutePath
    configurations = arrayOf("releaseRuntimeClasspath")
    renderers = arrayOf<ReportRenderer>(JsonReportRenderer("THIRD_PARTY_LICENSES.raw.json", false))
    filters = arrayOf<DependencyFilter>(SpdxLicenseBundleNormalizer())
}

val rawLicenseReport = layout.buildDirectory.file("outputs/THIRD_PARTY_LICENSES.raw.json")
val licenseOutputDirectory = layout.buildDirectory.dir("outputs")
val licenseFormatter = layout.projectDirectory.file("scripts/format_third_party_licenses.py")
tasks.register<Exec>("generateThirdPartyLicenses") {
    group = "verification"
    description = "Generates and validates a deterministic SPDX dependency inventory for the Android release gate."
    dependsOn("generateLicenseReport")
    doFirst {
        commandLine(
            "python3",
            licenseFormatter.asFile.absolutePath,
            rawLicenseReport.get().asFile.absolutePath,
            licenseOutputDirectory.get().asFile.absolutePath,
        )
    }
}

// GitHub's condensed annotations otherwise hide the nested cause from this composite report step.
val captureLicenseReportFailure = tasks.register("captureLicenseReportFailure") {
    group = "verification"
    doLast {
        val reportFailure = tasks.named("generateLicenseReport").get().state.failure
        val formatterFailure = tasks.named("generateThirdPartyLicenses").get().state.failure
        val failure = reportFailure ?: formatterFailure
        if (failure != null) {
            val details = generateSequence(failure as Throwable?) { it.cause }
                .map { "${it.javaClass.name}: ${it.message ?: "(no message)"}" }
                .joinToString(" -> ")
                .take(4000)
            val encoded = details.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
            println("::error title=Gradle License Report task failure::$encoded")
            System.getenv("GITHUB_STEP_SUMMARY")?.let { summary ->
                File(summary).appendText("\n## License report failure diagnostics\n\n`$details`\n", Charsets.UTF_8)
            }
        }
    }
}
tasks.named("generateLicenseReport").configure { finalizedBy(captureLicenseReportFailure) }
tasks.named("generateThirdPartyLicenses").configure { finalizedBy(captureLicenseReportFailure) }
