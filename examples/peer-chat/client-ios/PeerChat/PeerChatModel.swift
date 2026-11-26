import Foundation

struct ChatLine: Identifiable {
    let id = UUID()
    let text: String
}

@MainActor
final class PeerChatModel: ObservableObject {
    @Published var url = "ws://127.0.0.1:3101"
    @Published var handle = "ada"
    @Published var peer = "bea"
    @Published var draft = ""
    @Published var status = "disconnected"
    @Published var lines: [ChatLine] = []

    private var task: URLSessionWebSocketTask?

    func join() {
        task?.cancel(with: .goingAway, reason: nil)
        guard let socketURL = URL(string: url) else {
            status = "bad url"
            return
        }
        let session = URLSession(configuration: .default)
        let socket = session.webSocketTask(with: socketURL)
        task = socket
        socket.resume()
        status = "connecting"
        listen()
        send(.identify(handle: handle))
        status = "joined"
    }

    func loadHistory() {
        send(.loadHistory(withPeer: peer, limit: 50))
    }

    func sendDraft() {
        let body = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !body.isEmpty else { return }
        send(.sendMessage(toPeer: peer, body: body, clientId: UUID().uuidString))
        draft = ""
    }

    private func send(_ command: PeerCommand) {
        do {
            let data = try encodePeerCommandHost(value: command, format: .json)
            let text = String(decoding: data, as: UTF8.self)
            task?.send(.string(text)) { [weak self] error in
                if let error {
                    Task { @MainActor in self?.status = error.localizedDescription }
                }
            }
        } catch {
            status = error.localizedDescription
        }
    }

    private func listen() {
        task?.receive { [weak self] result in
            Task { @MainActor in
                guard let self else { return }
                switch result {
                case .success(let message):
                    if case .string(let text) = message {
                        self.lines.append(ChatLine(text: Self.describe(text)))
                    }
                    self.listen()
                case .failure(let error):
                    self.status = error.localizedDescription
                }
            }
        }
    }

    private static func describe(_ text: String) -> String {
        guard
            let data = text.data(using: .utf8),
            let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
        else { return text }
        let kind = (json["type"] as? String) ?? (json["frame"] as? String) ?? ""
        switch kind {
        case "messageReceived":
            return "\(json["fromPeer"] as? String ?? "?"): \(json["body"] as? String ?? "")"
        case "session":
            return "signed in as \(json["handle"] as? String ?? "")"
        case "messageAck":
            return "sent #\(json["messageId"] ?? "")"
        case "history":
            let count = (json["messages"] as? [Any])?.count ?? 0
            return "history: \(count) messages"
        case "error":
            return "error \(json["code"] as? String ?? ""): \(json["reason"] as? String ?? "")"
        default:
            return text
        }
    }
}
