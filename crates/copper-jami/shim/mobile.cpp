// What only a phone needs: on Android and iOS libjami asks the app where to keep its files
// (the GetAppDataPath signal: "files", "config", "cache") and for the device's name
// (GetDeviceName); with no answer its paths are empty and nothing is stored. Registered
// before init (the shim's own handlers replace only theirs). The same as the SwiftUI app's
// ios/app/Sources/JamiBridge/jami_bridge.cpp, for the Flutter app (mobile/).
#include <configurationmanager_interface.h>
#include <jami.h>

#include <map>
#include <memory>
#include <string>
#include <vector>

#ifdef __ANDROID__
// android_video.cpp: the camera and decoded video, answered by the app's Video.kt.
extern "C" void copper_android_video_handlers(
    std::map<std::string, std::shared_ptr<libjami::CallbackWrapperBase>> &h);
#else
// ios_video.cpp: the camera, run by the app's AppDelegate.swift.
extern "C" void copper_ios_video_handlers(
    std::map<std::string, std::shared_ptr<libjami::CallbackWrapperBase>> &h);
#endif

static std::string g_files, g_config, g_cache, g_device;

extern "C" void copper_mobile_paths(const char *files, const char *config, const char *cache,
                                  const char *device) {
    g_files = files;
    g_config = config;
    g_cache = cache;
    g_device = device;
    using namespace libjami;
    std::map<std::string, std::shared_ptr<CallbackWrapperBase>> h;
    h.insert(exportable_callback<ConfigurationSignal::GetAppDataPath>(
        [](const std::string &name, std::vector<std::string> *ret) {
            if (!ret) return;
            if (name == "files") ret->push_back(g_files);
            else if (name == "config") ret->push_back(g_config);
            else if (name == "cache") ret->push_back(g_cache);
        }));
    h.insert(exportable_callback<ConfigurationSignal::GetDeviceName>([](std::vector<std::string> *ret) {
        if (ret) ret->push_back(g_device);
    }));
#ifdef __ANDROID__
    copper_android_video_handlers(h);
#else
    copper_ios_video_handlers(h);
#endif
    registerSignalHandlers(h);
}
