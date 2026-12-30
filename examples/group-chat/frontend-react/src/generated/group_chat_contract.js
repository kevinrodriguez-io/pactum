import { WASM_ABI_VERSION, instantiateBoltFFI, wireArraySize, wireOptionalSize, wireStringSize } from "@boltffi/runtime";
import { wasmBindgen as _wasmBindgen } from "./group_chat_contract_imports.js";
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
const CreateGroupBodyCodec = {
    size: (value) => ((wireStringSize(value.slug) + wireStringSize(value.title)) + wireStringSize(value.topic)),
    encode: (writer, value) => {
        writer.writeString(value.slug);
        writer.writeString(value.title);
        writer.writeString(value.topic);
    },
    decode: (reader) => {
        const slug = reader.readString();
        const title = reader.readString();
        const topic = reader.readString();
        return {
            slug: slug,
            title: title,
            topic: topic,
        };
    },
};
const GroupJoinedViewCodec = {
    size: (value) => wireStringSize(value.member),
    encode: (writer, value) => {
        writer.writeString(value.member);
    },
    decode: (reader) => {
        const member = reader.readString();
        return {
            member: member,
        };
    },
};
const GroupListViewCodec = {
    size: (value) => wireArraySize(value.groups, (__boltffiValue0) => GroupViewCodec.size(__boltffiValue0)),
    encode: (writer, value) => {
        writer.writeArray(value.groups, (__boltffiValue0) => {
            GroupViewCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const groups = reader.readArray(() => GroupViewCodec.decode(reader));
        return {
            groups: groups,
        };
    },
};
const GroupMessageAckCodec = {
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
const GroupViewCodec = {
    size: (value) => ((wireStringSize(value.slug) + wireStringSize(value.title)) + wireStringSize(value.topic)),
    encode: (writer, value) => {
        writer.writeString(value.slug);
        writer.writeString(value.title);
        writer.writeString(value.topic);
    },
    decode: (reader) => {
        const slug = reader.readString();
        const title = reader.readString();
        const topic = reader.readString();
        return {
            slug: slug,
            title: title,
            topic: topic,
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
export const Endpoint = {
    ListGroups: 0,
    CreateGroup: 1,
};
const EndpointCodec = {
    size: () => 4,
    encode: (writer, value) => {
        writer.writeI32(value);
    },
    decode: (reader) => {
        const value = reader.readI32();
        switch (value) {
            case 0: return Endpoint.ListGroups;
            case 1: return Endpoint.CreateGroup;
            default: throw new Error(`Unknown Endpoint wire tag: ${value}`);
        }
    },
};
const GroupCommandCodec = {
    size: (value) => {
        switch (value.tag) {
            case "JoinGroup": return (4 + wireStringSize(value.name));
            case "SendGroupMessage": return (4 + wireStringSize(value.body));
            case "TogglePin": return (4 + 8);
            case "LeaveGroup": return 4;
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "JoinGroup":
                writer.writeI32(0);
                writer.writeString(value.name);
                break;
            case "SendGroupMessage":
                writer.writeI32(1);
                writer.writeString(value.body);
                break;
            case "TogglePin":
                writer.writeI32(2);
                writer.writeI64(value.messageId);
                break;
            case "LeaveGroup":
                writer.writeI32(3);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "JoinGroup", name: reader.readString() };
            case 1: return { tag: "SendGroupMessage", body: reader.readString() };
            case 2: return { tag: "TogglePin", messageId: reader.readI64() };
            case 3: return { tag: "LeaveGroup" };
            default: throw new Error(`Unknown GroupCommand wire tag: ${tag}`);
        }
    },
};
const GroupEventCodec = {
    size: (value) => {
        switch (value.tag) {
            case "MemberJoined": return (4 + wireStringSize(value.name));
            case "MessagePosted": return (((4 + 8) + wireStringSize(value.name)) + wireStringSize(value.body));
            case "MessagePinChanged": return ((4 + 8) + 1);
            case "MemberLeft": return (4 + wireStringSize(value.name));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "MemberJoined":
                writer.writeI32(0);
                writer.writeString(value.name);
                break;
            case "MessagePosted":
                writer.writeI32(1);
                writer.writeI64(value.id);
                writer.writeString(value.name);
                writer.writeString(value.body);
                break;
            case "MessagePinChanged":
                writer.writeI32(2);
                writer.writeI64(value.id);
                writer.writeBool(value.pinned);
                break;
            case "MemberLeft":
                writer.writeI32(3);
                writer.writeString(value.name);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "MemberJoined", name: reader.readString() };
            case 1: return { tag: "MessagePosted", id: reader.readI64(), name: reader.readString(), body: reader.readString() };
            case 2: return { tag: "MessagePinChanged", id: reader.readI64(), pinned: reader.readBool() };
            case 3: return { tag: "MemberLeft", name: reader.readString() };
            default: throw new Error(`Unknown GroupEvent wire tag: ${tag}`);
        }
    },
};
const GroupReplyCodec = {
    size: (value) => {
        switch (value.tag) {
            case "GroupJoinedView": return (4 + GroupJoinedViewCodec.size(value.value));
            case "GroupMessageAck": return (4 + GroupMessageAckCodec.size(value.value));
            case "OkView": return (4 + OkViewCodec.size(value.value));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "GroupJoinedView":
                writer.writeI32(0);
                GroupJoinedViewCodec.encode(writer, value.value);
                break;
            case "GroupMessageAck":
                writer.writeI32(1);
                GroupMessageAckCodec.encode(writer, value.value);
                break;
            case "OkView":
                writer.writeI32(2);
                OkViewCodec.encode(writer, value.value);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "GroupJoinedView", value: GroupJoinedViewCodec.decode(reader) };
            case 1: return { tag: "GroupMessageAck", value: GroupMessageAckCodec.decode(reader) };
            case 2: return { tag: "OkView", value: OkViewCodec.decode(reader) };
            default: throw new Error(`Unknown GroupReply wire tag: ${tag}`);
        }
    },
};
const GroupServerFrameCodec = {
    size: (value) => {
        switch (value.tag) {
            case "Joined": return ((4 + wireStringSize(value.id)) + wireStringSize(value.member));
            case "Ack": return ((4 + wireStringSize(value.id)) + 8);
            case "Ok": return (4 + wireStringSize(value.id));
            case "Event": return (4 + GroupEventCodec.size(value.event));
            case "Error": return ((4 + wireStringSize(value.id)) + wireStringSize(value.reason));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "Joined":
                writer.writeI32(0);
                writer.writeString(value.id);
                writer.writeString(value.member);
                break;
            case "Ack":
                writer.writeI32(1);
                writer.writeString(value.id);
                writer.writeI64(value.messageId);
                break;
            case "Ok":
                writer.writeI32(2);
                writer.writeString(value.id);
                break;
            case "Event":
                writer.writeI32(3);
                GroupEventCodec.encode(writer, value.event);
                break;
            case "Error":
                writer.writeI32(4);
                writer.writeString(value.id);
                writer.writeString(value.reason);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "Joined", id: reader.readString(), member: reader.readString() };
            case 1: return { tag: "Ack", id: reader.readString(), messageId: reader.readI64() };
            case 2: return { tag: "Ok", id: reader.readString() };
            case 3: return { tag: "Event", event: GroupEventCodec.decode(reader) };
            case 4: return { tag: "Error", id: reader.readString(), reason: reader.readString() };
            default: throw new Error(`Unknown GroupServerFrame wire tag: ${tag}`);
        }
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
export function contractAgentToolsJsonHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_19group_chat_contract30contract_agent_tools_json_host(__boltffiReturn);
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
        _exports.boltffi_function_19group_chat_contract22contract_idl_json_host(__boltffiReturn);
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
        _exports.boltffi_function_19group_chat_contract25contract_json_schema_host(__boltffiReturn);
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
        _exports.boltffi_function_19group_chat_contract26contract_openapi_json_host(__boltffiReturn);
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
        _exports.boltffi_function_19group_chat_contract24contract_operations_host(__boltffiReturn);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumOperationSpecCodec.decode(__boltffiReader)));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractTypescriptClientHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_19group_chat_contract31contract_typescript_client_host(__boltffiReturn);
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
        _exports.boltffi_function_19group_chat_contract24contract_typescript_host(__boltffiReturn);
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
export function decodeCreateGroupBodyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract29decode_create_group_body_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateGroupBodyCodec.decode(__boltffiReader));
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
export function decodeGroupCommandHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract25decode_group_command_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupCommandCodec.decode(__boltffiReader));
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
export function decodeGroupEventHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract23decode_group_event_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupEventCodec.decode(__boltffiReader));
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
export function decodeGroupJoinedViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract29decode_group_joined_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupJoinedViewCodec.decode(__boltffiReader));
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
export function decodeGroupListViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract27decode_group_list_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupListViewCodec.decode(__boltffiReader));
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
export function decodeGroupMessageAckHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(32);
        try {
            _exports.boltffi_function_19group_chat_contract29decode_group_message_ack_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 16));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return GroupMessageAckCodec.decode(_module.readerAt((__boltffiReturn + 8)));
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
export function decodeGroupReplyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract23decode_group_reply_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupReplyCodec.decode(__boltffiReader));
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
export function decodeGroupServerFrameHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract30decode_group_server_frame_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupServerFrameCodec.decode(__boltffiReader));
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
export function decodeGroupViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract22decode_group_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupViewCodec.decode(__boltffiReader));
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
            _exports.boltffi_function_19group_chat_contract19decode_ok_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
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
export function encodeCreateGroupBodyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(CreateGroupBodyCodec.size(value));
    CreateGroupBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract29encode_create_group_body_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeGroupCommandHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupCommandCodec.size(value));
    GroupCommandCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract25encode_group_command_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeGroupEventHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupEventCodec.size(value));
    GroupEventCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract23encode_group_event_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeGroupJoinedViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupJoinedViewCodec.size(value));
    GroupJoinedViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract29encode_group_joined_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeGroupListViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupListViewCodec.size(value));
    GroupListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract27encode_group_list_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeGroupMessageAckHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupMessageAckCodec.size(value));
    GroupMessageAckCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract29encode_group_message_ack_host(__boltffiReturn, __boltffi_value_writer.ptr, format);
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
export function encodeGroupReplyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupReplyCodec.size(value));
    GroupReplyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract23encode_group_reply_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeGroupServerFrameHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupServerFrameCodec.size(value));
    GroupServerFrameCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract30encode_group_server_frame_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeGroupViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(GroupViewCodec.size(value));
    GroupViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract22encode_group_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeOkViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(OkViewCodec.size(value));
    OkViewCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract19encode_ok_view_host(__boltffiReturn, __boltffi_value_writer.ptr, format);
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
export function formatPath(endpoint, args) {
    const __boltffi_args_writer = _module.allocWriter(wireArraySize(args, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
    __boltffi_args_writer.writeArray(args, (__boltffiValue0) => {
        __boltffi_args_writer.writeString(__boltffiValue0);
    });
    const __boltffi_args_lent = _module.lendSpan(__boltffi_args_writer.ptr, __boltffi_args_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract11format_path(__boltffiReturn, endpoint, __boltffi_args_lent);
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
        _module.releaseLent(__boltffi_args_lent);
        _module.freeWriter(__boltffi_args_writer);
    }
}
export function groupCommandCatalogHost() {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_19group_chat_contract26group_command_catalog_host(__boltffiReturn);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumCommandSpecCodec.decode(__boltffiReader)));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function routeOf(endpoint) {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_19group_chat_contract8route_of(__boltffiReturn, endpoint);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function routeWith(endpoint, style) {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_19group_chat_contract10route_with(__boltffiReturn, endpoint, style);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function validateCreateGroupBodyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(CreateGroupBodyCodec.size(value));
    CreateGroupBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract31validate_create_group_body_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateGroupBodyCodec.decode(__boltffiReader));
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
export function validateGroupCommandHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupCommandCodec.size(value));
    GroupCommandCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract27validate_group_command_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupCommandCodec.decode(__boltffiReader));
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
export function validateGroupEventHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupEventCodec.size(value));
    GroupEventCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract25validate_group_event_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupEventCodec.decode(__boltffiReader));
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
export function validateGroupJoinedViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupJoinedViewCodec.size(value));
    GroupJoinedViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract31validate_group_joined_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupJoinedViewCodec.decode(__boltffiReader));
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
export function validateGroupListViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupListViewCodec.size(value));
    GroupListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract29validate_group_list_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupListViewCodec.decode(__boltffiReader));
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
export function validateGroupMessageAckHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupMessageAckCodec.size(value));
    GroupMessageAckCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(32);
        try {
            _exports.boltffi_function_19group_chat_contract31validate_group_message_ack_host(__boltffiReturn, __boltffi_value_writer.ptr);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 16));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return GroupMessageAckCodec.decode(_module.readerAt((__boltffiReturn + 8)));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.freeWriter(__boltffi_value_writer);
    }
}
export function validateGroupReplyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupReplyCodec.size(value));
    GroupReplyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract25validate_group_reply_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupReplyCodec.decode(__boltffiReader));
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
export function validateGroupServerFrameHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupServerFrameCodec.size(value));
    GroupServerFrameCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract32validate_group_server_frame_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupServerFrameCodec.decode(__boltffiReader));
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
export function validateGroupViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(GroupViewCodec.size(value));
    GroupViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_19group_chat_contract24validate_group_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => GroupViewCodec.decode(__boltffiReader));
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
export function validateOkViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(OkViewCodec.size(value));
    OkViewCodec.encode(__boltffi_value_writer, value);
    try {
        const __boltffiReturn = _module.reserveReturn(20);
        try {
            _exports.boltffi_function_19group_chat_contract21validate_ok_view_host(__boltffiReturn, __boltffi_value_writer.ptr);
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
//# sourceMappingURL=group_chat_contract.js.map