export default function init(source: BufferSource | Response | WebAssembly.Module): Promise<void>;
export declare function __boltffiCancelById(callId: number): void;
export interface CardListView {
    readonly cards: Array<CardView>;
}
export interface CardView {
    readonly id: bigint;
    readonly title: string;
    readonly column: string;
    readonly assignee: string | null;
}
export interface CreateCardBody {
    readonly title: string;
    readonly column: string;
    readonly assignee: string | null;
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
export type BoardCommand = {
    readonly tag: "MoveCard";
    readonly id: bigint;
    readonly column: string;
} | {
    readonly tag: "AssignCard";
    readonly id: bigint;
    readonly assignee: string | null;
};
export type BoardEvent = {
    readonly tag: "CardCreated";
    readonly card: CardView;
} | {
    readonly tag: "CardUpdated";
    readonly card: CardView;
} | {
    readonly tag: "CardDeleted";
    readonly id: bigint;
};
export type BoardReply = {
    readonly tag: "CardView";
    readonly value: CardView;
};
export type BoardServerFrame = {
    readonly tag: "Event";
    readonly payload: BoardEvent;
} | {
    readonly tag: "Error";
    readonly code: string;
    readonly reason: string;
};
export type Endpoint = 0 | 1 | 2;
export declare const Endpoint: {
    readonly ListCards: 0;
    readonly CreateCard: 1;
    readonly DeleteCard: 2;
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
export declare function allowedNextColumns(currentColumn: string, assignee: string | null, doingCount: number): Array<string>;
export declare function boardCommandCatalogHost(): Array<PactumCommandSpec>;
export declare function contractAgentToolsJsonHost(): string;
export declare function contractIdlJsonHost(): string;
export declare function contractJsonSchemaHost(): string;
export declare function contractOpenapiJsonHost(): string;
export declare function contractOperationsHost(): Array<PactumOperationSpec>;
export declare function contractTypescriptClientHost(): string;
export declare function contractTypescriptHost(): string;
export declare function decodeBoardCommandHost(bytes: Uint8Array, format: HostFormat): BoardCommand;
export declare function decodeBoardEventHost(bytes: Uint8Array, format: HostFormat): BoardEvent;
export declare function decodeBoardReplyHost(bytes: Uint8Array, format: HostFormat): BoardReply;
export declare function decodeBoardServerFrameHost(bytes: Uint8Array, format: HostFormat): BoardServerFrame;
export declare function decodeCardListViewHost(bytes: Uint8Array, format: HostFormat): CardListView;
export declare function decodeCardViewHost(bytes: Uint8Array, format: HostFormat): CardView;
export declare function decodeCreateCardBodyHost(bytes: Uint8Array, format: HostFormat): CreateCardBody;
export declare function decodeErrorViewHost(bytes: Uint8Array, format: HostFormat): ErrorView;
export declare function decodeOkViewHost(bytes: Uint8Array, format: HostFormat): OkView;
export declare function encodeBoardCommandHost(value: BoardCommand, format: HostFormat): Uint8Array;
export declare function encodeBoardEventHost(value: BoardEvent, format: HostFormat): Uint8Array;
export declare function encodeBoardReplyHost(value: BoardReply, format: HostFormat): Uint8Array;
export declare function encodeBoardServerFrameHost(value: BoardServerFrame, format: HostFormat): Uint8Array;
export declare function encodeCardListViewHost(value: CardListView, format: HostFormat): Uint8Array;
export declare function encodeCardViewHost(value: CardView, format: HostFormat): Uint8Array;
export declare function encodeCreateCardBodyHost(value: CreateCardBody, format: HostFormat): Uint8Array;
export declare function encodeErrorViewHost(value: ErrorView, format: HostFormat): Uint8Array;
export declare function encodeOkViewHost(value: OkView, format: HostFormat): Uint8Array;
export declare function formatPath(endpoint: Endpoint, args: Array<string>): string;
export declare function routeOf(endpoint: Endpoint): PactumRoute;
export declare function routeWith(endpoint: Endpoint, style: PactumPathStyle): PactumRoute;
export declare function validateBoardCommandHost(value: BoardCommand): BoardCommand;
export declare function validateBoardEventHost(value: BoardEvent): BoardEvent;
export declare function validateBoardReplyHost(value: BoardReply): BoardReply;
export declare function validateBoardServerFrameHost(value: BoardServerFrame): BoardServerFrame;
export declare function validateCardDraft(title: string, column: string, assignee: string | null, doingCount: number): CreateCardBody;
export declare function validateCardListViewHost(value: CardListView): CardListView;
export declare function validateCardMove(fromColumn: string, toColumn: string, assignee: string | null, doingCount: number): string;
export declare function validateCardViewHost(value: CardView): CardView;
export declare function validateCreateCardBodyHost(value: CreateCardBody): CreateCardBody;
export declare function validateErrorViewHost(value: ErrorView): ErrorView;
export declare function validateOkViewHost(value: OkView): OkView;
export declare function wipRemaining(doingCount: number): number;
