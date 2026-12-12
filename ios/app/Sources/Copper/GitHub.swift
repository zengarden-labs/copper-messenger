import Foundation

/// Copper's GitHub App (crates/copper/github-app.json): the device flow and the backup
/// repository's files, as Android's CopperRestoreActivity does it. The token stays in memory.
enum GitHub {
    static let clientID = "Iv23liiV6E1tE6ePUfr7"
    static let installURL = URL(string: "https://github.com/apps/copper-messenger/installations/new")!
    static let repo = "copper-backup"
    /// The backup's name before the rename (2026-12-11): read when only that one exists, as
    /// the desktop and Android do.
    static let legacyRepo = "joma-backup"

    struct Failure: Error, CustomStringConvertible {
        let description: String
        init(_ s: String) { description = s }
    }

    /// The backup's repository is not visible: the App sees only the repositories it was
    /// given (the desktop pushes with your own GitHub sign-in).
    struct NoRepo: Error {
        let login: String
    }

    struct DeviceCode {
        let device: String
        let user: String
        let uri: URL
        let interval: Int
        let expires: Date
    }

    static func post(_ url: String, _ form: [String: String]) async throws -> [String: Any] {
        var r = URLRequest(url: URL(string: url)!)
        r.httpMethod = "POST"
        r.setValue("application/json", forHTTPHeaderField: "Accept")
        r.setValue("copper-ios", forHTTPHeaderField: "User-Agent")
        r.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
        var allowed = CharacterSet.alphanumerics
        allowed.insert(charactersIn: "-._~")
        r.httpBody = form.map { "\($0.key)=\($0.value.addingPercentEncoding(withAllowedCharacters: allowed) ?? "")" }
            .joined(separator: "&").data(using: .utf8)
        let (data, _) = try await URLSession.shared.data(for: r)
        return (try JSONSerialization.jsonObject(with: data) as? [String: Any]) ?? [:]
    }

    static func explain(_ r: [String: Any]) -> String {
        switch r["error"] as? String ?? "" {
        case "device_flow_disabled": "Copper's GitHub App has the device flow off (its settings: Enable Device Flow)."
        case "access_denied": "You cancelled the sign-in on GitHub."
        case "expired_token": "The code expired. Ask for a new one."
        case let e: "GitHub: \(e) \(r["error_description"] as? String ?? "")"
        }
    }

    static func deviceCode() async throws -> DeviceCode {
        let r = try await post("https://github.com/login/device/code", ["client_id": clientID])
        if r["error"] != nil { throw Failure(explain(r)) }
        guard let device = r["device_code"] as? String, let user = r["user_code"] as? String,
              let uri = URL(string: r["verification_uri"] as? String ?? "") else {
            throw Failure("GitHub answered without a code")
        }
        return DeviceCode(device: device, user: user, uri: uri,
                          interval: max(5, r["interval"] as? Int ?? 5),
                          expires: Date().addingTimeInterval(Double(r["expires_in"] as? Int ?? 900)))
    }

    /// Waits until the code is typed on GitHub; the token.
    static func token(for code: DeviceCode) async throws -> String {
        var every = code.interval
        while Date() < code.expires {
            try await Task.sleep(for: .seconds(every))
            let r: [String: Any]
            do {
                r = try await post("https://github.com/login/oauth/access_token", [
                    "client_id": clientID, "device_code": code.device,
                    "grant_type": "urn:ietf:params:oauth:grant-type:device_code",
                ])
            } catch let e as URLError where transient(e) {
                // iOS drops the app's connections while it is in the background (you are
                // typing the code in the browser): ask again on the next round.
                continue
            }
            if let t = r["access_token"] as? String { return t }
            switch r["error"] as? String {
            case "authorization_pending": continue
            case "slow_down": every = r["interval"] as? Int ?? every + 5
            default: throw Failure(explain(r))
            }
        }
        throw Failure("The code expired. Ask for a new one.")
    }

    /// A connection that dropped or did not answer: worth asking again.
    static func transient(_ e: URLError) -> Bool {
        [.networkConnectionLost, .timedOut, .notConnectedToInternet, .cannotConnectToHost,
         .dnsLookupFailed, .backgroundSessionWasDisconnected].contains(e.code)
    }

    /// An error in a line: the system's words for network errors, not their dump.
    static func words(_ error: Error) -> String {
        if let e = error as? URLError { return "No connection to GitHub: \(e.localizedDescription)" }
        return "\(error)"
    }

    /// GET api.github.com/<path>; nil on 404.
    static func api(_ path: String, token: String, raw: Bool = false) async throws -> Data? {
        var r = URLRequest(url: URL(string: "https://api.github.com/\(path)")!)
        r.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        r.setValue(raw ? "application/vnd.github.raw" : "application/vnd.github+json", forHTTPHeaderField: "Accept")
        r.setValue("copper-ios", forHTTPHeaderField: "User-Agent")
        let (data, response) = try await URLSession.shared.data(for: r)
        switch (response as? HTTPURLResponse)?.statusCode ?? 0 {
        case 200...299: return data
        case 404: return nil
        case 401: throw Failure("GitHub signed you out. Sign in again.")
        case let code: throw Failure("GitHub answered \(code)")
        }
    }

    struct Entry: Identifiable, Hashable {
        let jami: String
        let label: String
        let file: String
        var id: String { jami }
    }

    /// Your login, the backup's repository (copper-backup, else joma-backup) and the accounts
    /// in its index.json.
    static func backups(token: String) async throws -> (login: String, repo: String, accounts: [Entry]) {
        guard let user = try await api("user", token: token),
              let login = (try JSONSerialization.jsonObject(with: user) as? [String: Any])?["login"] as? String
        else { throw Failure("GitHub did not say who you are") }
        var found = repo
        var index = try await api("repos/\(login)/\(repo)/contents/index.json", token: token, raw: true)
        if index == nil {
            index = try await api("repos/\(login)/\(legacyRepo)/contents/index.json", token: token, raw: true)
            found = legacyRepo
        }
        guard let index else { throw NoRepo(login: login) }
        let accounts = ((try JSONSerialization.jsonObject(with: index) as? [String: Any])?["accounts"] as? [[String: Any]] ?? [])
            .compactMap { a -> Entry? in
                guard let jami = a["jami"] as? String, let file = a["file"] as? String else { return nil }
                return Entry(jami: jami, label: a["label"] as? String ?? "", file: file)
            }
        return (login, found, accounts)
    }
}
