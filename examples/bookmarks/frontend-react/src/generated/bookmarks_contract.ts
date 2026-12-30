import { BoltFFICancelledError, BoltFFIHandle, BoltFFIModule, CallbackRegistry, StreamCancellable, StreamSession, WASM_ABI_VERSION, instantiateBoltFFI, matchWireResult, utf8ByteCount, wireArraySize, wireMapSize, wireOptionalSize, wireResultSize, wireStringSize, writeUnexpectedCallbackError } from "@boltffi/runtime";
import type { BoltFFIExports, Duration, WireCodec, WireResult } from "@boltffi/runtime";
import { asUintN as __boltffiAsUintN, wasmBindgen as _wasmBindgen } from "./bookmarks_contract_imports.js";

let _module: BoltFFIModule;
let _exports: BoltFFIExports;
const _callbackImports: Record<string, WebAssembly.ImportValue> = {};



export default async function init(source: BufferSource | Response | WebAssembly.Module): Promise<void> {
  let rollback: (() => void) | undefined;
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
          if (_module !== module) return;
          _module = previousModule;
          _exports = previousExports;
        };
      },
    });

  } catch (error) {
    rollback?.();
    throw error;
  }
}

// Lower-level counterpart to `options.signal` / `options.cancelId`.
// `callId` must be unique among in-flight calls -- see AsyncFutureManager.cancelById.
export function __boltffiCancelById(callId: number): void {
  _module.asyncManager.cancelById(callId);
}

export interface BookmarkListView {
  readonly bookmarks: Array<BookmarkView>;
}


const BookmarkListViewCodec: WireCodec<BookmarkListView> = {
  size: (value) => wireArraySize(value.bookmarks, (__boltffiValue0) => BookmarkViewCodec.size(__boltffiValue0)),
  encode: (writer, value) => {
    writer.writeArray(value.bookmarks, (__boltffiValue0) => {
  BookmarkViewCodec.encode(writer, __boltffiValue0);
});
  },
  decode: (reader) => {
    const bookmarks = reader.readArray(() => BookmarkViewCodec.decode(reader));
    return {
      bookmarks: bookmarks,
    };
  },
};



export interface BookmarkView {
  readonly id: bigint;
  readonly url: string;
  readonly title: string;
  readonly tags: Array<string>;
  readonly rating: number;
}


const BookmarkViewCodec: WireCodec<BookmarkView> = {
  size: (value) => ((((8 + wireStringSize(value.url)) + wireStringSize(value.title)) + wireArraySize(value.tags, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + 1),
  encode: (writer, value) => {
    writer.writeI64(value.id);
    writer.writeString(value.url);
    writer.writeString(value.title);
    writer.writeArray(value.tags, (__boltffiValue0) => {
  writer.writeString(__boltffiValue0);
});
    writer.writeU8(value.rating);
  },
  decode: (reader) => {
    const id = reader.readI64();
    const url = reader.readString();
    const title = reader.readString();
    const tags = reader.readArray(() => reader.readString());
    const rating = reader.readU8();
    return {
      id: id,
      url: url,
      title: title,
      tags: tags,
      rating: rating,
    };
  },
};



export interface CreateBookmarkBody {
  readonly url: string;
  readonly title: string;
  readonly tags: Array<string>;
  readonly rating: number;
}


const CreateBookmarkBodyCodec: WireCodec<CreateBookmarkBody> = {
  size: (value) => (((wireStringSize(value.url) + wireStringSize(value.title)) + wireArraySize(value.tags, (__boltffiValue0) => wireStringSize(__boltffiValue0))) + 1),
  encode: (writer, value) => {
    writer.writeString(value.url);
    writer.writeString(value.title);
    writer.writeArray(value.tags, (__boltffiValue0) => {
  writer.writeString(__boltffiValue0);
});
    writer.writeU8(value.rating);
  },
  decode: (reader) => {
    const url = reader.readString();
    const title = reader.readString();
    const tags = reader.readArray(() => reader.readString());
    const rating = reader.readU8();
    return {
      url: url,
      title: title,
      tags: tags,
      rating: rating,
    };
  },
};



export interface ErrorView {
  readonly code: string;
  readonly reason: string;
}


const ErrorViewCodec: WireCodec<ErrorView> = {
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



export interface OkView {
  readonly ok: boolean;
}


const OkViewCodec: WireCodec<OkView> = {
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



export interface PactumCommandSpec {
  readonly name: string;
  readonly reply: string;
  readonly doc: string | null;
  readonly deprecated: boolean;
  readonly fields: Array<PactumFieldSchema>;
  readonly invariants: Array<PactumInvariantSpec>;
}


const PactumCommandSpecCodec: WireCodec<PactumCommandSpec> = {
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



export interface PactumFieldSchema {
  readonly name: string;
  readonly typeName: string;
  readonly optional: boolean;
  readonly doc: string | null;
  readonly deprecated: boolean;
  readonly flatten: boolean;
  readonly normalizers: Array<string>;
  readonly invariants: Array<PactumInvariantSpec>;
}


const PactumFieldSchemaCodec: WireCodec<PactumFieldSchema> = {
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



export interface PactumInvariantSpec {
  readonly code: string;
  readonly field: string | null;
  readonly kind: string;
  readonly detail: string;
  readonly scope: string | null;
}


const PactumInvariantSpecCodec: WireCodec<PactumInvariantSpec> = {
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



export interface PactumIssue {
  readonly field: string;
  readonly code: string;
  readonly reason: string;
}


const PactumIssueCodec: WireCodec<PactumIssue> = {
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



export interface PactumOperationSpec {
  readonly name: string;
  readonly body: string | null;
  readonly response: string;
  readonly method: string | null;
  readonly path: string | null;
  readonly status: number | null;
  readonly pathParams: string | null;
  readonly query: string | null;
  readonly headers: string | null;
  readonly errors: Array<number> | Uint16Array;
  readonly doc: string | null;
  readonly deprecated: boolean;
}


const PactumOperationSpecCodec: WireCodec<PactumOperationSpec> = {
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



export interface PactumRoute {
  readonly name: string;
  readonly method: string;
  readonly path: string;
  readonly pattern: string;
  readonly status: number;
  readonly colonPath: string;
  readonly segments: Array<PactumPathSegment>;
}


const PactumRouteCodec: WireCodec<PactumRoute> = {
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



export type Endpoint =
  | 0
  | 1;


export const Endpoint = {
  ListBookmarks: 0,
  CreateBookmark: 1,
} as const;



const EndpointCodec: WireCodec<Endpoint> = {
  size: () => 4,
  encode: (writer, value) => {
    writer.writeI32(value);
  },
  decode: (reader) => {
    const value = reader.readI32();
    switch (value) {
      case 0: return Endpoint.ListBookmarks;
      case 1: return Endpoint.CreateBookmark;
      default: throw new Error(`Unknown Endpoint wire tag: ${value}`);
    }
  },
};

export type HostFormat =
  | 0
  | 1;


export const HostFormat = {
  Binary: 0,
  Json: 1,
} as const;



const HostFormatCodec: WireCodec<HostFormat> = {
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

export type PactumBindError =
  | { readonly tag: "FrameTooLarge"; readonly reason: string; readonly maxFrameBytes: bigint; readonly actualBytes: bigint }
  | { readonly tag: "Codec"; readonly reason: string }
  | { readonly tag: "Invalid"; readonly code: string; readonly reason: string; readonly issues: Array<PactumIssue> }
  | { readonly tag: "Host"; readonly code: string; readonly reason: string };




export class PactumBindErrorException extends Error {
  constructor(public readonly value: PactumBindError) {
    super("PactumBindError");
    this.name = "PactumBindErrorException";
  }
}

const PactumBindErrorCodec: WireCodec<PactumBindError> = {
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

export type PactumPathSegment =
  | { readonly tag: "Static"; readonly value: string }
  | { readonly tag: "Param"; readonly name: string }
  | { readonly tag: "Wildcard"; readonly name: string };




const PactumPathSegmentCodec: WireCodec<PactumPathSegment> = {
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

export type PactumPathStyle =
  | 0
  | 1
  | 2
  | 3
  | 4
  | 5
  | 6;


export const PactumPathStyle = {
  Brace: 0,
  BraceStar: 1,
  BraceDots: 2,
  BracePath: 3,
  ColonStar: 4,
  ColonWildcard: 5,
  Angle: 6,
} as const;



const PactumPathStyleCodec: WireCodec<PactumPathStyle> = {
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

export function bookmarkDomain(url: string): string {
  const __boltffi_url_allocation = _module.allocOwnedString(url);
  const __boltffi_url_lent = _module.lendSpan(__boltffi_url_allocation.ptr, __boltffi_url_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(16);
  try {
    (_exports.boltffi_function_18bookmarks_contract15bookmark_domain as Function)(__boltffiReturn, __boltffi_url_lent);
    return _module.takeUtf8String(__boltffiReturn);
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_url_lent);
}

}

export function contractAgentToolsJsonHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_18bookmarks_contract30contract_agent_tools_json_host as Function)(__boltffiReturn);
  if (_module.failed(__boltffiReturn)) {
    const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
    throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
  }
  return _module.takeUtf8String((__boltffiReturn + 4));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractIdlJsonHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_18bookmarks_contract22contract_idl_json_host as Function)(__boltffiReturn);
  if (_module.failed(__boltffiReturn)) {
    const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
    throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
  }
  return _module.takeUtf8String((__boltffiReturn + 4));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractJsonSchemaHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_18bookmarks_contract25contract_json_schema_host as Function)(__boltffiReturn);
  if (_module.failed(__boltffiReturn)) {
    const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
    throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
  }
  return _module.takeUtf8String((__boltffiReturn + 4));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractOpenapiJsonHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_18bookmarks_contract26contract_openapi_json_host as Function)(__boltffiReturn);
  if (_module.failed(__boltffiReturn)) {
    const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
    throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
  }
  return _module.takeUtf8String((__boltffiReturn + 4));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractOperationsHost(): Array<PactumOperationSpec> {
  const __boltffiReturn = _module.reserveReturn(16);
  try {
  (_exports.boltffi_function_18bookmarks_contract24contract_operations_host as Function)(__boltffiReturn);
  return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumOperationSpecCodec.decode(__boltffiReader)));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractTypescriptClientHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_18bookmarks_contract31contract_typescript_client_host as Function)(__boltffiReturn);
  if (_module.failed(__boltffiReturn)) {
    const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
    throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
  }
  return _module.takeUtf8String((__boltffiReturn + 4));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractTypescriptHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_18bookmarks_contract24contract_typescript_host as Function)(__boltffiReturn);
  if (_module.failed(__boltffiReturn)) {
    const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
    throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
  }
  return _module.takeUtf8String((__boltffiReturn + 4));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function decodeBookmarkListViewHost(bytes: Uint8Array, format: HostFormat): BookmarkListView {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract30decode_bookmark_list_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BookmarkListViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeBookmarkViewHost(bytes: Uint8Array, format: HostFormat): BookmarkView {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract25decode_bookmark_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BookmarkViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeCreateBookmarkBodyHost(bytes: Uint8Array, format: HostFormat): CreateBookmarkBody {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract32decode_create_bookmark_body_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateBookmarkBodyCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeErrorViewHost(bytes: Uint8Array, format: HostFormat): ErrorView {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract22decode_error_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => ErrorViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeOkViewHost(bytes: Uint8Array, format: HostFormat): OkView {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(20);
  try {
    (_exports.boltffi_function_18bookmarks_contract19decode_ok_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 4));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return OkViewCodec.decode(_module.readerAt((__boltffiReturn + 1)));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function encodeBookmarkListViewHost(value: BookmarkListView, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(BookmarkListViewCodec.size(value));
  BookmarkListViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract30encode_bookmark_list_view_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.takeBytes((__boltffiReturn + 4));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function encodeBookmarkViewHost(value: BookmarkView, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(BookmarkViewCodec.size(value));
  BookmarkViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract25encode_bookmark_view_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.takeBytes((__boltffiReturn + 4));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function encodeCreateBookmarkBodyHost(value: CreateBookmarkBody, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(CreateBookmarkBodyCodec.size(value));
  CreateBookmarkBodyCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract32encode_create_bookmark_body_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.takeBytes((__boltffiReturn + 4));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function encodeErrorViewHost(value: ErrorView, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(ErrorViewCodec.size(value));
  ErrorViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract22encode_error_view_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.takeBytes((__boltffiReturn + 4));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function encodeOkViewHost(value: OkView, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(OkViewCodec.size(value));
  OkViewCodec.encode(__boltffi_value_writer, value);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract19encode_ok_view_host as Function)(__boltffiReturn, __boltffi_value_writer.ptr, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.takeBytes((__boltffiReturn + 4));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.freeWriter(__boltffi_value_writer);
}

}

export function formatPath(endpoint: Endpoint, args: Array<string>): string {
  const __boltffi_args_writer = _module.allocWriter(wireArraySize(args, (__boltffiValue0) => wireStringSize(__boltffiValue0)));
  __boltffi_args_writer.writeArray(args, (__boltffiValue0) => {
  __boltffi_args_writer.writeString(__boltffiValue0);
});
  const __boltffi_args_lent = _module.lendSpan(__boltffi_args_writer.ptr, __boltffi_args_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract11format_path as Function)(__boltffiReturn, endpoint, __boltffi_args_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.takeUtf8String((__boltffiReturn + 4));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_args_lent);
  _module.freeWriter(__boltffi_args_writer);
}

}

export function routeOf(endpoint: Endpoint): PactumRoute {
  const __boltffiReturn = _module.reserveReturn(16);
  try {
  (_exports.boltffi_function_18bookmarks_contract8route_of as Function)(__boltffiReturn, endpoint);
  return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function routeWith(endpoint: Endpoint, style: PactumPathStyle): PactumRoute {
  const __boltffiReturn = _module.reserveReturn(16);
  try {
  (_exports.boltffi_function_18bookmarks_contract10route_with as Function)(__boltffiReturn, endpoint, style);
  return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function validateBookmarkListViewHost(value: BookmarkListView): BookmarkListView {
  const __boltffi_value_writer = _module.allocWriter(BookmarkListViewCodec.size(value));
  BookmarkListViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract32validate_bookmark_list_view_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BookmarkListViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateBookmarkViewHost(value: BookmarkView): BookmarkView {
  const __boltffi_value_writer = _module.allocWriter(BookmarkViewCodec.size(value));
  BookmarkViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract27validate_bookmark_view_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BookmarkViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateCreateBookmarkBodyHost(value: CreateBookmarkBody): CreateBookmarkBody {
  const __boltffi_value_writer = _module.allocWriter(CreateBookmarkBodyCodec.size(value));
  CreateBookmarkBodyCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract34validate_create_bookmark_body_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateBookmarkBodyCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateErrorViewHost(value: ErrorView): ErrorView {
  const __boltffi_value_writer = _module.allocWriter(ErrorViewCodec.size(value));
  ErrorViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_18bookmarks_contract24validate_error_view_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => ErrorViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateOkViewHost(value: OkView): OkView {
  const __boltffi_value_writer = _module.allocWriter(OkViewCodec.size(value));
  OkViewCodec.encode(__boltffi_value_writer, value);
  try {
  const __boltffiReturn = _module.reserveReturn(20);
  try {
    (_exports.boltffi_function_18bookmarks_contract21validate_ok_view_host as Function)(__boltffiReturn, __boltffi_value_writer.ptr);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 4));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return OkViewCodec.decode(_module.readerAt((__boltffiReturn + 1)));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.freeWriter(__boltffi_value_writer);
}

}