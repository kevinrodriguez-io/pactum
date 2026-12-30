export default function init(source: BufferSource | Response | WebAssembly.Module): Promise<void>;
export declare function __boltffiCancelById(callId: number): void;
export interface CreateTodoBody {
    readonly title: string;
    readonly priority: string;
    readonly dueDate: string | null;
    readonly notes: string;
}
export interface CreateUserBody {
    readonly email: string;
    readonly displayName: string;
}
export interface ErrorView {
    readonly code: string;
    readonly reason: string;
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
export interface TodoListView {
    readonly todos: Array<TodoView>;
}
export interface TodoUrgency {
    readonly score: number;
    readonly label: string;
    readonly isOverdue: boolean;
}
export interface TodoView {
    readonly id: bigint;
    readonly userId: bigint;
    readonly title: string;
    readonly completed: boolean;
    readonly priority: string;
    readonly dueDate: string | null;
    readonly notes: string;
}
export interface UpdateTodoBody {
    readonly title: string;
    readonly completed: boolean;
    readonly priority: string;
    readonly dueDate: string | null;
}
export interface UserListView {
    readonly users: Array<UserView>;
}
export interface UserView {
    readonly id: bigint;
    readonly email: string;
    readonly displayName: string;
}
export type Endpoint = 0 | 1 | 2 | 3;
export declare const Endpoint: {
    readonly ListUsers: 0;
    readonly CreateUser: 1;
    readonly ListTodos: 2;
    readonly CreateTodo: 3;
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
export declare function decodeCreateTodoBodyHost(bytes: Uint8Array, format: HostFormat): CreateTodoBody;
export declare function decodeCreateUserBodyClientHost(bytes: Uint8Array, format: HostFormat): CreateUserBody;
export declare function decodeCreateUserBodyHost(bytes: Uint8Array, format: HostFormat): CreateUserBody;
export declare function decodeErrorViewHost(bytes: Uint8Array, format: HostFormat): ErrorView;
export declare function decodeTodoListViewHost(bytes: Uint8Array, format: HostFormat): TodoListView;
export declare function decodeTodoUrgencyHost(bytes: Uint8Array, format: HostFormat): TodoUrgency;
export declare function decodeTodoViewHost(bytes: Uint8Array, format: HostFormat): TodoView;
export declare function decodeUpdateTodoBodyHost(bytes: Uint8Array, format: HostFormat): UpdateTodoBody;
export declare function decodeUserListViewHost(bytes: Uint8Array, format: HostFormat): UserListView;
export declare function decodeUserViewHost(bytes: Uint8Array, format: HostFormat): UserView;
export declare function encodeCreateTodoBodyHost(value: CreateTodoBody, format: HostFormat): Uint8Array;
export declare function encodeCreateUserBodyClientHost(value: CreateUserBody, format: HostFormat): Uint8Array;
export declare function encodeCreateUserBodyHost(value: CreateUserBody, format: HostFormat): Uint8Array;
export declare function encodeErrorViewHost(value: ErrorView, format: HostFormat): Uint8Array;
export declare function encodeTodoListViewHost(value: TodoListView, format: HostFormat): Uint8Array;
export declare function encodeTodoUrgencyHost(value: TodoUrgency, format: HostFormat): Uint8Array;
export declare function encodeTodoViewHost(value: TodoView, format: HostFormat): Uint8Array;
export declare function encodeUpdateTodoBodyHost(value: UpdateTodoBody, format: HostFormat): Uint8Array;
export declare function encodeUserListViewHost(value: UserListView, format: HostFormat): Uint8Array;
export declare function encodeUserViewHost(value: UserView, format: HostFormat): Uint8Array;
export declare function evaluateTodoUrgency(priority: string, dueDate: string | null, todayYmd: string, completed: boolean): TodoUrgency;
export declare function formatPath(endpoint: Endpoint, args: Array<string>): string;
export declare function routeOf(endpoint: Endpoint): PactumRoute;
export declare function routeWith(endpoint: Endpoint, style: PactumPathStyle): PactumRoute;
export declare function validateCreateTodoBodyHost(value: CreateTodoBody): CreateTodoBody;
export declare function validateCreateUserBodyClientHost(value: CreateUserBody): CreateUserBody;
export declare function validateCreateUserBodyHost(value: CreateUserBody): CreateUserBody;
export declare function validateErrorViewHost(value: ErrorView): ErrorView;
export declare function validateTodoDraft(title: string, priority: string, dueDate: string | null, notes: string): CreateTodoBody;
export declare function validateTodoListViewHost(value: TodoListView): TodoListView;
export declare function validateTodoUrgencyHost(value: TodoUrgency): TodoUrgency;
export declare function validateTodoViewHost(value: TodoView): TodoView;
export declare function validateUpdateTodoBodyHost(value: UpdateTodoBody): UpdateTodoBody;
export declare function validateUserListViewHost(value: UserListView): UserListView;
export declare function validateUserViewHost(value: UserView): UserView;
