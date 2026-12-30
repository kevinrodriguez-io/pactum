export default function init(source: BufferSource | Response | WebAssembly.Module): Promise<void>;
export declare function __boltffiCancelById(callId: number): void;
export interface CreateGroupBody {
    readonly slug: string;
    readonly title: string;
    readonly topic: string;
}
export interface GroupJoinedView {
    readonly member: string;
}
export interface GroupListView {
    readonly groups: Array<GroupView>;
}
export interface GroupMessageAck {
    readonly messageId: bigint;
}
export interface GroupView {
    readonly slug: string;
    readonly title: string;
    readonly topic: string;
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
    readonly ListGroups: 0;
    readonly CreateGroup: 1;
};
export type GroupCommand = {
    readonly tag: "JoinGroup";
    readonly name: string;
} | {
    readonly tag: "SendGroupMessage";
    readonly body: string;
} | {
    readonly tag: "TogglePin";
    readonly messageId: bigint;
} | {
    readonly tag: "LeaveGroup";
};
export type GroupEvent = {
    readonly tag: "MemberJoined";
    readonly name: string;
} | {
    readonly tag: "MessagePosted";
    readonly id: bigint;
    readonly name: string;
    readonly body: string;
} | {
    readonly tag: "MessagePinChanged";
    readonly id: bigint;
    readonly pinned: boolean;
} | {
    readonly tag: "MemberLeft";
    readonly name: string;
};
export type GroupReply = {
    readonly tag: "GroupJoinedView";
    readonly value: GroupJoinedView;
} | {
    readonly tag: "GroupMessageAck";
    readonly value: GroupMessageAck;
} | {
    readonly tag: "OkView";
    readonly value: OkView;
};
export type GroupServerFrame = {
    readonly tag: "Joined";
    readonly id: string;
    readonly member: string;
} | {
    readonly tag: "Ack";
    readonly id: string;
    readonly messageId: bigint;
} | {
    readonly tag: "Ok";
    readonly id: string;
} | {
    readonly tag: "Event";
    readonly event: GroupEvent;
} | {
    readonly tag: "Error";
    readonly id: string;
    readonly reason: string;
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
export declare function contractAgentToolsJsonHost(): string;
export declare function contractIdlJsonHost(): string;
export declare function contractJsonSchemaHost(): string;
export declare function contractOpenapiJsonHost(): string;
export declare function contractOperationsHost(): Array<PactumOperationSpec>;
export declare function contractTypescriptClientHost(): string;
export declare function contractTypescriptHost(): string;
export declare function decodeCreateGroupBodyHost(bytes: Uint8Array, format: HostFormat): CreateGroupBody;
export declare function decodeGroupCommandHost(bytes: Uint8Array, format: HostFormat): GroupCommand;
export declare function decodeGroupEventHost(bytes: Uint8Array, format: HostFormat): GroupEvent;
export declare function decodeGroupJoinedViewHost(bytes: Uint8Array, format: HostFormat): GroupJoinedView;
export declare function decodeGroupListViewHost(bytes: Uint8Array, format: HostFormat): GroupListView;
export declare function decodeGroupMessageAckHost(bytes: Uint8Array, format: HostFormat): GroupMessageAck;
export declare function decodeGroupReplyHost(bytes: Uint8Array, format: HostFormat): GroupReply;
export declare function decodeGroupServerFrameHost(bytes: Uint8Array, format: HostFormat): GroupServerFrame;
export declare function decodeGroupViewHost(bytes: Uint8Array, format: HostFormat): GroupView;
export declare function decodeOkViewHost(bytes: Uint8Array, format: HostFormat): OkView;
export declare function encodeCreateGroupBodyHost(value: CreateGroupBody, format: HostFormat): Uint8Array;
export declare function encodeGroupCommandHost(value: GroupCommand, format: HostFormat): Uint8Array;
export declare function encodeGroupEventHost(value: GroupEvent, format: HostFormat): Uint8Array;
export declare function encodeGroupJoinedViewHost(value: GroupJoinedView, format: HostFormat): Uint8Array;
export declare function encodeGroupListViewHost(value: GroupListView, format: HostFormat): Uint8Array;
export declare function encodeGroupMessageAckHost(value: GroupMessageAck, format: HostFormat): Uint8Array;
export declare function encodeGroupReplyHost(value: GroupReply, format: HostFormat): Uint8Array;
export declare function encodeGroupServerFrameHost(value: GroupServerFrame, format: HostFormat): Uint8Array;
export declare function encodeGroupViewHost(value: GroupView, format: HostFormat): Uint8Array;
export declare function encodeOkViewHost(value: OkView, format: HostFormat): Uint8Array;
export declare function formatPath(endpoint: Endpoint, args: Array<string>): string;
export declare function groupCommandCatalogHost(): Array<PactumCommandSpec>;
export declare function routeOf(endpoint: Endpoint): PactumRoute;
export declare function routeWith(endpoint: Endpoint, style: PactumPathStyle): PactumRoute;
export declare function validateCreateGroupBodyHost(value: CreateGroupBody): CreateGroupBody;
export declare function validateGroupCommandHost(value: GroupCommand): GroupCommand;
export declare function validateGroupEventHost(value: GroupEvent): GroupEvent;
export declare function validateGroupJoinedViewHost(value: GroupJoinedView): GroupJoinedView;
export declare function validateGroupListViewHost(value: GroupListView): GroupListView;
export declare function validateGroupMessageAckHost(value: GroupMessageAck): GroupMessageAck;
export declare function validateGroupReplyHost(value: GroupReply): GroupReply;
export declare function validateGroupServerFrameHost(value: GroupServerFrame): GroupServerFrame;
export declare function validateGroupViewHost(value: GroupView): GroupView;
export declare function validateOkViewHost(value: OkView): OkView;
