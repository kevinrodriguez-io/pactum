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
        } catch let error as PactumBindError {
            status = Self.formatBindError(error)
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
                    } else if case .data(let data) = message {
                        self.lines.append(ChatLine(text: Self.describeData(data, format: .binary)))
                    }
                    self.listen()
                case .failure(let error):
                    self.status = error.localizedDescription
                }
            }
        }
    }

    private static func describe(_ text: String) -> String {
        guard let data = text.data(using: .utf8) else { return text }
        let out = describeData(data, format: .json)
        return out.isEmpty ? text : out
    }

    private static func describeData(_ data: Data, format: HostFormat) -> String {
        if let frame = try? decodePeerServerFrameHost(bytes: data, format: format) {
            switch frame {
            case .session(_, let handle):
                return "signed in as \(handle)"
            case .messageAck(_, let messageId):
                return "sent #\(messageId)"
            case .history(_, let messages):
                return "history: \(messages.count) messages"
            case .ok:
                return "ok"
            case .event(let event):
                return describeEvent(event)
            case .error(_, let reason):
                return "error: \(reason)"
            }
        }
        if let event = try? decodePeerEventHost(bytes: data, format: format) {
            return describeEvent(event)
        }
        return String(data: data, encoding: .utf8) ?? ""
    }

    private static func describeEvent(_ event: PeerEvent) -> String {
        switch event {
        case .messageReceived(_, let fromPeer, let body):
            return "\(fromPeer): \(body)"
        case .reactionUpdated(let messageId, let emoji):
            return "reaction \(emoji) on #\(messageId)"
        case .peerTyping(let fromPeer, let typing):
            return typing ? "\(fromPeer) is typing..." : "\(fromPeer) stopped typing"
        }
    }

    private static func formatBindError(_ error: PactumBindError) -> String {
        switch error {
        case .invalid(let code, let reason, _):
            return "\(code): \(reason)"
        case .host(let code, let reason):
            return "\(code): \(reason)"
        case .codec(let reason):
            return "CODEC: \(reason)"
        case .frameTooLarge(let reason, _, _):
            return "FRAME_TOO_LARGE: \(reason)"
        }
    }
}
