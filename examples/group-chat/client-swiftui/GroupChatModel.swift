import Foundation

/// macOS SwiftUI host using generated `group_chat_contract` BoltFFI bindings.
@MainActor
final class GroupChatModel: ObservableObject {
    @Published var lines: [String] = []
    private var task: URLSessionWebSocketTask?

    func join(slug: String, name: String) {
        let url = URL(string: "ws://127.0.0.1:3103/ws/groups/\(slug)")!
        let task = URLSession.shared.webSocketTask(with: url)
        self.task = task
        task.resume()
        send(.joinGroup(name: name))
        receive()
    }

    func sendMessage(body: String) {
        send(.sendGroupMessage(body: body))
    }

    private func send(_ command: GroupCommand) {
        do {
            let bytes = try encodeGroupCommandHost(value: command, format: .json)
            let text = String(decoding: bytes, as: UTF8.self)
            task?.send(.string(text)) { _ in }
        } catch let error as PactumBindError {
            lines.append("validation error: \(error)")
        } catch {
            lines.append(error.localizedDescription)
        }
    }

    private func receive() {
        task?.receive { [weak self] result in
            if case let .success(.string(text)) = result, let data = text.data(using: .utf8) {
                let line = Self.describe(data) ?? text
                Task { @MainActor in self?.lines.append(line) }
            }
            self?.receive()
        }
    }

    private static func describe(_ data: Data) -> String? {
        guard let frame = try? decodeGroupServerFrameHost(bytes: data, format: .json) else {
            return nil
        }
        switch frame {
        case .joined(_, let member):
            return "\(member) joined"
        case .ack(_, let messageId):
            return "ack #\(messageId)"
        case .ok:
            return "ok"
        case .event(let event):
            switch event {
            case .memberJoined(let name):
                return "* \(name) joined"
            case .messagePosted(_, let name, let body):
                return "\(name): \(body)"
            case .messagePinChanged(let id, let pinned):
                return "* #\(id) pinned=\(pinned)"
            case .memberLeft(let name):
                return "* \(name) left"
            }
        case .error(_, let reason):
            return "error: \(reason)"
        }
    }
}
