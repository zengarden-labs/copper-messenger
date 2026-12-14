// What the app's Swift calls (mobile/ios/Runner/AppDelegate.swift, `import copper_native`);
// Dart reaches the Rust library through flutter_rust_bridge.
#pragma once

// Calls' video (crates/copper-jami/shim/ios_video.cpp and jami_shim.cpp, inside
// libcopper_mobile.a): libjami asks for the camera (start) and lets it go (stop) on its
// threads, takes each BGRA picture, and gives the other side's pictures from a sink.
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
typedef void (*copper_camera_cb)(const char *device, bool start, void *user);
void copper_ios_camera(copper_camera_cb cb, void *user);
int copper_ios_camera_frame(const char *device, const uint8_t *bgra, size_t stride, int width, int height, int rotation);
// One libjami method as JSON ({"m":…,"a":[…]}); the answer is freed with copper_jami_free.
char *copper_jami_call(const char *request);
void copper_jami_free(char *s);
// The latest BGRA picture of a sink (attachSink) when newer than *serial: 1 copied, 0 none
// new, -1 `cap` too small (width and height say the size).
int copper_jami_sink_frame(const char *id, uint64_t *serial, uint8_t *dst, size_t cap, int *width, int *height);
int copper_jami_sink_frame_into(const char *id, uint64_t *serial, uint8_t *dst, size_t stride, int width, int height, int *fw, int *fh);
