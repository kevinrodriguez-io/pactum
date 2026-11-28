package chat.peer

import android.os.Handler
import android.os.Looper
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import uniffi.peer_chat_contract.HostFormat
import uniffi.peer_chat_contract.PeerCommand
import uniffi.peer_chat_contract.PeerEvent
import uniffi.peer_chat_contract.PeerServerFrame
import uniffi.peer_chat_contract.PactumBindException
import uniffi.peer_chat_contract.decodePeerEventHost
import uniffi.peer_chat_contract.decodePeerServerFrameHost
import uniffi.peer_chat_contract.encodePeerCommandHost
import java.util.UUID
import java.util.concurrent.TimeUnit

class PeerSession(
    private val onLine: (String) -> Unit,
    private val onOpen: () -> Unit,
    private val onClosed: (String) -> Unit,
) {
    private val main = Handler(Looper.getMainLooper())
    private val http = OkHttpClient.Builder()
        .readTimeout(0, TimeUnit.MILLISECONDS)
        .build()
    private val pending = ArrayDeque<String>()
    private var socket: WebSocket? = null
    private var open = false

    fun connect(url: String) {
        open = false
        pending.clear()
        socket?.close(1000, "reconnect")
        val request = Request.Builder().url(url).build()
        socket = http.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) {
                main.post {
                    open = true
                    while (pending.isNotEmpty()) {
                        webSocket.send(pending.removeFirst())
                    }
                    onOpen()
                }
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                main.post { onLine(describe(text)) }
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                main.post {
                    open = false
                    onClosed(t.message ?: "socket failed")
                }
            }

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                main.post {
                    open = false
                    onClosed(reason.ifBlank { "closed" })
                }
            }
        })
    }

    fun identify(handle: String) {
        send(PeerCommand.Identify(handle))
    }

    fun sendMessage(toPeer: String, body: String) {
        send(PeerCommand.SendMessage(toPeer, body, UUID.randomUUID().toString()))
    }

    fun loadHistory(withPeer: String) {
        send(PeerCommand.LoadHistory(withPeer, 50u))
    }

    fun close() {
        socket?.close(1000, "bye")
        socket = null
    }

    private fun send(command: PeerCommand) {
        try {
            val text = encodePeerCommandHost(command, HostFormat.JSON).toString(Charsets.UTF_8)
            if (open) socket?.send(text) else pending.addLast(text)
        } catch (err: PactumBindException.Invalid) {
            onLine("${err.code}: ${err.reason}")
        } catch (err: PactumBindException) {
            onLine(err.message ?: "wire error")
        }
    }

    private fun describe(text: String): String {
        val bytes = text.toByteArray(Charsets.UTF_8)
        runCatching { decodePeerServerFrameHost(bytes, HostFormat.JSON) }.getOrNull()?.let { frame ->
            return when (frame) {
                is PeerServerFrame.Session -> "signed in as ${frame.handle}"
                is PeerServerFrame.MessageAck -> "sent #${frame.messageId}"
                is PeerServerFrame.History -> "history: ${frame.messages.size} messages"
                is PeerServerFrame.Ok -> "ok"
                is PeerServerFrame.Event -> describeEvent(frame.event)
                is PeerServerFrame.Error -> "error: ${frame.reason}"
            }
        }
        runCatching { decodePeerEventHost(bytes, HostFormat.JSON) }.getOrNull()?.let { event ->
            return describeEvent(event)
        }
        return text
    }

    private fun describeEvent(event: PeerEvent): String = when (event) {
        is PeerEvent.MessageReceived -> "${event.fromPeer}: ${event.body}"
        is PeerEvent.ReactionUpdated -> "reaction ${event.emoji} on #${event.messageId}"
        is PeerEvent.PeerTyping -> if (event.typing) "${event.fromPeer} is typing..." else "${event.fromPeer} stopped typing"
    }
}
