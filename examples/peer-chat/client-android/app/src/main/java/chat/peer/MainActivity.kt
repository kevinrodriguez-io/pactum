package chat.peer

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { MaterialTheme { PeerChatScreen() } }
    }
}

@Composable
fun PeerChatScreen() {
    val lines = remember { mutableStateListOf<String>() }
    var status by remember { mutableStateOf("disconnected") }
    var url by remember { mutableStateOf("ws://10.0.2.2:3101") }
    var handle by remember { mutableStateOf("ada") }
    var peer by remember { mutableStateOf("bea") }
    var draft by remember { mutableStateOf("") }
    val session = remember {
        PeerSession(
            onLine = { lines.add(it) },
            onOpen = { status = "connected" },
            onClosed = { status = it },
        )
    }

    Scaffold { padding ->
        Column(
            modifier = Modifier.fillMaxSize().padding(padding).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("Peer chat", style = MaterialTheme.typography.headlineSmall)
            Text(status)
            OutlinedTextField(url, { url = it }, label = { Text("Server") }, modifier = Modifier.fillMaxWidth())
            OutlinedTextField(handle, { handle = it }, label = { Text("My handle") }, modifier = Modifier.fillMaxWidth())
            OutlinedTextField(peer, { peer = it }, label = { Text("Peer") }, modifier = Modifier.fillMaxWidth())
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = {
                    session.connect(url.trim())
                    session.identify(handle.trim())
                }) { Text("Join") }
                Button(onClick = { session.loadHistory(peer.trim()) }) { Text("History") }
            }
            LazyColumn(modifier = Modifier.weight(1f).fillMaxWidth()) {
                items(lines) { line -> Text(line, modifier = Modifier.padding(vertical = 2.dp)) }
            }
            OutlinedTextField(draft, { draft = it }, label = { Text("Message") }, modifier = Modifier.fillMaxWidth())
            Button(
                onClick = {
                    session.sendMessage(peer.trim(), draft)
                    draft = ""
                },
                modifier = Modifier.fillMaxWidth(),
            ) { Text("Send") }
        }
    }
}
