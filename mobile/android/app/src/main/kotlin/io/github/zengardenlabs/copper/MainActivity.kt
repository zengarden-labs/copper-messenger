package io.github.zengardenlabs.copper

import android.app.Activity
import android.content.Intent
import android.content.res.Configuration
import android.os.Bundle
import io.flutter.embedding.android.FlutterActivity

/** The screens, on the engine [CopperApplication] keeps for the process. */
class MainActivity : FlutterActivity() {
    override fun getCachedEngineId() = CopperApplication.ENGINE

    // The engine outlives the activity: libjami keeps running in it.
    override fun shouldDestroyEngineWithHost() = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Notify.activity = this
        if (savedInstanceState == null) opened(intent)
        // With an account: the service (a start from the background may have been
        // refused) and the permission (Dart asks first when the engine starts at boot,
        // with no screen to ask on).
        if (CopperService.wanted(this)) {
            CopperService.start(this)
            Notify.ask()
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        opened(intent)
    }

    /** A notification opened the app: a conversation, or a call (shown over the lock screen). */
    private fun opened(intent: Intent?) {
        val call = intent?.getStringExtra(Calls.CALL)
        if (call != null) {
            overLock(this, true)
            Calls.act(call, intent.getStringExtra(Calls.ACTION) ?: "open")
            intent.removeExtra(Calls.CALL)
            return
        }
        overLock(this, Calls.showing)
        Notify.opened(intent)
    }

    // Turning the phone does not recreate the activity (configChanges): the camera's turn
    // and our preview follow the screen here.
    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        Video.screenTurned()
    }

    override fun onDestroy() {
        if (Notify.activity === this) Notify.activity = null
        super.onDestroy()
    }

    override fun onRequestPermissionsResult(code: Int, permissions: Array<out String>, results: IntArray) {
        super.onRequestPermissionsResult(code, permissions, results)
        if (code == Notify.ASK_NOTIFY) Notify.askBattery(this)
        Video.answered(code, results)
    }

    companion object {
        /** During a call the screen shows over the lock screen and turns the display on. */
        fun overLock(a: Activity, on: Boolean) {
            a.setShowWhenLocked(on)
            a.setTurnScreenOn(on)
        }
    }
}
