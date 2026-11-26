import SwiftUI

@main
struct PeerChatApp: App {
    var body: some Scene {
        WindowGroup {
            PeerChatView()
        }
    }
}

struct PeerChatView: View {
    @StateObject private var model = PeerChatModel()

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: 12) {
                Text(model.status).font(.footnote).foregroundStyle(.secondary)
                TextField("Server", text: $model.url)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                TextField("My handle", text: $model.handle)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                TextField("Peer", text: $model.peer)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                HStack {
                    Button("Join", action: model.join)
                    Button("History", action: model.loadHistory)
                }
                .buttonStyle(.borderedProminent)
                List(model.lines) { line in
                    Text(line.text)
                }
                HStack {
                    TextField("Message", text: $model.draft)
                    Button("Send", action: model.sendDraft)
                }
            }
            .padding()
            .navigationTitle("Peer chat")
        }
    }
}
