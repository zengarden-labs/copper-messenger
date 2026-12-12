import Foundation
import Observation
import UIKit

/// A message as the chat shows it (the desktop's `Msg::from_swarm`, crates/copper/src/model.rs).
/// The file a data-transfer message offers.
struct FileRef: Equatable {
    let id: String
    let name: String
    let size: Int64

    static let pictureTypes: Set<String> = ["jpg", "jpeg", "png", "gif", "heic", "heif", "webp", "bmp", "tiff"]
    var picture: Bool { FileRef.pictureTypes.contains((name as NSString).pathExtension.lowercased()) }
    /// A voice message, or any sound copper plays in the conversation.
    var audio: Bool { Voice.types.contains((name as NSString).pathExtension.lowercased()) }
}

struct Message: Identifiable, Equatable {
    enum Kind { case text, event, notice, file }
    let id: String
    let author: String
    let text: String
    let time: Date
    let kind: Kind
    var file: FileRef?
    /// The message this one answers (a transcript answers its voice message).
    var replyTo: String?

    /// A folder notice from the desktop (`📁 added …`).
    static let notice = "📁 added "

    init?(swarm m: [String: Any]) {
        guard let id = m["id"] as? String, let type = m["type"] as? String else { return nil }
        let body = m["body"] as? [String: String] ?? [:]
        self.id = id
        author = bareURI(body["author"] ?? "")
        time = Date(timeIntervalSince1970: Double(body["timestamp"] ?? "") ?? 0)
        replyTo = body["reply-to"].flatMap { $0.isEmpty ? nil : $0 }
        switch type {
        case "text/plain":
            let text = body["body"] ?? ""
            // A deleted message keeps its id with an empty body; a reaction is a message
            // of its own on the one it is put on.
            if text.isEmpty && body["edit"] != nil { return nil }
            if !(body["react-to"] ?? "").isEmpty { return nil }
            self.text = text
            kind = text.hasPrefix(Message.notice) ? .notice : .text
        case "application/call-history+json":
            let secs = (Int(body["duration"] ?? "") ?? 0) / 1000
            text = secs > 0 ? String(format: "call · %d:%02d", secs / 60, secs % 60) : "missed call"
            kind = .event
        case "application/data-transfer+json":
            let name = body["displayName"] ?? ""
            text = name
            // A withdrawn file keeps its commit with an empty id.
            if let f = body["fileId"], !f.isEmpty {
                file = FileRef(id: f, name: name, size: Int64(body["totalSize"] ?? "") ?? 0)
                kind = .file
            } else {
                kind = .event
            }
        case "member":
            switch body["action"] {
            case "add": text = "was invited"
            case "join": text = "joined"
            case "remove": text = "left"
            case "ban": text = "was removed"
            default: return nil
            }
            kind = .event
        case "initial":
            text = "conversation started"
            kind = .event
        default:
            return nil
        }
    }
}

struct Conversation: Identifiable {
    let id: String
    var title = ""
    var ownTitle = false
    var peers: [String] = []
    /// Oldest first.
    var messages: [Message] = []
    var loaded = false
    /// Its history is on this phone. After a restore the account knows its conversations
    /// but each one still has to come from one of your other devices; until then libjami
    /// drops a message sent to it.
    var ready = false

    /// The last message to show in the list (a transcript reply stays under its voice message).
    var last: Message? { messages.last { !($0.text.hasPrefix("📝 ") && $0.replyTo != nil) } }
    var group: Bool { peers.count > 1 }
}

/// The app's state, fed by libjami's signals (the desktop's model, in short).
@Observable @MainActor
final class Model {
    enum Daemon { case starting, running, failed }

    var daemon: Daemon = .starting
    /// The account's local id; nil until there is one (then the restore screen shows).
    var account: String?
    /// The account's Jami id (40 hex digits).
    var me = ""
    var accountName = ""
    var registration = ""
    var conversations: [String: Conversation] = [:]
    var names: [String: String] = [:]
    #if DEBUG
    var selfCheck = ""
    #endif
    /// Voice messages' player.
    let voice = Voice()
    /// Calls by id (Calls.swift), and a line about the last one that went wrong.
    var calls: [String: Call] = [:]
    var callNote: String?
    /// Files on their way here (file id), and those that failed.
    var downloading: Set<String> = []
    var failedFiles: Set<String> = []
    /// Bumped when a transfer ends, so files are looked for again.
    var filesTick = 0
    /// Your username on the name server ("" without one), this device's id and name.
    var username = ""
    var deviceID = ""
    /// Your devices on this account: id → name (getKnownRingDevices).
    var devices: [String: String] = [:]
    /// Your contacts (not the banned ones), and who is online (presence).
    var contacts: [Contact] = []
    var online: Set<String> = []
    /// Contact requests waiting for you (getConversationRequests), oldest first.
    var requests: [Request] = []
    /// Peers whose presence we follow.
    private var followed: Set<String> = []
    /// The theme in use (its name): views are drawn again when it changes.
    var themeName = Palette.fallback
    /// "desktop" (follow your desktop Copper, the default) or a theme's name.
    var themeChoice = UserDefaults.standard.string(forKey: "theme") ?? "desktop" {
        didSet { UserDefaults.standard.set(themeChoice, forKey: "theme"); applyTheme() }
    }
    /// The last theme your desktop sent.
    var desktopTheme = UserDefaults.standard.string(forKey: "desktopTheme") ?? "" {
        didSet { UserDefaults.standard.set(desktopTheme, forKey: "desktopTheme"); applyTheme() }
    }

    /// The account message your desktop Copper sends its devices (crates/copper: THEME_MIME).
    static let themeMIME = "application/x-copper-theme+json"

    func applyTheme() {
        let wanted = themeChoice == "desktop" ? desktopTheme : themeChoice
        let p = Palette.named(wanted) ?? Palette.named(Palette.fallback)!
        Theme.palette = p
        themeName = p.name
    }

    private var asked = Set<String>()
    /// An archive being imported (deleted once the daemon has read it).
    private var importing: URL?

    var ordered: [Conversation] {
        conversations.values.sorted { ($0.last?.time ?? .distantPast) > ($1.last?.time ?? .distantPast) }
    }

    func start() async {
        applyTheme()
        Jami.onSignal = { [weak self] line in self?.signal(line) }
        let device = UIDevice.current.name
        let ok = await Task.detached { Jami.start(device: device) }.value
        daemon = ok ? .running : .failed
        if ok {
            // libjami's iOS audio layer forces the loudspeaker with its default output
            // (0, "built_in_spk"); 3 ("receiver") leaves the route to iOS: a headset when
            // one is on, else the earpiece. The speaker button overrides it in a call.
            _ = try? Jami.call("setAudioOutputDevice", [3])
            followRoute()
            reloadAccount()
        }
        #if DEBUG
        selfCheck = await Task.detached { Backup.selfCheck() }.value
        #endif
    }

    // ---- Account --------------------------------------------------------------------

    func reloadAccount() {
        account = Jami.strings("getAccountList").first
        guard let account else { return }
        let details = Jami.details("getAccountDetails", [account])
        let volatile = Jami.details("getVolatileAccountDetails", [account])
        me = bareURI(details["Account.username"] ?? "")
        accountName = [details["Account.displayName"], volatile["Account.registeredName"]]
            .compactMap { $0 }.first { !$0.isEmpty } ?? String(me.prefix(8))
        registration = volatile["Account.registrationStatus"] ?? ""
        username = volatile["Account.registeredName"] ?? ""
        deviceID = details["Account.deviceID"] ?? ""
        devices = Jami.details("getKnownRingDevices", [account])
        loadProfiles(account)
        reloadContacts()
        reloadRequests()
        reloadConversations()
    }

    /// Restore: Jami's archive into a new account (the desktop's `import_archive`): the
    /// same Jami id, a new device of it.
    func importArchive(_ archive: Data, jami: String) throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("copper-restore")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let file = dir.appendingPathComponent("\(jami).gz")
        try archive.write(to: file, options: .completeFileProtection)
        importing = file
        var details = Jami.details("getAccountTemplate", ["RING"])
        details["Account.type"] = "RING"
        details["Account.archivePath"] = file.path
        details["Account.archivePassword"] = ""
        try Jami.call("addAccount", [details])
    }

    // ---- Conversations --------------------------------------------------------------

    func reloadConversations() {
        guard let account else { return }
        for id in Jami.strings("getConversations", [account]) {
            setConversation(id)
            if conversations[id]?.messages.isEmpty ?? true { load(id, count: 20) }
        }
    }

    func setConversation(_ id: String) {
        guard let account else { return }
        let infos = Jami.details("conversationInfos", [account, id])
        let peers = Jami.detailsList("getConversationMembers", [account, id])
            .compactMap { $0["uri"] }.map(bareURI).filter { $0 != me }
        var c = conversations[id] ?? Conversation(id: id)
        c.peers = peers
        c.ownTitle = !(infos["title"] ?? "").isEmpty
        c.title = title(infos["title"], peers)
        conversations[id] = c
        peers.forEach(lookup)
        if peers.count == 1 { follow(peers[0]) }
    }

    /// A contact (getContacts).
    struct Contact: Identifiable, Hashable {
        let uri: String
        let conversation: String
        /// They accepted (false: our request is still waiting).
        let confirmed: Bool
        var id: String { uri }
    }

    /// Contacts' profiles the daemon keeps (`<account>/profiles/<base64 uri>.vcf`), as
    /// the desktop reads them: their names.
    func loadProfiles(_ account: String) {
        let dir = Jami.files.appendingPathComponent(account).appendingPathComponent("profiles")
        for f in (try? FileManager.default.contentsOfDirectory(at: dir, includingPropertiesForKeys: nil)) ?? [] {
            var stem = f.deletingPathExtension().lastPathComponent
            while stem.count % 4 != 0 { stem += "=" }
            guard let raw = Data(base64Encoded: stem), let uri = String(data: raw, encoding: .utf8),
                  let text = try? String(contentsOf: f, encoding: .utf8), let n = vcardName(text) else { continue }
            names[bareURI(uri)] = n
        }
        retitle()
    }

    func retitle() {
        for (id, c) in conversations where !c.ownTitle {
            conversations[id]?.title = title(nil, c.peers)
        }
    }

    func title(_ own: String?, _ peers: [String]) -> String {
        if let own, !own.isEmpty { return own }
        if peers.isEmpty { return "Notes to self" }
        return peers.map(name).joined(separator: ", ")
    }

    func name(_ uri: String) -> String {
        let bare = bareURI(uri)
        if bare == me { return "you" }
        return names[bare] ?? "\(bare.prefix(8))…"
    }

    /// Ask the name server for a username, once per id.
    func reloadContacts() {
        guard let account else { return }
        contacts = Jami.detailsList("getContacts", [account])
            .filter { $0["banned"] != "true" }
            .map { Contact(uri: bareURI($0["id"] ?? ""), conversation: $0["conversationId"] ?? "",
                           confirmed: $0["confirmed"] == "true") }
            .filter { !$0.uri.isEmpty }
        contacts.forEach { follow($0.uri); lookup($0.uri) }
    }

    /// A contact request: someone wants to talk with you (a conversation they started).
    struct Request: Identifiable, Hashable {
        /// The conversation it would open.
        let id: String
        let from: String
        let received: Date
    }

    func reloadRequests() {
        guard let account else { return }
        requests = Jami.detailsList("getConversationRequests", [account])
            .compactMap { r -> Request? in
                guard let id = r["id"] ?? r["conversationId"], !id.isEmpty, r["declined"] == nil || r["declined"] == "0"
                else { return nil }
                return Request(id: id, from: bareURI(r["from"] ?? ""),
                               received: Date(timeIntervalSince1970: Double(r["received"] ?? "") ?? 0))
            }
            .filter { !$0.from.isEmpty }
            .sorted { $0.received < $1.received }
        requests.forEach { lookup($0.from) }
        ensureNames()
    }

    /// Accept a request (the conversation then syncs and shows in Chats) or decline it.
    func answer(_ r: Request, accept: Bool) {
        guard let account else { return }
        do {
            _ = try Jami.call(accept ? "acceptConversationRequest" : "declineConversationRequest", [account, r.id])
            requests.removeAll { $0.id == r.id }
            if accept { follow(r.from) }
        } catch {
            callNote = "\(accept ? "Accepting" : "Declining") failed: \(error)"
        }
        reloadContacts()
    }

    /// Follow a peer's presence (once).
    func follow(_ uri: String) {
        guard let account, !uri.isEmpty, uri != me, followed.insert(uri).inserted else { return }
        _ = try? Jami.call("subscribeBuddy", [account, uri, true])
    }

    /// The one-to-one conversation with a contact, if it is here.
    func conversation(with uri: String) -> String? {
        if let c = contacts.first(where: { $0.uri == uri }), conversations[c.conversation] != nil { return c.conversation }
        return conversations.values.first { $0.peers == [uri] }?.id
    }

    // ---- Files ----------------------------------------------------------------------

    /// Where copper keeps the files it receives and sends: Documents/Copper (the Files app
    /// shows them under "On My iPhone → Copper").
    static let documents: URL = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]

    /// A file of a conversation on this phone, once received or sent: libjami links each
    /// one from its conversation folder (a symbolic link to a download, the file itself for
    /// one sent from here), as the desktop's `saved_file` reads it.
    func savedFile(_ conv: String, _ file: FileRef) -> URL? {
        _ = filesTick
        guard let account else { return nil }
        let link = Jami.files.appendingPathComponent(account).appendingPathComponent("conversation_data")
            .appendingPathComponent(conv).appendingPathComponent(file.id)
        let fm = FileManager.default
        if let target = try? fm.destinationOfSymbolicLink(atPath: link.path) {
            let url = target.hasPrefix("/") ? URL(fileURLWithPath: target)
                : link.deletingLastPathComponent().appendingPathComponent(target)
            return fm.fileExists(atPath: url.path) ? url : nil
        }
        return fm.fileExists(atPath: link.path) ? link : nil
    }

    /// A name in `dir` that is not taken: `name`, then `name (2)`, …
    static func free(_ name: String, in dir: URL) -> URL {
        let fm = FileManager.default
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        let clean = name.replacingOccurrences(of: "/", with: "_")
        let base = (clean as NSString).deletingPathExtension, ext = (clean as NSString).pathExtension
        var url = dir.appendingPathComponent(clean.isEmpty ? "file" : clean)
        var n = 2
        while fm.fileExists(atPath: url.path) {
            url = dir.appendingPathComponent(ext.isEmpty ? "\(base) (\(n))" : "\(base) (\(n)).\(ext)")
            n += 1
        }
        return url
    }

    func download(_ conv: String, _ m: Message) {
        guard let account, let f = m.file, savedFile(conv, f) == nil, downloading.insert(f.id).inserted else { return }
        failedFiles.remove(f.id)
        let to = Model.free(f.name, in: Model.documents.appendingPathComponent("Copper"))
        if ((try? Jami.call("downloadFile", [account, conv, m.id, f.id, to.path])) as? Bool) == false {
            downloading.remove(f.id)
            failedFiles.insert(f.id)
        }
    }

    /// A picture drawn with its pixels the right way up (orientation .up), full size.
    static func upright(_ image: UIImage) -> UIImage {
        if image.imageOrientation == .up { return image }
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        return UIGraphicsImageRenderer(size: CGSize(width: image.size.width * image.scale, height: image.size.height * image.scale), format: format)
            .image { _ in image.draw(in: CGRect(origin: .zero, size: CGSize(width: image.size.width * image.scale, height: image.size.height * image.scale))) }
    }

    /// Pictures up to this size come by themselves when shown, as on the desktop (50 MB).
    static let autoDownload: Int64 = 50 * 1024 * 1024

    /// Send a file that is in copper's folder (a copy of what was picked).
    func sendFile(_ url: URL, name: String, to conv: String) {
        guard let account else { return }
        _ = try? Jami.call("sendFile", [account, conv, url.path, name, ""])
    }

    /// Copy a picked file into Documents/Copper/sent (libjami keeps a link to it) and send it.
    func sendCopy(of data: Data, name: String, to conv: String) {
        var data = data, name = name
        // The iPhone's photos are HEIC, which the desktop (and older Jami apps) show only as
        // a file, and stored sideways with an EXIF tag saying how to turn them, which the
        // desktop does not read: they go as JPEG with their pixels upright (and without
        // the photo's metadata, such as where it was taken).
        let ext = (name as NSString).pathExtension.lowercased()
        let heic = ["heic", "heif"].contains(ext)
        if heic || ["jpg", "jpeg"].contains(ext), let image = UIImage(data: data),
           heic || image.imageOrientation != .up,
           let jpeg = Model.upright(image).jpegData(compressionQuality: 0.9) {
            data = jpeg
            name = (name as NSString).deletingPathExtension + (heic ? ".jpg" : "." + ext)
        }
        let to = Model.free(name, in: Model.documents.appendingPathComponent("Copper/sent"))
        guard (try? data.write(to: to)) != nil else { return }
        sendFile(to, name: to.lastPathComponent, to: conv)
    }

    /// Names still missing for request senders and contacts: asked of the name server
    /// directly (https, the account's RingNS.uri, else ns.jami.net). libjami's own lookup
    /// can go unanswered while the account starts, and then nothing asks again.
    func ensureNames() {
        guard let account else { return }
        let base = Jami.details("getAccountDetails", [account])["RingNS.uri"].flatMap { $0.isEmpty ? nil : $0 }
            ?? "https://ns.jami.net"
        let missing = Set(requests.map(\.from) + contacts.map(\.uri)).filter { names[$0] == nil && $0 != me }
        for uri in missing {
            Task { @MainActor in
                guard let url = URL(string: "\(base.hasPrefix("http") ? base : "https://" + base)/addr/\(uri)"),
                      let (data, response) = try? await URLSession.shared.data(from: url),
                      (response as? HTTPURLResponse)?.statusCode == 200,
                      let o = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                      let name = o["name"] as? String, !name.isEmpty, names[uri] == nil else { return }
                names[uri] = name
                retitle()
            }
        }
    }

    func lookup(_ uri: String) {
        guard let account, !uri.isEmpty, uri != me, names[uri] == nil, asked.insert(uri).inserted else { return }
        _ = try? Jami.call("lookupAddress", [account, "", uri])
    }

    func load(_ id: String, count: Int = 50) {
        guard let account else { return }
        _ = try? Jami.call("loadConversation", [account, id, "", count])
    }

    func send(_ text: String, to id: String) {
        guard let account, !text.isEmpty else { return }
        _ = try? Jami.call("sendMessage", [account, id, text, "", 0])
    }

    private func merge(_ id: String, _ swarm: [[String: Any]]) {
        guard var c = conversations[id] else { return }
        for m in swarm.compactMap(Message.init(swarm:)) {
            if let i = c.messages.firstIndex(where: { $0.id == m.id }) { c.messages[i] = m } else { c.messages.append(m) }
            lookup(m.author)
        }
        c.messages.sort { $0.time < $1.time }
        conversations[id] = c
    }

    // ---- Signals ----------------------------------------------------------------------

    func signal(_ line: String) {
        guard let s = Signal(line) else { return }
        switch s.name {
        case "IncomingAccountMessage" where s.s(0) == account && bareURI(s.s(1)) == me:
            // From another of our own devices: the desktop's theme.
            if let json = s.stringMap(3)[Model.themeMIME],
               let o = try? JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any],
               let name = o["name"] as? String, Palette.named(name) != nil, name != desktopTheme {
                desktopTheme = name
            }
        case "IncomingCall", "StateChange", "MediaChangeRequested", "DecodingStarted", "DecodingStopped":
            callSignal(s)
        case "DataTransferEvent" where s.s(0) == account:
            // libjami's DataTransferEventCode: 6 finished, 7 to 11 failed.
            let file = s.s(3), code = s.n(4)
            if code == 6 {
                downloading.remove(file)
                filesTick += 1
            } else if (7...11).contains(code) {
                downloading.remove(file)
                failedFiles.insert(file)
            }
        case "NewBuddyNotification" where s.s(0) == account:
            if s.n(2) > 0 { online.insert(bareURI(s.s(1))) } else { online.remove(bareURI(s.s(1))) }
        case "ContactAdded" where s.s(0) == account, "ContactRemoved" where s.s(0) == account:
            reloadContacts()
            reloadRequests()
        case "ConversationRequestReceived" where s.s(0) == account, "IncomingTrustRequest" where s.s(0) == account:
            // (answered on another of your devices: ConversationReady or ConversationRemoved below)
            reloadRequests()
        case "KnownDevicesChanged" where s.s(0) == account:
            devices = s.stringMap(1)
        case "AccountsChanged":
            reloadAccount()
        case "RegistrationStateChanged" where s.s(0) == account:
            let online = s.s(1) == "REGISTERED" && registration != "REGISTERED"
            registration = s.s(1)
            if online {
                // Lookups made while the account was still starting may have failed.
                // Everyone named on a screen: chats' members, contacts, and requests' senders.
                let everyone = conversations.values.flatMap(\.peers) + contacts.map(\.uri) + requests.map(\.from)
                let missing = Set(everyone).filter { names[$0] == nil }
                missing.forEach { asked.remove($0) }
                missing.forEach(lookup)
            }
            if s.s(1) != "INITIALIZING", let f = importing {
                try? FileManager.default.removeItem(at: f)
                importing = nil
                reloadAccount()
            }
        case "VolatileDetailsChanged" where s.s(0) == account, "AccountDetailsChanged" where s.s(0) == account:
            reloadAccount()
        case "ConversationReady" where s.s(0) == account, "ConversationProfileUpdated" where s.s(0) == account:
            setConversation(s.s(1))
            conversations[s.s(1)]?.ready = true
            load(s.s(1), count: 20)
            requests.removeAll { $0.id == s.s(1) }
        case "ConversationRemoved" where s.s(0) == account:
            conversations[s.s(1)] = nil
            reloadRequests()
        case "SwarmLoaded" where s.s(1) == account:
            merge(s.s(2), s.list(3))
            conversations[s.s(2)]?.loaded = true
            // Every conversation that is here has at least its first commit.
            if !s.list(3).isEmpty { conversations[s.s(2)]?.ready = true }
        case "SwarmMessageReceived" where s.s(0) == account, "SwarmMessageUpdated" where s.s(0) == account:
            merge(s.s(1), [s.object(2)])
            conversations[s.s(1)]?.ready = true
        case "RegisteredNameFound" where s.s(0) == account:
            let uri = bareURI(s.s(3))
            // 0 found; 2 no username (asking again is pointless); others failed: ask later.
            switch s.n(2) {
            case 0 where names[uri] == nil:
                names[uri] = s.s(4)
                retitle()
            case 0, 2: break
            default: asked.remove(uri)
            }
        case "ProfileReceived" where s.s(0) == account:
            // The daemon passes the vCard's path (or the vCard).
            let v = s.s(2)
            let text = v.contains("\n") ? v : (try? String(contentsOfFile: v, encoding: .utf8)) ?? ""
            if let n = vcardName(text) {
                names[bareURI(s.s(1))] = n
                retitle()
            }
        default:
            break
        }
    }
}

/// The display name in a vCard (`FN:` or `FN;…:`), as the desktop's `vcard_name`.
func vcardName(_ vcard: String) -> String? {
    for line in vcard.split(whereSeparator: \.isNewline) {
        guard let colon = line.firstIndex(of: ":") else { continue }
        let prop = line[..<colon].split(separator: ";").first ?? ""
        if prop.caseInsensitiveCompare("FN") == .orderedSame {
            let n = line[line.index(after: colon)...].trimmingCharacters(in: .whitespaces)
            return n.isEmpty ? nil : n
        }
    }
    return nil
}
