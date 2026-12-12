import SwiftUI

/// Requests waiting for you (accept or decline), then your contacts, online first then by
/// name; a tap opens your chat with them.
struct ContactsView: View {
    @Environment(Model.self) private var model
    let open: (String) -> Void

    private var sorted: [Model.Contact] {
        model.contacts.sorted {
            let a = model.online.contains($0.uri), b = model.online.contains($1.uri)
            return a != b ? a : model.name($0.uri).localizedCaseInsensitiveCompare(model.name($1.uri)) == .orderedAscending
        }
    }

    var body: some View {
        NavigationStack {
            List {
                if !model.requests.isEmpty {
                    Section {
                        ForEach(model.requests) { r in
                            request(r)
                                .listRowBackground(Theme.background)
                                .listRowSeparatorTint(Theme.hair)
                        }
                    } header: {
                        Text("REQUESTS").font(.caption).foregroundStyle(Theme.quiet)
                    }
                }
                Section {
                    ForEach(sorted) { c in
                        Button { if let id = model.conversation(with: c.uri) { open(id) } } label: { row(c) }
                            .listRowBackground(Theme.background)
                            .listRowSeparatorTint(Theme.hair)
                    }
                } header: {
                    if !model.requests.isEmpty { Text("CONTACTS").font(.caption).foregroundStyle(Theme.quiet) }
                }
            }
            .listStyle(.plain)
            .scrollContentBackground(.hidden)
            .background(Theme.background)
            .overlay {
                if model.contacts.isEmpty && model.requests.isEmpty {
                    Text("No contacts yet.").foregroundStyle(Theme.quiet)
                }
            }
            .copperBar("Contacts")
            .onAppear { model.ensureNames() }
        }
    }

    private func row(_ c: Model.Contact) -> some View {
        HStack(spacing: 8) {
            Text(model.name(c.uri)).foregroundStyle(Theme.bright).lineLimit(1)
            Spacer(minLength: 4)
            Text(state(c)).font(.caption).foregroundStyle(model.online.contains(c.uri) ? Theme.accent : Theme.quiet)
        }
        .padding(.vertical, 4)
    }

    /// A request: who, and accept or decline (as the desktop's ✓ and ✕).
    private func request(_ r: Model.Request) -> some View {
        HStack(spacing: 8) {
            VStack(alignment: .leading, spacing: 2) {
                Text(model.name(r.from)).foregroundStyle(Theme.bright).lineLimit(1)
                Text("wants to talk with you").font(.caption).foregroundStyle(Theme.quiet)
            }
            Spacer(minLength: 4)
            Button { model.answer(r, accept: true) } label: {
                Image(systemName: "checkmark").frame(width: 40, height: 36).background(Theme.raised)
                    .foregroundStyle(Theme.accent)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Accept \(model.name(r.from))")
            Button { model.answer(r, accept: false) } label: {
                Image(systemName: "xmark").frame(width: 40, height: 36).background(Theme.raised)
                    .foregroundStyle(Theme.quiet)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Decline \(model.name(r.from))")
        }
        .padding(.vertical, 4)
    }

    private func state(_ c: Model.Contact) -> String {
        if !c.confirmed { return "request sent" }
        return model.online.contains(c.uri) ? "online" : "offline"
    }
}
