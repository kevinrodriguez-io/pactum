# Types and codec

## Commands, bodies, views, events

They are ordinary annotated types. `wire` does not invent frames, path matchers, or reply enums.

- **WebSocket commands:** an enum with `#[reply(Type)]` on each variant.
- **HTTP:** a body struct and a response struct. The host router owns the path and verb.
- **Events:** an enum the host encodes for pushes without a request.
- **Envelopes** (optional): author-defined models such as `{ id, command }`.

Serde chooses the on-wire shape (`tag`, `rename_all`). For internally tagged enums, put `#[serde(rename_all = "camelCase")]` on **each struct variant** so fields rename; enum-level `rename_all` renames variants only.

## Encode / decode

```rust
wire::encode(value, WireFormat::Binary, max_frame_bytes)?;
wire::decode::<T>(bytes, WireFormat::Json, max_frame_bytes)?;
```

- `WireFormat::Binary` — MessagePack named maps (`rmp_serde::to_vec_named`). Unknown fields ignored; `#[serde(default)]` covers fields older peers omit.
- `WireFormat::Json` — UTF-8 JSON with the same serde attributes.
- `peek_string_field(bytes, format, "id")` — read one top-level string without validating the rest.

`#[export]` on a type emits `decode_snake_name` / `encode_snake_name`. Command enums with `#[reply]` also emit `snake_name_catalog() -> Vec<CommandSpec>`.

## IDL

`ContractCatalog` and `render_idl_json` describe the contract for agents. TypeScript for browsers comes from `uniffi-bindgen-react-native` (`ubrn build wasm2`). TypeScript for Node comes from NAPI-RS.
