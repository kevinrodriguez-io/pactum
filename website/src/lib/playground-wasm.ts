import wasmMeta from "./playground-wasm-meta.json";

export type ScopeMode = "client" | "server";

export interface FieldIssue {
  field: string;
  code: string;
  reason: string;
}

export interface PlaygroundEvalInput {
  scope: ScopeMode;
  hostHandle: string;
  reachAt: string;
  tags: string[];
  startAtMs: number;
  endAtMs: number;
}

export interface NormalizedBooking {
  hostHandle: string;
  reachAt: string;
  tags: string[];
  startAtMs: number;
  endAtMs: number;
}

export interface PipelineEvalResult {
  ok: boolean;
  normalized: NormalizedBooking | null;
  code?: string;
  reason?: string;
  issues: FieldIssue[];
  jsonBytes: number | null;
  msgpackBytes: number | null;
  msgpackHex: string | null;
}

export interface ContractArtifacts {
  openapi: string;
  typescriptClient: string;
  jsonSchema: string;
  agentTools: string;
}

export interface PlaygroundWasmEngine {
  evalPipeline: (input: PlaygroundEvalInput) => PipelineEvalResult;
  renderArtifacts: () => ContractArtifacts;
  meta: {
    rawBytes: number;
    gzipBytes: number;
  };
}

interface RawWasmExports {
  memory: WebAssembly.Memory;
  alloc: (len: number) => number;
  dealloc: (ptr: number, len: number) => void;
  eval_pipeline: (ptr: number, len: number) => bigint;
  render_artifacts: () => bigint;
}

export const TAKEN_EMAILS = new Set(["taken@acme.dev", "admin@pactum.dev"]);

let cachedPromise: Promise<PlaygroundWasmEngine> | null = null;

export function loadPlaygroundWasm(): Promise<PlaygroundWasmEngine> {
  if (!cachedPromise) {
    cachedPromise = instantiateEngine().catch((err) => {
      cachedPromise = null;
      throw err;
    });
  }
  return cachedPromise;
}

async function instantiateEngine(): Promise<PlaygroundWasmEngine> {
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  let exportsRef: RawWasmExports | null = null;

  const imports = {
    env: {
      host_reach_available(ptr: number, len: number): number {
        if (!exportsRef) return 1;
        const slice = new Uint8Array(exportsRef.memory.buffer, ptr, len);
        const value = decoder.decode(slice).toLowerCase();
        return TAKEN_EMAILS.has(value) ? 0 : 1;
      },
    },
  };

  let instance: WebAssembly.Instance;
  const response = await fetch("/wasm/pactum_playground.wasm");
  if (!response.ok) {
    throw new Error(`Failed to fetch playground WASM (${response.status})`);
  }

  if (typeof WebAssembly.instantiateStreaming === "function") {
    try {
      const streamed = await WebAssembly.instantiateStreaming(
        response.clone(),
        imports,
      );
      instance = streamed.instance;
    } catch {
      const buf = await response.arrayBuffer();
      const loaded = await WebAssembly.instantiate(buf, imports);
      instance = loaded.instance;
    }
  } else {
    const buf = await response.arrayBuffer();
    const loaded = await WebAssembly.instantiate(buf, imports);
    instance = loaded.instance;
  }

  const raw = instance.exports as unknown as RawWasmExports;
  exportsRef = raw;

  function readPackedJson<T>(packed: bigint): T {
    const ptr = Number(packed >> 32n);
    const len = Number(packed & 0xffffffffn);
    const bytes = new Uint8Array(raw.memory.buffer, ptr, len);
    const text = decoder.decode(bytes);
    raw.dealloc(ptr, len);
    return JSON.parse(text) as T;
  }

  let cachedArtifacts: ContractArtifacts | null = null;

  return {
    evalPipeline(input: PlaygroundEvalInput): PipelineEvalResult {
      const bytes = encoder.encode(JSON.stringify(input));
      const ptr = raw.alloc(bytes.length);
      new Uint8Array(raw.memory.buffer, ptr, bytes.length).set(bytes);
      const packed = raw.eval_pipeline(ptr, bytes.length);
      raw.dealloc(ptr, bytes.length);
      return readPackedJson<PipelineEvalResult>(packed);
    },
    renderArtifacts(): ContractArtifacts {
      if (!cachedArtifacts) {
        cachedArtifacts = readPackedJson<ContractArtifacts>(
          raw.render_artifacts(),
        );
      }
      return cachedArtifacts;
    },
    meta: {
      rawBytes: wasmMeta.rawBytes,
      gzipBytes: wasmMeta.gzipBytes,
    },
  };
}
