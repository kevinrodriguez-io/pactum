# couple-chat example

A contract-only crate: commands, replies, events, and HTTP body/view types.
No handlers, routers, or database code.

## Host loop

```text
for spec in couple_command_catalog():
    register(spec.name, spec.reply)

command = decode_couple_command(body, format)   # invariants run here
reply   = host_process(command)                 # database and tools stay here
bytes   = encode_emoji_ack(reply, format)       # spec.reply selects the encoder
socket.send(bytes)
```

Node-shaped sketch:

```js
for (const spec of coupleCommandCatalog()) {
  registry.set(spec.name, spec.reply);
}
const command = decodeCoupleCommand(body, "json");
const reply = await hostProcess(command); // your DB / queues
socket.send(encodeEmojiAck(reply, "json"));
```

Python-shaped sketch:

```python
for spec in couple_command_catalog():
    registry[spec.name] = spec.reply
command = decode_couple_command(body, WireFormat.JSON)
reply = host_process(command)
socket.send(encode_emoji_ack(reply, WireFormat.JSON))
```

## Tests

```bash
cargo test -p couple-chat
```
