from __future__ import annotations

from uuid import UUID as _UUID


from dataclasses import dataclass



from enum import IntEnum



from collections.abc import Sequence




MODULE_NAME: str
PACKAGE_NAME: str
PACKAGE_VERSION: str | None

@dataclass(frozen=True, slots=True)
class CreateTodoBody:
    title: str
    priority: str
    due_date: str | None
    notes: str



@dataclass(frozen=True, slots=True)
class CreateUserBody:
    email: str
    display_name: str



@dataclass(frozen=True, slots=True)
class ErrorView:
    code: str
    reason: str



@dataclass(frozen=True, slots=True)
class PactumCommandSpec:
    """Discoverable command entry exposed over BoltFFI."""
    name: str
    reply: str
    doc: str | None
    deprecated: bool
    fields: list[PactumFieldSchema]
    invariants: list[PactumInvariantSpec]



@dataclass(frozen=True, slots=True)
class PactumFieldSchema:
    """Discoverable field schema exposed over BoltFFI."""
    name: str
    type_name: str
    optional: bool
    doc: str | None
    deprecated: bool
    flatten: bool
    normalizers: list[str]
    invariants: list[PactumInvariantSpec]



@dataclass(frozen=True, slots=True)
class PactumInvariantSpec:
    """Discoverable invariant spec exposed over BoltFFI."""
    code: str
    field: str | None
    kind: str
    detail: str
    scope: str | None



@dataclass(frozen=True, slots=True)
class PactumIssue:
    """One field or cross-field invariant failure exposed over BoltFFI."""
    field: str
    code: str
    reason: str



@dataclass(frozen=True, slots=True)
class PactumOperationSpec:
    """Discoverable HTTP-style operation with optional passive route strings exposed over BoltFFI."""
    name: str
    body: str | None
    response: str
    method: str | None
    path: str | None
    status: int | None
    path_params: str | None
    query: str | None
    headers: str | None
    errors: list[int]
    doc: str | None
    deprecated: bool



@dataclass(frozen=True, slots=True)
class PactumRoute:
    """Typed HTTP route descriptor exposed over BoltFFI for individual `@ METHOD "/path"` operations."""
    name: str
    method: str
    path: str
    pattern: str
    status: int
    colon_path: str
    segments: list[PactumPathSegment]



@dataclass(frozen=True, slots=True)
class TodoListView:
    todos: list[TodoView]



@dataclass(frozen=True, slots=True)
class TodoUrgency:
    score: int
    label: str
    is_overdue: bool



@dataclass(frozen=True, slots=True)
class TodoView:
    id: int
    user_id: int
    title: str
    completed: bool
    priority: str
    due_date: str | None
    notes: str



@dataclass(frozen=True, slots=True)
class UpdateTodoBody:
    title: str
    completed: bool
    priority: str
    due_date: str | None



@dataclass(frozen=True, slots=True)
class UserListView:
    users: list[UserView]



@dataclass(frozen=True, slots=True)
class UserView:
    id: int
    email: str
    display_name: str




class Endpoint(IntEnum):
    LIST_USERS = 0
    CREATE_USER = 1
    LIST_TODOS = 2
    CREATE_TODO = 3


class HostFormat(IntEnum):
    """Host-facing codec selector. Converts into [`pactum::Format`]."""
    BINARY = 0
    JSON = 1


class PactumBindError:
    """Rich structured error exposed across BoltFFI (preserves machine code and field issues)."""
    pass


@dataclass(frozen=True, slots=True)
class PactumBindErrorFrameTooLarge(PactumBindError):
    reason: str
    max_frame_bytes: int
    actual_bytes: int


@dataclass(frozen=True, slots=True)
class PactumBindErrorCodec(PactumBindError):
    reason: str


@dataclass(frozen=True, slots=True)
class PactumBindErrorInvalid(PactumBindError):
    code: str
    reason: str
    issues: list[PactumIssue]


@dataclass(frozen=True, slots=True)
class PactumBindErrorHost(PactumBindError):
    code: str
    reason: str



class PactumBindErrorException(RuntimeError):
    error: PactumBindError
    def __init__(self, error: PactumBindError) -> None: ...



class PactumPathSegment:
    """Parsed path segment AST exposed over BoltFFI for custom router adapters."""
    pass


@dataclass(frozen=True, slots=True)
class PactumPathSegmentStatic(PactumPathSegment):
    value: str


@dataclass(frozen=True, slots=True)
class PactumPathSegmentParam(PactumPathSegment):
    name: str


@dataclass(frozen=True, slots=True)
class PactumPathSegmentWildcard(PactumPathSegment):
    name: str




class PactumPathStyle(IntEnum):
    """Syntax preset for rendering parameterized paths and trailing wildcards across routers."""
    BRACE = 0
    BRACE_STAR = 1
    BRACE_DOTS = 2
    BRACE_PATH = 3
    COLON_STAR = 4
    COLON_WILDCARD = 5
    ANGLE = 6





def contract_agent_tools_json_host() -> str: ...
def contract_idl_json_host() -> str: ...
def contract_json_schema_host() -> str: ...
def contract_openapi_json_host() -> str: ...
def contract_operations_host() -> list[PactumOperationSpec]: ...
def contract_typescript_client_host() -> str: ...
def contract_typescript_host() -> str: ...
def decode_create_todo_body_host(bytes: bytes, format: HostFormat) -> CreateTodoBody: ...
def decode_create_user_body_host(bytes: bytes, format: HostFormat) -> CreateUserBody: ...
async def decode_create_user_body_server_async_host(bytes: bytes, format: HostFormat, resolver: object) -> CreateUserBody: ...
def decode_create_user_body_server_host(bytes: bytes, format: HostFormat) -> CreateUserBody: ...
def decode_error_view_host(bytes: bytes, format: HostFormat) -> ErrorView: ...
def decode_todo_list_view_host(bytes: bytes, format: HostFormat) -> TodoListView: ...
def decode_todo_urgency_host(bytes: bytes, format: HostFormat) -> TodoUrgency: ...
def decode_todo_view_host(bytes: bytes, format: HostFormat) -> TodoView: ...
def decode_update_todo_body_host(bytes: bytes, format: HostFormat) -> UpdateTodoBody: ...
def decode_user_list_view_host(bytes: bytes, format: HostFormat) -> UserListView: ...
def decode_user_view_host(bytes: bytes, format: HostFormat) -> UserView: ...
def encode_create_todo_body_host(value: CreateTodoBody, format: HostFormat) -> bytes: ...
def encode_create_user_body_host(value: CreateUserBody, format: HostFormat) -> bytes: ...
def encode_create_user_body_server_host(value: CreateUserBody, format: HostFormat) -> bytes: ...
def encode_error_view_host(value: ErrorView, format: HostFormat) -> bytes: ...
def encode_todo_list_view_host(value: TodoListView, format: HostFormat) -> bytes: ...
def encode_todo_urgency_host(value: TodoUrgency, format: HostFormat) -> bytes: ...
def encode_todo_view_host(value: TodoView, format: HostFormat) -> bytes: ...
def encode_update_todo_body_host(value: UpdateTodoBody, format: HostFormat) -> bytes: ...
def encode_user_list_view_host(value: UserListView, format: HostFormat) -> bytes: ...
def encode_user_view_host(value: UserView, format: HostFormat) -> bytes: ...
def evaluate_todo_urgency(priority: str, due_date: str | None, today_ymd: str, completed: bool) -> TodoUrgency: ...
def format_path(endpoint: Endpoint, args: Sequence[str]) -> str: ...
def route_of(endpoint: Endpoint) -> PactumRoute: ...
def route_with(endpoint: Endpoint, style: PactumPathStyle) -> PactumRoute: ...
def validate_create_todo_body_host(value: CreateTodoBody) -> CreateTodoBody: ...
def validate_create_user_body_host(value: CreateUserBody) -> CreateUserBody: ...
async def validate_create_user_body_server_async_host(value: CreateUserBody, resolver: object) -> CreateUserBody: ...
def validate_create_user_body_server_host(value: CreateUserBody) -> CreateUserBody: ...
def validate_error_view_host(value: ErrorView) -> ErrorView: ...
def validate_todo_draft(title: str, priority: str, due_date: str | None, notes: str) -> CreateTodoBody: ...
def validate_todo_list_view_host(value: TodoListView) -> TodoListView: ...
def validate_todo_urgency_host(value: TodoUrgency) -> TodoUrgency: ...
def validate_todo_view_host(value: TodoView) -> TodoView: ...
def validate_update_todo_body_host(value: UpdateTodoBody) -> UpdateTodoBody: ...
def validate_user_list_view_host(value: UserListView) -> UserListView: ...
def validate_user_view_host(value: UserView) -> UserView: ...
