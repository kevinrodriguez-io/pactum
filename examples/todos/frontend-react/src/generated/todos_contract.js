import { WASM_ABI_VERSION, instantiateBoltFFI, wireArraySize, wireOptionalSize, wireStringSize } from "@boltffi/runtime";
import { wasmBindgen as _wasmBindgen } from "./todos_contract_imports.js";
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
const CreateTodoBodyCodec = {
    size: (value) => (((wireStringSize(value.title) + wireStringSize(value.priority)) + wireOptionalSize(value.dueDate, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireStringSize(value.notes)),
    encode: (writer, value) => {
        writer.writeString(value.title);
        writer.writeString(value.priority);
        writer.writeOptional(value.dueDate, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeString(value.notes);
    },
    decode: (reader) => {
        const title = reader.readString();
        const priority = reader.readString();
        const dueDate = reader.readOptional(() => reader.readString());
        const notes = reader.readString();
        return {
            title: title,
            priority: priority,
            dueDate: dueDate,
            notes: notes,
        };
    },
};
const CreateUserBodyCodec = {
    size: (value) => (wireStringSize(value.email) + wireStringSize(value.displayName)),
    encode: (writer, value) => {
        writer.writeString(value.email);
        writer.writeString(value.displayName);
    },
    decode: (reader) => {
        const email = reader.readString();
        const displayName = reader.readString();
        return {
            email: email,
            displayName: displayName,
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
const TodoListViewCodec = {
    size: (value) => wireArraySize(value.todos, (__boltffiValue0) => TodoViewCodec.size(__boltffiValue0)),
    encode: (writer, value) => {
        writer.writeArray(value.todos, (__boltffiValue0) => {
            TodoViewCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const todos = reader.readArray(() => TodoViewCodec.decode(reader));
        return {
            todos: todos,
        };
    },
};
const TodoUrgencyCodec = {
    size: (value) => ((1 + wireStringSize(value.label)) + 1),
    encode: (writer, value) => {
        writer.writeU8(value.score);
        writer.writeString(value.label);
        writer.writeBool(value.isOverdue);
    },
    decode: (reader) => {
        const score = reader.readU8();
        const label = reader.readString();
        const isOverdue = reader.readBool();
        return {
            score: score,
            label: label,
            isOverdue: isOverdue,
        };
    },
};
const TodoViewCodec = {
    size: (value) => ((((((8 + 8) + wireStringSize(value.title)) + 1) + wireStringSize(value.priority)) + wireOptionalSize(value.dueDate, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + wireStringSize(value.notes)),
    encode: (writer, value) => {
        writer.writeI64(value.id);
        writer.writeI64(value.userId);
        writer.writeString(value.title);
        writer.writeBool(value.completed);
        writer.writeString(value.priority);
        writer.writeOptional(value.dueDate, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
        writer.writeString(value.notes);
    },
    decode: (reader) => {
        const id = reader.readI64();
        const userId = reader.readI64();
        const title = reader.readString();
        const completed = reader.readBool();
        const priority = reader.readString();
        const dueDate = reader.readOptional(() => reader.readString());
        const notes = reader.readString();
        return {
            id: id,
            userId: userId,
            title: title,
            completed: completed,
            priority: priority,
            dueDate: dueDate,
            notes: notes,
        };
    },
};
const UpdateTodoBodyCodec = {
    size: (value) => (((wireStringSize(value.title) + 1) + wireStringSize(value.priority)) + wireOptionalSize(value.dueDate, (__boltffiValue0) => wireStringSize(__boltffiValue0))),
    encode: (writer, value) => {
        writer.writeString(value.title);
        writer.writeBool(value.completed);
        writer.writeString(value.priority);
        writer.writeOptional(value.dueDate, (__boltffiValue0) => {
            writer.writeString(__boltffiValue0);
        });
    },
    decode: (reader) => {
        const title = reader.readString();
        const completed = reader.readBool();
        const priority = reader.readString();
        const dueDate = reader.readOptional(() => reader.readString());
        return {
            title: title,
            completed: completed,
            priority: priority,
            dueDate: dueDate,
        };
    },
};
const UserListViewCodec = {
    size: (value) => wireArraySize(value.users, (__boltffiValue0) => UserViewCodec.size(__boltffiValue0)),
    encode: (writer, value) => {
        writer.writeArray(value.users, (__boltffiValue0) => {
            UserViewCodec.encode(writer, __boltffiValue0);
        });
    },
    decode: (reader) => {
        const users = reader.readArray(() => UserViewCodec.decode(reader));
        return {
            users: users,
        };
    },
};
const UserViewCodec = {
    size: (value) => ((8 + wireStringSize(value.email)) + wireStringSize(value.displayName)),
    encode: (writer, value) => {
        writer.writeI64(value.id);
        writer.writeString(value.email);
        writer.writeString(value.displayName);
    },
    decode: (reader) => {
        const id = reader.readI64();
        const email = reader.readString();
        const displayName = reader.readString();
        return {
            id: id,
            email: email,
            displayName: displayName,
        };
    },
};
export const Endpoint = {
    ListUsers: 0,
    CreateUser: 1,
    ListTodos: 2,
    CreateTodo: 3,
};
const EndpointCodec = {
    size: () => 4,
    encode: (writer, value) => {
        writer.writeI32(value);
    },
    decode: (reader) => {
        const value = reader.readI32();
        switch (value) {
            case 0: return Endpoint.ListUsers;
            case 1: return Endpoint.CreateUser;
            case 2: return Endpoint.ListTodos;
            case 3: return Endpoint.CreateTodo;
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
export function contractAgentToolsJsonHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_14todos_contract30contract_agent_tools_json_host(__boltffiReturn);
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
        _exports.boltffi_function_14todos_contract22contract_idl_json_host(__boltffiReturn);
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
        _exports.boltffi_function_14todos_contract25contract_json_schema_host(__boltffiReturn);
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
        _exports.boltffi_function_14todos_contract26contract_openapi_json_host(__boltffiReturn);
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
        _exports.boltffi_function_14todos_contract24contract_operations_host(__boltffiReturn);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumOperationSpecCodec.decode(__boltffiReader)));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function contractTypescriptClientHost() {
    const __boltffiReturn = _module.reserveReturn(36);
    try {
        _exports.boltffi_function_14todos_contract31contract_typescript_client_host(__boltffiReturn);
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
        _exports.boltffi_function_14todos_contract24contract_typescript_host(__boltffiReturn);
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
export function decodeCreateTodoBodyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28decode_create_todo_body_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateTodoBodyCodec.decode(__boltffiReader));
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
export function decodeCreateUserBodyClientHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract35decode_create_user_body_client_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateUserBodyCodec.decode(__boltffiReader));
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
export function decodeCreateUserBodyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28decode_create_user_body_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateUserBodyCodec.decode(__boltffiReader));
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
            _exports.boltffi_function_14todos_contract22decode_error_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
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
export function decodeTodoListViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract26decode_todo_list_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => TodoListViewCodec.decode(__boltffiReader));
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
export function decodeTodoUrgencyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract24decode_todo_urgency_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => TodoUrgencyCodec.decode(__boltffiReader));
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
export function decodeTodoViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract21decode_todo_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => TodoViewCodec.decode(__boltffiReader));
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
export function decodeUpdateTodoBodyHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28decode_update_todo_body_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => UpdateTodoBodyCodec.decode(__boltffiReader));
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
export function decodeUserListViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract26decode_user_list_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => UserListViewCodec.decode(__boltffiReader));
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
export function decodeUserViewHost(bytes, format) {
    const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
    const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract21decode_user_view_host(__boltffiReturn, __boltffi_bytes_lent, format);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => UserViewCodec.decode(__boltffiReader));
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
export function encodeCreateTodoBodyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(CreateTodoBodyCodec.size(value));
    CreateTodoBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28encode_create_todo_body_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeCreateUserBodyClientHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(CreateUserBodyCodec.size(value));
    CreateUserBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract35encode_create_user_body_client_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeCreateUserBodyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(CreateUserBodyCodec.size(value));
    CreateUserBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28encode_create_user_body_host(__boltffiReturn, __boltffi_value_lent, format);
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
            _exports.boltffi_function_14todos_contract22encode_error_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeTodoListViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(TodoListViewCodec.size(value));
    TodoListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract26encode_todo_list_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeTodoUrgencyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(TodoUrgencyCodec.size(value));
    TodoUrgencyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract24encode_todo_urgency_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeTodoViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(TodoViewCodec.size(value));
    TodoViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract21encode_todo_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeUpdateTodoBodyHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(UpdateTodoBodyCodec.size(value));
    UpdateTodoBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28encode_update_todo_body_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeUserListViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(UserListViewCodec.size(value));
    UserListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract26encode_user_list_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function encodeUserViewHost(value, format) {
    const __boltffi_value_writer = _module.allocWriter(UserViewCodec.size(value));
    UserViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract21encode_user_view_host(__boltffiReturn, __boltffi_value_lent, format);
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
export function evaluateTodoUrgency(priority, dueDate, todayYmd, completed) {
    const __boltffi_priority_allocation = _module.allocWireString(priority);
    const __boltffi_priority_lent = _module.lendSpan(__boltffi_priority_allocation.ptr, __boltffi_priority_allocation.len);
    const __boltffi_dueDate_writer = _module.allocWriter(wireOptionalSize(dueDate, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
    __boltffi_dueDate_writer.writeOptional(dueDate, (__boltffiValue0) => {
        __boltffi_dueDate_writer.writeString(__boltffiValue0);
    });
    const __boltffi_dueDate_lent = _module.lendSpan(__boltffi_dueDate_writer.ptr, __boltffi_dueDate_writer.len);
    const __boltffi_todayYmd_allocation = _module.allocWireString(todayYmd);
    const __boltffi_todayYmd_lent = _module.lendSpan(__boltffi_todayYmd_allocation.ptr, __boltffi_todayYmd_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract21evaluate_todo_urgency(__boltffiReturn, __boltffi_priority_lent, __boltffi_dueDate_lent, __boltffi_todayYmd_lent, completed);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => TodoUrgencyCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_priority_lent);
        _module.freeAlloc(__boltffi_priority_allocation);
        _module.releaseLent(__boltffi_dueDate_lent);
        _module.freeWriter(__boltffi_dueDate_writer);
        _module.releaseLent(__boltffi_todayYmd_lent);
        _module.freeAlloc(__boltffi_todayYmd_allocation);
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
            _exports.boltffi_function_14todos_contract11format_path(__boltffiReturn, endpoint, __boltffi_args_lent);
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
        _exports.boltffi_function_14todos_contract8route_of(__boltffiReturn, endpoint);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function routeWith(endpoint, style) {
    const __boltffiReturn = _module.reserveReturn(16);
    try {
        _exports.boltffi_function_14todos_contract10route_with(__boltffiReturn, endpoint, style);
        return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
    }
    finally {
        _module.releaseReturn(__boltffiReturn);
    }
}
export function validateCreateTodoBodyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(CreateTodoBodyCodec.size(value));
    CreateTodoBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract30validate_create_todo_body_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateTodoBodyCodec.decode(__boltffiReader));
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
export function validateCreateUserBodyClientHost(value) {
    const __boltffi_value_writer = _module.allocWriter(CreateUserBodyCodec.size(value));
    CreateUserBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract37validate_create_user_body_client_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateUserBodyCodec.decode(__boltffiReader));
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
export function validateCreateUserBodyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(CreateUserBodyCodec.size(value));
    CreateUserBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract30validate_create_user_body_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateUserBodyCodec.decode(__boltffiReader));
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
            _exports.boltffi_function_14todos_contract24validate_error_view_host(__boltffiReturn, __boltffi_value_lent);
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
export function validateTodoDraft(title, priority, dueDate, notes) {
    const __boltffi_title_allocation = _module.allocWireString(title);
    const __boltffi_title_lent = _module.lendSpan(__boltffi_title_allocation.ptr, __boltffi_title_allocation.len);
    const __boltffi_priority_allocation = _module.allocWireString(priority);
    const __boltffi_priority_lent = _module.lendSpan(__boltffi_priority_allocation.ptr, __boltffi_priority_allocation.len);
    const __boltffi_dueDate_writer = _module.allocWriter(wireOptionalSize(dueDate, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
    __boltffi_dueDate_writer.writeOptional(dueDate, (__boltffiValue0) => {
        __boltffi_dueDate_writer.writeString(__boltffiValue0);
    });
    const __boltffi_dueDate_lent = _module.lendSpan(__boltffi_dueDate_writer.ptr, __boltffi_dueDate_writer.len);
    const __boltffi_notes_allocation = _module.allocWireString(notes);
    const __boltffi_notes_lent = _module.lendSpan(__boltffi_notes_allocation.ptr, __boltffi_notes_allocation.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract19validate_todo_draft(__boltffiReturn, __boltffi_title_lent, __boltffi_priority_lent, __boltffi_dueDate_lent, __boltffi_notes_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateTodoBodyCodec.decode(__boltffiReader));
        }
        finally {
            _module.releaseReturn(__boltffiReturn);
        }
    }
    finally {
        _module.releaseLent(__boltffi_title_lent);
        _module.freeAlloc(__boltffi_title_allocation);
        _module.releaseLent(__boltffi_priority_lent);
        _module.freeAlloc(__boltffi_priority_allocation);
        _module.releaseLent(__boltffi_dueDate_lent);
        _module.freeWriter(__boltffi_dueDate_writer);
        _module.releaseLent(__boltffi_notes_lent);
        _module.freeAlloc(__boltffi_notes_allocation);
    }
}
export function validateTodoListViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(TodoListViewCodec.size(value));
    TodoListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28validate_todo_list_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => TodoListViewCodec.decode(__boltffiReader));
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
export function validateTodoUrgencyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(TodoUrgencyCodec.size(value));
    TodoUrgencyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract26validate_todo_urgency_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => TodoUrgencyCodec.decode(__boltffiReader));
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
export function validateTodoViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(TodoViewCodec.size(value));
    TodoViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract23validate_todo_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => TodoViewCodec.decode(__boltffiReader));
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
export function validateUpdateTodoBodyHost(value) {
    const __boltffi_value_writer = _module.allocWriter(UpdateTodoBodyCodec.size(value));
    UpdateTodoBodyCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract30validate_update_todo_body_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => UpdateTodoBodyCodec.decode(__boltffiReader));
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
export function validateUserListViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(UserListViewCodec.size(value));
    UserListViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract28validate_user_list_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => UserListViewCodec.decode(__boltffiReader));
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
export function validateUserViewHost(value) {
    const __boltffi_value_writer = _module.allocWriter(UserViewCodec.size(value));
    UserViewCodec.encode(__boltffi_value_writer, value);
    const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
    try {
        const __boltffiReturn = _module.reserveReturn(36);
        try {
            _exports.boltffi_function_14todos_contract23validate_user_view_host(__boltffiReturn, __boltffi_value_lent);
            if (_module.failed(__boltffiReturn)) {
                const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
                throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
            }
            return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => UserViewCodec.decode(__boltffiReader));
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
//# sourceMappingURL=todos_contract.js.map