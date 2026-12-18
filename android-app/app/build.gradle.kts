import com.github.jk1.license.filter.DependencyFilter
import com.github.jk1.license.filter.SpdxLicenseBundleNormalizer
import com.github.jk1.license.render.JsonReportRenderer
import com.github.jk1.license.render.ReportRenderer
import groovy.json.JsonOutput
import groovy.json.JsonSlurper

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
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

tasks.register("generateThirdPartyLicenses") {
    group = "verification"
    description = "Generates a deterministic SPDX dependency inventory for the Android release gate."
    dependsOn("generateLicenseReport")
    doLast {
        val rawFile = layout.buildDirectory.file("outputs/THIRD_PARTY_LICENSES.raw.json").get().asFile
        require(rawFile.isFile && rawFile.length() > 0L) { "Gradle License Report did not produce $rawFile" }
        val raw = JsonSlurper().parse(rawFile) as Map<*, *>
        val dependencies = raw["dependencies"] as? List<*> ?: error("License report has no dependencies array")
        val allowlisted = setOf("MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "MPL-2.0", "BSL-1.0", "Zlib", "ISC", "Unicode-3.0")
        val components = dependencies.map { dependency ->
            val entry = dependency as? Map<*, *> ?: error("Invalid dependency entry in license report")
            val coordinates = (entry["moduleName"] as? String)?.split(":", limit = 2)
                ?: error("Missing dependency coordinates: $entry")
            require(coordinates.size == 2 && coordinates.all(String::isNotBlank)) { "Invalid dependency coordinates: $entry" }
            val allLicenses = (entry["moduleLicenses"] as? List<*>)?.map { license ->
                ((license as? Map<*, *>)?.get("moduleLicense") as? String)?.trim()
                    ?.takeIf(String::isNotEmpty) ?: error("Missing license metadata for ${entry["moduleName"]}")
            }?.distinct().orEmpty()
            val component = linkedMapOf<String, Any>(
                "group" to coordinates[0],
                "name" to coordinates[1],
                "version" to (entry["moduleVersion"] as? String ?: error("Missing version for ${entry["moduleName"]}")),
                "licenses" to allLicenses,
            )
            if (allLicenses.size > 1) {
                val preferred = when (entry["moduleName"]) {
                    "net.java.dev.jna:jna" -> "Apache-2.0"
                    else -> allLicenses.filter { it in allowlisted }.singleOrNull()
                }
                if (preferred != null) component["selected_license"] = preferred
            }
            component
        }.sortedWith(compareBy({ it["group"] as String }, { it["name"] as String }, { it["version"] as String }))
        require(components.isNotEmpty()) { "Resolved Android runtime dependency inventory is empty" }
        val outputDir = layout.buildDirectory.dir("outputs").get().asFile.apply { mkdirs() }
        val jsonFile = outputDir.resolve("THIRD_PARTY_LICENSES.json")
        jsonFile.writeText(JsonOutput.prettyPrint(JsonOutput.toJson(mapOf("components" to components))) + "\n")
        val markdown = buildString {
            appendLine("# StatForge Android runtime dependencies")
            appendLine()
            appendLine("Generated from the release runtime dependency graph by Gradle License Report. Unknown or non-allowlisted licenses fail the release audit.")
            appendLine()
            appendLine("| Dependency | Version | Declared SPDX license(s) | Selected for APK |")
            appendLine("|---|---:|---|---|")
            components.forEach { component ->
                appendLine("| `${component["group"]}:${component["name"]}` | `${component["version"]}` | ${(component["licenses"] as List<*>).joinToString(", ")} | ${component["selected_license"] ?: "(single declared license)"} |")
            }
        }
        outputDir.resolve("THIRD_PARTY_LICENSES.md").writeText(markdown)
        System.getenv("GITHUB_STEP_SUMMARY")?.let { summaryFile ->
            File(summaryFile).appendText(markdown, Charsets.UTF_8)
        }
        val issues = mutableListOf<String>()
        val seen = mutableSetOf<List<String>>()
        components.forEachIndexed { index, component ->
            val coordinate = listOf(component["group"] as String, component["name"] as String, component["version"] as String)
            if (!seen.add(coordinate)) issues += "components[$index] duplicates dependency ${coordinate.joinToString(":")}"            @Suppress("UNCHECKED_CAST")
            val licenses = component["licenses"] as List<String>
            if (licenses.isEmpty()) issues += "components[$index] ${coordinate.joinToString(":")} has no license metadata"
            val selected = component["selected_license"] as? String ?: licenses.singleOrNull()
            if (licenses.size > 1 && selected == null) issues += "components[$index] ${coordinate.joinToString(":")} requires explicit selected_license for alternatives $licenses"
            if (selected != null && selected !in licenses) issues += "components[$index] selected_license '$selected' is not declared in $licenses"
            if (selected != null && selected !in allowlisted) issues += "components[$index] ${coordinate.joinToString(":")} selects non-allowlisted license '$selected'"
        }
        issues.forEach { issue ->
            val encoded = issue.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
            println("::error title=Gradle runtime license audit::$encoded")
        }
        check(issues.isEmpty()) { "Runtime dependency license audit failed:\n${issues.joinToString("\n")}" }
        println("Wrote ${components.size} runtime dependencies to ${jsonFile.absolutePath}; license audit passed.")
    }
}

val licenseReportTask = tasks.named("generateLicenseReport")
val captureLicenseReportFailure = tasks.register("captureLicenseReportFailure") {
    group = "verification"
    doLast {
        val failure = licenseReportTask.get().state.failure
        if (failure != null) {
            val details = generateSequence(failure as Throwable?) { it.cause }
                .map { "${it.javaClass.name}: ${it.message ?: "(no message)"}" }
                .joinToString(" -> ")
                .take(4000)
            val encoded = details.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
            println("::error title=Gradle License Report task failure::$encoded")
            System.getenv("GITHUB_STEP_SUMMARY")?.let { summaryFile ->
                File(summaryFile).appendText("\\n## License report failure diagnostics\\n\\n`$details`\\n", Charsets.UTF_8)
            }
        }
    }
}
licenseReportTask.configure { finalizedBy(captureLicenseReportFailure) }
