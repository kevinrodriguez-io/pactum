import { BoltFFICancelledError, BoltFFIHandle, BoltFFIModule, CallbackRegistry, StreamCancellable, StreamSession, WASM_ABI_VERSION, instantiateBoltFFI, matchWireResult, utf8ByteCount, wireArraySize, wireMapSize, wireOptionalSize, wireResultSize, wireStringSize, writeUnexpectedCallbackError } from "@boltffi/runtime";
import type { BoltFFIExports, Duration, WireCodec, WireResult } from "@boltffi/runtime";
import { asUintN as __boltffiAsUintN, wasmBindgen as _wasmBindgen } from "./kanban_contract_imports.js";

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

export interface CardListView {
  readonly cards: Array<CardView>;
}


const CardListViewCodec: WireCodec<CardListView> = {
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



export interface CardView {
  readonly id: bigint;
  readonly title: string;
  readonly column: string;
  readonly assignee: string | null;
}


const CardViewCodec: WireCodec<CardView> = {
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



export interface CreateCardBody {
  readonly title: string;
  readonly column: string;
  readonly assignee: string | null;
}


const CreateCardBodyCodec: WireCodec<CreateCardBody> = {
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



export type BoardCommand =
  | { readonly tag: "MoveCard"; readonly id: bigint; readonly column: string }
  | { readonly tag: "AssignCard"; readonly id: bigint; readonly assignee: string | null };




const BoardCommandCodec: WireCodec<BoardCommand> = {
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

export type BoardEvent =
  | { readonly tag: "CardCreated"; readonly card: CardView }
  | { readonly tag: "CardUpdated"; readonly card: CardView }
  | { readonly tag: "CardDeleted"; readonly id: bigint };




const BoardEventCodec: WireCodec<BoardEvent> = {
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

export type BoardReply =
  | { readonly tag: "CardView"; readonly value: CardView };




const BoardReplyCodec: WireCodec<BoardReply> = {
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

export type BoardServerFrame =
  | { readonly tag: "Event"; readonly payload: BoardEvent }
  | { readonly tag: "Error"; readonly code: string; readonly reason: string };




const BoardServerFrameCodec: WireCodec<BoardServerFrame> = {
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

export type Endpoint =
  | 0
  | 1
  | 2;


export const Endpoint = {
  ListCards: 0,
  CreateCard: 1,
  DeleteCard: 2,
} as const;



const EndpointCodec: WireCodec<Endpoint> = {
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

export function allowedNextColumns(currentColumn: string, assignee: string | null, doingCount: number): Array<string> {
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
    (_exports.boltffi_function_15kanban_contract20allowed_next_columns as Function)(__boltffiReturn, __boltffi_currentColumn_lent, __boltffi_assignee_lent, doingCount);
    return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => __boltffiReader.readString()));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_currentColumn_lent);
  _module.freeAlloc(__boltffi_currentColumn_allocation);
  _module.releaseLent(__boltffi_assignee_lent);
  _module.freeWriter(__boltffi_assignee_writer);
}

}

export function boardCommandCatalogHost(): Array<PactumCommandSpec> {
  const __boltffiReturn = _module.reserveReturn(16);
  try {
  (_exports.boltffi_function_15kanban_contract26board_command_catalog_host as Function)(__boltffiReturn);
  return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumCommandSpecCodec.decode(__boltffiReader)));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractAgentToolsJsonHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_15kanban_contract30contract_agent_tools_json_host as Function)(__boltffiReturn);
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
  (_exports.boltffi_function_15kanban_contract22contract_idl_json_host as Function)(__boltffiReturn);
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
  (_exports.boltffi_function_15kanban_contract25contract_json_schema_host as Function)(__boltffiReturn);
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
  (_exports.boltffi_function_15kanban_contract26contract_openapi_json_host as Function)(__boltffiReturn);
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
  (_exports.boltffi_function_15kanban_contract24contract_operations_host as Function)(__boltffiReturn);
  return _module.readBuffer(__boltffiReturn, (__boltffiReader) => __boltffiReader.readArray(() => PactumOperationSpecCodec.decode(__boltffiReader)));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function contractTypescriptClientHost(): string {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
  (_exports.boltffi_function_15kanban_contract31contract_typescript_client_host as Function)(__boltffiReturn);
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
  (_exports.boltffi_function_15kanban_contract24contract_typescript_host as Function)(__boltffiReturn);
  if (_module.failed(__boltffiReturn)) {
    const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
    throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
  }
  return _module.takeUtf8String((__boltffiReturn + 4));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function decodeBoardCommandHost(bytes: Uint8Array, format: HostFormat): BoardCommand {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract25decode_board_command_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardCommandCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeBoardEventHost(bytes: Uint8Array, format: HostFormat): BoardEvent {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract23decode_board_event_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardEventCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeBoardReplyHost(bytes: Uint8Array, format: HostFormat): BoardReply {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract23decode_board_reply_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardReplyCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeBoardServerFrameHost(bytes: Uint8Array, format: HostFormat): BoardServerFrame {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract30decode_board_server_frame_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardServerFrameCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeCardListViewHost(bytes: Uint8Array, format: HostFormat): CardListView {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract26decode_card_list_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardListViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeCardViewHost(bytes: Uint8Array, format: HostFormat): CardView {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract21decode_card_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_bytes_lent);
  _module.freeAlloc(__boltffi_bytes_allocation);
}

}

export function decodeCreateCardBodyHost(bytes: Uint8Array, format: HostFormat): CreateCardBody {
  const __boltffi_bytes_allocation = _module.allocWireBytes(bytes);
  const __boltffi_bytes_lent = _module.lendSpan(__boltffi_bytes_allocation.ptr, __boltffi_bytes_allocation.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract28decode_create_card_body_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateCardBodyCodec.decode(__boltffiReader));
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
    (_exports.boltffi_function_15kanban_contract22decode_error_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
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
    (_exports.boltffi_function_15kanban_contract19decode_ok_view_host as Function)(__boltffiReturn, __boltffi_bytes_lent, format);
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

export function encodeBoardCommandHost(value: BoardCommand, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(BoardCommandCodec.size(value));
  BoardCommandCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract25encode_board_command_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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

export function encodeBoardEventHost(value: BoardEvent, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(BoardEventCodec.size(value));
  BoardEventCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract23encode_board_event_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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

export function encodeBoardReplyHost(value: BoardReply, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(BoardReplyCodec.size(value));
  BoardReplyCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract23encode_board_reply_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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

export function encodeBoardServerFrameHost(value: BoardServerFrame, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(BoardServerFrameCodec.size(value));
  BoardServerFrameCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract30encode_board_server_frame_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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

export function encodeCardListViewHost(value: CardListView, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(CardListViewCodec.size(value));
  CardListViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract26encode_card_list_view_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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

export function encodeCardViewHost(value: CardView, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(CardViewCodec.size(value));
  CardViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract21encode_card_view_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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

export function encodeCreateCardBodyHost(value: CreateCardBody, format: HostFormat): Uint8Array {
  const __boltffi_value_writer = _module.allocWriter(CreateCardBodyCodec.size(value));
  CreateCardBodyCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract28encode_create_card_body_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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
    (_exports.boltffi_function_15kanban_contract22encode_error_view_host as Function)(__boltffiReturn, __boltffi_value_lent, format);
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
    (_exports.boltffi_function_15kanban_contract19encode_ok_view_host as Function)(__boltffiReturn, __boltffi_value_writer.ptr, format);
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
    (_exports.boltffi_function_15kanban_contract11format_path as Function)(__boltffiReturn, endpoint, __boltffi_args_lent);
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
  (_exports.boltffi_function_15kanban_contract8route_of as Function)(__boltffiReturn, endpoint);
  return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function routeWith(endpoint: Endpoint, style: PactumPathStyle): PactumRoute {
  const __boltffiReturn = _module.reserveReturn(16);
  try {
  (_exports.boltffi_function_15kanban_contract10route_with as Function)(__boltffiReturn, endpoint, style);
  return _module.readBuffer(__boltffiReturn, (__boltffiReader) => PactumRouteCodec.decode(__boltffiReader));
} finally {
  _module.releaseReturn(__boltffiReturn);
}

}

export function validateBoardCommandHost(value: BoardCommand): BoardCommand {
  const __boltffi_value_writer = _module.allocWriter(BoardCommandCodec.size(value));
  BoardCommandCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract27validate_board_command_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardCommandCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateBoardEventHost(value: BoardEvent): BoardEvent {
  const __boltffi_value_writer = _module.allocWriter(BoardEventCodec.size(value));
  BoardEventCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract25validate_board_event_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardEventCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateBoardReplyHost(value: BoardReply): BoardReply {
  const __boltffi_value_writer = _module.allocWriter(BoardReplyCodec.size(value));
  BoardReplyCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract25validate_board_reply_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardReplyCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateBoardServerFrameHost(value: BoardServerFrame): BoardServerFrame {
  const __boltffi_value_writer = _module.allocWriter(BoardServerFrameCodec.size(value));
  BoardServerFrameCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract32validate_board_server_frame_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => BoardServerFrameCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateCardDraft(title: string, column: string, assignee: string | null, doingCount: number): CreateCardBody {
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
    (_exports.boltffi_function_15kanban_contract19validate_card_draft as Function)(__boltffiReturn, __boltffi_title_lent, __boltffi_column_lent, __boltffi_assignee_lent, doingCount);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateCardBodyCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_title_lent);
  _module.freeAlloc(__boltffi_title_allocation);
  _module.releaseLent(__boltffi_column_lent);
  _module.freeAlloc(__boltffi_column_allocation);
  _module.releaseLent(__boltffi_assignee_lent);
  _module.freeWriter(__boltffi_assignee_writer);
}

}

export function validateCardListViewHost(value: CardListView): CardListView {
  const __boltffi_value_writer = _module.allocWriter(CardListViewCodec.size(value));
  CardListViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract28validate_card_list_view_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardListViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateCardMove(fromColumn: string, toColumn: string, assignee: string | null, doingCount: number): string {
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
    (_exports.boltffi_function_15kanban_contract18validate_card_move as Function)(__boltffiReturn, __boltffi_fromColumn_lent, __boltffi_toColumn_lent, __boltffi_assignee_lent, doingCount);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.takeUtf8String((__boltffiReturn + 4));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_fromColumn_lent);
  _module.freeAlloc(__boltffi_fromColumn_allocation);
  _module.releaseLent(__boltffi_toColumn_lent);
  _module.freeAlloc(__boltffi_toColumn_allocation);
  _module.releaseLent(__boltffi_assignee_lent);
  _module.freeWriter(__boltffi_assignee_writer);
}

}

export function validateCardViewHost(value: CardView): CardView {
  const __boltffi_value_writer = _module.allocWriter(CardViewCodec.size(value));
  CardViewCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract23validate_card_view_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CardViewCodec.decode(__boltffiReader));
  } finally {
    _module.releaseReturn(__boltffiReturn);
  }
} finally {
  _module.releaseLent(__boltffi_value_lent);
  _module.freeWriter(__boltffi_value_writer);
}

}

export function validateCreateCardBodyHost(value: CreateCardBody): CreateCardBody {
  const __boltffi_value_writer = _module.allocWriter(CreateCardBodyCodec.size(value));
  CreateCardBodyCodec.encode(__boltffi_value_writer, value);
  const __boltffi_value_lent = _module.lendSpan(__boltffi_value_writer.ptr, __boltffi_value_writer.len);
  try {
  const __boltffiReturn = _module.reserveReturn(36);
  try {
    (_exports.boltffi_function_15kanban_contract30validate_create_card_body_host as Function)(__boltffiReturn, __boltffi_value_lent);
    if (_module.failed(__boltffiReturn)) {
      const __boltffiErrorReader = _module.takeBuffer((__boltffiReturn + 20));
      throw new PactumBindErrorException(PactumBindErrorCodec.decode(__boltffiErrorReader));
    }
    return _module.readBuffer((__boltffiReturn + 4), (__boltffiReader) => CreateCardBodyCodec.decode(__boltffiReader));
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
    (_exports.boltffi_function_15kanban_contract24validate_error_view_host as Function)(__boltffiReturn, __boltffi_value_lent);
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
    (_exports.boltffi_function_15kanban_contract21validate_ok_view_host as Function)(__boltffiReturn, __boltffi_value_writer.ptr);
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

export function wipRemaining(doingCount: number): number {
  return ((_exports.boltffi_function_15kanban_contract13wip_remaining as Function)(doingCount) >>> 0);

}