import SwiftUI
import UIKit

/// Restore an account from your GitHub backup (D-32's first step, the same steps as
/// Android's CopperRestoreActivity and the desktop's restore screen): sign in with Copper's
/// GitHub App, pick an account in <you>/copper-backup, type the backup's password. The file
/// is decrypted here and Jami imports the archive as a new device of the account.
struct RestoreView: View {
    @Environment(Model.self) private var model
    @Environment(\.openURL) private var openURL

    indirect enum Step {
        case start
        case asking
        case code(GitHub.DeviceCode)
        case reading
        case list(login: String, [GitHub.Entry])
        case noRepo(login: String)
        case password(GitHub.Entry)
        case working(String)
        case failed(String, retry: Step)
    }

    @State private var step: Step = .start
    @State private var token: String?
    @State private var login = ""
    @State private var repo = GitHub.repo
    @State private var password = ""
    @State private var flow: Task<Void, Never>?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("copper").font(.largeTitle).foregroundStyle(Theme.bright)
                content
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(24)
        }
        .background(Theme.background)
        .onDisappear { flow?.cancel() }
    }

    @ViewBuilder private var content: some View {
        switch step {
        case .start:
            Text("Restore your account from your GitHub backup. Your desktop Copper makes it: Settings → Backup.")
            button("Restore from GitHub") { signIn() }
            #if DEBUG
            Text(model.selfCheck).font(.caption).foregroundStyle(Theme.quiet)
            #endif
        case .asking:
            busy("Asking GitHub for a code…")
        case .code(let code):
            Text("On GitHub, type this code:")
            Text(code.user).font(.system(size: 34, weight: .medium, design: .monospaced))
                .foregroundStyle(Theme.bright).textSelection(.enabled)
            button("Copy the code and open GitHub") {
                UIPasteboard.general.string = code.user
                openURL(code.uri)
            }
            quiet("Copper's GitHub App reads only the repositories you give it. Waiting for GitHub…")
        case .reading:
            busy("Reading your backup…")
        case .list(let login, let accounts):
            quiet("github.com/\(login)/\(repo)")
            if accounts.isEmpty { Text("The backup has no accounts yet.") }
            ForEach(accounts) { a in
                button("\(a.label.isEmpty ? String(a.jami.prefix(8)) : a.label) · \(a.jami.prefix(8))…") {
                    password = ""
                    step = .password(a)
                }
            }
        case .noRepo(let login):
            Text("Copper's GitHub App cannot see your backup: github.com/\(login)/copper-backup, or joma-backup if your desktop made it before the rename. Give the App that repository on GitHub, then try again.")
            button("Give the App the repository") { openURL(GitHub.installURL) }
            button("Try again") { list() }
        case .password(let entry):
            Text(entry.label.isEmpty ? String(entry.jami.prefix(8)) : entry.label).foregroundStyle(Theme.bright)
            SecureField("The backup's password", text: $password)
                .textContentType(.password)
                .padding(12)
                .background(Theme.panel)
                .overlay(Rectangle().stroke(Theme.hair))
                .onSubmit { restore(entry) }
            quiet("The password you chose when your desktop made the backup.")
            button("Restore") { restore(entry) }
        case .working(let what):
            busy(what)
        case .failed(let why, let retry):
            Text(why)
            button("Try again") {
                switch retry {
                case .start: signIn()
                case .reading: list()
                default: step = retry
                }
            }
        }
    }

    private func button(_ title: String, _ action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title).frame(maxWidth: .infinity, alignment: .leading).padding(12)
                .background(Theme.raised).foregroundStyle(Theme.bright)
        }
        .buttonStyle(.plain)
    }

    private func quiet(_ s: String) -> some View {
        Text(s).font(.footnote).foregroundStyle(Theme.quiet)
    }

    private func busy(_ s: String) -> some View {
        HStack(spacing: 12) { ProgressView(); quiet(s) }
    }

    // ---- The steps ----------------------------------------------------------------------

    private func signIn() {
        step = .asking
        flow?.cancel()
        flow = Task {
            do {
                let code = try await GitHub.deviceCode()
                step = .code(code)
                token = try await GitHub.token(for: code)
                list()
            } catch is CancellationError {
            } catch {
                step = .failed(GitHub.words(error), retry: .start)
            }
        }
    }

    private func list() {
        guard let token else { return signIn() }
        step = .reading
        flow = Task {
            do {
                let (login, repo, accounts) = try await GitHub.backups(token: token)
                self.login = login
                self.repo = repo
                step = .list(login: login, accounts)
            } catch let e as GitHub.NoRepo {
                login = e.login
                step = .noRepo(login: e.login)
            } catch {
                step = .failed(GitHub.words(error), retry: .reading)
            }
        }
    }

    private func restore(_ entry: GitHub.Entry) {
        guard let token, !password.isEmpty else { return }
        let pw = password
        step = .working("Downloading the backup…")
        flow = Task {
            do {
                guard let data = try await GitHub.api("repos/\(login)/\(repo)/contents/\(entry.file)",
                                                      token: token, raw: true)
                else { throw GitHub.Failure("\(entry.file) is in the index but not in the repository") }
                step = .working("Opening it with your password…")
                let archive = try await Task.detached { try Backup.open(data, password: pw) }.value
                step = .working("Adding this iPhone to your account…")
                try model.importArchive(archive, jami: entry.jami)
                password = ""
            } catch Backup.Failure.wrongPassword {
                step = .failed("Wrong password.", retry: .password(entry))
            } catch {
                step = .failed(GitHub.words(error), retry: .password(entry))
            }
        }
    }
}
