package io.github.zengardenlabs.copper

import android.app.Application
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.embedding.engine.FlutterEngineCache
import io.flutter.embedding.engine.dart.DartExecutor

/**
 * Copper has no push: it receives only while libjami runs, and libjami runs in the Dart
 * side's process. The app owns one Flutter engine for the life of the process (the
 * activity attaches to it and leaves it running), so libjami and the Dart side that
 * posts notifications go on after the activity closes, kept alive by [CopperService].
 */
class CopperApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        // The Rust library (Dart opens it too): its JNI_OnLoad registers Video's natives
        // and gives libjami the camera's callbacks, before libjami starts.
        System.loadLibrary("copper_mobile")
        val engine = FlutterEngine(this)
        Notify.attach(this, engine)
        Calls.attach(this, engine)
        Video.attach(this, engine)
        engine.dartExecutor.executeDartEntrypoint(DartExecutor.DartEntrypoint.createDefault())
        FlutterEngineCache.getInstance().put(ENGINE, engine)
    }

    companion object {
        const val ENGINE = "copper"
    }
}
