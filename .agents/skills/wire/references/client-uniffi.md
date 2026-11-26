# Clients (UniFFI)

Swift and Kotlin call encode, send with their own HTTP or socket stack, then decode.

1. Build a command value in the generated bindings.
2. `encode_peer_command(command, format)` → `Data` / `ByteArray`.
3. Send on `URLSession`, `OkHttp`, or the app's WebSocket client.
4. On the response bytes, `decode_message_ack(bytes, format)` (or the reply type named in the catalog).
5. Update UI from the typed value.

Pin `uniffi = "=0.32.1"` and generate with the workspace `uniffi-bindgen` / `uniffi-bindgen-swift` binaries so scaffolding and bindgen never skew.

The contract crate must use `crate-type = ["cdylib", "staticlib"]` when shipping mobile bindings. Cancellation does not propagate through UniFFI; expose an explicit cancel flag in the product core if needed (see rust-domain).

Clients validate on encode before the bytes leave the device. The server validates again on decode. Same annotations, same codes.
