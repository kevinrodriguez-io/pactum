#![cfg(feature = "json")]
#![allow(unexpected_cfgs, deprecated)]

use pactum::{contract, export, render_typescript_client_with, Model, TypeScriptClientOptions};
use serde::{Deserialize, Serialize};

/// Path parameters for file routes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct FilePathParams {
    pub org_id: String,
    pub filepath: String,
}

/// Optional query parameters for listing files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct ListQuery {
    #[serde(default)]
    pub limit: u32,
    pub cursor: Option<String>,
}

/// Required query parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct SearchQuery {
    pub q: String,
}

/// Optional tenant headers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "kebab-case")]
pub struct OptionalHeaders {
    pub x_request_id: Option<String>,
}

/// Request body for uploading a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct PutFileBody {
    pub content: String,
}

/// File summary returned by the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(rename_all = "camelCase")]
pub struct FileView {
    pub path: String,
    pub size_bytes: u64,
}

/// Paginated list of files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct FileList {
    pub files: Vec<FileView>,
}

/// Empty ack view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
pub struct EmptyAck {
    pub ok: bool,
}

/// Server-pushed file events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum FileEvent {
    /// Emitted when a file is written.
    Written { path: String },
    /// Legacy purge event.
    #[deprecated]
    Purged,
}

/// WebSocket commands for watching files.
#[export]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
#[serde(tag = "command", rename_all = "camelCase")]
pub enum FileCommand {
    /// Subscribe to file changes under a prefix.
    #[reply(EmptyAck)]
    #[serde(rename_all = "camelCase")]
    WatchPrefix { path_prefix: String },
    /// Unsubscribe from all watches.
    #[reply(EmptyAck)]
    UnwatchAll,
}

contract! {
    name: "storage",
    version: "0.5.0",
    commands: [FileCommand],
    events: [FileEvent],
    operations: [
        /// Health check endpoint.
        ping() -> EmptyAck @ GET "/health" = 200,
        /// List files with optional pagination and optional headers.
        list_files() -> FileList @ GET "/files" = 200
            query ListQuery
            headers OptionalHeaders,
        /// Search files (requires `q`).
        search_files() -> FileList @ GET "/files/search" = 200
            query SearchQuery,
        /// Read a file at an arbitrary wildcard path.
        ///
        /// Preserves nested slashes while encoding path segments.
        read_file() -> FileView @ GET "/orgs/{org_id}/files/{*filepath}" = 200
            params FilePathParams
            errors [404],
        /// Legacy write endpoint.
        #[pactum(deprecated)]
        put_file(PutFileBody) -> FileView @ PUT "/orgs/{org_id}/files/{*filepath}" = 200
            params FilePathParams
            errors [404, 409],
    ],
    models: [FileView, FileList, EmptyAck],
}

#[test]
fn contract_typescript_client_generates_typed_methods_routes_and_variant_jsdoc() {
    let client = contract_typescript_client().unwrap();

    // Variant JSDoc on FileEvent union branches
    assert!(
        client.contains("  /** Emitted when a file is written. */\n  | {\n      event: \"written\";"),
        "{client}"
    );
    assert!(
        client.contains("  /**\n   * Legacy purge event.\n   * @deprecated\n   */\n  | { event: \"purged\" }"),
        "{client}"
    );

    // Runtime imports/re-exports from @pactum/client & routes
    assert!(client.contains("import {\n  bindHttpClient,\n  bindWsClient,\n  type PactumClientOptions,"), "{client}");
    assert!(client.contains("} from \"@pactum/client\";"), "{client}");
    assert!(
        client.contains("export { createFetchTransport, PactumHttpError, createWebSocketTransport, PactumWsError } from \"@pactum/client\";"),
        "{client}"
    );
    assert!(!client.contains("export class PactumHttpError"), "{client}");
    assert!(!client.contains("export class PactumWsError"), "{client}");
    assert!(client.contains("export const CONTRACT_ROUTES = {"), "{client}");
    assert!(client.contains("export type ContractRouteName = keyof typeof CONTRACT_ROUTES;"), "{client}");
    assert!(
        client.contains("read_file: { method: \"GET\", path: \"/orgs/{org_id}/files/{*filepath}\", status: 200 },"),
        "{client}"
    );
    assert!(client.contains("return bindHttpClient<RequestOptions, ContractRouteName, ContractClient<RequestOptions>>(options, __PACTUM_HTTP_METHODS);"), "{client}");

    // Typed client interface & method signatures
    assert!(
        client.contains("export type ContractClient<RequestOptions = PactumRequestOptions> = {"),
        "{client}"
    );
    assert!(
        client.contains("  ping(init?: RequestOptions): Promise<EmptyAck>;"),
        "{client}"
    );
    assert!(
        client.contains(
            "  listFiles(input?: { query?: ListQuery; headers?: OptionalHeaders }, init?: RequestOptions): Promise<FileList>;"
        ),
        "{client}"
    );
    assert!(
        client.contains(
            "  searchFiles(input: { query: SearchQuery }, init?: RequestOptions): Promise<FileList>;"
        ),
        "{client}"
    );
    assert!(
        client.contains(
            "  readFile(input: { params: FilePathParams }, init?: RequestOptions): Promise<FileView>;"
        ),
        "{client}"
    );
    assert!(
        client.contains(
            "  putFile(input: { params: FilePathParams; body: PutFileBody }, init?: RequestOptions): Promise<FileView>;"
        ),
        "{client}"
    );
    assert!(client.contains("@throws {PactumHttpError<404 | 409 | 422>}"), "{client}");
    assert!(
        client.contains("export function createClient<RequestOptions = PactumRequestOptions>(\n  options: PactumClientOptions<RequestOptions, ContractRouteName>,\n): ContractClient<RequestOptions>"),
        "{client}"
    );

    // WebSocket client (hybrid HTTP + WS contract)
    assert!(client.contains("  PactumClientEnvelope,\n"), "{client}");
    assert!(client.contains("  PactumServerEnvelope,\n"), "{client}");
    assert!(
        client.contains("export type ContractWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions> = PactumWsBaseClient<FileEvent> & {"),
        "{client}"
    );
    assert!(client.contains("  send(command: FileCommand, init?: SendOptions): Promise<EmptyAck>;"), "{client}");
    assert!(
        client.contains("  watchPrefix(input: { pathPrefix: string }, init?: SendOptions): Promise<EmptyAck>;"),
        "{client}"
    );
    assert!(client.contains("  unwatchAll(init?: SendOptions): Promise<EmptyAck>;"), "{client}");
    assert!(client.contains("return bindWsClient<FileEvent, SendOptions, ContractWsClient<SendOptions>>(options, __PACTUM_WS_COMMANDS);"), "{client}");
    assert!(client.contains("export function createWsClient<SendOptions extends PactumWsSendOptions = PactumWsSendOptions>("), "{client}");

    // Split types_import mode
    let split = render_typescript_client_with(
        &contract_catalog(),
        &TypeScriptClientOptions {
            types_import: Some("./storage".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        split.contains(
            "import type { EmptyAck, FileCommand, FileEvent, FileList, FilePathParams, FileView, ListQuery, OptionalHeaders, PutFileBody, SearchQuery } from \"./storage\";"
        ),
        "{split}"
    );
    assert!(!split.contains("export type FileView = {"));
}
