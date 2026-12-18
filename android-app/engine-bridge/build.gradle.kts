// PLATFORM-owned Android library module. Plugin version is supplied by APP's version catalog.
plugins {
    alias(libs.plugins.android.library)
}

val rustWorkspace = rootDir.resolve("../rust-core")
val rustLockfile = rustWorkspace.resolve("Cargo.lock")
val nativeBuildScript = rootDir.resolve("../scripts/build_android_engine.sh")

android {
    namespace = "id.statforge.bridge"
    compileSdk = providers.gradleProperty("statforge.compileSdk").get().toInt()

    defaultConfig {
        minSdk = providers.gradleProperty("statforge.minSdk").get().toInt()
        consumerProguardFiles("consumer-rules.pro")
    }

    sourceSets.named("main") {
        // cargo-ndk native library and uniffi-bindgen Kotlin output are generated, never committed.
        jniLibs.srcDir(layout.buildDirectory.dir("native/jniLibs"))
        java.srcDir(layout.buildDirectory.dir("generated/uniffi"))
    }
}

// A missing CORE workspace or unresolved lockfile must not break the APP's ordinary debug build.
// Release remains fail-closed in release.yml until the native bridge prerequisites are satisfied.
val buildNativeEngine = tasks.register<Exec>("buildNativeEngine") {
    group = "build"
    description = "Builds stat-ffi for arm64-v8a and verifies 16 KB ELF segment alignment."

    onlyIf {
        when {
            !rustWorkspace.isDirectory -> {
                logger.lifecycle("Skipping native engine build: rust-core/ is not present.")
                false
            }
            !rustLockfile.isFile -> {
                logger.lifecycle("Skipping native engine build: rust-core/Cargo.lock is not present; see Issue #14.")
                false
            }
            else -> true
        }
    }

    workingDir(rootDir)
    commandLine("bash", nativeBuildScript.absolutePath)
}

tasks.configureEach {
    if (name == "preBuild") {
        dependsOn(buildNativeEngine)
    }
}

// UniFFI's generated Kotlin bindings require JNA. Add it only when APP's engine-api module
// is present, avoiding an unused runtime dependency while the bridge is not yet consumable.
if (rootProject.findProject(":engine-api") != null) {
    dependencies {
        add("implementation", "net.java.dev.jna:jna:5.19.1@aar")
        add("api", project(":engine-api"))
    }
}
