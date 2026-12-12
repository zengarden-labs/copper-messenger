import SwiftUI

/// The phone layout Android and the desktop's compact panel share: one page at a time,
/// a bar along the bottom (chats, contacts, settings).
struct MainView: View {
    @Environment(Model.self) private var model
    enum Page: CaseIterable { case chats, contacts, settings }

    @State private var page: Page = .chats
    /// The conversation open on the chats page (a contact's chat opens there).
    @State private var path = NavigationPath()

    var body: some View {
        VStack(spacing: 0) {
            Group {
                switch page {
                case .chats: ChatsView(path: $path)
                case .contacts: ContactsView { id in path = NavigationPath([id]); page = .chats }
                case .settings: SettingsView()
                }
            }
            .frame(maxHeight: .infinity)
            Rectangle().fill(Theme.hair).frame(height: 1)
            HStack(spacing: 0) {
                ForEach(Page.allCases, id: \.self) { p in
                    Button {
                        if p == page && p == .chats { path = NavigationPath() }
                        page = p
                    } label: {
                        Image(systemName: icon(p))
                            .font(.system(size: 20))
                            .foregroundStyle(p == page ? Theme.accent : Theme.quiet)
                            .overlay(alignment: .topTrailing) {
                                if p == .contacts && !model.requests.isEmpty {
                                    Text("\(model.requests.count)").font(.caption2.bold()).foregroundStyle(Theme.background)
                                        .padding(.horizontal, 5).padding(.vertical, 1)
                                        .background(Theme.accent, in: Capsule())
                                        .offset(x: 12, y: -8)
                                }
                            }
                            .frame(maxWidth: .infinity, minHeight: 48)
                            .contentShape(Rectangle())
                    }
                    .accessibilityLabel(p == .contacts && !model.requests.isEmpty
                                        ? "Contacts, \(model.requests.count) waiting" : label(p))
                }
            }
            .background(Theme.bar)
        }
        .overlay {
            if let call = model.activeCall { CallView(call: call).transition(.opacity) }
        }
        .overlay(alignment: .top) {
            if let note = model.callNote {
                Text(note).font(.footnote).foregroundStyle(Theme.bright)
                    .padding(10).frame(maxWidth: .infinity).background(Theme.panel)
                    .task(id: note) {
                        try? await Task.sleep(for: .seconds(4))
                        if model.callNote == note { model.callNote = nil }
                    }
            }
        }
    }

    private func icon(_ p: Page) -> String {
        switch p {
        case .chats: "bubble.left.and.bubble.right"
        case .contacts: "person.2"
        case .settings: "gearshape"
        }
    }

    private func label(_ p: Page) -> String {
        switch p {
        case .chats: "Chats"
        case .contacts: "Contacts"
        case .settings: "Settings"
        }
    }
}

/// A page's top bar in the panel's fill, as the chats and conversation have it.
extension View {
    func copperBar(_ title: String) -> some View {
        navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbarBackground(Theme.panel, for: .navigationBar)
            .toolbarBackground(.visible, for: .navigationBar)
    }
}
