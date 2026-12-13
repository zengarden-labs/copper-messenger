import AVFoundation
import AudioToolbox
import BackgroundTasks
import CallKit
import Flutter
import UIKit
import UserNotifications

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  let notify = Notify()
  let calls = Calls()

  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    notify.calls = calls
    notify.launch()
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
    notify.attach(engineBridge.applicationRegistrar.messenger())
    calls.attach(engineBridge.applicationRegistrar.messenger())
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
