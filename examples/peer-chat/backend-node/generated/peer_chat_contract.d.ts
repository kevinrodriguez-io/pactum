export default function init(source: BufferSource | Response | WebAssembly.Module): Promise<void>;
export declare function __boltffiCancelById(callId: number): void;
export interface ChatMessage {
    readonly id: bigint;
    readonly fromPeer: string;
    readonly body: string;
}
export interface HistoryView {
    readonly messages: Array<ChatMessage>;
}
export interface MessageAck {
    readonly messageId: bigint;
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
export interface SessionReady {
    readonly handle: string;
}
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
export type PeerCommand = {
    readonly tag: "Identify";
    readonly handle: string;
} | {
    readonly tag: "SendMessage";
    readonly toPeer: string;
    readonly body: string;
    readonly clientId: string;
} | {
    readonly tag: "ReactMessage";
    readonly messageId: bigint;
    readonly emoji: string;
} | {
    readonly tag: "SetTyping";
    readonly toPeer: string;
    readonly typing: boolean;
} | {
    readonly tag: "LoadHistory";
    readonly withPeer: string;
    readonly limit: number;
};
export type PeerEvent = {
    readonly tag: "MessageReceived";
    readonly id: bigint;
    readonly fromPeer: string;
    readonly body: string;
} | {
    readonly tag: "ReactionUpdated";
    readonly messageId: bigint;
    readonly emoji: string;
} | {
    readonly tag: "PeerTyping";
    readonly fromPeer: string;
    readonly typing: boolean;
};
export type PeerReply = {
    readonly tag: "SessionReady";
    readonly value: SessionReady;
} | {
    readonly tag: "MessageAck";
    readonly value: MessageAck;
} | {
    readonly tag: "OkView";
    readonly value: OkView;
} | {
    readonly tag: "HistoryView";
    readonly value: HistoryView;
};
export type PeerServerFrame = {
    readonly tag: "MessageAck";
    readonly id: string;
    readonly messageId: bigint;
} | {
    readonly tag: "Ok";
    readonly id: string;
} | {
    readonly tag: "Session";
    readonly id: string;
    readonly handle: string;
} | {
    readonly tag: "History";
    readonly id: string;
    readonly messages: Array<ChatMessage>;
} | {
    readonly tag: "Event";
    readonly event: PeerEvent;
} | {
    readonly tag: "Error";
    readonly id: string;
    readonly reason: string;
};
export declare function contractAgentToolsJsonHost(): string;
export declare function contractIdlJsonHost(): string;
export declare function contractJsonSchemaHost(): string;
export declare function contractOpenapiJsonHost(): string;
export declare function contractOperationsHost(): Array<PactumOperationSpec>;
export declare function contractTypescriptClientHost(): string;
export declare function contractTypescriptHost(): string;
export declare function decodeChatMessageHost(bytes: Uint8Array, format: HostFormat): ChatMessage;
export declare function decodeHistoryViewHost(bytes: Uint8Array, format: HostFormat): HistoryView;
export declare function decodeMessageAckHost(bytes: Uint8Array, format: HostFormat): MessageAck;
export declare function decodeOkViewHost(bytes: Uint8Array, format: HostFormat): OkView;
export declare function decodePeerCommandHost(bytes: Uint8Array, format: HostFormat): PeerCommand;
export declare function decodePeerEventHost(bytes: Uint8Array, format: HostFormat): PeerEvent;
export declare function decodePeerReplyHost(bytes: Uint8Array, format: HostFormat): PeerReply;
export declare function decodePeerServerFrameHost(bytes: Uint8Array, format: HostFormat): PeerServerFrame;
export declare function decodeSessionReadyHost(bytes: Uint8Array, format: HostFormat): SessionReady;
export declare function encodeChatMessageHost(value: ChatMessage, format: HostFormat): Uint8Array;
export declare function encodeHistoryViewHost(value: HistoryView, format: HostFormat): Uint8Array;
export declare function encodeMessageAckHost(value: MessageAck, format: HostFormat): Uint8Array;
export declare function encodeOkViewHost(value: OkView, format: HostFormat): Uint8Array;
export declare function encodePeerCommandHost(value: PeerCommand, format: HostFormat): Uint8Array;
export declare function encodePeerEventHost(value: PeerEvent, format: HostFormat): Uint8Array;
export declare function encodePeerReplyHost(value: PeerReply, format: HostFormat): Uint8Array;
export declare function encodePeerServerFrameHost(value: PeerServerFrame, format: HostFormat): Uint8Array;
export declare function encodeSessionReadyHost(value: SessionReady, format: HostFormat): Uint8Array;
export declare function extractMentions(body: string): Array<string>;
export declare function peerCommandCatalogHost(): Array<PactumCommandSpec>;
export declare function validateChatMessageHost(value: ChatMessage): ChatMessage;
export declare function validateDirectMessage(fromPeer: string, toPeer: string, body: string): string;
export declare function validateHistoryViewHost(value: HistoryView): HistoryView;
export declare function validateMessageAckHost(value: MessageAck): MessageAck;
export declare function validateOkViewHost(value: OkView): OkView;
export declare function validatePeerCommandHost(value: PeerCommand): PeerCommand;
export declare function validatePeerEventHost(value: PeerEvent): PeerEvent;
export declare function validatePeerReplyHost(value: PeerReply): PeerReply;
export declare function validatePeerServerFrameHost(value: PeerServerFrame): PeerServerFrame;
export declare function validateSessionReadyHost(value: SessionReady): SessionReady;
