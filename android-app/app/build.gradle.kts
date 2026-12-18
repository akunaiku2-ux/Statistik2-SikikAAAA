plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "id.statforge.app"
    compileSdk = Integer.parseInt(project.property("statforge.compileSdk") as String)
    compileSdkMinor = Integer.parseInt((project.findProperty("statforge.compileSdkMinor") ?: "0") as String)

    defaultConfig {
        applicationId = "id.statforge.app"
        minSdk = Integer.parseInt(project.property("statforge.minSdk") as String)
        targetSdk = Integer.parseInt(project.property("statforge.targetSdk") as String)
        versionCode = 1
        versionName = "0.1.0-alpha1"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    testOptions {
        unitTests {
            isIncludeAndroidResources = true
        }
    }
}

dependencies {
    // Charter A.7.2: dependensi kondisional ke modul PLATFORM engine-bridge.
    // Bila modul tidak ada (fallback B.7), aplikasi tetap berjalan dan menampilkan
    // layar jujur "mesin statistik belum terpasang" — tanpa data palsu.
    if (findProject(":engine-bridge") != null) {
        implementation(project(":engine-bridge"))
    }

    implementation(project(":engine-api"))
    implementation(project(":core-designsystem"))
    implementation(project(":core-common"))
    implementation(project(":feature-data-studio"))
    implementation(project(":feature-analyze"))
    implementation(project(":feature-canvas"))
    implementation(project(":feature-output"))

    implementation(platform(libs.compose.bom))
    implementation(libs.compose.material3)
    implementation(libs.compose.ui)
    implementation(libs.activity.compose)
    implementation(libs.navigation.compose)
    implementation(libs.lifecycle.runtime.compose)

    testImplementation(libs.junit)
    testImplementation(libs.robolectric)
    testImplementation(platform(libs.compose.bom))
    testImplementation(libs.compose.ui.test.junit4)
    testImplementation(libs.compose.ui.test.manifest)
    testImplementation(libs.kotlinx.coroutines.test)
}
