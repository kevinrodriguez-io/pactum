export default function init(source: BufferSource | Response | WebAssembly.Module): Promise<void>;
export declare function __boltffiCancelById(callId: number): void;
export interface BookmarkListView {
    readonly bookmarks: Array<BookmarkView>;
}
export interface BookmarkView {
    readonly id: bigint;
    readonly url: string;
    readonly title: string;
    readonly tags: Array<string>;
    readonly rating: number;
}
export interface CreateBookmarkBody {
    readonly url: string;
    readonly title: string;
    readonly tags: Array<string>;
    readonly rating: number;
}
export interface ErrorView {
    readonly code: string;
    readonly reason: string;
}
export interface OkView {
    readonly ok: boolean;
}
export interface PactumCommandSpec {
    readonly name: string;
    readonly reply: string;
    readonly doc: string | null;
    readonly deprecated: boolean;
    readonly fields: Array<PactumFieldSchema>;
    readonly invariants: Array<PactumInvariantSpec>;
}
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
export interface PactumInvariantSpec {
    readonly code: string;
    readonly field: string | null;
    readonly kind: string;
    readonly detail: string;
    readonly scope: string | null;
}
export interface PactumIssue {
    readonly field: string;
    readonly code: string;
    readonly reason: string;
}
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
export interface PactumRoute {
    readonly name: string;
    readonly method: string;
    readonly path: string;
    readonly pattern: string;
    readonly status: number;
    readonly colonPath: string;
    readonly segments: Array<PactumPathSegment>;
}
export type Endpoint = 0 | 1;
export declare const Endpoint: {
    readonly ListBookmarks: 0;
    readonly CreateBookmark: 1;
};
export type HostFormat = 0 | 1;
export declare const HostFormat: {
    readonly Binary: 0;
    readonly Json: 1;
};
export type PactumBindError = {
    readonly tag: "FrameTooLarge";
    readonly reason: string;
    readonly maxFrameBytes: bigint;
    readonly actualBytes: bigint;
} | {
    readonly tag: "Codec";
    readonly reason: string;
} | {
    readonly tag: "Invalid";
    readonly code: string;
    readonly reason: string;
    readonly issues: Array<PactumIssue>;
} | {
    readonly tag: "Host";
    readonly code: string;
    readonly reason: string;
};
export declare class PactumBindErrorException extends Error {
    readonly value: PactumBindError;
    constructor(value: PactumBindError);
}
export type PactumPathSegment = {
    readonly tag: "Static";
    readonly value: string;
} | {
    readonly tag: "Param";
    readonly name: string;
} | {
    readonly tag: "Wildcard";
    readonly name: string;
};
export type PactumPathStyle = 0 | 1 | 2 | 3 | 4 | 5 | 6;
export declare const PactumPathStyle: {
    readonly Brace: 0;
    readonly BraceStar: 1;
    readonly BraceDots: 2;
    readonly BracePath: 3;
    readonly ColonStar: 4;
    readonly ColonWildcard: 5;
    readonly Angle: 6;
};
export declare function bookmarkDomain(url: string): string;
export declare function contractAgentToolsJsonHost(): string;
export declare function contractIdlJsonHost(): string;
export declare function contractJsonSchemaHost(): string;
export declare function contractOpenapiJsonHost(): string;
export declare function contractOperationsHost(): Array<PactumOperationSpec>;
export declare function contractTypescriptClientHost(): string;
export declare function contractTypescriptHost(): string;
export declare function decodeBookmarkListViewHost(bytes: Uint8Array, format: HostFormat): BookmarkListView;
export declare function decodeBookmarkViewHost(bytes: Uint8Array, format: HostFormat): BookmarkView;
export declare function decodeCreateBookmarkBodyHost(bytes: Uint8Array, format: HostFormat): CreateBookmarkBody;
export declare function decodeErrorViewHost(bytes: Uint8Array, format: HostFormat): ErrorView;
export declare function decodeOkViewHost(bytes: Uint8Array, format: HostFormat): OkView;
export declare function encodeBookmarkListViewHost(value: BookmarkListView, format: HostFormat): Uint8Array;
export declare function encodeBookmarkViewHost(value: BookmarkView, format: HostFormat): Uint8Array;
export declare function encodeCreateBookmarkBodyHost(value: CreateBookmarkBody, format: HostFormat): Uint8Array;
export declare function encodeErrorViewHost(value: ErrorView, format: HostFormat): Uint8Array;
export declare function encodeOkViewHost(value: OkView, format: HostFormat): Uint8Array;
export declare function formatPath(endpoint: Endpoint, args: Array<string>): string;
export declare function routeOf(endpoint: Endpoint): PactumRoute;
export declare function routeWith(endpoint: Endpoint, style: PactumPathStyle): PactumRoute;
export declare function validateBookmarkListViewHost(value: BookmarkListView): BookmarkListView;
export declare function validateBookmarkViewHost(value: BookmarkView): BookmarkView;
export declare function validateCreateBookmarkBodyHost(value: CreateBookmarkBody): CreateBookmarkBody;
export declare function validateErrorViewHost(value: ErrorView): ErrorView;
export declare function validateOkViewHost(value: OkView): OkView;
