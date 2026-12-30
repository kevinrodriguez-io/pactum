import { WASM_ABI_VERSION, instantiateBoltFFI, wireArraySize, wireOptionalSize, wireStringSize } from "@boltffi/runtime";
import { wasmBindgen as _wasmBindgen } from "./kanban_contract_imports.js";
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
const CardListViewCodec = {
    size: (value) => wireArraySize(value.cards, (__boltffiValue0) => CardViewCodec.size(__boltffiValue0)),
    encode: (writer, value) => {
        writer.writeArray(value.cards, (__boltffiValue0) => {
            CardViewCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const cards = reader.readArray(() => CardViewCodec.decode(reader));
        return {
            cards: cards,
        };
    },
};
const CardViewCodec = {
    size: (value) => (((8 + wireStringSize(value.title)) + wireStringSize(value.column)) + wireOptionalSize(value.assignee, (__boltffiValue0) => wireStringSize(__boltffiValue0))),
    encode: (writer, value) => {
        writer.writeI64(value.id);
        writer.writeString(value.title);
        writer.writeString(value.column);
        writer.writeOptional(value.assignee, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
    },
    decode: (reader) => {
        const id = reader.readI64();
        const title = reader.readString();
        const column = reader.readString();
        const assignee = reader.readOptional(() => reader.readString());
        return {
            id: id,
            title: title,
            column: column,
            assignee: assignee,
        };
    },
};
const CreateCardBodyCodec = {
    size: (value) => ((wireStringSize(value.title) + wireStringSize(value.column)) + wireOptionalSize(value.assignee, (__boltffiValue0) => wireStringSize(__boltffiValue0))),
    encode: (writer, value) => {
        writer.writeString(value.title);
        writer.writeString(value.column);
        writer.writeOptional(value.assignee, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
    },
    decode: (reader) => {
        const title = reader.readString();
        const column = reader.readString();
        const assignee = reader.readOptional(() => reader.readString());
        return {
            title: title,
            column: column,
            assignee: assignee,
        };
    },
};
const ErrorViewCodec = {
    size: (value) => (wireStringSize(value.code) + wireStringSize(value.reason)),
    encode: (writer, value) => {
        writer.writeString(value.code);
        writer.writeString(value.reason);
    },
    decode: (reader) => {
        const code = reader.readString();
        const reason = reader.readString();
        return {
            code: code,
            reason: reason,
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
const BoardCommandCodec = {
    size: (value) => {
        switch (value.tag) {
            case "MoveCard": return ((4 + 8) + wireStringSize(value.column));
            case "AssignCard": return ((4 + 8) + wireOptionalSize(value.assignee, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "MoveCard":
                writer.writeI32(0);
                writer.writeI64(value.id);
                writer.writeString(value.column);
                break;
            case "AssignCard":
                writer.writeI32(1);
                writer.writeI64(value.id);
                writer.writeOptional(value.assignee, (__boltffiValue0) => {
                    writer.writeString(__boltffiValue0);
                });
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "MoveCard", id: reader.readI64(), column: reader.readString() };
            case 1: return { tag: "AssignCard", id: reader.readI64(), assignee: reader.readOptional(() => reader.readString()) };
            default: throw new Error(`Unknown BoardCommand wire tag: ${tag}`);
        }
    },
};
const BoardEventCodec = {
    size: (value) => {
        switch (value.tag) {
            case "CardCreated": return (4 + CardViewCodec.size(value.card));
            case "CardUpdated": return (4 + CardViewCodec.size(value.card));
            case "CardDeleted": return (4 + 8);
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "CardCreated":
                writer.writeI32(0);
                CardViewCodec.encode(writer, value.card);
                break;
            case "CardUpdated":
                writer.writeI32(1);
                CardViewCodec.encode(writer, value.card);
                break;
            case "CardDeleted":
                writer.writeI32(2);
                writer.writeI64(value.id);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "CardCreated", card: CardViewCodec.decode(reader) };
            case 1: return { tag: "CardUpdated", card: CardViewCodec.decode(reader) };
            case 2: return { tag: "CardDeleted", id: reader.readI64() };
            default: throw new Error(`Unknown BoardEvent wire tag: ${tag}`);
        }
    },
};
const BoardReplyCodec = {
    size: (value) => {
        switch (value.tag) {
            case "CardView": return (4 + CardViewCodec.size(value.value));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "CardView":
                writer.writeI32(0);
                CardViewCodec.encode(writer, value.value);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "CardView", value: CardViewCodec.decode(reader) };
            default: throw new Error(`Unknown BoardReply wire tag: ${tag}`);
        }
    },
};
const BoardServerFrameCodec = {
    size: (value) => {
        switch (value.tag) {
            case "Event": return (4 + BoardEventCodec.size(value.payload));
            case "Error": return ((4 + wireStringSize(value.code)) + wireStringSize(value.reason));
        }
    },
    encode: (writer, value) => {
        switch (value.tag) {
            case "Event":
                writer.writeI32(0);
                BoardEventCodec.encode(writer, value.payload);
                break;
            case "Error":
                writer.writeI32(1);
                writer.writeString(value.code);
                writer.writeString(value.reason);
                break;
        }
    },
    decode: (reader) => {
        const tag = reader.readI32();
        switch (tag) {
            case 0: return { tag: "Event", payload: BoardEventCodec.decode(reader) };
            case 1: return { tag: "Error", code: reader.readString(), reason: reader.readString() };
            default: throw new Error(`Unknown BoardServerFrame wire tag: ${tag}`);
        }
    },
};
export const Endpoint = {
    ListCards: 0,
    CreateCard: 1,
    DeleteCard: 2,
};
const EndpointCodec = {
    size: () => 4,
    encode: (writer, value) => {
        writer.writeI32(value);
    },
    decode: (reader) => {
        const value = reader.readI32();
        switch (value) {
            case 0: return Endpoint.ListCards;
            case 1: return Endpoint.CreateCard;
            case 2: return Endpoint.DeleteCard;
            default: throw new Error(`Unknown Endpoint wire tag: ${value}`);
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
export function allowedNextColumns(currentColumn, assignee, doingCount) {
    const __boltffi_currentColumn_allocation = _module.allocWireString(currentColumn);
    const __boltffi_currentColumn_lent = _module.lendSpan(__boltffi_currentColumn_allocation.ptr, __boltffi_currentColumn_allocation.len);
    const __boltffi_assignee_writer = _module.allocWriter(wireOptionalSize(assignee, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
    __boltffi_assignee_writer.writeOptional(assignee, (__boltffiValue0) => {
        __boltffi_assignee_writer.writeString(__boltffiValue0);
    });
    const __boltffi_assignee_lent = _module.lendSpan(__boltffi_assignee_writer.ptr, __boltffi_assignee_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(16);
        try {
            _exports.boltffi_function_15kanban_contract20allowed_next_columns(__boltffiReturn, __boltffi_currentColumn_lent, __boltffi_assignee_lent, doingCount);
            return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => __boltffiReader.readString()));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_currentColumn_lent);
        _module.freeAlloc(__boltffi_currentColumn_allocation);
        _module.releaseLent(__boltffi_assignee_lent);
        _module.freeWriter(__boltffi_assignee_writer);
    }
}
export function boardCommandCatalogHost() {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_15kanban_contract26board_command_catalog_host(__boltffiReturn);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumCommandSpecCodec.decode(__boltffiReader)));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractAgentToolsJsonHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_15kanban_contract30contract_agent_tools_json_host(__boltffiReturn);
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
        _exports.boltffi_function_15kanban_contract22contract_idl_json_host(__boltffiReturn);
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
        _exports.boltffi_function_15kanban_contract25contract_json_schema_host(__boltffiReturn);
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
        _exports.boltffi_function_15kanban_contract26contract_openapi_json_host(__boltffiReturn);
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
        _exports.boltffi_function_15kanban_contract24contract_operations_host(__boltffiReturn);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumOperationSpecCodec.decode(__boltffiReader)));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractTypescriptClientHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_15kanban_contract31contract_typescript_client_host(__boltffiReturn);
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
        _exports.boltffi_function_15kanban_contract24contract_typescript_host(__boltffiReturn);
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
export function decodeBoardCommandHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract25decode_board_command_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardCommandCodec.decode(__boltffiReader));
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
export function decodeBoardEventHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract23decode_board_event_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardEventCodec.decode(__boltffiReader));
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
export function decodeBoardReplyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract23decode_board_reply_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardReplyCodec.decode(__boltffiReader));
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
export function decodeBoardServerFrameHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract30decode_board_server_frame_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardServerFrameCodec.decode(__boltffiReader));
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
export function decodeCardListViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract26decode_card_list_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardListViewCodec.decode(__boltffiReader));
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
export function decodeCardViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract21decode_card_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardViewCodec.decode(__boltffiReader));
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
export function decodeCreateCardBodyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract28decode_create_card_body_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateCardBodyCodec.decode(__boltffiReader));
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
export function decodeErrorViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract22decode_error_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => ErrorViewCodec.decode(__boltffiReader));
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
            _exports.boltffi_function_15kanban_contract19decode_ok_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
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
export function encodeBoardCommandHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(BoardCommandCodec.size(value));
    BoardCommandCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract25encode_board_command_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeBoardEventHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(BoardEventCodec.size(value));
    BoardEventCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract23encode_board_event_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeBoardReplyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(BoardReplyCodec.size(value));
    BoardReplyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract23encode_board_reply_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeBoardServerFrameHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(BoardServerFrameCodec.size(value));
    BoardServerFrameCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract30encode_board_server_frame_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeCardListViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(CardListViewCodec.size(value));
    CardListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract26encode_card_list_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeCardViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(CardViewCodec.size(value));
    CardViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract21encode_card_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeCreateCardBodyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(CreateCardBodyCodec.size(value));
    CreateCardBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract28encode_create_card_body_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeErrorViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(ErrorViewCodec.size(value));
    ErrorViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract22encode_error_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
            _exports.boltffi_function_15kanban_contract19encode_ok_view_host(__boltffiReturn, __boltffi_value_writer.ptr, format);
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
            _exports.boltffi_function_15kanban_contract11format_path(__boltffiReturn, endpoint, __boltffi_args_lent);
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
export function routeOf(endpoint) {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_15kanban_contract8route_of(__boltffiReturn, endpoint);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function routeWith(endpoint, style) {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_15kanban_contract10route_with(__boltffiReturn, endpoint, style);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function validateBoardCommandHost(value) {
    const __boltffi_value_writer = _module.allocWriter(BoardCommandCodec.size(value));
    BoardCommandCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract27validate_board_command_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardCommandCodec.decode(__boltffiReader));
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
export function validateBoardEventHost(value) {
    const __boltffi_value_writer = _module.allocWriter(BoardEventCodec.size(value));
    BoardEventCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract25validate_board_event_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardEventCodec.decode(__boltffiReader));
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
export function validateBoardReplyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(BoardReplyCodec.size(value));
    BoardReplyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract25validate_board_reply_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardReplyCodec.decode(__boltffiReader));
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
export function validateBoardServerFrameHost(value) {
    const __boltffi_value_writer = _module.allocWriter(BoardServerFrameCodec.size(value));
    BoardServerFrameCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract32validate_board_server_frame_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardServerFrameCodec.decode(__boltffiReader));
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
export function validateCardDraft(title, column, assignee, doingCount) {
    const __boltffi_title_allocation = _module.allocWireString(title);
    const __boltffi_title_lent = _module.lendSpan(__boltffi_title_allocation.ptr, __boltffi_title_allocation.len);
    const __boltffi_column_allocation = _module.allocWireString(column);
    const __boltffi_column_lent = _module.lendSpan(__boltffi_column_allocation.ptr, __boltffi_column_allocation.len);
    const __boltffi_assignee_writer = _module.allocWriter(wireOptionalSize(assignee, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
    __boltffi_assignee_writer.writeOptional(assignee, (__boltffiValue0) => {
        __boltffi_assignee_writer.writeString(__boltffiValue0);
    });
    const __boltffi_assignee_lent = _module.lendSpan(__boltffi_assignee_writer.ptr, __boltffi_assignee_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract19validate_card_draft(__boltffiReturn, __boltffi_title_lent, __boltffi_column_lent, __boltffi_assignee_lent, doingCount);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateCardBodyCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_title_lent);
        _module.freeAlloc(__boltffi_title_allocation);
        _module.releaseLent(__boltffi_column_lent);
        _module.freeAlloc(__boltffi_column_allocation);
        _module.releaseLent(__boltffi_assignee_lent);
        _module.freeWriter(__boltffi_assignee_writer);
    }
}
export function validateCardListViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(CardListViewCodec.size(value));
    CardListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract28validate_card_list_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardListViewCodec.decode(__boltffiReader));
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
export function validateCardMove(fromColumn, toColumn, assignee, doingCount) {
    const __boltffi_fromColumn_allocation = _module.allocWireString(fromColumn);
    const __boltffi_fromColumn_lent = _module.lendSpan(__boltffi_fromColumn_allocation.ptr, __boltffi_fromColumn_allocation.len);
    const __boltffi_toColumn_allocation = _module.allocWireString(toColumn);
    const __boltffi_toColumn_lent = _module.lendSpan(__boltffi_toColumn_allocation.ptr, __boltffi_toColumn_allocation.len);
    const __boltffi_assignee_writer = _module.allocWriter(wireOptionalSize(assignee, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
    __boltffi_assignee_writer.writeOptional(assignee, (__boltffiValue0) => {
        __boltffi_assignee_writer.writeString(__boltffiValue0);
    });
    const __boltffi_assignee_lent = _module.lendSpan(__boltffi_assignee_writer.ptr, __boltffi_assignee_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract18validate_card_move(__boltffiReturn, __boltffi_fromColumn_lent, __boltffi_toColumn_lent, __boltffi_assignee_lent, doingCount);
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
        _module.releaseLent(__boltffi_fromColumn_lent);
        _module.freeAlloc(__boltffi_fromColumn_allocation);
        _module.releaseLent(__boltffi_toColumn_lent);
        _module.freeAlloc(__boltffi_toColumn_allocation);
        _module.releaseLent(__boltffi_assignee_lent);
        _module.freeWriter(__boltffi_assignee_writer);
    }
}
export function validateCardViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(CardViewCodec.size(value));
    CardViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract23validate_card_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardViewCodec.decode(__boltffiReader));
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
export function validateCreateCardBodyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(CreateCardBodyCodec.size(value));
    CreateCardBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract30validate_create_card_body_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateCardBodyCodec.decode(__boltffiReader));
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
export function validateErrorViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(ErrorViewCodec.size(value));
    ErrorViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_15kanban_contract24validate_error_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => ErrorViewCodec.decode(__boltffiReader));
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
            _exports.boltffi_function_15kanban_contract21validate_ok_view_host(__boltffiReturn, __boltffi_value_writer.ptr);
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
export function wipRemaining(doingCount) {
    return (_exports.boltffi_function_15kanban_contract13wip_remaining(doingCount) >>> 0);
}
//# sourceMappingURL=kanban_contract.js.map