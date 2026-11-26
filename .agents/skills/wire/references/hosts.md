# Hosts

After decode, the host matches the UniFFI / NAPI / Rust value with its own control flow and database client. Rust does not call the next step.

## Loop

```text
for spec in peer_command_catalog():
    register(spec.name, spec.reply)

command = decode_peer_command(body, format)
reply   = host_process(command)
bytes   = encode_<reply_type>(reply, format)
socket.send(bytes)
```

Unknown commands fail in `decode` because they are not enum variants. Broken invariants fail in `decode` with that check's `code`. Map `WireError` onto the host's HTTP status or socket frame.

## Rust host

```rust
let command = decode_peer_command(&body, WireFormat::Json)?;
let reply = match command {
    PeerCommand::SendMessage { body, client_id } => {
        db.insert_emoji(&emoji, &client_id).await?;
        EmojiAck { ok: true }
    }
    PeerCommand::SetTyping { typing } => {
        presence.set_typing(typing).await?;
        // wrong reply type for this arm in a real app — use OkView
        return encode_ok_view(OkView { ok: true }, WireFormat::Json);
    }
};
Ok(encode_message_ack(reply, WireFormat::Json)?)
```

## Node host

```js
for (const spec of peerCommandCatalog()) {
  registry.set(spec.name, spec.reply);
}
const command = decodePeerCommand(body, "json");
const reply = await hostProcess(command); // your DB
socket.send(encodeMessageAck(reply, "json"));
```

## Python host

```python
for spec in peer_command_catalog():
    registry[spec.name] = spec.reply
command = decode_peer_command(body, WireFormat.JSON)
reply = host_process(command)
socket.send(encode_message_ack(reply, WireFormat.JSON))
```

Do not reimplement field checks in the host. Discover them from the catalog for docs, codegen, or UI; enforce them by calling decode.

Go hosts generate their types with the workspace `uniffi-bindgen-go` binary. The bookmarks server calls `DecodeCreateBookmarkBodyHost` and `EncodeBookmarkViewHost`; it does not declare the bookmark struct. Browsers use `uniffi-bindgen-react-native` (`ubrn build wasm2`) when the page should run the same checks.
