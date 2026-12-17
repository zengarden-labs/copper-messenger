package io.github.zengardenlabs.copper

import android.annotation.SuppressLint
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.media.RingtoneManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.app.Person
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

/**
 * The phone's side of calls for lib/calls.dart, on the channel `copper/call`. libjami plays
 * and records the call itself (AAudio, voice communication); this rings, shows the call
 * over the lock screen, and routes the sound.
 *
 * Dart to here: `incoming` (ring: a notification with Answer and Decline that opens the
 * call over the lock screen), `active` (talking: the earpiece, the proximity sensor, an
 * ongoing notification with Hang up), `speaker`, `ended`, `ready` (returns the action a
 * notification took before Dart listened).
 * Here to Dart: `answer`, `decline`, `hangup`, `open`, each with the call id.
 */
@SuppressLint("StaticFieldLeak")
object Calls {
    private const val CHANNEL = "calls"
    private const val ONGOING = "call"
    const val CALL = "call"
    const val ACTION = "call_action"
    private const val TAG = "call"

    private lateinit var app: Context
    private var channel: MethodChannel? = null
    private var ready = false
    private var pending: Map<String, String>? = null
    private var proximity: PowerManager.WakeLock? = null
    private val main = Handler(Looper.getMainLooper())

    /** A call is ringing or going on: the screen shows over the lock screen. */
    var showing = false
        private set

    fun attach(context: Context, engine: FlutterEngine) {
        app = context.applicationContext
        val nm = app.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel(CHANNEL, "Incoming calls", NotificationManager.IMPORTANCE_HIGH).apply {
            setSound(RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE),
                AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
            enableVibration(true)
            vibrationPattern = longArrayOf(0, 800, 800)
        })
        nm.createNotificationChannel(NotificationChannel(ONGOING, "Ongoing call", NotificationManager.IMPORTANCE_LOW).apply {
            setSound(null, null)
        })
        channel = MethodChannel(engine.dartExecutor.binaryMessenger, "copper/call").apply {
            setMethodCallHandler { call, result ->
                try {
                    when (call.method) {
                        "incoming" -> incoming(call.argument<String>("call")!!, call.argument<String>("name")!!)
                        "active" -> active(call.argument<String>("call")!!, call.argument<String>("name")!!)
                        "speaker" -> speaker(call.argument<Boolean>("on") ?: false)
                        "ended" -> ended()
                        "ready" -> { ready = true; result.success(pending); pending = null; return@setMethodCallHandler }
                        else -> return@setMethodCallHandler result.notImplemented()
                    }
                    result.success(null)
                } catch (e: Exception) {
                    result.error("call", e.message, null)
                }
            }
        }
    }

    private fun activity(call: String, action: String, code: Int) = PendingIntent.getActivity(app, code,
        Intent(app, MainActivity::class.java).putExtra(CALL, call).putExtra(ACTION, action)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)

    private fun broadcast(call: String, action: String, code: Int) = PendingIntent.getBroadcast(app, code,
        Intent(app, CallReceiver::class.java).putExtra(CALL, call).putExtra(ACTION, action),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)

    @SuppressLint("MissingPermission")
    private fun incoming(call: String, name: String) {
        showing = true
        val person = Person.Builder().setName(name).setImportant(true).build()
        val open = activity(call, "open", 10)
        val n = NotificationCompat.Builder(app, CHANNEL)
            .setSmallIcon(R.drawable.ic_notify)
            .setStyle(NotificationCompat.CallStyle.forIncomingCall(person,
                broadcast(call, "decline", 11), activity(call, "answer", 12)))
            .setContentTitle(name)
            .setContentText("Copper call")
            .setCategory(NotificationCompat.CATEGORY_CALL)
            .setPriority(NotificationCompat.PRIORITY_MAX)
            .setContentIntent(open)
            .setFullScreenIntent(open, true)
            .setOngoing(true)
            .build()
        // Rings until answered or gone.
        n.flags = n.flags or android.app.Notification.FLAG_INSISTENT
        NotificationManagerCompat.from(app).notify(TAG, 0, n)
    }

    @SuppressLint("MissingPermission")
    private fun active(call: String, name: String) {
        showing = true
        val am = app.getSystemService(AudioManager::class.java)
        am.mode = AudioManager.MODE_IN_COMMUNICATION
        speaker(false)
        CopperService.call(app, true)
        val person = Person.Builder().setName(name).build()
        val n = NotificationCompat.Builder(app, ONGOING)
            .setSmallIcon(R.drawable.ic_notify)
            .setStyle(NotificationCompat.CallStyle.forOngoingCall(person, broadcast(call, "hangup", 13)))
            .setContentTitle(name)
            .setCategory(NotificationCompat.CATEGORY_CALL)
            .setContentIntent(activity(call, "open", 10))
            .setOngoing(true)
            .setUsesChronometer(true)
            .setWhen(System.currentTimeMillis())
            .build()
        NotificationManagerCompat.from(app).notify(TAG, 0, n)
    }

    /** The loudspeaker, or the earpiece with the screen off against your ear. */
    private fun speaker(on: Boolean) {
        val am = app.getSystemService(AudioManager::class.java)
        if (Build.VERSION.SDK_INT >= 31) {
            if (on) {
                am.availableCommunicationDevices.firstOrNull { it.type == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER }
                    ?.let { am.setCommunicationDevice(it) }
            } else {
                am.clearCommunicationDevice()
            }
        } else {
            @Suppress("DEPRECATION")
            am.isSpeakerphoneOn = on
        }
        nearEar(!on)
    }

    private fun nearEar(on: Boolean) {
        if (on) {
            if (proximity == null) {
                val pm = app.getSystemService(PowerManager::class.java)
                if (pm.isWakeLockLevelSupported(PowerManager.PROXIMITY_SCREEN_OFF_WAKE_LOCK)) {
                    proximity = pm.newWakeLock(PowerManager.PROXIMITY_SCREEN_OFF_WAKE_LOCK, "copper:call")
                        .apply { acquire(4 * 60 * 60 * 1000L) }
                }
            }
        } else {
            proximity?.let { if (it.isHeld) it.release() }
            proximity = null
        }
    }

    private fun ended() {
        showing = false
        NotificationManagerCompat.from(app).cancel(TAG, 0)
        nearEar(false)
        CopperService.call(app, false)
        val am = app.getSystemService(AudioManager::class.java)
        if (Build.VERSION.SDK_INT >= 31) am.clearCommunicationDevice()
        am.mode = AudioManager.MODE_NORMAL
        Notify.activity?.let { MainActivity.overLock(it, false) }
    }

    /** A notification's button or the call screen opened: tell Dart, now or when it listens. */
    fun act(call: String, action: String) {
        if (action == "decline" || action == "hangup") {
            // Stop ringing at once; Dart ends the call.
            NotificationManagerCompat.from(app).cancel(TAG, 0)
        }
        main.post {
            if (ready) channel?.invokeMethod(action, call) else pending = mapOf("call" to call, "action" to action)
        }
    }
}

/** Decline and Hang up from a notification. */
class CallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val call = intent.getStringExtra(Calls.CALL) ?: return
        Calls.act(call, intent.getStringExtra(Calls.ACTION) ?: return)
    }
}
