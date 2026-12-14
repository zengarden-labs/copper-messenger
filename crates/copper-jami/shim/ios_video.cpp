// The iPhone's camera in calls (the Flutter app's iOS side, mobile/ios/Runner/
// AppDelegate.swift). On iOS libjami does not open cameras: the app adds one
// (addVideoDevice: its format, size and rate), libjami asks for it with StartCapture and
// StopCapture, and the app hands it each picture (getNewFrame, then publishFrame), as
// Jami's iOS app does. The other side's pictures come out of the shim's sinks
// (attachSink, copper_jami_sink_frame). Moved from the paused SwiftUI app
// (ios/app/Sources/JamiBridge/video.cpp).
#include <jami.h>
#include <videomanager_interface.h>

extern "C" {
#include <libavutil/display.h>
#include <libavutil/frame.h>
#include <libavutil/pixfmt.h>
}

#include <cstring>
#include <map>
#include <memory>
#include <string>
#include <vector>

typedef void (*copper_camera_cb)(const char *device, bool start, void *user);
static copper_camera_cb g_camera_cb = nullptr;
static void *g_camera_user = nullptr;

// The app's camera: called with start (true) or stop on libjami's threads. Set at launch.
extern "C" void copper_ios_camera(copper_camera_cb cb, void *user) {
    g_camera_cb = cb;
    g_camera_user = user;
}

// Registered with the folders' handlers, before libjami starts (mobile.cpp).
extern "C" void copper_ios_video_handlers(
    std::map<std::string, std::shared_ptr<libjami::CallbackWrapperBase>> &h) {
    using namespace libjami;
    h.insert(exportable_callback<VideoSignal::StartCapture>([](const std::string &device) {
        if (g_camera_cb) g_camera_cb(device.c_str(), true, g_camera_user);
    }));
    h.insert(exportable_callback<VideoSignal::StopCapture>([](const std::string &device) {
        if (g_camera_cb) g_camera_cb(device.c_str(), false, g_camera_user);
    }));
}

// The camera libjami may ask for, in BGRA pictures of width x height, and the default.
extern "C" void copper_ios_add_camera(const char *name, int width, int height, int rate) {
    std::vector<std::map<std::string, std::string>> info {{
        {"format", "BGRA"},
        {"width", std::to_string(width)},
        {"height", std::to_string(height)},
        {"rate", std::to_string(rate)},
    }};
    libjami::addVideoDevice(name, info);
    libjami::setDefaultDevice(name);
    // The iPhone's own H.264 encoder (VideoToolbox), as Jami's iOS app sets it: libjami's
    // x264 crashed encoding the camera's first pictures (cavlc_block_residual_internal,
    // 2026-12-14).
    libjami::setEncodingAccelerated(true);
    // Decoding stays in software: the app's sink takes BGRA frames, so each VideoToolbox
    // picture went back from the GPU and through swscale, and the other side's video
    // lagged (2026-12-14).
    libjami::setDecodingAccelerated(false);
}

// One BGRA picture of the camera (rows `stride` bytes apart), upright for a phone held
// upright, turned `rotation` degrees for whoever shows it (the phone held sideways); 0
// when libjami took it. libjami passes the turn on to the other side.
// `device` is StartCapture's name ("camera"); libjami keeps the input under its source,
// "camera://camera" (the bare name found nothing: the iPhone sent no video, 2026-12-14).
extern "C" int copper_ios_camera_frame(const char *device, const uint8_t *bgra, size_t stride, int width, int height,
                                       int rotation) {
    std::string input(device);
    if (input.rfind("camera://", 0) != 0) input = "camera://" + input;
    auto *frame = libjami::getNewFrame(input);
    if (!frame) {
        input = device;
        frame = libjami::getNewFrame(input);
    }
    if (!frame) return -1;
    // The frame points at the camera's picture, as Jami's iOS app does (VideoUtils.mm
    // configureFrame): libjami encodes it before publishFrame returns, while the app still
    // holds the picture locked. (reserve() and a copy crashed once the hardware encoder
    // was on: the reused frame's buffer was gone, 2026-12-14.)
    AVFrame *f = frame->pointer();
    if (!f) return -2;
    av_frame_unref(f);
    f->format = AV_PIX_FMT_BGRA;
    f->width = width;
    f->height = height;
    f->data[0] = const_cast<uint8_t *>(bgra);
    f->linesize[0] = (int) stride;
    if (rotation % 360 != 0) {
        if (auto *side = av_frame_new_side_data(f, AV_FRAME_DATA_DISPLAYMATRIX, sizeof(int32_t) * 9))
            av_display_rotation_set(reinterpret_cast<int32_t *>(side->data), rotation);
    }
    libjami::publishFrame(input);
    return 0;
}
