import { WASM_ABI_VERSION, instantiateBoltFFI, wireArraySize, wireOptionalSize, wireStringSize } from "@boltffi/runtime";
import { wasmBindgen as _wasmBindgen } from "./peer_chat_contract_imports.js";
let _module;
let _exports;
const _callbackImports = {};
export default async function init(source) {
    let rollback;
    try {
        await instantiateBoltFFI(source, WASM_ABI_VERSION, {
            env: _callbackImports,
            wasmBindgen: _wasmBindgen,
            bind(module) {
                const previousModule = _module;
                const previousExports = _exports;
                _module = module;
                _exports = module.exports;
                rollback = () => {
                    if (_module !== module)
                        return;
                    _module = previousModule;
                    _exports = previousExports;
                };
            },
        });
    }
    catch (error) {
        rollback?.();
        throw error;
    }
}
// Lower-level counterpart to `options.signal` / `options.cancelId`.
// `callId` must be unique among in-flight calls -- see AsyncFutureManager.cancelById.
export function __boltffiCancelById(callId) {
    _module.asyncManager.cancelById(callId);
}
const ChatMessageCodec = {
    size: (value) => ((8 + wireStringSize(value.fromPeer)) + wireStringSize(value.body)),
    encode: (writer, value) => {
        writer.writeI64(value.id);
        writer.writeString(value.fromPeer);
        writer.writeString(value.body);
    },
    decode: (reader) => {
        const id = reader.readI64();
        const fromPeer = reader.readString();
        const body = reader.readString();
        return {
            id: id,
            fromPeer: fromPeer,
            body: body,
        };
    },
};
const HistoryViewCodec = {
    size: (value) => wireArraySize(value.messages, (__boltffiValue0) => ChatMessageCodec.size(__boltffiValue0)),
    encode: (writer, value) => {
        writer.writeArray(value.messages, (__boltffiValue0) => {
            ChatMessageCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const messages = reader.readArray(() => ChatMessageCodec.decode(reader));
        return {
            messages: messages,
        };
    },
};
const MessageAckCodec = {
    size: (value) => 8,
    encode: (writer, value) => {
        writer.writeI64(value.messageId);
    },
    decode: (reader) => {
        const messageId = reader.readI64();
        return {
            messageId: messageId,
        };
    },
};
const OkViewCodec = {
    size: (value) => 1,
    encode: (writer, value) => {
        writer.writeBool(value.ok);
    },
    decode: (reader) => {
        const ok = reader.readBool();
        return {
            ok: ok,
        };
    },
};
const PactumCommandSpecCodec = {
    size: (value) => (((((wireStringSize(value.name) + wireStringSize(value.reply)) + wireOptionalSize(value.doc, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + 1) + wireArraySize(value.fields, (__boltffiValue0) => PactumFieldSchemaCodec.size(__boltffiValue0))) + wireArraySize(value.invariants, (__boltffiValue0) => PactumInvariantSpecCodec.size(__boltffiValue0))),
    encode: (writer, value) => {
        writer.writeString(value.name);
        writer.writeString(value.reply);
        writer.writeOptional(value.doc, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeBool(value.deprecated);
        writer.writeArray(value.fields, (__boltffiValue0) => {
            PactumFieldSchemaCodec.encode(writer, __boltffiValue0);
        });
        writer.writeArray(value.invariants, (__boltffiValue0) => {
            PactumInvariantSpecCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const name = reader.readString();
        const reply = reader.readString();
        const doc = reader.readOptional(() => reader.readString());
        const deprecated = reader.readBool();
        const fields = reader.readArray(() => PactumFieldSchemaCodec.decode(reader));
        const invariants = reader.readArray(() => PactumInvariantSpecCodec.decode(reader));
        return {
            name: name,
            reply: reply,
            doc: doc,
            deprecated: deprecated,
            fields: fields,
            invariants: invariants,
        };
    },
};
const PactumFieldSchemaCodec = {
    size: (value) => (((((((wireStringSize(value.name) + wireStringSize(value.typeName)) + 1) + wireOptionalSize(value.doc, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + 1) + 1) + wireArraySize(value.normalizers, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireArraySize(value.invariants, (__boltffiValue0) => PactumInvariantSpecCodec.size(__boltffiValue0))),
    encode: (writer, value) => {
        writer.writeString(value.name);
        writer.writeString(value.typeName);
        writer.writeBool(value.optional);
        writer.writeOptional(value.doc, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeBool(value.deprecated);
        writer.writeBool(value.flatten);
        writer.writeArray(value.normalizers, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeArray(value.invariants, (__boltffiValue0) => {
            PactumInvariantSpecCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const name = reader.readString();
        const typeName = reader.readString();
        const optional = reader.readBool();
        const doc = reader.readOptional(() => reader.readString());
        const deprecated = reader.readBool();
        const flatten = reader.readBool();
        const normalizers = reader.readArray(() => reader.readString());
        const invariants = reader.readArray(() => PactumInvariantSpecCodec.decode(reader));
        return {
            name: name,
            typeName: typeName,
            optional: optional,
            doc: doc,
            deprecated: deprecated,
            flatten: flatten,
            normalizers: normalizers,
            invariants: invariants,
        };
    },
};
const PactumInvariantSpecCodec = {
    size: (value) => ((((wireStringSize(value.code) + wireOptionalSize(value.field, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireStringSize(value.kind)) + wireStringSize(value.detail)) + wireOptionalSize(value.scope, (__boltffiValue0) => wireStringSize(__boltffiValue0))),
    encode: (writer, value) => {
        writer.writeString(value.code);
        writer.writeOptional(value.field, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeString(value.kind);
        writer.writeString(value.detail);
        writer.writeOptional(value.scope, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
    },
    decode: (reader) => {
        const code = reader.readString();
        const field = reader.readOptional(() => reader.readString());
        const kind = reader.readString();
        const detail = reader.readString();
        const scope = reader.readOptional(() => reader.readString());
        return {
            code: code,
            field: field,
            kind: kind,
            detail: detail,
            scope: scope,
        };
    },
};
const PactumIssueCodec = {
    size: (value) => ((wireStringSize(value.field) + wireStringSize(value.code)) + wireStringSize(value.reason)),
    encode: (writer, value) => {
        writer.writeString(value.field);
        writer.writeString(value.code);
        writer.writeString(value.reason);
    },
    decode: (reader) => {
        const field = reader.readString();
        const code = reader.readString();
        const reason = reader.readString();
        return {
            field: field,
            code: code,
            reason: reason,
        };
    },
};
const PactumOperationSpecCodec = {
    size: (value) => (((((((((((wireStringSize(value.name) + wireOptionalSize(value.body, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireStringSize(value.response)) + wireOptionalSize(value.method, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireOptionalSize(value.path, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireOptionalSize(value.status, (__boltffiValue0) => 2)) + wireOptionalSize(value.pathParams, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireOptionalSize(value.query, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireOptionalSize(value.headers, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + (4 + (value.errors.length * 2))) + wireOptionalSize(value.doc, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + 1),
    encode: (writer, value) => {
        writer.writeString(value.name);
        writer.writeOptional(value.body, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeString(value.response);
        writer.writeOptional(value.method, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeOptional(value.path, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeOptional(value.status, (__boltffiValue0) => {
            writer.writeU16(__boltffiValue0);
        });
        writer.writeOptional(value.pathParams, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeOptional(value.query, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeOptional(value.headers, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeArray(value.errors, (__boltffiValue0) => {
            writer.writeU16(__boltffiValue0);
        });
        writer.writeOptional(value.doc, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeBool(value.deprecated);
    },
    decode: (reader) => {
        const name = reader.readString();
        const body = reader.readOptional(() => reader.readString());
        const response = reader.readString();
        const method = reader.readOptional(() => reader.readString());
        const path = reader.readOptional(() => reader.readString());
        const status = reader.readOptional(() => reader.readU16());
        const pathParams = reader.readOptional(() => reader.readString());
        const query = reader.readOptional(() => reader.readString());
        const headers = reader.readOptional(() => reader.readString());
        const errors = reader.readU16Array();
        const doc = reader.readOptional(() => reader.readString());
        const deprecated = reader.readBool();
        return {
            name: name,
            body: body,
            response: response,
            method: method,
            path: path,
            status: status,
            pathParams: pathParams,
            query: query,
            headers: headers,
            errors: errors,
            doc: doc,
            deprecated: deprecated,
        };
    },
};
const PactumRouteCodec = {
    size: (value) => ((((((wireStringSize(value.name) + wireStringSize(value.method)) + wireStringSize(value.path)) + wireStringSize(value.pattern)) + 2) + wireStringSize(value.colonPath)) + wireArraySize(value.segments, (__boltffiValue0) => PactumPathSegmentCodec.size(__boltffiValue0))),
    encode: (writer, value) => {
        writer.writeString(value.name);
        writer.writeString(value.method);
        writer.writeString(value.path);
        writer.writeString(value.pattern);
        writer.writeU16(value.status);
        writer.writeString(value.colonPath);
        writer.writeArray(value.segments, (__boltffiValue0) => {
            PactumPathSegmentCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const name = reader.readString();
        const method = reader.readString();
        const path = reader.readString();
        const pattern = reader.readString();
        const status = reader.readU16();
        const colonPath = reader.readString();
        const segments = reader.readArray(() => PactumPathSegmentCodec.decode(reader));
        return {
            name: name,
            method: method,
            path: path,
            pattern: pattern,
            status: status,
            colonPath: colonPath,
            segments: segments,
        };
    },
};
const SessionReadyCodec = {
    size: (value) => wireStringSize(value.handle),
    encode: (writer, value) => {
        writer.writeString(value.handle);
    },
    decode: (reader) => {
        const handle = reader.readString();
        return {
            handle: handle,
        };
    },
};
export const HostFormat = {
    Binary: 0,
    Json: 1,
};
const HostFormatCodec = {
    size: () => 4,
    encode: (writer, value) => {
        writer.writeI32(value);
    },
    decode: (reader) => {
        const value = reader.readI32();
        switch (value) {
            case 0: return HostFormat.Binary;
            case 1: return HostFormat.Json;
            default: throw new Error(`Unknown HostFormat wire tag: ${value}`);
        }
    },
};
export class PactumBindErrorException extends Error {
    constructor(value) {
        super("PactumBindError");
        this.value = value;
        this.name = "PactumBindErrorException";
    }
}
const PactumBindErrorCodec = {
    size: (value) => {
        switch (value.tag) {
            case "FrameTooLarge": return (((4 + wireStringSize(value.reason)) + 8) + 8);
            case "Codec": return (4 + wireStringSize(value.reason));
            case "Invalid": return (((4 + wireStringSize(value.code)) + wireStringSize(value.reason)) + wireArraySize(value.issues, (__boltffiValue0) => PactumIssueCodec.size(__boltffiValue0)));
            case "Host": return ((4 + wireStringSize(value.code)) + wireStringSize(value.reason));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "FrameTooLarge":
                writer.writeI32(0);
                writer.writeString(value.reason);
                writer.writeU64(value.maxFrameBytes);
                writer.writeU64(value.actualBytes);
                break;
            case "Codec":
                writer.writeI32(1);
                writer.writeString(value.reason);
                break;
            case "Invalid":
                writer.writeI32(2);
                writer.writeString(value.code);
                writer.writeString(value.reason);
                writer.writeArray(value.issues, (__boltffiValue0) => {
                    PactumIssueCodec.encode(writer, __boltffiValue0);
                });
                break;
            case "Host":
                writer.writeI32(3);
                writer.writeString(value.code);
                writer.writeString(value.reason);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "FrameTooLarge", reason: reader.readString(), maxFrameBytes: reader.readU64(), actualBytes: reader.readU64() };
            case 1: return { tag: "Codec", reason: reader.readString() };
            case 2: return { tag: "Invalid", code: reader.readString(), reason: reader.readString(), issues: reader.readArray(() => PactumIssueCodec.decode(reader)) };
            case 3: return { tag: "Host", code: reader.readString(), reason: reader.readString() };
            default: throw new Error(`Unknown PactumBindError wire tag: ${tag}`);
        }
    },
};
const PactumPathSegmentCodec = {
    size: (value) => {
        switch (value.tag) {
            case "Static": return (4 + wireStringSize(value.value));
            case "Param": return (4 + wireStringSize(value.name));
            case "Wildcard": return (4 + wireStringSize(value.name));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "Static":
                writer.writeI32(0);
                writer.writeString(value.value);
                break;
            case "Param":
                writer.writeI32(1);
                writer.writeString(value.name);
                break;
            case "Wildcard":
                writer.writeI32(2);
                writer.writeString(value.name);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "Static", value: reader.readString() };
            case 1: return { tag: "Param", name: reader.readString() };
            case 2: return { tag: "Wildcard", name: reader.readString() };
            default: throw new Error(`Unknown PactumPathSegment wire tag: ${tag}`);
        }
    },
};
export const PactumPathStyle = {
    Brace: 0,
    BraceStar: 1,
    BraceDots: 2,
    BracePath: 3,
    ColonStar: 4,
    ColonWildcard: 5,
    Angle: 6,
};
const PactumPathStyleCodec = {
    size: () => 4,
    encode: (writer, value) => {
        writer.writeI32(value);
    },
    decode: (reader) => {
        const value = reader.readI32();
        switch (value) {
            case 0: return PactumPathStyle.Brace;
            case 1: return PactumPathStyle.BraceStar;
            case 2: return PactumPathStyle.BraceDots;
            case 3: return PactumPathStyle.BracePath;
            case 4: return PactumPathStyle.ColonStar;
            case 5: return PactumPathStyle.ColonWildcard;
            case 6: return PactumPathStyle.Angle;
            default: throw new Error(`Unknown PactumPathStyle wire tag: ${value}`);
        }
    },
};
const PeerCommandCodec = {
    size: (value) => {
        switch (value.tag) {
            case "Identify": return (4 + wireStringSize(value.handle));
            case "SendMessage": return (((4 + wireStringSize(value.toPeer)) + wireStringSize(value.body)) + wireStringSize(value.clientId));
            case "ReactMessage": return ((4 + 8) + wireStringSize(value.emoji));
            case "SetTyping": return ((4 + wireStringSize(value.toPeer)) + 1);
            case "LoadHistory": return ((4 + wireStringSize(value.withPeer)) + 4);
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "Identify":
                writer.writeI32(0);
                writer.writeString(value.handle);
                break;
            case "SendMessage":
                writer.writeI32(1);
                writer.writeString(value.toPeer);
                writer.writeString(value.body);
                writer.writeString(value.clientId);
                break;
            case "ReactMessage":
                writer.writeI32(2);
                writer.writeI64(value.messageId);
                writer.writeString(value.emoji);
                break;
            case "SetTyping":
                writer.writeI32(3);
                writer.writeString(value.toPeer);
                writer.writeBool(value.typing);
                break;
            case "LoadHistory":
                writer.writeI32(4);
                writer.writeString(value.withPeer);
                writer.writeU32(value.limit);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "Identify", handle: reader.readString() };
            case 1: return { tag: "SendMessage", toPeer: reader.readString(), body: reader.readString(), clientId: reader.readString() };
            case 2: return { tag: "ReactMessage", messageId: reader.readI64(), emoji: reader.readString() };
            case 3: return { tag: "SetTyping", toPeer: reader.readString(), typing: reader.readBool() };
            case 4: return { tag: "LoadHistory", withPeer: reader.readString(), limit: reader.readU32() };
            default: throw new Error(`Unknown PeerCommand wire tag: ${tag}`);
        }
    },
};
const PeerEventCodec = {
    size: (value) => {
        switch (value.tag) {
            case "MessageReceived": return (((4 + 8) + wireStringSize(value.fromPeer)) + wireStringSize(value.body));
            case "ReactionUpdated": return ((4 + 8) + wireStringSize(value.emoji));
            case "PeerTyping": return ((4 + wireStringSize(value.fromPeer)) + 1);
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "MessageReceived":
                writer.writeI32(0);
                writer.writeI64(value.id);
                writer.writeString(value.fromPeer);
                writer.writeString(value.body);
                break;
            case "ReactionUpdated":
                writer.writeI32(1);
                writer.writeI64(value.messageId);
                writer.writeString(value.emoji);
                break;
            case "PeerTyping":
                writer.writeI32(2);
                writer.writeString(value.fromPeer);
                writer.writeBool(value.typing);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "MessageReceived", id: reader.readI64(), fromPeer: reader.readString(), body: reader.readString() };
            case 1: return { tag: "ReactionUpdated", messageId: reader.readI64(), emoji: reader.readString() };
            case 2: return { tag: "PeerTyping", fromPeer: reader.readString(), typing: reader.readBool() };
            default: throw new Error(`Unknown PeerEvent wire tag: ${tag}`);
        }
    },
};
const PeerReplyCodec = {
    size: (value) => {
        switch (value.tag) {
            case "SessionReady": return (4 + SessionReadyCodec.size(value.value));
            case "MessageAck": return (4 + MessageAckCodec.size(value.value));
            case "OkView": return (4 + OkViewCodec.size(value.value));
            case "HistoryView": return (4 + HistoryViewCodec.size(value.value));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "SessionReady":
                writer.writeI32(0);
                SessionReadyCodec.encode(writer, value.value);
                break;
            case "MessageAck":
                writer.writeI32(1);
                MessageAckCodec.encode(writer, value.value);
                break;
            case "OkView":
                writer.writeI32(2);
                OkViewCodec.encode(writer, value.value);
                break;
            case "HistoryView":
                writer.writeI32(3);
                HistoryViewCodec.encode(writer, value.value);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "SessionReady", value: SessionReadyCodec.decode(reader) };
            case 1: return { tag: "MessageAck", value: MessageAckCodec.decode(reader) };
            case 2: return { tag: "OkView", value: OkViewCodec.decode(reader) };
            case 3: return { tag: "HistoryView", value: HistoryViewCodec.decode(reader) };
            default: throw new Error(`Unknown PeerReply wire tag: ${tag}`);
        }
    },
};
const PeerServerFrameCodec = {
    size: (value) => {
        switch (value.tag) {
            case "MessageAck": return ((4 + wireStringSize(value.id)) + 8);
            case "Ok": return (4 + wireStringSize(value.id));
            case "Session": return ((4 + wireStringSize(value.id)) + wireStringSize(value.handle));
            case "History": return ((4 + wireStringSize(value.id)) + wireArraySize(value.messages, (__boltffiValue0) => ChatMessageCodec.size(__boltffiValue0)));
            case "Event": return (4 + PeerEventCodec.size(value.event));
            case "Error": return ((4 + wireStringSize(value.id)) + wireStringSize(value.reason));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "MessageAck":
                writer.writeI32(0);
                writer.writeString(value.id);
                writer.writeI64(value.messageId);
                break;
            case "Ok":
                writer.writeI32(1);
                writer.writeString(value.id);
                break;
            case "Session":
                writer.writeI32(2);
                writer.writeString(value.id);
                writer.writeString(value.handle);
                break;
            case "History":
                writer.writeI32(3);
                writer.writeString(value.id);
                writer.writeArray(value.messages, (__boltffiValue0) => {
                    ChatMessageCodec.encode(writer, __boltffiValue0);
                });
                break;
            case "Event":
                writer.writeI32(4);
                PeerEventCodec.encode(writer, value.event);
                break;
            case "Error":
                writer.writeI32(5);
                writer.writeString(value.id);
                writer.writeString(value.reason);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "MessageAck", id: reader.readString(), messageId: reader.readI64() };
            case 1: return { tag: "Ok", id: reader.readString() };
            case 2: return { tag: "Session", id: reader.readString(), handle: reader.readString() };
            case 3: return { tag: "History", id: reader.readString(), messages: reader.readArray(() => ChatMessageCodec.decode(reader)) };
            case 4: return { tag: "Event", event: PeerEventCodec.decode(reader) };
            case 5: return { tag: "Error", id: reader.readString(), reason: reader.readString() };
            default: throw new Error(`Unknown PeerServerFrame wire tag: ${tag}`);
        }
    },
};
export function contractAgentToolsJsonHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_18peer_chat_contract30contract_agent_tools_json_host(__boltffiReturn);
        if (_module.failed(__boltffiReturn)) {
            const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
            throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
        }
        return _module.takeUtf8String((__boltffiReturn + 4));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractIdlJsonHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_18peer_chat_contract22contract_idl_json_host(__boltffiReturn);
        if (_module.failed(__boltffiReturn)) {
            const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
            throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
        }
        return _module.takeUtf8String((__boltffiReturn + 4));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractJsonSchemaHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_18peer_chat_contract25contract_json_schema_host(__boltffiReturn);
        if (_module.failed(__boltffiReturn)) {
            const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
            throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
        }
        return _module.takeUtf8String((__boltffiReturn + 4));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractOpenapiJsonHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_18peer_chat_contract26contract_openapi_json_host(__boltffiReturn);
        if (_module.failed(__boltffiReturn)) {
            const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
            throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
        }
        return _module.takeUtf8String((__boltffiReturn + 4));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractOperationsHost() {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_18peer_chat_contract24contract_operations_host(__boltffiReturn);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumOperationSpecCodec.decode(__boltffiReader)));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractTypescriptClientHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_18peer_chat_contract31contract_typescript_client_host(__boltffiReturn);
        if (_module.failed(__boltffiReturn)) {
            const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
            throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
        }
        return _module.takeUtf8String((__boltffiReturn + 4));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractTypescriptHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_18peer_chat_contract24contract_typescript_host(__boltffiReturn);
        if (_module.failed(__boltffiReturn)) {
            const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
            throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
        }
        return _module.takeUtf8String((__boltffiReturn + 4));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function decodeChatMessageHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24decode_chat_message_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => ChatMessageCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodeHistoryViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24decode_history_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => HistoryViewCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodeMessageAckHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(32);
        try {
            _exports.boltffi_function_18peer_chat_contract23decode_message_ack_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 16));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return MessageAckCodec.decode(_module.readerAt((__boltffiReturn + 8)));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodeOkViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(20);
        try {
            _exports.boltffi_function_18peer_chat_contract19decode_ok_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 4));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return OkViewCodec.decode(_module.readerAt((__boltffiReturn + 1)));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodePeerCommandHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24decode_peer_command_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerCommandCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodePeerEventHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract22decode_peer_event_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerEventCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodePeerReplyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract22decode_peer_reply_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerReplyCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodePeerServerFrameHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract29decode_peer_server_frame_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerServerFrameCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function decodeSessionReadyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract25decode_session_ready_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => SessionReadyCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_bytes_lent);
        _module.freeAlloc(__boltffi_bytes_allocation);
    }
}
export function encodeChatMessageHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(ChatMessageCodec.size(value));
    ChatMessageCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24encode_chat_message_host(__boltffiReturn, __boltffi_value_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodeHistoryViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(HistoryViewCodec.size(value));
    HistoryViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24encode_history_view_host(__boltffiReturn, __boltffi_value_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodeMessageAckHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(MessageAckCodec.size(value));
    MessageAckCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract23encode_message_ack_host(__boltffiReturn, __boltffi_value_writer.ptr, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodeOkViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(OkViewCodec.size(value));
    OkViewCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract19encode_ok_view_host(__boltffiReturn, __boltffi_value_writer.ptr, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodePeerCommandHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(PeerCommandCodec.size(value));
    PeerCommandCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24encode_peer_command_host(__boltffiReturn, __boltffi_value_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodePeerEventHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(PeerEventCodec.size(value));
    PeerEventCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract22encode_peer_event_host(__boltffiReturn, __boltffi_value_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodePeerReplyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(PeerReplyCodec.size(value));
    PeerReplyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract22encode_peer_reply_host(__boltffiReturn, __boltffi_value_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodePeerServerFrameHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(PeerServerFrameCodec.size(value));
    PeerServerFrameCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract29encode_peer_server_frame_host(__boltffiReturn, __boltffi_value_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function encodeSessionReadyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(SessionReadyCodec.size(value));
    SessionReadyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract25encode_session_ready_host(__boltffiReturn, __boltffi_value_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeBytes((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function extractMentions(body) {
    const __boltffi_body_allocation = _module.allocWireString(body);
    const __boltffi_body_lent = _module.lendSpan(__boltffi_body_allocation.ptr, __boltffi_body_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(16);
        try {
            _exports.boltffi_function_18peer_chat_contract16extract_mentions(__boltffiReturn, __boltffi_body_lent);
            return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => __boltffiReader.readString()));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_body_lent);
        _module.freeAlloc(__boltffi_body_allocation);
    }
}
export function peerCommandCatalogHost() {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_18peer_chat_contract25peer_command_catalog_host(__boltffiReturn);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumCommandSpecCodec.decode(__boltffiReader)));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function validateChatMessageHost(value) {
    const __boltffi_value_writer = _module.allocWriter(ChatMessageCodec.size(value));
    ChatMessageCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract26validate_chat_message_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => ChatMessageCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validateDirectMessage(fromPeer, toPeer, body) {
    const __boltffi_fromPeer_allocation = _module.allocWireString(fromPeer);
    const __boltffi_fromPeer_lent = _module.lendSpan(__boltffi_fromPeer_allocation.ptr, __boltffi_fromPeer_allocation.len);
    const __boltffi_toPeer_allocation = _module.allocWireString(toPeer);
    const __boltffi_toPeer_lent = _module.lendSpan(__boltffi_toPeer_allocation.ptr, __boltffi_toPeer_allocation.len);
    const __boltffi_body_allocation = _module.allocWireString(body);
    const __boltffi_body_lent = _module.lendSpan(__boltffi_body_allocation.ptr, __boltffi_body_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract23validate_direct_message(__boltffiReturn, __boltffi_fromPeer_lent, __boltffi_toPeer_lent, __boltffi_body_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.takeUtf8String((__boltffiReturn + 4));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_fromPeer_lent);
        _module.freeAlloc(__boltffi_fromPeer_allocation);
        _module.releaseLent(__boltffi_toPeer_lent);
        _module.freeAlloc(__boltffi_toPeer_allocation);
        _module.releaseLent(__boltffi_body_lent);
        _module.freeAlloc(__boltffi_body_allocation);
    }
}
export function validateHistoryViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(HistoryViewCodec.size(value));
    HistoryViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract26validate_history_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => HistoryViewCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validateMessageAckHost(value) {
    const __boltffi_value_writer = _module.allocWriter(MessageAckCodec.size(value));
    MessageAckCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(32);
        try {
            _exports.boltffi_function_18peer_chat_contract25validate_message_ack_host(__boltffiReturn, __boltffi_value_writer.ptr);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 16));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return MessageAckCodec.decode(_module.readerAt((__boltffiReturn + 8)));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validateOkViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(OkViewCodec.size(value));
    OkViewCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(20);
        try {
            _exports.boltffi_function_18peer_chat_contract21validate_ok_view_host(__boltffiReturn, __boltffi_value_writer.ptr);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 4));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return OkViewCodec.decode(_module.readerAt((__boltffiReturn + 1)));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validatePeerCommandHost(value) {
    const __boltffi_value_writer = _module.allocWriter(PeerCommandCodec.size(value));
    PeerCommandCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract26validate_peer_command_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerCommandCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validatePeerEventHost(value) {
    const __boltffi_value_writer = _module.allocWriter(PeerEventCodec.size(value));
    PeerEventCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24validate_peer_event_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerEventCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validatePeerReplyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(PeerReplyCodec.size(value));
    PeerReplyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract24validate_peer_reply_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerReplyCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validatePeerServerFrameHost(value) {
    const __boltffi_value_writer = _module.allocWriter(PeerServerFrameCodec.size(value));
    PeerServerFrameCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract31validate_peer_server_frame_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => PeerServerFrameCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validateSessionReadyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(SessionReadyCodec.size(value));
    SessionReadyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_18peer_chat_contract27validate_session_ready_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => SessionReadyCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_value_lent);
        _module.freeWriter(__boltffi_value_writer);
    }
}
//# sourceMappingURL=peer_chat_contract.js.map