package chat.group.desktop

import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.WebSocket

/** Compose Desktop host. `./gradlew run` is the local repro next to the SwiftUI window. */
class GroupSocket(base: String, slug: String) {
    private val socket: WebSocket

    init {
        val request = Request.Builder().url("$base/ws/groups/$slug").build()
        socket = OkHttpClient().newWebSocket(request, okhttp3.WebSocketListener())
    }

    fun send(json: String) {
        socket.send(json)
    }
}
