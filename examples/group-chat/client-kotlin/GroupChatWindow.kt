package chat.group.desktop

import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import pactum.group_chat_contract.GroupCommand
import pactum.group_chat_contract.GroupEvent
import pactum.group_chat_contract.GroupServerFrame
import pactum.group_chat_contract.HostFormat
import pactum.group_chat_contract.decodeGroupServerFrameHost
import pactum.group_chat_contract.encodeGroupCommandHost

/** Compose Desktop host using generated `group_chat_contract` BoltFFI bindings. */
class GroupSocket(
    base: String,
    slug: String,
    private val onLine: (String) -> Unit = {},
) {
    private val socket: WebSocket

    init {
        val request = Request.Builder().url("$base/ws/groups/$slug").build()
        socket = OkHttpClient().newWebSocket(request, object : WebSocketListener() {
            override fun onMessage(webSocket: WebSocket, text: String) {
                val frame = runCatching {
                    decodeGroupServerFrameHost(text.toByteArray(Charsets.UTF_8), HostFormat.JSON)
                }.getOrNull()
                onLine(frame?.let(::describe) ?: text)
            }
        })
    }

    fun send(command: GroupCommand) {
        val text = encodeGroupCommandHost(command, HostFormat.JSON).toString(Charsets.UTF_8)
        socket.send(text)
    }

    private fun describe(frame: GroupServerFrame): String = when (frame) {
        is GroupServerFrame.Joined -> "${frame.member} joined"
        is GroupServerFrame.Ack -> "ack #${frame.messageId}"
        is GroupServerFrame.Ok -> "ok"
        is GroupServerFrame.Error -> "error: ${frame.reason}"
        is GroupServerFrame.Event -> when (val ev = frame.event) {
            is GroupEvent.MemberJoined -> "* ${ev.name} joined"
            is GroupEvent.MessagePosted -> "${ev.name}: ${ev.body}"
            is GroupEvent.MessagePinChanged -> "* #${ev.id} pinned=${ev.pinned}"
            is GroupEvent.MemberLeft -> "* ${ev.name} left"
        }
    }
}
