import Foundation

/// macOS SwiftUI host. `swift run` opens this model against the Axum server.
@MainActor
final class GroupChatModel: ObservableObject {
    @Published var lines: [String] = []
    private var task: URLSessionWebSocketTask?

    func join(slug: String, name: String) {
        let url = URL(string: "ws://127.0.0.1:3103/ws/groups/\(slug)")!
        let task = URLSession.shared.webSocketTask(with: url)
        self.task = task
        task.resume()
        task.send(.string("{\"command\":\"joinGroup\",\"name\":\"\(name)\"}")) { _ in }
        receive()
    }

    private func receive() {
        task?.receive { [weak self] result in
            if case let .success(.string(text)) = result {
                Task { @MainActor in self?.lines.append(text) }
            }
            self?.receive()
        }
    }
}
