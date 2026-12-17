package io.github.zengardenlabs.copper

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.ImageFormat
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CaptureRequest
import android.hardware.camera2.CaptureResult
import android.hardware.camera2.TotalCaptureResult
import android.hardware.display.DisplayManager
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat
import android.os.Bundle
import android.os.SystemClock
import java.nio.ByteBuffer
import android.media.Image
import android.media.ImageReader
import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import android.util.Log
import android.util.Range
import android.view.Display
import android.view.Surface
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import io.flutter.view.TextureRegistry

/**
 * Video in calls for lib/calls.dart, on the channel `copper/video`. libjami leaves the
 * camera to the app: it asks a camera's size ([cameraInfo]), picks it ([setParameters]),
 * and starts and stops it ([startCapture], [stopCapture]); each frame goes back through
 * [captureFrame]. Decoded video is drawn by libjami straight into a Flutter texture's
 * Surface ([attach]). The natives are in copper-jami's `shim/android_video.cpp`,
 * registered when the library loads (CopperApplication).
 *
 * Dart to here: `init` (the cameras to libjami, once), `cameras` (`[{id, front}]`),
 * `ask` (the camera permission: true when given), `sink` (`{id, width, height}`: draw a
 * decoder, returns the texture id), `unsink` (`{id}`), `reset` (every sink gone).
 * Here to Dart: `preview` (`{texture, width, height, turns, mirror, front}` while the
 * camera runs, null once it stops): our own picture, straight from the camera.
 */
@SuppressLint("StaticFieldLeak")
object Video {
    private const val TAG = "copper-video"
    private const val ASK_CAMERA = 72

    private lateinit var app: Context
    private lateinit var textures: TextureRegistry
    private var channel: MethodChannel? = null
    private val main = Handler(Looper.getMainLooper())
    private val thread = HandlerThread("camera").apply { start() }
    private val camHandler = Handler(thread.looper)
    private var added = false
    private var asking: MethodChannel.Result? = null

    /** What libjami asked of a camera. */
    private class Params(val id: String, val width: Int, val height: Int, val fps: Int,
                         val sensor: Int, val front: Boolean) {
        /** The turn libjami was told at setParameters. */
        @Volatile var rotation = 0
        /** libjami's latest bitrate for it, kbit/s (0: not said yet). */
        @Volatile var bitrate = 0
    }
    private val params = HashMap<String, Params>()

    /** The camera that films: libjami's, or the other one after [flip]. */
    private class Lens(val id: String, val sensor: Int, val front: Boolean, val realtime: Boolean = false)

    /** The camera running: its device, session, frames and preview. libjami knows it as
     *  [p]; [lens] films (Flip changes it under the same encoder, so the peer's picture
     *  does not stop, as on the iPhone; libjami's own switch blanked it, 2026-12-14). */
    private class Capture(val p: Params) {
        @Volatile var lens = Lens(p.id, p.sensor, p.front)
        /** The turn each frame carries (frameRotation of [lens]); follows the screen. */
        @Volatile var rotation = 0
        /** After Flip: the new camera's turn ([rotation] from the picture taken at [nextFrom],
         *  µs, on): the encoder repeats the last picture of the camera before until then,
         *  and the peer showed it with the new turn a moment, 2026-12-14. -1: none. */
        @Volatile var nextRotation = -1
        @Volatile var nextFrom = 0L
        /** When [nextFrom] was set (elapsedRealtime, ms): past half a second the turn
         *  changes anyway. */
        @Volatile var nextSince = 0L
        var device: CameraDevice? = null
        var session: CameraCaptureSession? = null
        var reader: ImageReader? = null
        var preview: TextureRegistry.SurfaceProducer? = null
        /** The phone's H.264 encoder and the Surface the camera draws into for it. */
        var encoder: MediaCodec? = null
        var encoderInput: Surface? = null
        /** The encoder's SPS and PPS, put before each keyframe (a peer joining late, or
         *  one that lost the first packets, can then decode). */
        var config: ByteBuffer? = null
        var joined: ByteBuffer? = null
        var stopped = false
    }
    private var capture: Capture? = null

    /** A decoder drawn into a texture. */
    private class Sink(val id: String, val producer: TextureRegistry.SurfaceProducer) {
        var width = 0
        var height = 0
        var window = 0L
    }
    private val sinks = HashMap<String, Sink>()

    // ---- natives (android_video.cpp) -------------------------------------------------

    @JvmStatic external fun captureFrame(input: String, image: Image, rotation: Int)
    @JvmStatic external fun capturePacket(input: String, buffer: ByteBuffer, size: Int, offset: Int,
                                          keyframe: Boolean, ptsUs: Long, rotation: Int)
    @JvmStatic external fun attach(sink: String, surface: Surface, width: Int, height: Int): Long
    @JvmStatic external fun detach(sink: String, window: Long)
    @JvmStatic external fun addCamera(id: String)
    @JvmStatic external fun setDefaultCamera(id: String)

    /** The screen turned (the phone held sideways): the frames' turn and our preview
     *  follow it (they kept the turn the camera started with, 2026-12-14). Main thread:
     *  MainActivity's configuration change, and the display listener for a turn the
     *  activity does not see. */
    fun screenTurned() {
        val c = capture ?: return
        if (c.stopped) return
        val r = frameRotation(c.lens.sensor, c.lens.front)
        if (c.nextRotation >= 0) c.nextRotation = r else c.rotation = r
        sayPreview(c)
    }

    private val screenWatch = object : DisplayManager.DisplayListener {
        override fun onDisplayAdded(id: Int) {}
        override fun onDisplayRemoved(id: Int) {}
        override fun onDisplayChanged(id: Int) {
            if (id == Display.DEFAULT_DISPLAY) screenTurned()
        }
    }

    fun attach(context: Context, engine: FlutterEngine) {
        app = context.applicationContext
        textures = engine.renderer
        app.getSystemService(DisplayManager::class.java).registerDisplayListener(screenWatch, main)
        channel = MethodChannel(engine.dartExecutor.binaryMessenger, "copper/video").apply {
            setMethodCallHandler { call, result ->
                try {
                    when (call.method) {
                        "init" -> { init(); result.success(null) }
                        "cameras" -> result.success(cameras())
                        "ask" -> ask(result)
                        "flip" -> result.success(flip())
                        "sink" -> result.success(sink(call.argument<String>("id")!!,
                            call.argument<Number>("width")!!.toInt(), call.argument<Number>("height")!!.toInt()))
                        "unsink" -> { unsink(call.argument<String>("id")!!); result.success(null) }
                        "reset" -> { for (id in sinks.keys.toList()) unsink(id); result.success(null) }
                        else -> result.notImplemented()
                    }
                } catch (e: Exception) {
                    Log.e(TAG, "${call.method}: $e")
                    result.error("video", e.message, null)
                }
            }
        }
    }

    private val manager get() = app.getSystemService(CameraManager::class.java)

    /** The cameras a call can use: the back-compatible ones, front first. */
    private fun cameraIds(): List<Pair<String, Boolean>> = try {
        manager.cameraIdList.mapNotNull { id ->
            val cc = manager.getCameraCharacteristics(id)
            val caps = cc.get(CameraCharacteristics.REQUEST_AVAILABLE_CAPABILITIES) ?: intArrayOf()
            if (CameraCharacteristics.REQUEST_AVAILABLE_CAPABILITIES_BACKWARD_COMPATIBLE !in caps) return@mapNotNull null
            val facing = cc.get(CameraCharacteristics.LENS_FACING)
            if (facing == CameraCharacteristics.LENS_FACING_EXTERNAL) return@mapNotNull null
            id to (facing == CameraCharacteristics.LENS_FACING_FRONT)
        }.sortedBy { !it.second }
    } catch (e: Exception) {
        Log.e(TAG, "cameras: $e")
        emptyList()
    }

    private fun cameras() = cameraIds().map { mapOf("id" to it.first, "front" to it.second) }

    /** Tell libjami the cameras (it asks [cameraInfo] for each), the front one by default. */
    private fun init() {
        if (added) return
        val ids = cameraIds()
        if (ids.isEmpty()) return
        added = true
        for ((id, _) in ids) addCamera(id)
        setDefaultCamera(ids.first().first)
    }

    private fun ask(result: MethodChannel.Result) {
        if (app.checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
            return result.success(true)
        }
        val a: Activity = Notify.activity ?: return result.success(false)
        asking?.success(false)
        asking = result
        a.requestPermissions(arrayOf(Manifest.permission.CAMERA), ASK_CAMERA)
    }

    /** MainActivity's permission answer. */
    fun answered(code: Int, results: IntArray) {
        if (code != ASK_CAMERA) return
        asking?.success(results.firstOrNull() == PackageManager.PERMISSION_GRANTED)
        asking = null
    }

    // ---- libjami asks (its threads) --------------------------------------------------

    /** `[width, height, frames per second]`: the largest landscape size up to 1280×720.
     *  The phone's own encoder compresses it ([encoder]); libjami's x264 took about 120 ms
     *  a picture at this size, 8 pictures a second (2026-12-14). */
    @JvmStatic
    fun cameraInfo(id: String): IntArray {
        try {
            val cc = manager.getCameraCharacteristics(id)
            val map = cc.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP) ?: return intArrayOf()
            val sizes = map.getOutputSizes(ImageFormat.YUV_420_888) ?: return intArrayOf()
            val size = sizes.filter { it.width >= it.height && it.width <= 1280 && it.height <= 720 }
                .maxByOrNull { it.width * it.height } ?: sizes.minBy { it.width * it.height }
            val min = map.getOutputMinFrameDuration(ImageFormat.YUV_420_888, size)
            val fps = if (min > 0) minOf(30, (1_000_000_000L / min).toInt()) else 30
            val sensor = cc.get(CameraCharacteristics.SENSOR_ORIENTATION) ?: 0
            val front = cc.get(CameraCharacteristics.LENS_FACING) == CameraCharacteristics.LENS_FACING_FRONT
            synchronized(params) { params[id] = Params(id, size.width, size.height, fps, sensor, front) }
            return intArrayOf(size.width, size.height, fps)
        } catch (e: Exception) {
            Log.e(TAG, "cameraInfo $id: $e")
            return intArrayOf()
        }
    }

    private fun displayDegrees(): Int {
        val d = app.getSystemService(DisplayManager::class.java).getDisplay(Display.DEFAULT_DISPLAY)
        return when (d?.rotation) {
            Surface.ROTATION_90 -> 90
            Surface.ROTATION_180 -> 180
            Surface.ROTATION_270 -> 270
            else -> 0
        }
    }

    /**
     * The turn libjami gives each frame so the peer sees it upright (as Jami for Android
     * computes it).
     */
    private fun frameRotation(sensor: Int, front: Boolean): Int {
        val screen = displayDegrees()
        val r = if (front) (sensor + screen + 360) % 360 else (sensor - screen + 360) % 360
        return (360 - r) % 360
    }

    /** libjami picked a size; returns the frames' rotation. */
    @JvmStatic
    fun setParameters(id: String, width: Int, height: Int, rate: Int): Int {
        val p = synchronized(params) { params[id] } ?: return 0
        p.rotation = frameRotation(p.sensor, p.front)
        return p.rotation
    }

    @JvmStatic
    fun startCapture(id: String) {
        val p = synchronized(params) { params[id] }
            ?: run { cameraInfo(id); synchronized(params) { params[id] } }
            ?: return
        // A new call: libjami's bitrate of the last one does not hold (it says the new one).
        p.bitrate = 0
        main.post {
            capture?.let { stop(it) }
            val c = Capture(p)
            c.rotation = frameRotation(p.sensor, p.front)
            capture = c
            // Our own picture: the camera's buffers as they come; Dart turns them upright.
            c.preview = textures.createSurfaceProducer().apply { setSize(p.width, p.height) }
            camHandler.post { open(c) }
        }
    }

    /** libjami: the peer needs a keyframe (it joined, or lost packets). */
    @JvmStatic
    fun requestKeyFrame(id: String) {
        val c = capture ?: return
        if (c.p.id != id) return
        try {
            c.encoder?.setParameters(Bundle().apply { putInt(MediaCodec.PARAMETER_KEY_REQUEST_SYNC_FRAME, 0) })
        } catch (e: IllegalStateException) {
            Log.w(TAG, "keyframe $id: $e")
        }
    }

    /** libjami's bandwidth estimate changed: kbit/s for the encoder. */
    @JvmStatic
    fun setBitrate(id: String, kbps: Int) {
        val p = synchronized(params) { params[id] } ?: return
        p.bitrate = kbps
        val c = capture ?: return
        if (c.p !== p) return
        try {
            c.encoder?.setParameters(Bundle().apply { putInt(MediaCodec.PARAMETER_KEY_VIDEO_BITRATE, kbps * 1000) })
        } catch (e: IllegalStateException) {
            Log.w(TAG, "bitrate $id: $e")
        }
    }

    @JvmStatic
    fun stopCapture(id: String) {
        main.post {
            val c = capture ?: return@post
            if (c.p.id == id) stop(c)
        }
    }

    // ---- the camera (its own thread) -------------------------------------------------

    @SuppressLint("MissingPermission")
    private fun open(c: Capture) {
        if (c.stopped) return
        if (app.checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
            Log.w(TAG, "no camera permission")
            return
        }
        val input = "camera://${c.p.id}"
        if (!encoder(c, input)) frames(c, input)
        openLens(c)
    }

    /** The turn of the picture taken at [us] (µs, the camera's own clock: [encoded] packets
     *  carry the encoder's, which is the monotonic clock where the camera counts boot time,
     *  as on this phone, 2026-12-14). */
    private fun rotationAt(c: Capture, us: Long, encoded: Boolean): Int {
        val next = c.nextRotation
        if (next < 0) return c.rotation
        val at = if (encoded && c.lens.realtime)
            us + (SystemClock.elapsedRealtimeNanos() - System.nanoTime()) / 1000 else us
        val late = c.nextSince > 0 && SystemClock.elapsedRealtime() - c.nextSince > 500
        if (at >= c.nextFrom || late) {
            c.rotation = next
            c.nextRotation = -1
        }
        return c.rotation
    }

    /** Opens [Capture.lens] into the capture's encoder (or frames) and preview. Camera thread. */
    @SuppressLint("MissingPermission")
    private fun openLens(c: Capture) {
        val lens = c.lens
        try {
            manager.openCamera(lens.id, object : CameraDevice.StateCallback() {
                override fun onOpened(device: CameraDevice) {
                    if (c.stopped || c.lens !== lens) return device.close()
                    c.device = device
                    session(c)
                }
                override fun onDisconnected(device: CameraDevice) { device.close() }
                override fun onError(device: CameraDevice, error: Int) {
                    Log.e(TAG, "camera ${lens.id}: error $error")
                    device.close()
                }
            }, camHandler)
        } catch (e: Exception) {
            Log.e(TAG, "open ${lens.id}: $e")
        }
    }

    /**
     * Flip: the other camera films into the same encoder, libjami's input does not change.
     * False when it cannot give the size libjami chose (Dart then asks libjami to switch).
     * Main thread.
     */
    private fun flip(): Boolean {
        val c = capture ?: return false
        if (c.stopped) return false
        val (id, front) = cameraIds().firstOrNull { it.second != c.lens.front } ?: return false
        val cc = manager.getCameraCharacteristics(id)
        val map = cc.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP) ?: return false
        val sizes = if (c.encoderInput != null) map.getOutputSizes(MediaCodec::class.java)
                    else map.getOutputSizes(ImageFormat.YUV_420_888)
        if (sizes?.any { it.width == c.p.width && it.height == c.p.height } != true) return false
        val lens = Lens(id, cc.get(CameraCharacteristics.SENSOR_ORIENTATION) ?: 0, front,
            cc.get(CameraCharacteristics.SENSOR_INFO_TIMESTAMP_SOURCE) ==
                CameraCharacteristics.SENSOR_INFO_TIMESTAMP_SOURCE_REALTIME)
        sayPreview(c, switching = true)
        camHandler.post {
            if (c.stopped) return@post
            try { c.session?.close() } catch (_: Exception) {}
            try { c.device?.close() } catch (_: Exception) {}
            c.session = null
            c.device = null
            c.lens = lens
            c.nextFrom = Long.MAX_VALUE
            c.nextSince = 0
            c.nextRotation = frameRotation(lens.sensor, lens.front)
            openLens(c)
        }
        return true
    }

    /**
     * The phone's own H.264 encoder, as Jami for Android does it: the camera draws into its
     * input Surface and each packet goes to libjami ready made (libjami sends it as it is).
     * False when the phone has none that takes this size.
     */
    private fun encoder(c: Capture, input: String): Boolean {
        val p = c.p
        val bitrate = (if (p.bitrate > 0) p.bitrate else 1200) * 1000
        val format = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, p.width, p.height).apply {
            setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface)
            setInteger(MediaFormat.KEY_BIT_RATE, bitrate)
            setInteger(MediaFormat.KEY_FRAME_RATE, p.fps)
            setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 5)
            // A still picture is sent again, so the peer's decoder keeps going.
            setLong(MediaFormat.KEY_REPEAT_PREVIOUS_FRAME_AFTER, 1_000_000L / p.fps)
        }
        val name = MediaCodecList(MediaCodecList.REGULAR_CODECS).findEncoderForFormat(format) ?: run {
            Log.w(TAG, "no H.264 encoder for ${p.width}x${p.height}: x264")
            return false
        }
        var codec: MediaCodec? = null
        try {
            codec = MediaCodec.createByCodecName(name)
            codec.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
            val surface = codec.createInputSurface()
            codec.setCallback(object : MediaCodec.Callback() {
                override fun onInputBufferAvailable(codec: MediaCodec, index: Int) {}
                override fun onOutputBufferAvailable(codec: MediaCodec, index: Int, info: MediaCodec.BufferInfo) {
                    try {
                        val buffer = codec.getOutputBuffer(index) ?: return
                        if (c.stopped || info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0) return
                        if (info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG != 0) {
                            buffer.position(info.offset).limit(info.offset + info.size)
                            c.config = ByteBuffer.allocateDirect(info.size).put(buffer).also { it.flip() }
                            return
                        }
                        val key = info.flags and MediaCodec.BUFFER_FLAG_KEY_FRAME != 0
                        val config = c.config
                        if (key && config != null) {
                            val need = config.remaining() + info.size
                            val j = c.joined?.takeIf { it.capacity() >= need } ?: ByteBuffer.allocateDirect(need)
                            j.clear()
                            j.put(config.duplicate())
                            buffer.position(info.offset).limit(info.offset + info.size)
                            j.put(buffer)
                            j.flip()
                            c.joined = j
                            capturePacket(input, j, need, 0, true, info.presentationTimeUs, rotationAt(c, info.presentationTimeUs, true))
                        } else {
                            capturePacket(input, buffer, info.size, info.offset, key, info.presentationTimeUs,
                                rotationAt(c, info.presentationTimeUs, true))
                        }
                    } catch (e: IllegalStateException) {
                        Log.e(TAG, "encoder ${p.id}: $e")
                    } finally {
                        try { codec.releaseOutputBuffer(index, false) } catch (_: IllegalStateException) {}
                    }
                }
                override fun onError(codec: MediaCodec, e: MediaCodec.CodecException) {
                    Log.e(TAG, "encoder ${p.id}: $e")
                }
                override fun onOutputFormatChanged(codec: MediaCodec, format: MediaFormat) {}
            }, camHandler)
            codec.start()
            c.encoder = codec
            c.encoderInput = surface
            Log.i(TAG, "camera ${p.id}: ${p.width}x${p.height} encoded by $name")
            return true
        } catch (e: Exception) {
            Log.e(TAG, "encoder $name: $e")
            try { codec?.release() } catch (_: Exception) {}
            return false
        }
    }

    /** No encoder: the camera's pictures go to libjami, which encodes them (x264). */
    private fun frames(c: Capture, input: String) {
        val p = c.p
        val reader = ImageReader.newInstance(p.width, p.height, ImageFormat.YUV_420_888, 3)
        c.reader = reader
        reader.setOnImageAvailableListener({ r ->
            val image = try { r.acquireLatestImage() } catch (e: IllegalStateException) { null }
            if (image != null) {
                if (!c.stopped) captureFrame(input, image, rotationAt(c, image.timestamp / 1000, false))
                image.close()
            }
        }, camHandler)
    }

    @Suppress("DEPRECATION")
    private fun session(c: Capture) {
        val device = c.device ?: return
        val out = c.encoderInput ?: c.reader?.surface ?: return
        val preview = c.preview?.surface
        val targets = listOfNotNull(out, preview)
        try {
            device.createCaptureSession(targets, object : CameraCaptureSession.StateCallback() {
                override fun onConfigured(session: CameraCaptureSession) {
                    if (c.stopped) return session.close()
                    c.session = session
                    val req = device.createCaptureRequest(CameraDevice.TEMPLATE_RECORD).apply {
                        for (t in targets) addTarget(t)
                        fpsRange(c.lens.id, c.p.fps)?.let { set(CaptureRequest.CONTROL_AE_TARGET_FPS_RANGE, it) }
                    }
                    // Our preview's turn and mirror change once this camera's pictures show:
                    // told at once, they applied to the last picture of the one before Flip
                    // (it showed mirrored a moment, 2026-12-14). Flip hides the preview
                    // until then.
                    var first = true
                    session.setRepeatingRequest(req.build(), object : CameraCaptureSession.CaptureCallback() {
                        override fun onCaptureCompleted(s: CameraCaptureSession, r: CaptureRequest, result: TotalCaptureResult) {
                            if (!first) return
                            first = false
                            // This camera's pictures from this one on carry its turn.
                            result.get(CaptureResult.SENSOR_TIMESTAMP)?.let { c.nextFrom = it / 1000 }
                            c.nextSince = SystemClock.elapsedRealtime()
                            main.postDelayed({ if (!c.stopped && c.session === session) sayPreview(c) }, 150)
                        }
                    }, camHandler)
                    // After a Flip, the peer's decoder starts clean on the new camera.
                    try {
                        c.encoder?.setParameters(Bundle().apply { putInt(MediaCodec.PARAMETER_KEY_REQUEST_SYNC_FRAME, 0) })
                    } catch (_: IllegalStateException) {}
                }
                override fun onConfigureFailed(session: CameraCaptureSession) {
                    Log.e(TAG, "camera ${c.p.id}: session failed")
                }
            }, camHandler)
        } catch (e: Exception) {
            Log.e(TAG, "session ${c.p.id}: $e")
        }
    }

    /** The range closest to the camera's rate, at most 30 frames a second. */
    private fun fpsRange(id: String, fps: Int): Range<Int>? {
        val ranges = manager.getCameraCharacteristics(id)
            .get(CameraCharacteristics.CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES) ?: return null
        return ranges.filter { it.upper <= 30 }
            .minWithOrNull(compareBy<Range<Int>> { kotlin.math.abs(it.upper - fps) }.thenBy { -it.lower })
    }

    /** Main thread. */
    private fun stop(c: Capture) {
        c.stopped = true
        if (capture === c) capture = null
        val preview = c.preview
        c.preview = null
        camHandler.post {
            try { c.session?.close() } catch (_: Exception) {}
            try { c.device?.close() } catch (_: Exception) {}
            try { c.reader?.close() } catch (_: Exception) {}
            try { c.encoder?.stop() } catch (_: Exception) {}
            try { c.encoder?.release() } catch (_: Exception) {}
            try { c.encoderInput?.release() } catch (_: Exception) {}
            main.post { preview?.release() }
        }
        channel?.invokeMethod("preview", null)
    }

    /** Tell Dart how to show our picture. Main thread. */
    private fun sayPreview(c: Capture, switching: Boolean = false) {
        val producer = c.preview ?: return
        val p = c.p
        val lens = c.lens
        val screen = displayDegrees()
        // How far the camera's buffers are turned from upright, clockwise.
        val turn = if (lens.front) (lens.sensor + screen) % 360 else (lens.sensor - screen + 360) % 360
        val handled = producer.handlesCropAndRotation()
        val sideways = turn % 180 != 0
        channel?.invokeMethod("preview", mapOf(
            "texture" to producer.id(),
            // A SurfaceTexture applies the camera's turn (and the front camera's mirror)
            // itself: its picture is upright, sideways buffers swap sides.
            "width" to if (handled && sideways) p.height else p.width,
            "height" to if (handled && sideways) p.width else p.height,
            "turns" to if (handled) 0 else turn / 90,
            "mirror" to (!handled && lens.front),
            "front" to lens.front,
            // Flip: the camera changes (Dart hides our picture until it is told again).
            "switching" to switching,
        ))
    }

    // ---- decoders into textures (main thread) -----------------------------------------

    /** The screen stays on while the other side's video shows (it locked during a video
     *  call, and the camera stopped with it, 2026-12-14). */
    private fun keepAwake() {
        val w = Notify.activity?.window ?: return
        if (sinks.isEmpty()) w.clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        else w.addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    private fun sink(id: String, width: Int, height: Int): Long? {
        val s = sinks[id] ?: Sink(id, textures.createSurfaceProducer()).also { s ->
            sinks[id] = s
            keepAwake()
            s.producer.setCallback(object : TextureRegistry.SurfaceProducer.Callback {
                // The app went to the background and came back: a new Surface.
                override fun onSurfaceAvailable() { connect(s) }
                override fun onSurfaceCleanup() { disconnect(s) }
            })
        }
        Log.i(TAG, "sink $id: ${width}x$height (was ${s.width}x${s.height}, window ${s.window != 0L})")
        if (s.width == width && s.height == height && s.window != 0L) return s.producer.id()
        s.width = width
        s.height = height
        disconnect(s)
        s.producer.setSize(width, height)
        connect(s)
        return if (s.window != 0L) s.producer.id() else null.also { unsink(id) }
    }

    private fun connect(s: Sink) {
        if (s.window != 0L) return
        s.window = attach(s.id, s.producer.surface, s.width, s.height)
        if (s.window == 0L) Log.w(TAG, "no sink ${s.id}")
    }

    private fun disconnect(s: Sink) {
        if (s.window == 0L) return
        detach(s.id, s.window)
        s.window = 0L
    }

    private fun unsink(id: String) {
        val s = sinks.remove(id) ?: return
        disconnect(s)
        s.producer.release()
        keepAwake()
    }
}
