// Video on Android (the Flutter app, mobile/): libjami leaves the camera to the app
// ("managed by the client"). It asks for a camera's sizes (GetCameraInfo), says which one
// to use (SetParameters) and when (StartCapture, StopCapture); the app's camera hands each
// frame back (captureFrame). Decoded video is drawn straight into an Android Surface (a
// Flutter texture's): libjami scales each frame into the window's buffer.
//
// The Kotlin side is io.github.zengardenlabs.copper.Video (Video.kt). Its natives are
// registered in JNI_OnLoad (exported by the Rust library, which forwards here), since a
// Rust cdylib exports only Rust's own symbols. Adapted from Jami for Android's
// daemon/bin/jni/videomanager.i (GPL-3.0, Savoir-faire Linux).
#include <jami.h>
#include <videomanager_interface.h>

#include <android/log.h>
#include <android/native_window.h>
#include <android/native_window_jni.h>
#include <jni.h>

#include <algorithm>
#include <map>
#include <memory>
#include <mutex>
#include <string>
#include <vector>

extern "C" {
#include <libavcodec/jni.h>
#include <libavcodec/packet.h>
#include <libavutil/display.h>
#include <libavutil/frame.h>
#include <libavutil/pixfmt.h>
}

static constexpr char TAG[] = "copper-video";
static JavaVM *g_vm = nullptr;
static jclass g_video = nullptr;  // global ref to Video
static jmethodID g_camera_info, g_set_parameters, g_start_capture, g_stop_capture;
static jmethodID g_request_key_frame, g_set_bitrate;  // the phone's encoder (optional)

// ---- Calling Kotlin from libjami's threads --------------------------------------

struct Env {
    JNIEnv *env = nullptr;
    bool attached = false;
    Env() {
        if (!g_vm) return;
        if (g_vm->GetEnv((void **)&env, JNI_VERSION_1_6) == JNI_EDETACHED) {
            if (g_vm->AttachCurrentThread(&env, nullptr) != 0) env = nullptr;
            else attached = true;
        }
    }
    ~Env() {
        if (env && env->ExceptionCheck()) {
            env->ExceptionDescribe();
            env->ExceptionClear();
        }
        if (attached) g_vm->DetachCurrentThread();
    }
    jstring str(const std::string &s) { return env->NewStringUTF(s.c_str()); }
};

// "camera://1" or "1": the camera's id.
static std::string bare(const std::string &id) {
    const std::string p = "camera://";
    return id.rfind(p, 0) == 0 ? id.substr(p.size()) : id;
}

// ---- Frames from the camera ------------------------------------------------------

static int rotAngle = 0;
static AVBufferRef *rotMatrix = nullptr;

static void setRotation(int angle) {
    if (angle == rotAngle) return;
    AVBufferRef *b = angle == 0 ? nullptr : av_buffer_alloc(sizeof(int32_t) * 9);
    if (b) av_display_rotation_set(reinterpret_cast<int32_t *>(b->data), angle);
    std::swap(rotMatrix, b);
    rotAngle = angle;
    av_buffer_unref(&b);
}

// An android.media.Image (YUV_420_888) of input `inputId` ("camera://<id>"), turned
// `rotation` degrees for whoever shows it. The caller closes the image after: libjami
// encodes it before publishFrame returns.
static void captureFrame(JNIEnv *env, jclass, jstring inputId, jobject image, jint rotation) {
    static jclass imageClass = (jclass)env->NewGlobalRef(env->GetObjectClass(image));
    static jmethodID getWidth = env->GetMethodID(imageClass, "getWidth", "()I");
    static jmethodID getHeight = env->GetMethodID(imageClass, "getHeight", "()I");
    static jmethodID getPlanes = env->GetMethodID(imageClass, "getPlanes", "()[Landroid/media/Image$Plane;");
    const char *chars = env->GetStringUTFChars(inputId, nullptr);
    if (!chars) return;
    std::string input(chars);
    env->ReleaseStringUTFChars(inputId, chars);
    try {
        auto frame = libjami::getNewFrame(input);
        if (!frame) return;
        AVFrame *f = frame->pointer();
        f->width = env->CallIntMethod(image, getWidth);
        f->height = env->CallIntMethod(image, getHeight);
        auto planes = (jobjectArray)env->CallObjectMethod(image, getPlanes);
        jobject y = env->GetObjectArrayElement(planes, 0);
        jobject u = env->GetObjectArrayElement(planes, 1);
        jobject v = env->GetObjectArrayElement(planes, 2);
        static jclass planeClass = (jclass)env->NewGlobalRef(env->GetObjectClass(y));
        static jmethodID getBuffer = env->GetMethodID(planeClass, "getBuffer", "()Ljava/nio/ByteBuffer;");
        static jmethodID getRowStride = env->GetMethodID(planeClass, "getRowStride", "()I");
        static jmethodID getPixelStride = env->GetMethodID(planeClass, "getPixelStride", "()I");
        auto data = [&](jobject p) { return (uint8_t *)env->GetDirectBufferAddress(env->CallObjectMethod(p, getBuffer)); };
        uint8_t *yd = data(y), *ud = data(u), *vd = data(v);
        int ys = env->CallIntMethod(y, getRowStride), uvs = env->CallIntMethod(u, getRowStride);
        int px = env->CallIntMethod(u, getPixelStride);
        f->data[0] = yd;
        f->linesize[0] = ys;
        if (px == 1) {
            f->format = AV_PIX_FMT_YUV420P;
            f->data[1] = ud;
            f->linesize[1] = uvs;
            f->data[2] = vd;
            f->linesize[2] = uvs;
        } else {
            // Interleaved chroma: NV12 (U first) or NV21 (V first).
            f->format = ud < vd ? AV_PIX_FMT_NV12 : AV_PIX_FMT_NV21;
            f->data[1] = ud < vd ? ud : vd;
            f->linesize[1] = uvs;
        }
        setRotation(rotation);
        if (rotMatrix) av_frame_new_side_data_from_buf(f, AV_FRAME_DATA_DISPLAYMATRIX, av_buffer_ref(rotMatrix));
        libjami::publishFrame(input);
    } catch (const std::exception &e) {
        __android_log_print(ANDROID_LOG_ERROR, TAG, "frame: %s", e.what());
    }
}

// A packet from the phone's H.264 encoder (MediaCodec), `size` bytes at `offset` of a
// direct buffer, stamped in microseconds: libjami sends it as it is (Jami for Android's
// captureVideoPacket). The buffer goes back to the encoder after: libjami has sent the
// packet before publishFrame returns.
static void capturePacket(JNIEnv *env, jclass, jstring inputId, jobject buffer, jint size, jint offset,
                          jboolean keyframe, jlong pts, jint rotation) {
    const char *chars = env->GetStringUTFChars(inputId, nullptr);
    if (!chars) return;
    std::string input(chars);
    env->ReleaseStringUTFChars(inputId, chars);
    auto *data = (uint8_t *)env->GetDirectBufferAddress(buffer);
    if (!data || size <= 0) return;
    try {
        auto frame = libjami::getNewFrame(input);
        if (!frame) return;
        auto packet = libjami::PacketBuffer(av_packet_alloc());
        if (!packet) return;
        if (keyframe) packet->flags = AV_PKT_FLAG_KEY;
        setRotation(rotation);
        if (rotMatrix) {
            auto *side = av_packet_new_side_data(packet.get(), AV_PKT_DATA_DISPLAYMATRIX, rotMatrix->size);
            if (side) std::copy_n(rotMatrix->data, rotMatrix->size, side);
        }
        packet->data = data + offset;
        packet->size = size;
        packet->pts = pts;
        frame->setPacket(std::move(packet));
        libjami::publishFrame(input);
    } catch (const std::exception &e) {
        __android_log_print(ANDROID_LOG_ERROR, TAG, "packet: %s", e.what());
    }
}

// ---- Decoded video into a Surface -------------------------------------------------

static std::mutex g_windows_lock;
static std::map<ANativeWindow *, libjami::FrameBuffer> g_windows;

static void keep(ANativeWindow *w, libjami::FrameBuffer frame) {
    std::lock_guard<std::mutex> l(g_windows_lock);
    auto it = g_windows.find(w);
    if (it != g_windows.end()) it->second = std::move(frame);
}

// libjami asks for a frame to scale into: the window's next buffer.
static libjami::FrameBuffer pull(ANativeWindow *w) {
    libjami::FrameBuffer frame;
    {
        std::lock_guard<std::mutex> l(g_windows_lock);
        auto it = g_windows.find(w);
        if (it == g_windows.end()) return {};
        frame = std::move(it->second);
    }
    if (!frame) return {};
    ANativeWindow_Buffer b;
    if (ANativeWindow_lock(w, &b, nullptr) != 0) {
        keep(w, std::move(frame));
        return {};
    }
    frame->format = AV_PIX_FMT_RGBA;
    frame->width = b.width;
    frame->height = b.height;
    frame->data[0] = (uint8_t *)b.bits;
    frame->linesize[0] = b.stride * 4;
    return frame;
}

static void push(ANativeWindow *w, libjami::FrameBuffer frame) {
    ANativeWindow_unlockAndPost(w);
    keep(w, std::move(frame));
}

// Draw sink `sinkId` into `surface`, `width`×`height`; returns the window to detach later
// (0 if libjami has no such sink).
static jlong attach(JNIEnv *env, jclass, jstring sinkId, jobject surface, jint width, jint height) {
    const char *chars = env->GetStringUTFChars(sinkId, nullptr);
    if (!chars) return 0;
    std::string sink(chars);
    env->ReleaseStringUTFChars(sinkId, chars);
    ANativeWindow *w = ANativeWindow_fromSurface(env, surface);
    if (!w) return 0;
    ANativeWindow_setBuffersGeometry(w, width, height, WINDOW_FORMAT_RGBX_8888);
    {
        std::lock_guard<std::mutex> l(g_windows_lock);
        g_windows[w] = libjami::FrameBuffer(av_frame_alloc());
    }
    libjami::SinkTarget t;
    t.pull = [w] { return pull(w); };
    t.push = [w](libjami::FrameBuffer f) { push(w, std::move(f)); };
    if (!libjami::registerSinkTarget(sink, std::move(t))) {
        std::lock_guard<std::mutex> l(g_windows_lock);
        g_windows.erase(w);
        ANativeWindow_release(w);
        return 0;
    }
    return (jlong)(intptr_t)w;
}

static void detach(JNIEnv *env, jclass, jstring sinkId, jlong window) {
    const char *chars = env->GetStringUTFChars(sinkId, nullptr);
    if (chars) {
        libjami::registerSinkTarget(chars, {});
        env->ReleaseStringUTFChars(sinkId, chars);
    }
    auto *w = (ANativeWindow *)(intptr_t)window;
    if (!w) return;
    {
        std::lock_guard<std::mutex> l(g_windows_lock);
        g_windows.erase(w);
    }
    ANativeWindow_release(w);
}

// ---- The cameras -------------------------------------------------------------------

static void addCamera(JNIEnv *env, jclass, jstring id) {
    const char *chars = env->GetStringUTFChars(id, nullptr);
    if (!chars) return;
    libjami::addVideoDevice(chars, {});
    env->ReleaseStringUTFChars(id, chars);
}

static void setDefaultCamera(JNIEnv *env, jclass, jstring id) {
    const char *chars = env->GetStringUTFChars(id, nullptr);
    if (!chars) return;
    libjami::setDefaultDevice(chars);
    env->ReleaseStringUTFChars(id, chars);
}

// libjami's signals, answered by Video.kt.
extern "C" void copper_android_video_handlers(
    std::map<std::string, std::shared_ptr<libjami::CallbackWrapperBase>> &h) {
    using namespace libjami;
    h.insert(exportable_callback<VideoSignal::GetCameraInfo>(
        [](const std::string &device, std::vector<int> *formats, std::vector<unsigned> *sizes,
           std::vector<unsigned> *rates) {
            Env e;
            if (!e.env || !g_video) return;
            // [width, height, frames per second]
            auto a = (jintArray)e.env->CallStaticObjectMethod(g_video, g_camera_info, e.str(bare(device)));
            if (!a || e.env->GetArrayLength(a) < 3) return;
            jint v[3];
            e.env->GetIntArrayRegion(a, 0, 3, v);
            if (sizes) {
                sizes->push_back(v[0]);
                sizes->push_back(v[1]);
            }
            if (rates) rates->push_back(v[2]);
            if (formats) formats->push_back(842094169);  // libjami's YUV420; frames say their own
        }));
    h.insert(exportable_callback<VideoSignal::SetParameters>(
        [](const std::string &device, int, int width, int height, int rate) {
            // Each frame carries its own turn (captureFrame). Not setDeviceOrientation
            // here: libjami calls this holding its device monitor's lock, which that
            // takes again (it hung the app at start, 2026-12-14).
            Env e;
            if (e.env && g_video)
                e.env->CallStaticIntMethod(g_video, g_set_parameters, e.str(bare(device)), width, height, rate);
        }));
    h.insert(exportable_callback<VideoSignal::StartCapture>([](const std::string &device) {
        Env e;
        if (e.env && g_video) e.env->CallStaticVoidMethod(g_video, g_start_capture, e.str(bare(device)));
    }));
    h.insert(exportable_callback<VideoSignal::RequestKeyFrame>([](const std::string &device) {
        Env e;
        if (e.env && g_video && g_request_key_frame)
            e.env->CallStaticVoidMethod(g_video, g_request_key_frame, e.str(bare(device)));
    }));
    h.insert(exportable_callback<VideoSignal::SetBitrate>([](const std::string &device, int kbps) {
        Env e;
        if (e.env && g_video && g_set_bitrate)
            e.env->CallStaticVoidMethod(g_video, g_set_bitrate, e.str(bare(device)), kbps);
    }));
    h.insert(exportable_callback<VideoSignal::StopCapture>([](const std::string &device) {
        Env e;
        if (e.env && g_video) e.env->CallStaticVoidMethod(g_video, g_stop_capture, e.str(bare(device)));
    }));
}

// Called from the Rust library's JNI_OnLoad (Kotlin's System.loadLibrary), on a thread
// that can see the app's classes.
extern "C" int copper_android_jni_onload(JavaVM *vm) {
    g_vm = vm;
    av_jni_set_java_vm(vm, nullptr);  // FFmpeg's MediaCodec decoders
    JNIEnv *env = nullptr;
    if (vm->GetEnv((void **)&env, JNI_VERSION_1_6) != JNI_OK) return JNI_VERSION_1_6;
    jclass c = env->FindClass("io/github/zengardenlabs/copper/Video");
    if (!c) {
        env->ExceptionClear();
        __android_log_print(ANDROID_LOG_WARN, TAG, "no Video class: no camera");
        return JNI_VERSION_1_6;
    }
    // Each lookup checked: a pending exception makes the next JNI call abort the app.
    auto method = [&](const char *name, const char *sig) {
        jmethodID m = env->GetStaticMethodID(c, name, sig);
        if (!m) {
            env->ExceptionClear();
            __android_log_print(ANDROID_LOG_ERROR, TAG, "no Video.%s: no camera", name);
        }
        return m;
    };
    g_camera_info = method("cameraInfo", "(Ljava/lang/String;)[I");
    g_set_parameters = method("setParameters", "(Ljava/lang/String;III)I");
    g_start_capture = method("startCapture", "(Ljava/lang/String;)V");
    g_stop_capture = method("stopCapture", "(Ljava/lang/String;)V");
    if (!g_camera_info || !g_set_parameters || !g_start_capture || !g_stop_capture) return JNI_VERSION_1_6;
    g_request_key_frame = method("requestKeyFrame", "(Ljava/lang/String;)V");
    g_set_bitrate = method("setBitrate", "(Ljava/lang/String;I)V");
    g_video = (jclass)env->NewGlobalRef(c);
    static const JNINativeMethod natives[] = {
        {"captureFrame", "(Ljava/lang/String;Landroid/media/Image;I)V", (void *)captureFrame},
        {"capturePacket", "(Ljava/lang/String;Ljava/nio/ByteBuffer;IIZJI)V", (void *)capturePacket},
        {"attach", "(Ljava/lang/String;Landroid/view/Surface;II)J", (void *)attach},
        {"detach", "(Ljava/lang/String;J)V", (void *)detach},
        {"addCamera", "(Ljava/lang/String;)V", (void *)addCamera},
        {"setDefaultCamera", "(Ljava/lang/String;)V", (void *)setDefaultCamera},
    };
    if (env->RegisterNatives(c, natives, sizeof natives / sizeof *natives) != 0) {
        env->ExceptionClear();
        __android_log_print(ANDROID_LOG_ERROR, TAG, "cannot register Video's natives");
    }
    if (env->ExceptionCheck()) env->ExceptionClear();
    return JNI_VERSION_1_6;
}
