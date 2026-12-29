plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "io.github.zengardenlabs.copper"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        // Copper's id (D-29, question 6). While the Flutter app grows, its builds carry
        // ".flutter" so they install next to Android 0.1.x, the phone app in daily use.
        applicationId = "io.github.zengardenlabs.copper"
        // -PcopperDev: a build to try (the branch dev), "Copper Dev", next to both.
        val dev = project.hasProperty("copperDev")
        applicationIdSuffix = if (dev) ".dev" else ".flutter"
        manifestPlaceholders["copperLabel"] = if (dev) "Copper Dev" else "Copper"
        // libjami is built for arm64 only (android/build.sh libs).
        ndk { abiFilters += listOf("arm64-v8a") }
        minSdk = flutter.minSdkVersion
        targetSdk = flutter.targetSdkVersion
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    // libcopper_mobile.so (crates/copper-mobile with libjami in it), built by
    // mobile/tools/build.sh outside the repository: -PcopperJniLibs=<dir>/jniLibs.
    sourceSets {
        getByName("main") {
            (project.findProperty("copperJniLibs") as String?)?.let { jniLibs.srcDir(it) }
        }
    }

    // Plugins bring libraries for other ABIs (libdartjni.so); with an x86_64 one in the
    // APK, an x86_64 device (the emulator) runs it natively and finds no Flutter engine
    // instead of using its ARM translation.
    packaging {
        jniLibs.excludes += listOf("lib/x86_64/**", "lib/x86/**", "lib/armeabi-v7a/**")
    }

    buildTypes {
        release {
            // TODO: Add your own signing config for the release build.
            // Signing with the debug keys for now, so `flutter run --release` works.
            signingConfig = signingConfigs.getByName("debug")
            // Kept from the shrinker: what native code calls (Video.kt).
            proguardFiles("proguard-rules.pro")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

dependencies {
    // Notifications in Android's messaging style, with Reply (Notify.kt).
    implementation("androidx.core:core-ktx:1.17.0")
}

flutter {
    source = "../.."
}
