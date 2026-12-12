import AVFoundation
import AudioToolbox
import BackgroundTasks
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
/// the audio session); this rings, routes the sound and keeps the screen dark at the ear.
///
/// Dart to here: `incoming` (ring: in the app, the alert sound every few seconds; outside,
/// a notification with Answer and Decline), `active` (talking: the earpiece, the proximity
/// sensor), `speaker`, `ended`, `ready` (returns the action a notification took before
/// Dart listened). Here to Dart: `answer`, `decline`, `open`, each with the call id.
///
/// Without push (a paid developer account) a call reaches the iPhone only while Copper
/// runs: open, in the half minute after you leave it, or in a background refresh.
final class Calls: NSObject {
  static let category = UNNotificationCategory(
    identifier: "call",
    actions: [
      UNNotificationAction(identifier: "answer", title: "Answer", options: [.foreground]),
      UNNotificationAction(identifier: "decline", title: "Decline", options: [.destructive]),
    ],
    intentIdentifiers: [], options: [])
  /// The system's alert sound for ringing (it vibrates when the phone is on silent).
  private static let ringSound: SystemSoundID = 1005

  private var channel: FlutterMethodChannel?
  private var ready = false
  private var pending: [String: String]?
  private var ringing: Timer?
  private var call: String?

  func attach(_ messenger: FlutterBinaryMessenger) {
    let ch = FlutterMethodChannel(name: "copper/call", binaryMessenger: messenger)
    ch.setMethodCallHandler { [weak self] c, result in
      guard let self else { return result(nil) }
      let a = c.arguments as? [String: Any] ?? [:]
      switch c.method {
      case "incoming":
        self.incoming(a["call"] as? String ?? "", a["name"] as? String ?? "")
      case "active":
        self.active()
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

  private func incoming(_ id: String, _ name: String) {
    call = id
    if UIApplication.shared.applicationState == .active {
      // On screen: Dart shows the call; ring until it is answered or gone.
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

  /// Talking: the earpiece (libjami's output 3), the screen dark at the ear and awake
  /// otherwise; `UIBackgroundModes: audio` keeps the call going when the phone locks.
  private func active() {
    stopRinging()
    UIApplication.shared.isIdleTimerDisabled = true
    UIDevice.current.isProximityMonitoringEnabled = true
  }

  /// The loudspeaker, or back to the headset or earpiece.
  private func speaker(_ on: Bool) {
    try? AVAudioSession.sharedInstance().overrideOutputAudioPort(on ? .speaker : .none)
    UIDevice.current.isProximityMonitoringEnabled = !on
  }

  private func ended() {
    stopRinging()
    call = nil
    UIApplication.shared.isIdleTimerDisabled = false
    UIDevice.current.isProximityMonitoringEnabled = false
  }

  /// A call notification's button, or a tap on it (show the call).
  func tapped(_ id: String, _ action: String) {
    stopRinging()
    let what = action == "answer" || action == "decline" ? action : "open"
    if ready, let channel {
      channel.invokeMethod(what, arguments: id)
    } else {
      pending = ["call": id, "action": what]
    }
  }
}
