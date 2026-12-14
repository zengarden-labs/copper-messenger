# Video.kt is called from native code (crates/copper-jami/shim/android_video.cpp: its static
# methods, and its natives registered by name in JNI_OnLoad); the shrinker cannot see that.
-keep class io.github.zengardenlabs.copper.Video {
    public static *** cameraInfo(...);
    public static *** setParameters(...);
    public static *** startCapture(...);
    public static *** stopCapture(...);
    public static *** requestKeyFrame(...);
    public static *** setBitrate(...);
    native <methods>;
}
