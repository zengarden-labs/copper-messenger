import AVFoundation
import AudioToolbox
import BackgroundTasks
import CallKit
import Darwin.Mach
import MachO
import Flutter
import UIKit
import UserNotifications
import copper_native

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  let notify = Notify()
  let calls = Calls()
  let video = Video()
  let thermal = Thermal()

  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    notify.calls = calls
    notify.launch()
    video.launch()
    thermal.launch()
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
    notify.attach(engineBridge.applicationRegistrar.messenger())
    calls.attach(engineBridge.applicationRegistrar.messenger())
    if let r = engineBridge.pluginRegistry.registrar(forPlugin: "CopperVideo") {
      video.attach(r.messenger(), r.textures())
    }
  }
}

/// Notifications for the Dart side (lib/notify.dart), on the channel `copper/notify`, as
/// Android's Notify.kt: `ask`, `show`, `request`, `cancel`, `ready`; to Dart `open`,
/// `reply` and `wake`.
///
/// Copper has no push on iOS (that needs a paid developer account), so it notifies while
/// it runs: open, the half minute iOS gives after you leave it, and when iOS wakes it for
/// a background refresh (now and then, iOS decides when), where libjami reconnects and
/// fetches what came meanwhile.
final class Notify: NSObject, UNUserNotificationCenterDelegate {
  static let refresh = "copper.refresh"
  private var channel: FlutterMethodChannel?
  private var ready = false
  private var pending: String?
  private var grace: UIBackgroundTaskIdentifier = .invalid
  /// A call's notification (its buttons) goes to the calls' side.
  weak var calls: Calls?

  func launch() {
    let center = UNUserNotificationCenter.current()
    center.delegate = self
    let reply = UNTextInputNotificationAction(
      identifier: "reply", title: "Reply", options: [], textInputButtonTitle: "Send", textInputPlaceholder: "")
    center.setNotificationCategories([
      UNNotificationCategory(identifier: "message", actions: [reply], intentIdentifiers: [], options: []),
      Calls.category,
    ])
    BGTaskScheduler.shared.register(forTaskWithIdentifier: Notify.refresh, using: nil) { [weak self] task in
      self?.woken(task)
    }
    let nc = NotificationCenter.default
    nc.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: .main) { [weak self] _ in
      self?.left()
    }
    nc.addObserver(forName: UIApplication.willEnterForegroundNotification, object: nil, queue: .main) { [weak self] _ in
      self?.endGrace()
      self?.channel?.invokeMethod("wake", arguments: nil)
    }
  }

  func attach(_ messenger: FlutterBinaryMessenger) {
    let ch = FlutterMethodChannel(name: "copper/notify", binaryMessenger: messenger)
    ch.setMethodCallHandler { [weak self] call, result in
      guard let self else { return result(nil) }
      let a = call.arguments as? [String: Any] ?? [:]
      switch call.method {
      case "start":
        self.schedule()
        result(nil)
      case "ask":
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in }
        result(nil)
      case "show":
        self.show(a)
        result(nil)
      case "request":
        self.post(id: a["id"] as? String ?? "request", thread: "requests", title: a["title"] as? String ?? "",
                  subtitle: nil, body: a["text"] as? String ?? "", chat: "", category: nil)
        result(nil)
      case "cancel":
        self.cancel(a["tag"] as? String ?? "")
        result(nil)
      case "ready":
        self.ready = true
        result(self.pending)
        self.pending = nil
      default:
        result(FlutterMethodNotImplemented)
      }
    }
    channel = ch
  }

  /// The newest line of a conversation's unread ones; iOS groups them by conversation.
  /// Your own reply is not posted (iOS shows it as sent).
  private func show(_ a: [String: Any]) {
    guard let chat = a["chat"] as? String, let lines = a["lines"] as? [[String: Any]],
          let last = lines.last, (last["mine"] as? Bool) != true else { return }
    let group = a["group"] as? Bool ?? false
    let who = last["who"] as? String ?? ""
    let time = (last["time"] as? NSNumber)?.int64Value ?? 0
    post(id: "\(chat)-\(time)", thread: chat, title: group ? (a["title"] as? String ?? who) : who,
         subtitle: group ? who : nil, body: last["text"] as? String ?? "", chat: chat, category: "message")
  }

  private func post(id: String, thread: String, title: String, subtitle: String?, body: String, chat: String,
                    category: String?) {
    let c = UNMutableNotificationContent()
    c.title = title
    if let subtitle { c.subtitle = subtitle }
    c.body = body
    c.sound = .default
    c.threadIdentifier = thread
    c.userInfo = ["chat": chat]
    if let category { c.categoryIdentifier = category }
    UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: id, content: c, trigger: nil))
  }

  /// A conversation's notifications (its thread), or one by its id.
  private func cancel(_ tag: String) {
    let center = UNUserNotificationCenter.current()
    center.getDeliveredNotifications { list in
      let ids = list.filter { $0.request.content.threadIdentifier == tag || $0.request.identifier == tag }
        .map { $0.request.identifier }
      center.removeDeliveredNotifications(withIdentifiers: ids)
    }
  }

  // Dart decides when to notify (not for the conversation on screen): show it as it comes.
  func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification,
                              withCompletionHandler done: @escaping (UNNotificationPresentationOptions) -> Void) {
    done([.banner, .list, .sound])
  }

  func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
                              withCompletionHandler done: @escaping () -> Void) {
    let info = response.notification.request.content.userInfo
    if let call = info["call"] as? String {
      calls?.tapped(call, response.actionIdentifier)
      return done()
    }
    let chat = info["chat"] as? String ?? ""
    if let text = response as? UNTextInputNotificationResponse {
      // Sent from the background: keep running a little while libjami sends it.
      let t = UIApplication.shared.beginBackgroundTask(withName: "copper.reply")
      channel?.invokeMethod("wake", arguments: nil)
      channel?.invokeMethod("reply", arguments: ["chat": chat, "text": text.userText])
      DispatchQueue.main.asyncAfter(deadline: .now() + 20) { UIApplication.shared.endBackgroundTask(t) }
    } else if response.actionIdentifier == UNNotificationDefaultActionIdentifier, !chat.isEmpty {
      if ready, let channel { channel.invokeMethod("open", arguments: chat) } else { pending = chat }
    }
    done()
  }

  /// Ask iOS to wake Copper in a while (15 minutes at the earliest; iOS picks the time).
  private func schedule() {
    let r = BGAppRefreshTaskRequest(identifier: Notify.refresh)
    r.earliestBeginDate = Date(timeIntervalSinceNow: 15 * 60)
    try? BGTaskScheduler.shared.submit(r)
  }

  /// Woken for a refresh: libjami reconnects and has about half a minute to fetch.
  /// Only an app iOS kept suspended has its engine; launched from nothing it has none
  /// until a screen opens, and the refresh passes.
  private func woken(_ task: BGTask) {
    schedule()
    var done = false
    let finish = { (ok: Bool) in
      if done { return }
      done = true
      task.setTaskCompleted(success: ok)
    }
    task.expirationHandler = { finish(false) }
    guard let channel else { return finish(false) }
    channel.invokeMethod("wake", arguments: nil)
    DispatchQueue.main.asyncAfter(deadline: .now() + 25) { finish(true) }
  }

  /// Left the app: the half minute iOS gives, then a refresh later.
  private func left() {
    schedule()
    endGrace()
    grace = UIApplication.shared.beginBackgroundTask(withName: "copper.grace") { [weak self] in self?.endGrace() }
  }

  private func endGrace() {
    if grace != .invalid {
      UIApplication.shared.endBackgroundTask(grace)
      grace = .invalid
    }
  }
}

/// The phone's side of calls for lib/calls.dart, on the channel `copper/call`, as Android's
/// Calls.kt. libjami plays and records the call itself (its CoreAudio layer, which sets up
/// and activates the audio session); this tells CallKit about the call, routes the sound
/// and keeps the screen dark at the ear.
///
/// CallKit shows the system's call screens: ringing over the lock screen (or a banner on an
/// unlocked phone) with Answer and Decline, the green indicator while talking, mute and
/// end from the system's screen, Bluetooth and car buttons. Every answer goes through
/// CallKit (the app's own button asks it too), and Dart is told to answer once CallKit has
/// activated the audio session, so libjami's audio starts on an active session. If
/// CallKit refuses a call (Focus, say), the app rings itself or posts a notification with
/// Answer and Decline, as before.
///
/// Dart to here: `incoming`, `outgoing`, `answer` (the app's Answer button), `mute`,
/// `active` (talking: the earpiece, the proximity sensor), `speaker`, `ended`, `ready`
/// (returns the action taken before Dart listened). Here to Dart: `answer`, `decline`,
/// `hangup`, `mute`, `unmute`, `open`, each with the call id.
///
/// Without push (a paid developer account) a call reaches the iPhone only while Copper
/// runs: open, in the half minute after you leave it, or in a background refresh.
final class Calls: NSObject, CXProviderDelegate {
  static let category = UNNotificationCategory(
    identifier: "call",
    actions: [
      UNNotificationAction(identifier: "answer", title: "Answer", options: [.foreground]),
      UNNotificationAction(identifier: "decline", title: "Decline", options: [.destructive]),
    ],
    intentIdentifiers: [], options: [])
  /// The system's alert sound for ringing in the app when CallKit is not used.
  private static let ringSound: SystemSoundID = 1005

  private var channel: FlutterMethodChannel?
  private var ready = false
  private var pending: [String: String]?
  private var ringing: Timer?
  /// The call (libjami's id) and its CallKit id; nil uuid when CallKit refused it.
  private var call: String?
  private var uuid: UUID?
  private var incoming = false
  private var answered = false
  /// Answered in CallKit, told to Dart once the audio session is active.
  private var answering: String?
  private var muted = false
  /// Keeps Copper running while a call rings in the background.
  private var keep: UIBackgroundTaskIdentifier = .invalid

  private let provider: CXProvider = {
    let c = CXProviderConfiguration()
    c.supportsVideo = false
    c.maximumCallGroups = 1
    c.maximumCallsPerCallGroup = 1
    c.supportedHandleTypes = [.generic]
    // A Copper call in the Phone app's Recents would do nothing when tapped.
    c.includesCallsInRecents = false
    return CXProvider(configuration: c)
  }()
  private let controller = CXCallController()

  override init() {
    super.init()
    provider.setDelegate(self, queue: nil)
  }

  func attach(_ messenger: FlutterBinaryMessenger) {
    let ch = FlutterMethodChannel(name: "copper/call", binaryMessenger: messenger)
    ch.setMethodCallHandler { [weak self] c, result in
      guard let self else { return result(nil) }
      let a = c.arguments as? [String: Any] ?? [:]
      switch c.method {
      case "incoming":
        self.incoming(a["call"] as? String ?? "", a["name"] as? String ?? "")
      case "outgoing":
        self.outgoing(a["call"] as? String ?? "", a["name"] as? String ?? "")
      case "answer":
        self.answer()
      case "mute":
        self.mute(a["on"] as? Bool ?? false)
      case "active":
        self.active(a["name"] as? String ?? "")
      case "speaker":
        self.speaker(a["on"] as? Bool ?? false)
      case "ended":
        self.ended()
      case "ready":
        self.ready = true
        result(self.pending)
        self.pending = nil
        return
      default:
        return result(FlutterMethodNotImplemented)
      }
      result(nil)
    }
    channel = ch
  }

  private func say(_ what: String, _ id: String) {
    if ready, let channel {
      channel.invokeMethod(what, arguments: id)
    } else {
      pending = ["call": id, "action": what]
    }
  }

  private func update(_ name: String) -> CXCallUpdate {
    let u = CXCallUpdate()
    u.remoteHandle = CXHandle(type: .generic, value: name)
    u.localizedCallerName = name
    u.hasVideo = false
    u.supportsHolding = false
    u.supportsGrouping = false
    u.supportsUngrouping = false
    u.supportsDTMF = false
    return u
  }

  private func incoming(_ id: String, _ name: String) {
    reset()
    call = id
    incoming = true
    let u = UUID()
    uuid = u
    keepRunning()
    provider.reportNewIncomingCall(with: u, update: update(name)) { [weak self] error in
      guard let self, error != nil, self.call == id else { return }
      // CallKit said no (Focus, a blocked caller, …): ring the old way.
      self.uuid = nil
      self.ringOurselves(id, name)
    }
  }

  private func outgoing(_ id: String, _ name: String) {
    reset()
    call = id
    incoming = false
    answered = true
    let u = UUID()
    uuid = u
    let start = CXStartCallAction(call: u, handle: CXHandle(type: .generic, value: name))
    controller.request(CXTransaction(action: start)) { [weak self] error in
      guard let self, self.uuid == u else { return }
      if error != nil {
        self.uuid = nil
        return
      }
      self.provider.reportCall(with: u, updated: self.update(name))
    }
  }

  /// The app's Answer button: through CallKit, which then tells Dart.
  private func answer() {
    guard let call else { return }
    if let uuid, !answered {
      controller.request(CXTransaction(action: CXAnswerCallAction(call: uuid))) { [weak self] error in
        if error != nil { self?.say("answer", call) }
      }
    } else {
      say("answer", call)
    }
  }

  /// The app's mute button: CallKit's screen shows it too.
  private func mute(_ on: Bool) {
    muted = on
    if let uuid {
      controller.request(CXTransaction(action: CXSetMutedCallAction(call: uuid, muted: on))) { _ in }
    }
  }

  /// CallKit refused the call: ring in the app, or a notification with Answer and Decline.
  private func ringOurselves(_ id: String, _ name: String) {
    if UIApplication.shared.applicationState == .active {
      ring()
      ringing = Timer.scheduledTimer(withTimeInterval: 2.5, repeats: true) { [weak self] _ in self?.ring() }
    } else {
      let c = UNMutableNotificationContent()
      c.title = name
      c.body = "is calling you"
      c.sound = .default
      c.categoryIdentifier = Calls.category.identifier
      c.userInfo = ["call": id]
      UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: "call-\(id)", content: c, trigger: nil))
    }
  }

  private func ring() {
    AudioServicesPlayAlertSound(Calls.ringSound)
  }

  private func stopRinging() {
    ringing?.invalidate()
    ringing = nil
    if let call {
      UNUserNotificationCenter.current().removeDeliveredNotifications(withIdentifiers: ["call-\(call)"])
    }
  }

  private func keepRunning() {
    letGo()
    keep = UIApplication.shared.beginBackgroundTask(withName: "copper.call") { [weak self] in self?.letGo() }
  }

  private func letGo() {
    if keep != .invalid {
      UIApplication.shared.endBackgroundTask(keep)
      keep = .invalid
    }
  }

  /// Talking: the earpiece (libjami's output 3), the screen dark at the ear and awake
  /// otherwise; `UIBackgroundModes: audio` keeps the call going when the phone locks.
  private func active(_ name: String) {
    stopRinging()
    answered = true
    if let uuid, !incoming {
      provider.reportOutgoingCall(with: uuid, connectedAt: nil)
    } else if let uuid, answering == nil {
      // Answered without CallKit knowing (should not happen): tell it.
      controller.request(CXTransaction(action: CXAnswerCallAction(call: uuid))) { _ in }
    }
    letGo()
    UIApplication.shared.isIdleTimerDisabled = true
    UIDevice.current.isProximityMonitoringEnabled = true
  }

  /// The loudspeaker, or back to the headset or earpiece.
  private func speaker(_ on: Bool) {
    try? AVAudioSession.sharedInstance().overrideOutputAudioPort(on ? .speaker : .none)
    UIDevice.current.isProximityMonitoringEnabled = !on
  }

  /// Over in Dart (hung up here or there, declined, failed): CallKit ends it too.
  private func ended() {
    stopRinging()
    if let uuid {
      provider.reportCall(with: uuid, endedAt: nil, reason: answered ? .remoteEnded : .unanswered)
    }
    reset()
    UIApplication.shared.isIdleTimerDisabled = false
    UIDevice.current.isProximityMonitoringEnabled = false
  }

  private func reset() {
    call = nil
    uuid = nil
    incoming = false
    answered = false
    answering = nil
    muted = false
    letGo()
  }

  /// A call notification's button, or a tap on it (show the call).
  func tapped(_ id: String, _ action: String) {
    stopRinging()
    say(action == "answer" || action == "decline" ? action : "open", id)
  }

  // MARK: CallKit

  /// The audio session is set up as libjami sets it, before CallKit activates it.
  private func prepareAudio() {
    try? AVAudioSession.sharedInstance().setCategory(.playAndRecord, mode: .voiceChat, options: [.allowBluetooth])
  }

  func providerDidReset(_ provider: CXProvider) {
    if let call { say("hangup", call) }
    reset()
  }

  func provider(_ provider: CXProvider, perform action: CXStartCallAction) {
    prepareAudio()
    provider.reportOutgoingCall(with: action.callUUID, startedConnectingAt: nil)
    action.fulfill()
  }

  func provider(_ provider: CXProvider, perform action: CXAnswerCallAction) {
    guard action.callUUID == uuid, let call else { return action.fail() }
    prepareAudio()
    answered = true
    answering = call
    action.fulfill()
    // If iOS does not say the session is active, answer anyway.
    DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { [weak self] in self?.answerNow() }
  }

  func provider(_ provider: CXProvider, didActivate audioSession: AVAudioSession) {
    answerNow()
  }

  func provider(_ provider: CXProvider, didDeactivate audioSession: AVAudioSession) {}

  private func answerNow() {
    guard let id = answering else { return }
    answering = nil
    say("answer", id)
  }

  func provider(_ provider: CXProvider, perform action: CXEndCallAction) {
    if action.callUUID == uuid, let call {
      say(answered ? "hangup" : "decline", call)
      reset()
    }
    action.fulfill()
  }

  func provider(_ provider: CXProvider, perform action: CXSetMutedCallAction) {
    if action.callUUID == uuid, let call, action.isMuted != muted {
      muted = action.isMuted
      say(muted ? "mute" : "unmute", call)
    }
    action.fulfill()
  }
}

/// Video in calls for lib/calls.dart, on the channel `copper/video` (Android's is
/// Video.kt). libjami knows one camera, `camera`, in portrait BGRA pictures (Rust adds it
/// when libjami starts); front or back is the app's choice. libjami starts and stops it
/// (StartCapture, StopCapture, crates/copper-jami/shim/ios_video.cpp) and gets each
/// picture; the same pictures are our own preview, a Flutter texture. The other side's
/// video: the shim's sink, copied into a second texture on every screen refresh.
///
/// Dart to here: `init` (nothing to do: Rust adds the camera), `ask` (the camera
/// permission), `flip` (the other camera), `sink` (`{id, width, height}`: returns the
/// texture id), `unsink` (`{id}`), `reset`. Here to Dart: `preview` (`{texture, width,
/// height, turns, mirror, front}` while the camera runs, nil once it stops).
final class Video: NSObject, AVCaptureVideoDataOutputSampleBufferDelegate, @unchecked Sendable {
  static let width = 720, height = 1280

  private var channel: FlutterMethodChannel?
  private var textures: FlutterTextureRegistry?
  private let session = AVCaptureSession()
  private let output = AVCaptureVideoDataOutput()
  private let queue = DispatchQueue(label: "copper.camera")
  /// libjami's name for the camera it asked for; nil while stopped. On `queue`.
  private var feeding: String?
  private var front = true
  /// How far the screen is turned from upright, as Android counts it (90: turned to the
  /// left, the top at the left). Set on the main thread, read on `queue`.
  private var screen = 0
  private var preview: Picture?
  private var previewId: Int64 = 0
  private var sinks: [String: Sink] = [:]

  /// The one the camera callback reaches (a C function pointer captures nothing).
  static var shared: Video?

  func launch() {
    Video.shared = self
    UIDevice.current.beginGeneratingDeviceOrientationNotifications()
    NotificationCenter.default.addObserver(
      forName: UIDevice.orientationDidChangeNotification, object: nil, queue: .main
    ) { [weak self] _ in
      // The screen turns a moment after the phone.
      self?.readScreen()
      DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { self?.readScreen() }
    }
    copper_ios_camera({ device, start, _ in
      guard let device else { return }
      Video.shared?.capture(String(cString: device), start)
    }, nil)
  }

  func attach(_ messenger: FlutterBinaryMessenger, _ textures: FlutterTextureRegistry) {
    self.textures = textures
    let ch = FlutterMethodChannel(name: "copper/video", binaryMessenger: messenger)
    ch.setMethodCallHandler { [weak self] c, result in
      guard let self else { return result(nil) }
      let a = c.arguments as? [String: Any] ?? [:]
      switch c.method {
      case "init":
        result(nil)
      case "ask":
        AVCaptureDevice.requestAccess(for: .video) { ok in DispatchQueue.main.async { result(ok) } }
      case "flip":
        self.flip()
        result(nil)
      case "sink":
        let w = (a["width"] as? NSNumber)?.intValue ?? 0, h = (a["height"] as? NSNumber)?.intValue ?? 0
        result(self.sink(a["id"] as? String ?? "", w, h))
      case "unsink":
        self.unsink(a["id"] as? String ?? "")
        result(nil)
      case "reset":
        for id in Array(self.sinks.keys) { self.unsink(id) }
        result(nil)
      default:
        result(FlutterMethodNotImplemented)
      }
    }
    channel = ch
  }

  // ---- the camera ----------------------------------------------------------------

  /// libjami asks (on its own threads).
  func capture(_ device: String, _ start: Bool) {
    queue.async {
      if start { self.start(device) } else { self.stop() }
    }
  }

  private func flip() {
    queue.async {
      self.front.toggle()
      if self.session.isRunning { self.configure() }
      DispatchQueue.main.async { self.sayPreview() }
    }
  }

  private func start(_ device: String) {
    feeding = device
    if !session.isRunning {
      configure()
      session.startRunning()
    }
    DispatchQueue.main.async {
      guard let textures = self.textures, self.preview == nil else { return }
      let p = Picture()
      self.preview = p
      self.previewId = textures.register(p)
      self.sayPreview()
    }
  }

  private func stop() {
    feeding = nil
    if session.isRunning { session.stopRunning() }
    DispatchQueue.main.async {
      if self.preview != nil { self.textures?.unregisterTexture(self.previewId) }
      self.preview = nil
      self.channel?.invokeMethod("preview", arguments: nil)
    }
  }

  /// Main thread.
  /// The screen's turn now. Main thread.
  private func readScreen() {
    let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
    let degrees: Int
    switch scene?.interfaceOrientation {
    case .landscapeRight: degrees = 90  // the top at the left
    case .portraitUpsideDown: degrees = 180
    case .landscapeLeft: degrees = 270
    default: degrees = 0
    }
    guard degrees != screen else { return }
    screen = degrees
    sayPreview()
  }

  /// The turn each picture is sent with, as Jami for Android computes it, for pictures
  /// upright on a phone held upright (AVFoundation turns both cameras' pictures so): the
  /// other side shows ours upright when the phone is held sideways.
  private var sendTurn: Int { front ? (360 - screen) % 360 : screen }

  private func sayPreview() {
    guard preview != nil else { return }
    // Portrait pictures, turned on a sideways screen as Android turns its camera's; the
    // front camera's shown as a mirror (the other side sees it as it is).
    let turn = front ? screen : (360 - screen) % 360
    channel?.invokeMethod("preview", arguments: [
      "texture": previewId, "width": Video.width, "height": Video.height,
      "turns": turn / 90, "mirror": front, "front": front,
    ])
  }

  private func configure() {
    session.beginConfiguration()
    defer { session.commitConfiguration() }
    session.sessionPreset = .hd1280x720
    for i in session.inputs { session.removeInput(i) }
    let position: AVCaptureDevice.Position = front ? .front : .back
    guard let cam = AVCaptureDevice.default(.builtInWideAngleCamera, for: .video, position: position),
      let input = try? AVCaptureDeviceInput(device: cam), session.canAddInput(input)
    else { return }
    session.addInput(input)
    if session.outputs.isEmpty {
      output.videoSettings = [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA]
      output.alwaysDiscardsLateVideoFrames = true
      output.setSampleBufferDelegate(self, queue: queue)
      if session.canAddOutput(output) { session.addOutput(output) }
    }
    // Portrait pictures, as the phone is held, not mirrored.
    if let c = output.connection(with: .video) {
      if #available(iOS 17.0, *) {
        if c.isVideoRotationAngleSupported(90) { c.videoRotationAngle = 90 }
      } else if c.isVideoOrientationSupported {
        c.videoOrientation = .portrait
      }
      if c.isVideoMirroringSupported {
        c.automaticallyAdjustsVideoMirroring = false
        c.isVideoMirrored = false
      }
    }
  }

  func captureOutput(_ output: AVCaptureOutput, didOutput sample: CMSampleBuffer, from connection: AVCaptureConnection) {
    guard let device = feeding, let px = CMSampleBufferGetImageBuffer(sample) else { return }
    Thermal.mark("camera+encode")
    CVPixelBufferLockBaseAddress(px, .readOnly)
    if let base = CVPixelBufferGetBaseAddress(px) {
      _ = copper_ios_camera_frame(
        device, base.assumingMemoryBound(to: UInt8.self), CVPixelBufferGetBytesPerRow(px),
        Int32(CVPixelBufferGetWidth(px)), Int32(CVPixelBufferGetHeight(px)), Int32(sendTurn))
    }
    CVPixelBufferUnlockBaseAddress(px, .readOnly)
    if let p = preview {
      p.set(px)
      let id = previewId
      DispatchQueue.main.async { self.textures?.textureFrameAvailable(id) }
    }
  }

  // ---- the other side's video (main thread) --------------------------------------

  private func call(_ method: String, _ args: [Any]) {
    guard let req = try? JSONSerialization.data(withJSONObject: ["m": method, "a": args]),
      let out = copper_jami_call(String(decoding: req, as: UTF8.self))
    else { return }
    copper_jami_free(out)
  }

  private func sink(_ id: String, _ width: Int, _ height: Int) -> Int64? {
    guard let textures, width > 0, height > 0 else { return nil }
    let s: Sink
    if let old = sinks[id] {
      s = old
    } else {
      s = Sink(id)
      s.texture = textures.register(s.picture)
      s.onFrame = { [weak textures] t in textures?.textureFrameAvailable(t) }
      sinks[id] = s
      // The screen stays on while the other side's video shows.
      UIApplication.shared.isIdleTimerDisabled = true
    }
    // libjami scales into frames of this size (the shim's sink).
    call("attachSink", [id, width, height])
    s.start()
    return s.texture
  }

  private func unsink(_ id: String) {
    guard let s = sinks.removeValue(forKey: id) else { return }
    s.stop()
    call("detachSink", [id])
    textures?.unregisterTexture(s.texture)
    if sinks.isEmpty { UIApplication.shared.isIdleTimerDisabled = false }
  }
}

/// A texture showing the newest picture given.
final class Picture: NSObject, FlutterTexture, @unchecked Sendable {
  private let lock = NSLock()
  private var latest: CVPixelBuffer?

  func set(_ px: CVPixelBuffer) {
    lock.lock()
    latest = px
    lock.unlock()
  }

  func copyPixelBuffer() -> Unmanaged<CVPixelBuffer>? {
    lock.lock()
    defer { lock.unlock() }
    guard let px = latest else { return nil }
    return Unmanaged.passRetained(px)
  }
}

/// The other side's video: on every screen refresh that brings a new picture, the shim's
/// sink is copied once, straight into a pixel buffer from a pool (a copy through an array
/// and a new buffer for each picture made the video lag, 2026-12-14).
final class Sink: NSObject {
  let id: String
  let picture = Picture()
  var texture: Int64 = 0
  var onFrame: ((Int64) -> Void)?
  private var link: CADisplayLink?
  private var serial: UInt64 = 0
  private var pool: CVPixelBufferPool?
  private var width: Int32 = 0, height: Int32 = 0

  init(_ id: String) { self.id = id }

  func start() {
    guard link == nil else { return }
    let l = CADisplayLink(target: self, selector: #selector(tick))
    l.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: 60, preferred: 60)
    l.add(to: .main, forMode: .common)
    link = l
  }

  func stop() {
    link?.invalidate()
    link = nil
  }

  private func makePool(_ w: Int32, _ h: Int32) {
    let attrs: [String: Any] = [
      kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA,
      kCVPixelBufferWidthKey as String: Int(w),
      kCVPixelBufferHeightKey as String: Int(h),
      kCVPixelBufferIOSurfacePropertiesKey as String: [String: Any](),
    ]
    var p: CVPixelBufferPool?
    CVPixelBufferPoolCreate(nil, nil, attrs as CFDictionary, &p)
    pool = p
    width = w
    height = h
  }

  @objc private func tick() {
    Thermal.mark("main")
    var fw: Int32 = 0, fh: Int32 = 0
    if pool == nil {
      // Only the size: nothing is copied into a missing picture.
      guard copper_jami_sink_frame_into(id, &serial, nil, 0, 0, 0, &fw, &fh) == -1, fw > 0, fh > 0
      else { return }
      makePool(fw, fh)
    }
    for _ in 0..<2 {
      guard let pool else { return }
      var out: CVPixelBuffer?
      guard CVPixelBufferPoolCreatePixelBuffer(nil, pool, &out) == kCVReturnSuccess, let px = out
      else { return }
      CVPixelBufferLockBaseAddress(px, [])
      let r = copper_jami_sink_frame_into(
        id, &serial, CVPixelBufferGetBaseAddress(px)?.assumingMemoryBound(to: UInt8.self),
        CVPixelBufferGetBytesPerRow(px), width, height, &fw, &fh)
      CVPixelBufferUnlockBaseAddress(px, [])
      if r == 1 {
        picture.set(px)
        onFrame?(texture)
        return
      }
      guard r == -1, fw > 0, fh > 0 else { return }
      makePool(fw, fh)
    }
  }
}

/// How warm the iPhone runs, for finding out what heats it (Diego, 2026-12-17: warm in a
/// video call). iOS gives apps no temperature, only its thermal state; every 30 s and at
/// each change of state a line goes to `Library/Caches/copper-thermal.log`: the time, the
/// state, Copper's processor use since the line before (1.0 = one core busy), the
/// battery's level and state, the drain since the phone was unplugged (percent an hour,
/// over how many minutes: iOS gives the level in 1% steps, so it means something after a
/// quarter of an hour), and whether the app is in front. Read it with afcclient.
final class Thermal {
  private var timer: Timer?
  private var last = (wall: Date(), cpu: 0.0)
  /// When the battery was last seen unplugged, and its level then.
  private var unplugged: (at: Date, level: Float)?
  private lazy var file: URL? = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first?
    .appendingPathComponent("copper-thermal.log")

  func launch() {
    UIDevice.current.isBatteryMonitoringEnabled = true
    last = (Date(), Self.cpuSeconds())
    // Started again past 1 MB.
    if let f = file, let size = try? f.resourceValues(forKeys: [.fileSizeKey]).fileSize, size > 1 << 20 {
      try? FileManager.default.removeItem(at: f)
    }
    write("start")
    NotificationCenter.default.addObserver(
      forName: ProcessInfo.thermalStateDidChangeNotification, object: nil, queue: .main
    ) { [weak self] _ in self?.write("change") }
    NotificationCenter.default.addObserver(
      forName: UIDevice.batteryStateDidChangeNotification, object: nil, queue: .main
    ) { [weak self] _ in self?.write("battery") }
    timer = Timer.scheduledTimer(withTimeInterval: 30, repeats: true) { [weak self] _ in self?.write("tick") }
  }

  /// Names for threads that have none (GCD's, the main one), given by the code on them.
  private static let lock = NSLock()
  nonisolated(unsafe) private static var labels: [UInt64: String] = [:]
  private var threadLast: [UInt64: Double] = [:]

  /// Names the calling thread in the log (cheap after the first call on a thread).
  static func mark(_ name: String) {
    var id: UInt64 = 0
    pthread_threadid_np(nil, &id)
    lock.lock()
    if labels[id] == nil { labels[id] = name }
    lock.unlock()
  }

  /// Each thread's processor seconds since the line before, the busiest first:
  /// "name:cores" for the five busiest, and the rest together.
  private func busiest(_ wall: Double) -> String {
    var list: thread_act_array_t?
    var count: mach_msg_type_number_t = 0
    guard task_threads(mach_task_self_, &list, &count) == KERN_SUCCESS, let list else { return "" }
    defer {
      for i in 0..<Int(count) { mach_port_deallocate(mach_task_self_, list[i]) }
      vm_deallocate(mach_task_self_, vm_address_t(bitPattern: list), vm_size_t(Int(count) * MemoryLayout<thread_t>.stride))
    }
    Self.lock.lock()
    let labels = Self.labels
    Self.lock.unlock()
    var now: [UInt64: Double] = [:]
    var used: [(String, Double)] = []
    var hot: [String] = []
    for i in 0..<Int(count) {
      let t = list[i]
      var idInfo = thread_identifier_info_data_t()
      var n = mach_msg_type_number_t(MemoryLayout<thread_identifier_info_data_t>.size / MemoryLayout<natural_t>.size)
      let ok = withUnsafeMutablePointer(to: &idInfo) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(n)) { thread_info(t, thread_flavor_t(THREAD_IDENTIFIER_INFO), $0, &n) }
      }
      guard ok == KERN_SUCCESS else { continue }
      var basic = thread_basic_info_data_t()
      n = mach_msg_type_number_t(MemoryLayout<thread_basic_info_data_t>.size / MemoryLayout<natural_t>.size)
      let ok2 = withUnsafeMutablePointer(to: &basic) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(n)) { thread_info(t, thread_flavor_t(THREAD_BASIC_INFO), $0, &n) }
      }
      guard ok2 == KERN_SUCCESS else { continue }
      let secs = Double(basic.user_time.seconds + basic.system_time.seconds)
        + Double(basic.user_time.microseconds + basic.system_time.microseconds) / 1e6
      let id = idInfo.thread_id
      now[id] = secs
      let delta = secs - (threadLast[id] ?? 0)
      var name = labels[id] ?? ""
      if name.isEmpty, let p = pthread_from_mach_thread_np(t) {
        var buf = [CChar](repeating: 0, count: 64)
        pthread_getname_np(p, &buf, buf.count)
        name = String(cString: buf)
      }
      if name.isEmpty { name = "t\(id % 100000)" }
      name = name.replacingOccurrences(of: " ", with: "_")
      if wall > 0.5, delta / wall > 0.5 { hot.append("\(name)@" + Self.stack(t)) }
      used.append((name, delta))
    }
    threadLast = now
    guard wall > 0.5 else { return "" }
    used.sort { $0.1 > $1.1 }
    var parts = used.prefix(5).map { String(format: "%@:%.2f", $0.0, $0.1 / wall) }
    let rest = used.dropFirst(5).reduce(0) { $0 + $1.1 }
    parts.append(String(format: "rest(%d):%.2f", max(0, used.count - 5), rest / wall))
    return " top=" + parts.joined(separator: ",") + (hot.isEmpty ? "" : " hot=" + hot.joined(separator: ";"))
  }

  /// Where a busy thread is: its program counter and up to 15 return addresses, without
  /// the app's slide (look them up in Runner.app.dSYM with llvm-symbolizer). The thread is
  /// paused for the walk; memory is read with vm_read_overwrite, which fails instead of
  /// crashing on a bad frame.
  private static func stack(_ t: thread_t) -> String {
    #if arch(arm64)
    // The walk itself takes no lock and allocates nothing: the paused thread may hold
    // malloc's lock. Never this thread itself.
    let me = mach_thread_self()
    mach_port_deallocate(mach_task_self_, me)
    if t == me { return "self" }
    let slide = UInt64(bitPattern: Int64(_dyld_get_image_vmaddr_slide(0)))
    let pcs = UnsafeMutablePointer<UInt64>.allocate(capacity: 17)
    defer { pcs.deallocate() }
    var count = 0
    var state = arm_thread_state64_t()
    var n = mach_msg_type_number_t(MemoryLayout<arm_thread_state64_t>.size / MemoryLayout<UInt32>.size)
    var frame = (UInt64(0), UInt64(0))
    guard thread_suspend(t) == KERN_SUCCESS else { return "?" }
    let ok = withUnsafeMutablePointer(to: &state) {
      $0.withMemoryRebound(to: natural_t.self, capacity: Int(n)) {
        thread_get_state(t, thread_state_flavor_t(ARM_THREAD_STATE64), $0, &n)
      }
    }
    if ok == KERN_SUCCESS {
      pcs[0] = state.__pc
      pcs[1] = state.__lr
      count = 2
      var fp = state.__fp
      while count < 17, fp != 0, fp % 8 == 0 {
        var size = vm_size_t(16)
        let r = withUnsafeMutablePointer(to: &frame) {
          vm_read_overwrite(mach_task_self_, vm_address_t(fp), 16, vm_address_t(UInt(bitPattern: $0)), &size)
        }
        guard r == KERN_SUCCESS, frame.1 != 0, frame.0 > fp else { break }
        pcs[count] = frame.1
        count += 1
        fp = frame.0
      }
    }
    thread_resume(t)
    guard count > 0 else { return "?" }
    return (0..<count).map { String(format: "%llx", pcs[$0] &- slide) }.joined(separator: ",")
    #else
    return "?"
    #endif
  }

  private static func cpuSeconds() -> Double {
    var u = rusage()
    getrusage(RUSAGE_SELF, &u)
    func s(_ t: timeval) -> Double { Double(t.tv_sec) + Double(t.tv_usec) / 1e6 }
    return s(u.ru_utime) + s(u.ru_stime)
  }

  private func write(_ why: String) {
    let now = Date(), cpu = Self.cpuSeconds()
    let wall = now.timeIntervalSince(last.wall)
    let load = wall > 0.5 ? (cpu - last.cpu) / wall : 0
    last = (now, cpu)
    let state: String
    switch ProcessInfo.processInfo.thermalState {
    case .nominal: state = "nominal"
    case .fair: state = "fair"
    case .serious: state = "serious"
    case .critical: state = "critical"
    @unknown default: state = "unknown"
    }
    let d = UIDevice.current
    let battery: String
    switch d.batteryState {
    case .charging: battery = "charging"
    case .full: battery = "full"
    case .unplugged: battery = "unplugged"
    default: battery = "unknown"
    }
    var drain = "drain=-"
    if d.batteryState == .unplugged, d.batteryLevel >= 0 {
      let u = unplugged ?? (now, d.batteryLevel)
      unplugged = u
      let hours = now.timeIntervalSince(u.at) / 3600
      if hours > 0 {
        drain = String(format: "drain=%.1f%%/h over %.0fmin", Double(u.level - d.batteryLevel) * 100 / hours, hours * 60)
      }
    } else {
      unplugged = nil
    }
    let front = UIApplication.shared.applicationState == .active ? "front" : "back"
    let line = String(
      format: "%@ %@ thermal=%@ cpu=%.2f battery=%.0f%% %@ %@ %@%@\n",
      ISO8601DateFormatter().string(from: now), why, state, load, d.batteryLevel * 100, battery, drain, front,
      busiest(wall))
    guard let f = file, let data = line.data(using: .utf8) else { return }
    if let h = try? FileHandle(forWritingTo: f) {
      h.seekToEndOfFile()
      h.write(data)
      try? h.close()
    } else {
      try? data.write(to: f)
    }
  }
}
