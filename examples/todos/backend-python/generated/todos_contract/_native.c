#define PY_SSIZE_T_CLEAN
#include <Python.h>
#include <float.h>
#include <limits.h>
#include <math.h>
#include <string.h>

#include "../boltffi.h"

#ifdef _WIN32
#include <windows.h>
#else
#include <dlfcn.h>
#endif
typedef void (*boltffi_python_boltffi_free_string_fn)(FfiString);
static boltffi_python_boltffi_free_string_fn boltffi_python_boltffi_free_string = NULL;
typedef void (*boltffi_python_boltffi_free_buf_fn)(FfiBuf_u8);
static boltffi_python_boltffi_free_buf_fn boltffi_python_boltffi_free_buf = NULL;
typedef FfiString (*boltffi_python_boltffi_buf_into_string_fn)(FfiBuf_u8);
static boltffi_python_boltffi_buf_into_string_fn boltffi_python_boltffi_buf_into_string = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_buf_from_bytes_fn)(const uint8_t *, uintptr_t);
static boltffi_python_boltffi_buf_from_bytes_fn boltffi_python_boltffi_buf_from_bytes = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_buf_with_len_fn)(uintptr_t);
static boltffi_python_boltffi_buf_with_len_fn boltffi_python_boltffi_buf_with_len = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_callback_error_fn)(const uint8_t *, uintptr_t);
static boltffi_python_boltffi_callback_error_fn boltffi_python_boltffi_callback_error = NULL;
typedef FfiStatus (*boltffi_python_boltffi_last_error_message_fn)(FfiString *);
static boltffi_python_boltffi_last_error_message_fn boltffi_python_boltffi_last_error_message = NULL;
typedef void (*boltffi_python_boltffi_clear_last_error_fn)(void);
static boltffi_python_boltffi_clear_last_error_fn boltffi_python_boltffi_clear_last_error = NULL;
typedef void (*boltffi_python_boltffi_register_callback_14todos_contract9UserStore_fn)(const ___UserStoreVTable *);
static boltffi_python_boltffi_register_callback_14todos_contract9UserStore_fn boltffi_python_boltffi_register_callback_14todos_contract9UserStore = NULL;
typedef BoltFFICallbackHandle (*boltffi_python_boltffi_create_callback_14todos_contract9UserStore_fn)(uint64_t);
static boltffi_python_boltffi_create_callback_14todos_contract9UserStore_fn boltffi_python_boltffi_create_callback_14todos_contract9UserStore = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host_fn)(void);
static boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host_fn boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host_fn)(void);
static boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host_fn boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host_fn)(void);
static boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host_fn boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host_fn)(void);
static boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host_fn boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract24contract_operations_host_fn)(void);
static boltffi_python_boltffi_function_14todos_contract24contract_operations_host_fn boltffi_python_boltffi_function_14todos_contract24contract_operations_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host_fn)(void);
static boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host_fn boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract24contract_typescript_host_fn)(void);
static boltffi_python_boltffi_function_14todos_contract24contract_typescript_host_fn boltffi_python_boltffi_function_14todos_contract24contract_typescript_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host_fn boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host_fn boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host = NULL;
typedef RustFutureHandle (*boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host_fn)(FfiSpan, ___HostFormat, BoltFFICallbackHandle);
static boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host_fn boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host = NULL;
typedef int8_t (*boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll_fn)(RustFutureHandle, uint64_t, void (*)(uint64_t, int8_t));
static boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll_fn boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete_fn)(RustFutureHandle, FfiStatus *);
static boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete_fn boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message_fn)(RustFutureHandle);
static boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message_fn boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message = NULL;
typedef void (*boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel_fn)(RustFutureHandle);
static boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel_fn boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel = NULL;
typedef void (*boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free_fn)(RustFutureHandle);
static boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free_fn boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host_fn boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract22decode_error_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract22decode_error_view_host_fn boltffi_python_boltffi_function_14todos_contract22decode_error_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host_fn boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host_fn boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host_fn boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host_fn boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host_fn boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract21decode_user_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract21decode_user_view_host_fn boltffi_python_boltffi_function_14todos_contract21decode_user_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host_fn boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host_fn boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host_fn boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract22encode_error_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract22encode_error_view_host_fn boltffi_python_boltffi_function_14todos_contract22encode_error_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host_fn boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host_fn boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host_fn boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host_fn boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host_fn boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract21encode_user_view_host_fn)(FfiSpan, ___HostFormat);
static boltffi_python_boltffi_function_14todos_contract21encode_user_view_host_fn boltffi_python_boltffi_function_14todos_contract21encode_user_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency_fn)(FfiSpan, FfiSpan, FfiSpan, bool);
static boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency_fn boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract11format_path_fn)(___Endpoint, FfiSpan);
static boltffi_python_boltffi_function_14todos_contract11format_path_fn boltffi_python_boltffi_function_14todos_contract11format_path = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract8route_of_fn)(___Endpoint);
static boltffi_python_boltffi_function_14todos_contract8route_of_fn boltffi_python_boltffi_function_14todos_contract8route_of = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract10route_with_fn)(___Endpoint, ___PactumPathStyle);
static boltffi_python_boltffi_function_14todos_contract10route_with_fn boltffi_python_boltffi_function_14todos_contract10route_with = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host_fn boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host_fn boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host = NULL;
typedef RustFutureHandle (*boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host_fn)(FfiSpan, BoltFFICallbackHandle);
static boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host_fn boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host = NULL;
typedef int8_t (*boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll_fn)(RustFutureHandle, uint64_t, void (*)(uint64_t, int8_t));
static boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll_fn boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete_fn)(RustFutureHandle, FfiStatus *);
static boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete_fn boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete = NULL;
typedef FfiBuf_u8 (*boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message_fn)(RustFutureHandle);
static boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message_fn boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message = NULL;
typedef void (*boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel_fn)(RustFutureHandle);
static boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel_fn boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel = NULL;
typedef void (*boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free_fn)(RustFutureHandle);
static boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free_fn boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host_fn boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract24validate_error_view_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract24validate_error_view_host_fn boltffi_python_boltffi_function_14todos_contract24validate_error_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract19validate_todo_draft_fn)(FfiSpan, FfiSpan, FfiSpan, FfiSpan);
static boltffi_python_boltffi_function_14todos_contract19validate_todo_draft_fn boltffi_python_boltffi_function_14todos_contract19validate_todo_draft = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host_fn boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host_fn boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host_fn boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host_fn boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host_fn boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host = NULL;
typedef FfiFallible_FfiBuf_u8 (*boltffi_python_boltffi_function_14todos_contract23validate_user_view_host_fn)(FfiSpan);
static boltffi_python_boltffi_function_14todos_contract23validate_user_view_host_fn boltffi_python_boltffi_function_14todos_contract23validate_user_view_host = NULL;

#ifdef _WIN32
static HMODULE boltffi_python_library_handle = NULL;
#else
static void *boltffi_python_library_handle = NULL;
#endif

static void boltffi_python_release_host_state(void);
static int boltffi_python_bind_host_state(void);

static void boltffi_python_clear_symbols(void) {
    boltffi_python_boltffi_free_string = NULL;
    boltffi_python_boltffi_free_buf = NULL;
    boltffi_python_boltffi_buf_into_string = NULL;
    boltffi_python_boltffi_buf_from_bytes = NULL;
    boltffi_python_boltffi_buf_with_len = NULL;
    boltffi_python_boltffi_callback_error = NULL;
    boltffi_python_boltffi_last_error_message = NULL;
    boltffi_python_boltffi_clear_last_error = NULL;
    boltffi_python_boltffi_register_callback_14todos_contract9UserStore = NULL;
    boltffi_python_boltffi_create_callback_14todos_contract9UserStore = NULL;
    boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host = NULL;
    boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host = NULL;
    boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host = NULL;
    boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host = NULL;
    boltffi_python_boltffi_function_14todos_contract24contract_operations_host = NULL;
    boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host = NULL;
    boltffi_python_boltffi_function_14todos_contract24contract_typescript_host = NULL;
    boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host = NULL;
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll = NULL;
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete = NULL;
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message = NULL;
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel = NULL;
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free = NULL;
    boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host = NULL;
    boltffi_python_boltffi_function_14todos_contract22decode_error_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host = NULL;
    boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract21decode_user_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host = NULL;
    boltffi_python_boltffi_function_14todos_contract22encode_error_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host = NULL;
    boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract21encode_user_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency = NULL;
    boltffi_python_boltffi_function_14todos_contract11format_path = NULL;
    boltffi_python_boltffi_function_14todos_contract8route_of = NULL;
    boltffi_python_boltffi_function_14todos_contract10route_with = NULL;
    boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host = NULL;
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll = NULL;
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete = NULL;
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message = NULL;
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel = NULL;
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free = NULL;
    boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host = NULL;
    boltffi_python_boltffi_function_14todos_contract24validate_error_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract19validate_todo_draft = NULL;
    boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host = NULL;
    boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host = NULL;
    boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host = NULL;
    boltffi_python_boltffi_function_14todos_contract23validate_user_view_host = NULL;
}

static void boltffi_python_unload_library(void) {
    boltffi_python_clear_symbols();
    if (boltffi_python_library_handle == NULL) {
        return;
    }
#ifdef _WIN32
    FreeLibrary(boltffi_python_library_handle);
#else
    dlclose(boltffi_python_library_handle);
#endif
    boltffi_python_library_handle = NULL;
}

static int boltffi_python_load_library(PyObject *library_path) {
#ifdef _WIN32
    wchar_t *wide_library_path = NULL;
#else
    const char *utf8_library_path = NULL;
    const char *loader_error = NULL;
#endif
    if (!PyUnicode_Check(library_path)) {
        PyErr_SetString(PyExc_TypeError, "expected str library path");
        return 0;
    }
#ifdef _WIN32
    wide_library_path = PyUnicode_AsWideCharString(library_path, NULL);
    if (wide_library_path == NULL) {
        return 0;
    }
    boltffi_python_library_handle = LoadLibraryW(wide_library_path);
    PyMem_Free(wide_library_path);
    if (boltffi_python_library_handle == NULL) {
        PyErr_Format(PyExc_ImportError, "failed to load native library from %S", library_path);
        return 0;
    }
#else
    utf8_library_path = PyUnicode_AsUTF8(library_path);
    if (utf8_library_path == NULL) {
        return 0;
    }
    dlerror();
    boltffi_python_library_handle = dlopen(utf8_library_path, RTLD_NOW | RTLD_LOCAL);
    if (boltffi_python_library_handle == NULL) {
        loader_error = dlerror();
        if (loader_error == NULL) {
            PyErr_Format(PyExc_ImportError, "failed to load native library from %S", library_path);
        } else {
            PyErr_Format(PyExc_ImportError, "failed to load native library from %S: %s", library_path, loader_error);
        }
        return 0;
    }
#endif
    return 1;
}

static int boltffi_python_bind_symbols(void) {
#ifdef _WIN32
    boltffi_python_boltffi_free_string = (boltffi_python_boltffi_free_string_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_free_string");
#else
    boltffi_python_boltffi_free_string = (boltffi_python_boltffi_free_string_fn)dlsym(boltffi_python_library_handle, "boltffi_free_string");
#endif
    if (boltffi_python_boltffi_free_string == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_free_string");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_free_buf = (boltffi_python_boltffi_free_buf_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_free_buf");
#else
    boltffi_python_boltffi_free_buf = (boltffi_python_boltffi_free_buf_fn)dlsym(boltffi_python_library_handle, "boltffi_free_buf");
#endif
    if (boltffi_python_boltffi_free_buf == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_free_buf");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_buf_into_string = (boltffi_python_boltffi_buf_into_string_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_buf_into_string");
#else
    boltffi_python_boltffi_buf_into_string = (boltffi_python_boltffi_buf_into_string_fn)dlsym(boltffi_python_library_handle, "boltffi_buf_into_string");
#endif
    if (boltffi_python_boltffi_buf_into_string == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_buf_into_string");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_buf_from_bytes = (boltffi_python_boltffi_buf_from_bytes_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_buf_from_bytes");
#else
    boltffi_python_boltffi_buf_from_bytes = (boltffi_python_boltffi_buf_from_bytes_fn)dlsym(boltffi_python_library_handle, "boltffi_buf_from_bytes");
#endif
    if (boltffi_python_boltffi_buf_from_bytes == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_buf_from_bytes");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_buf_with_len = (boltffi_python_boltffi_buf_with_len_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_buf_with_len");
#else
    boltffi_python_boltffi_buf_with_len = (boltffi_python_boltffi_buf_with_len_fn)dlsym(boltffi_python_library_handle, "boltffi_buf_with_len");
#endif
    if (boltffi_python_boltffi_buf_with_len == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_buf_with_len");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_callback_error = (boltffi_python_boltffi_callback_error_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_callback_error");
#else
    boltffi_python_boltffi_callback_error = (boltffi_python_boltffi_callback_error_fn)dlsym(boltffi_python_library_handle, "boltffi_callback_error");
#endif
    if (boltffi_python_boltffi_callback_error == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_callback_error");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_last_error_message = (boltffi_python_boltffi_last_error_message_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_last_error_message");
#else
    boltffi_python_boltffi_last_error_message = (boltffi_python_boltffi_last_error_message_fn)dlsym(boltffi_python_library_handle, "boltffi_last_error_message");
#endif
    if (boltffi_python_boltffi_last_error_message == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_last_error_message");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_clear_last_error = (boltffi_python_boltffi_clear_last_error_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_clear_last_error");
#else
    boltffi_python_boltffi_clear_last_error = (boltffi_python_boltffi_clear_last_error_fn)dlsym(boltffi_python_library_handle, "boltffi_clear_last_error");
#endif
    if (boltffi_python_boltffi_clear_last_error == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_clear_last_error");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_register_callback_14todos_contract9UserStore = (boltffi_python_boltffi_register_callback_14todos_contract9UserStore_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_register_callback_14todos_contract9UserStore");
#else
    boltffi_python_boltffi_register_callback_14todos_contract9UserStore = (boltffi_python_boltffi_register_callback_14todos_contract9UserStore_fn)dlsym(boltffi_python_library_handle, "boltffi_register_callback_14todos_contract9UserStore");
#endif
    if (boltffi_python_boltffi_register_callback_14todos_contract9UserStore == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_register_callback_14todos_contract9UserStore");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_create_callback_14todos_contract9UserStore = (boltffi_python_boltffi_create_callback_14todos_contract9UserStore_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_create_callback_14todos_contract9UserStore");
#else
    boltffi_python_boltffi_create_callback_14todos_contract9UserStore = (boltffi_python_boltffi_create_callback_14todos_contract9UserStore_fn)dlsym(boltffi_python_library_handle, "boltffi_create_callback_14todos_contract9UserStore");
#endif
    if (boltffi_python_boltffi_create_callback_14todos_contract9UserStore == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_create_callback_14todos_contract9UserStore");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host = (boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract30contract_agent_tools_json_host");
#else
    boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host = (boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract30contract_agent_tools_json_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract30contract_agent_tools_json_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host = (boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract22contract_idl_json_host");
#else
    boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host = (boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract22contract_idl_json_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract22contract_idl_json_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host = (boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract25contract_json_schema_host");
#else
    boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host = (boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract25contract_json_schema_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract25contract_json_schema_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host = (boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract26contract_openapi_json_host");
#else
    boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host = (boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract26contract_openapi_json_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract26contract_openapi_json_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract24contract_operations_host = (boltffi_python_boltffi_function_14todos_contract24contract_operations_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract24contract_operations_host");
#else
    boltffi_python_boltffi_function_14todos_contract24contract_operations_host = (boltffi_python_boltffi_function_14todos_contract24contract_operations_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract24contract_operations_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract24contract_operations_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract24contract_operations_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host = (boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract31contract_typescript_client_host");
#else
    boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host = (boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract31contract_typescript_client_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract31contract_typescript_client_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract24contract_typescript_host = (boltffi_python_boltffi_function_14todos_contract24contract_typescript_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract24contract_typescript_host");
#else
    boltffi_python_boltffi_function_14todos_contract24contract_typescript_host = (boltffi_python_boltffi_function_14todos_contract24contract_typescript_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract24contract_typescript_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract24contract_typescript_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract24contract_typescript_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28decode_create_todo_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28decode_create_todo_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28decode_create_todo_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host = (boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28decode_create_user_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host = (boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28decode_create_user_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28decode_create_user_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host = (boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract41decode_create_user_body_server_async_host");
#else
    boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host = (boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract41decode_create_user_body_server_async_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract41decode_create_user_body_server_async_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll");
#else
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete");
#else
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message");
#else
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel");
#else
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free");
#else
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free = (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host = (boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract35decode_create_user_body_server_host");
#else
    boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host = (boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract35decode_create_user_body_server_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract35decode_create_user_body_server_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract22decode_error_view_host = (boltffi_python_boltffi_function_14todos_contract22decode_error_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract22decode_error_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract22decode_error_view_host = (boltffi_python_boltffi_function_14todos_contract22decode_error_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract22decode_error_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract22decode_error_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract22decode_error_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host = (boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract26decode_todo_list_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host = (boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract26decode_todo_list_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract26decode_todo_list_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host = (boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract24decode_todo_urgency_host");
#else
    boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host = (boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract24decode_todo_urgency_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract24decode_todo_urgency_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host = (boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract21decode_todo_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host = (boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract21decode_todo_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract21decode_todo_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28decode_update_todo_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28decode_update_todo_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28decode_update_todo_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host = (boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract26decode_user_list_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host = (boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract26decode_user_list_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract26decode_user_list_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract21decode_user_view_host = (boltffi_python_boltffi_function_14todos_contract21decode_user_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract21decode_user_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract21decode_user_view_host = (boltffi_python_boltffi_function_14todos_contract21decode_user_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract21decode_user_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract21decode_user_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract21decode_user_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28encode_create_todo_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28encode_create_todo_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28encode_create_todo_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host = (boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28encode_create_user_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host = (boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28encode_create_user_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28encode_create_user_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host = (boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract35encode_create_user_body_server_host");
#else
    boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host = (boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract35encode_create_user_body_server_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract35encode_create_user_body_server_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract22encode_error_view_host = (boltffi_python_boltffi_function_14todos_contract22encode_error_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract22encode_error_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract22encode_error_view_host = (boltffi_python_boltffi_function_14todos_contract22encode_error_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract22encode_error_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract22encode_error_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract22encode_error_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host = (boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract26encode_todo_list_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host = (boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract26encode_todo_list_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract26encode_todo_list_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host = (boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract24encode_todo_urgency_host");
#else
    boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host = (boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract24encode_todo_urgency_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract24encode_todo_urgency_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host = (boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract21encode_todo_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host = (boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract21encode_todo_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract21encode_todo_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28encode_update_todo_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host = (boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28encode_update_todo_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28encode_update_todo_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host = (boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract26encode_user_list_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host = (boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract26encode_user_list_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract26encode_user_list_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract21encode_user_view_host = (boltffi_python_boltffi_function_14todos_contract21encode_user_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract21encode_user_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract21encode_user_view_host = (boltffi_python_boltffi_function_14todos_contract21encode_user_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract21encode_user_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract21encode_user_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract21encode_user_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency = (boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract21evaluate_todo_urgency");
#else
    boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency = (boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract21evaluate_todo_urgency");
#endif
    if (boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract21evaluate_todo_urgency");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract11format_path = (boltffi_python_boltffi_function_14todos_contract11format_path_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract11format_path");
#else
    boltffi_python_boltffi_function_14todos_contract11format_path = (boltffi_python_boltffi_function_14todos_contract11format_path_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract11format_path");
#endif
    if (boltffi_python_boltffi_function_14todos_contract11format_path == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract11format_path");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract8route_of = (boltffi_python_boltffi_function_14todos_contract8route_of_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract8route_of");
#else
    boltffi_python_boltffi_function_14todos_contract8route_of = (boltffi_python_boltffi_function_14todos_contract8route_of_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract8route_of");
#endif
    if (boltffi_python_boltffi_function_14todos_contract8route_of == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract8route_of");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract10route_with = (boltffi_python_boltffi_function_14todos_contract10route_with_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract10route_with");
#else
    boltffi_python_boltffi_function_14todos_contract10route_with = (boltffi_python_boltffi_function_14todos_contract10route_with_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract10route_with");
#endif
    if (boltffi_python_boltffi_function_14todos_contract10route_with == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract10route_with");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host = (boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract30validate_create_todo_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host = (boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract30validate_create_todo_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract30validate_create_todo_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host = (boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract30validate_create_user_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host = (boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract30validate_create_user_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract30validate_create_user_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host = (boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract43validate_create_user_body_server_async_host");
#else
    boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host = (boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract43validate_create_user_body_server_async_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract43validate_create_user_body_server_async_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll");
#else
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete");
#else
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message");
#else
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel");
#else
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free");
#else
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free = (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free_fn)dlsym(boltffi_python_library_handle, "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free");
#endif
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host = (boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract37validate_create_user_body_server_host");
#else
    boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host = (boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract37validate_create_user_body_server_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract37validate_create_user_body_server_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract24validate_error_view_host = (boltffi_python_boltffi_function_14todos_contract24validate_error_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract24validate_error_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract24validate_error_view_host = (boltffi_python_boltffi_function_14todos_contract24validate_error_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract24validate_error_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract24validate_error_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract24validate_error_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract19validate_todo_draft = (boltffi_python_boltffi_function_14todos_contract19validate_todo_draft_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract19validate_todo_draft");
#else
    boltffi_python_boltffi_function_14todos_contract19validate_todo_draft = (boltffi_python_boltffi_function_14todos_contract19validate_todo_draft_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract19validate_todo_draft");
#endif
    if (boltffi_python_boltffi_function_14todos_contract19validate_todo_draft == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract19validate_todo_draft");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host = (boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28validate_todo_list_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host = (boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28validate_todo_list_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28validate_todo_list_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host = (boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract26validate_todo_urgency_host");
#else
    boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host = (boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract26validate_todo_urgency_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract26validate_todo_urgency_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host = (boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract23validate_todo_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host = (boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract23validate_todo_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract23validate_todo_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host = (boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract30validate_update_todo_body_host");
#else
    boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host = (boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract30validate_update_todo_body_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract30validate_update_todo_body_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host = (boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract28validate_user_list_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host = (boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract28validate_user_list_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract28validate_user_list_view_host");
        return 0;
    }
#ifdef _WIN32
    boltffi_python_boltffi_function_14todos_contract23validate_user_view_host = (boltffi_python_boltffi_function_14todos_contract23validate_user_view_host_fn)GetProcAddress(boltffi_python_library_handle, "boltffi_function_14todos_contract23validate_user_view_host");
#else
    boltffi_python_boltffi_function_14todos_contract23validate_user_view_host = (boltffi_python_boltffi_function_14todos_contract23validate_user_view_host_fn)dlsym(boltffi_python_library_handle, "boltffi_function_14todos_contract23validate_user_view_host");
#endif
    if (boltffi_python_boltffi_function_14todos_contract23validate_user_view_host == NULL) {
        boltffi_python_unload_library();
        PyErr_SetString(PyExc_ImportError, "failed to resolve native symbol " "boltffi_function_14todos_contract23validate_user_view_host");
        return 0;
    }
    return 1;
}

static PyObject *boltffi_python_initialize_loader(PyObject *self, PyObject *library_path) {
    (void)self;
    if (boltffi_python_library_handle != NULL) {
        Py_RETURN_NONE;
    }
    if (!boltffi_python_load_library(library_path)) {
        return NULL;
    }
    if (!boltffi_python_bind_symbols()) {
        return NULL;
    }
    if (!boltffi_python_bind_host_state()) {
        return NULL;
    }
    Py_RETURN_NONE;
}

static void boltffi_python_free_module(void *module) {
    (void)module;
    boltffi_python_release_host_state();
    boltffi_python_unload_library();
}static FfiBuf_u8 boltffi_python_callback_error(void) {
    PyObject *exception_type = NULL;
    PyObject *exception = NULL;
    PyObject *traceback = NULL;
    PyErr_Fetch(&exception_type, &exception, &traceback);
    PyErr_NormalizeException(&exception_type, &exception, &traceback);
    PyObject *message = exception != NULL ? PyObject_Str(exception) : NULL;
    Py_ssize_t length = 0;
    const char *bytes = message != NULL ? PyUnicode_AsUTF8AndSize(message, &length) : NULL;
    FfiBuf_u8 error = boltffi_python_boltffi_callback_error((const uint8_t *)bytes, (uintptr_t)length);
    Py_XDECREF(message);
    Py_XDECREF(exception_type);
    Py_XDECREF(exception);
    Py_XDECREF(traceback);
    PyErr_Clear();
    return error;
}



static void boltffi_python_write_u16_le(uint8_t *buffer, uint16_t value) {
    buffer[0] = (uint8_t)(value & 0xffu);
    buffer[1] = (uint8_t)((value >> 8) & 0xffu);
}

static void boltffi_python_write_u32_le(uint8_t *buffer, uint32_t value) {
    buffer[0] = (uint8_t)(value & 0xffu);
    buffer[1] = (uint8_t)((value >> 8) & 0xffu);
    buffer[2] = (uint8_t)((value >> 16) & 0xffu);
    buffer[3] = (uint8_t)((value >> 24) & 0xffu);
}

static void boltffi_python_write_u64_le(uint8_t *buffer, uint64_t value) {
    buffer[0] = (uint8_t)(value & 0xffu);
    buffer[1] = (uint8_t)((value >> 8) & 0xffu);
    buffer[2] = (uint8_t)((value >> 16) & 0xffu);
    buffer[3] = (uint8_t)((value >> 24) & 0xffu);
    buffer[4] = (uint8_t)((value >> 32) & 0xffu);
    buffer[5] = (uint8_t)((value >> 40) & 0xffu);
    buffer[6] = (uint8_t)((value >> 48) & 0xffu);
    buffer[7] = (uint8_t)((value >> 56) & 0xffu);
}

static int boltffi_python_wire_fixed(const uint8_t *payload, Py_ssize_t payload_len, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = PyBytes_FromStringAndSize((const char *)payload, payload_len);
    if (wire == NULL) {
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)payload_len;
    return 1;
}

static int boltffi_python_wire_payload(const uint8_t *payload, Py_ssize_t payload_len, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    if (payload_len < 0 || (uint64_t)payload_len > UINT32_MAX || payload_len > PY_SSIZE_T_MAX - 4) {
        PyErr_SetString(PyExc_OverflowError, "payload is too large");
        return 0;
    }
    Py_ssize_t wire_len = payload_len + 4;
    PyObject *wire = PyBytes_FromStringAndSize(NULL, wire_len);
    if (wire == NULL) {
        return 0;
    }
    uint8_t *bytes = (uint8_t *)PyBytes_AS_STRING(wire);
    boltffi_python_write_u32_le(bytes, (uint32_t)payload_len);
    if (payload_len > 0) {
        memcpy(bytes + 4, payload, (size_t)payload_len);
    }
    *out_wire = wire;
    *out_ptr = bytes;
    *out_len = (uintptr_t)wire_len;
    return 1;
}


static int boltffi_python_wire_string(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    Py_ssize_t len = 0;
    const char *utf8 = PyUnicode_AsUTF8AndSize(value, &len);
    if (utf8 == NULL) {
        return 0;
    }
    return boltffi_python_wire_payload((const uint8_t *)utf8, len, out_wire, out_ptr, out_len);
}


static int boltffi_python_wire_bytes(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    Py_buffer view;
    if (PyObject_GetBuffer(value, &view, PyBUF_CONTIG_RO) < 0) {
        return 0;
    }
    int ok = boltffi_python_wire_payload((const uint8_t *)view.buf, view.len, out_wire, out_ptr, out_len);
    PyBuffer_Release(&view);
    return ok;
}


static int boltffi_python_wire_raw(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    Py_buffer view;
    if (PyObject_GetBuffer(value, &view, PyBUF_CONTIG_RO) < 0) {
        return 0;
    }
    int ok = boltffi_python_wire_fixed((const uint8_t *)view.buf, view.len, out_wire, out_ptr, out_len);
    PyBuffer_Release(&view);
    return ok;
}


static PyObject *boltffi_python_wire_codecs = NULL;

static int boltffi_python_validate_codec_bytes(const uint8_t *ptr, uintptr_t len) {
    if (ptr == NULL && len != 0) {
        PyErr_SetString(PyExc_RuntimeError, "native callback argument contains an invalid buffer");
        return 0;
    }
    if (len > PY_SSIZE_T_MAX) {
        PyErr_SetString(PyExc_OverflowError, "native callback argument is too large");
        return 0;
    }
    return 1;
}

static PyObject *boltffi_python_register_wire_codec(PyObject *self, PyObject *args) {
    const char *key = NULL;
    PyObject *callable = NULL;
    (void)self;
    if (!PyArg_ParseTuple(args, "sO", &key, &callable)) {
        return NULL;
    }
    if (!PyCallable_Check(callable)) {
        PyErr_SetString(PyExc_TypeError, "wire codec must be callable");
        return NULL;
    }
    if (boltffi_python_wire_codecs == NULL) {
        boltffi_python_wire_codecs = PyDict_New();
        if (boltffi_python_wire_codecs == NULL) {
            return NULL;
        }
    }
    if (PyDict_SetItemString(boltffi_python_wire_codecs, key, callable) < 0) {
        return NULL;
    }
    Py_RETURN_NONE;
}

static PyObject *boltffi_python_wire_codec(const char *key) {
    PyObject *callable = NULL;
    if (boltffi_python_wire_codecs == NULL) {
        PyErr_SetString(PyExc_RuntimeError, "wire codec registry is not initialized");
        return NULL;
    }
    callable = PyDict_GetItemString(boltffi_python_wire_codecs, key);
    if (callable == NULL) {
        PyErr_Format(PyExc_RuntimeError, "wire codec %s is not registered", key);
        return NULL;
    }
    return callable;
}

static PyObject *boltffi_python_decode_wire_codec(const char *key, const uint8_t *ptr, uintptr_t len) {
    PyObject *callable = NULL;
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_codec_bytes(ptr, len)) {
        return NULL;
    }
    callable = boltffi_python_wire_codec(key);
    if (callable == NULL) {
        return NULL;
    }
    wire = PyBytes_FromStringAndSize((const char *)ptr, (Py_ssize_t)len);
    if (wire == NULL) {
        return NULL;
    }
    result = PyObject_CallOneArg(callable, wire);
    Py_DECREF(wire);
    return result;
}

static int boltffi_python_encode_wire_codec(const char *key, PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *callable = boltffi_python_wire_codec(key);
    PyObject *wire = NULL;
    if (callable == NULL) {
        return 0;
    }
    wire = PyObject_CallOneArg(callable, value);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "wire codec must return bytes");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}


static PyObject *boltffi_python_decode_read_89cd31291d2aefa4(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_89cd31291d2aefa4", ptr, len);
}

static PyObject *boltffi_python_decode_read_4935a24d451f6a8e(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_4935a24d451f6a8e", ptr, len);
}

static PyObject *boltffi_python_decode_read_59402d300c29d9aa(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_59402d300c29d9aa", ptr, len);
}

static PyObject *boltffi_python_decode_read_749d25f90ca5ba82(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_749d25f90ca5ba82", ptr, len);
}

static PyObject *boltffi_python_decode_read_1497d20162db7713(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_1497d20162db7713", ptr, len);
}

static PyObject *boltffi_python_decode_read_34a7cde8603a4160(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_34a7cde8603a4160", ptr, len);
}

static PyObject *boltffi_python_decode_read_146d324414895b9b(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_146d324414895b9b", ptr, len);
}

static PyObject *boltffi_python_decode_read_347d2e2b11e825e8(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_347d2e2b11e825e8", ptr, len);
}

static PyObject *boltffi_python_decode_read_d477da33681de279(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_d477da33681de279", ptr, len);
}

static PyObject *boltffi_python_decode_read_f45d365d172a914e(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_f45d365d172a914e", ptr, len);
}

static PyObject *boltffi_python_decode_read_9457e2656d604ddf(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_9457e2656d604ddf", ptr, len);
}

static PyObject *boltffi_python_decode_read_b467de4c6abf182c(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_b467de4c6abf182c", ptr, len);
}

static PyObject *boltffi_python_decode_read_0de21504f16dc720(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_0de21504f16dc720", ptr, len);
}

static PyObject *boltffi_python_decode_read_7472863bbe539f0a(const uint8_t *ptr, uintptr_t len) {
    return boltffi_python_decode_wire_codec("read_7472863bbe539f0a", ptr, len);
}


static int boltffi_python_encode_write_0ca7b2c561df87ce(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_0ca7b2c561df87ce", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_af047352c661dda4(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_af047352c661dda4", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_30a09154c506c328(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_30a09154c506c328", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_d09b3d5d1b3c7fb9(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_d09b3d5d1b3c7fb9", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_7095e96571723c4a(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_7095e96571723c4a", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_d0c5dd1a698e9b31(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_d0c5dd1a698e9b31", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_70c08922bfc457c2(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_70c08922bfc457c2", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_10bb352b15fa1453(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_10bb352b15fa1453", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_b0b5e1336c2fd0e4(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_b0b5e1336c2fd0e4", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_50b08d3bc2658d75(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_50b08d3bc2658d75", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_f0ab3944189b4a06(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_f0ab3944189b4a06", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_ee227212efa340c3(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_ee227212efa340c3", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_7be14cea86527e09(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_7be14cea86527e09", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_fe8e44f698e0c3ae(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_fe8e44f698e0c3ae", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_65b04df6a6f005f7(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_65b04df6a6f005f7", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_4a8602185af9f863(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_4a8602185af9f863", value, out_wire, out_ptr, out_len);
}

static int boltffi_python_encode_write_b3e52993cc420f2e(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    return boltffi_python_encode_wire_codec("write_b3e52993cc420f2e", value, out_wire, out_ptr, out_len);
}



static uint16_t boltffi_python_read_u16_le(const uint8_t *buffer) {
    return ((uint16_t)buffer[0])
        | ((uint16_t)buffer[1] << 8);
}

static uint32_t boltffi_python_read_u32_le(const uint8_t *buffer) {
    return ((uint32_t)buffer[0])
        | ((uint32_t)buffer[1] << 8)
        | ((uint32_t)buffer[2] << 16)
        | ((uint32_t)buffer[3] << 24);
}

static uint64_t boltffi_python_read_u64_le(const uint8_t *buffer) {
    return ((uint64_t)buffer[0])
        | ((uint64_t)buffer[1] << 8)
        | ((uint64_t)buffer[2] << 16)
        | ((uint64_t)buffer[3] << 24)
        | ((uint64_t)buffer[4] << 32)
        | ((uint64_t)buffer[5] << 40)
        | ((uint64_t)buffer[6] << 48)
        | ((uint64_t)buffer[7] << 56);
}

typedef struct {
    const uint8_t *ptr;
    uintptr_t len;
    uintptr_t offset;
} boltffi_python_wire_reader;

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
    uintptr_t offset;
} boltffi_python_wire_writer;

static int boltffi_python_wire_add(uintptr_t *size, uintptr_t amount) {
    if (amount > (uintptr_t)PY_SSIZE_T_MAX - *size) {
        PyErr_SetString(PyExc_OverflowError, "wire payload is too large");
        return 0;
    }
    *size += amount;
    return 1;
}

static int boltffi_python_wire_reader_read(boltffi_python_wire_reader *reader, uintptr_t count, const uint8_t **out) {
    if (count > reader->len - reader->offset) {
        PyErr_SetString(PyExc_ValueError, "truncated BoltFFI wire bytes");
        return 0;
    }
    *out = reader->ptr + reader->offset;
    reader->offset += count;
    return 1;
}

static int boltffi_python_wire_reader_u8(boltffi_python_wire_reader *reader, uint8_t *out) {
    const uint8_t *bytes = NULL;
    if (!boltffi_python_wire_reader_read(reader, 1, &bytes)) {
        return 0;
    }
    *out = bytes[0];
    return 1;
}

static int boltffi_python_wire_reader_u16(boltffi_python_wire_reader *reader, uint16_t *out) {
    const uint8_t *bytes = NULL;
    if (!boltffi_python_wire_reader_read(reader, 2, &bytes)) {
        return 0;
    }
    *out = boltffi_python_read_u16_le(bytes);
    return 1;
}

static int boltffi_python_wire_reader_u32(boltffi_python_wire_reader *reader, uint32_t *out) {
    const uint8_t *bytes = NULL;
    if (!boltffi_python_wire_reader_read(reader, 4, &bytes)) {
        return 0;
    }
    *out = boltffi_python_read_u32_le(bytes);
    return 1;
}

static int boltffi_python_wire_reader_u64(boltffi_python_wire_reader *reader, uint64_t *out) {
    const uint8_t *bytes = NULL;
    if (!boltffi_python_wire_reader_read(reader, 8, &bytes)) {
        return 0;
    }
    *out = boltffi_python_read_u64_le(bytes);
    return 1;
}

static int boltffi_python_wire_writer_write(boltffi_python_wire_writer *writer, const uint8_t *payload, uintptr_t len) {
    if (len > writer->len - writer->offset) {
        PyErr_SetString(PyExc_RuntimeError, "wire writer overflow");
        return 0;
    }
    if (len != 0) {
        memcpy(writer->ptr + writer->offset, payload, (size_t)len);
    }
    writer->offset += len;
    return 1;
}

static int boltffi_python_wire_writer_u8(boltffi_python_wire_writer *writer, uint8_t value) {
    return boltffi_python_wire_writer_write(writer, &value, 1);
}

static int boltffi_python_wire_writer_u16(boltffi_python_wire_writer *writer, uint16_t value) {
    uint8_t bytes[2];
    boltffi_python_write_u16_le(bytes, value);
    return boltffi_python_wire_writer_write(writer, bytes, 2);
}

static int boltffi_python_wire_writer_u32(boltffi_python_wire_writer *writer, uint32_t value) {
    uint8_t bytes[4];
    boltffi_python_write_u32_le(bytes, value);
    return boltffi_python_wire_writer_write(writer, bytes, 4);
}

static int boltffi_python_wire_writer_u64(boltffi_python_wire_writer *writer, uint64_t value) {
    uint8_t bytes[8];
    boltffi_python_write_u64_le(bytes, value);
    return boltffi_python_wire_writer_write(writer, bytes, 8);
}

static int boltffi_python_validate_owned_memory(FfiBuf_u8 buffer) {
    if (buffer.ptr == NULL && buffer.len != 0) {
        PyErr_SetString(PyExc_RuntimeError, "native function returned invalid buffer");
        return 0;
    }
    if (buffer.len > PY_SSIZE_T_MAX) {
        PyErr_SetString(PyExc_OverflowError, "native buffer is too large");
        return 0;
    }
    return 1;
}

static int boltffi_python_validate_owned_buffer(FfiBuf_u8 buffer) {
    if (!boltffi_python_validate_owned_memory(buffer)) {
        return 0;
    }
    if (buffer.len < 4) {
        PyErr_SetString(PyExc_RuntimeError, "native function returned truncated wire buffer");
        return 0;
    }
    return 1;
}

static int boltffi_python_validate_owned_fixed_buffer(FfiBuf_u8 buffer, uintptr_t expected_len) {
    if (!boltffi_python_validate_owned_memory(buffer)) {
        return 0;
    }
    if (buffer.len != expected_len) {
        PyErr_SetString(PyExc_RuntimeError, "native function returned wrong fixed wire size");
        return 0;
    }
    return 1;
}

static void boltffi_python_release_owned_buffer(FfiBuf_u8 buffer) {
    boltffi_python_boltffi_free_buf(buffer);
}


typedef struct {
    void (*free)(uint64_t);
    uint64_t (*clone)(uint64_t);
} boltffi_python_callback_vtable_header;

static void boltffi_python_release_callback_handle_value(BoltFFICallbackHandle handle) {
    const boltffi_python_callback_vtable_header *vtable = (const boltffi_python_callback_vtable_header *)handle.vtable;
    if (vtable != NULL && vtable->free != NULL) {
        vtable->free(handle.handle);
    }
}

static void boltffi_python_release_callback_capsule(PyObject *capsule) {
    BoltFFICallbackHandle *handle = PyCapsule_GetPointer(capsule, "boltffi.callback");
    if (handle == NULL) {
        PyErr_Clear();
        return;
    }
    boltffi_python_release_callback_handle_value(*handle);
    PyMem_Free(handle);
}

static PyObject *boltffi_python_box_callback_handle(BoltFFICallbackHandle handle) {
    BoltFFICallbackHandle *stored = PyMem_Malloc(sizeof(BoltFFICallbackHandle));
    PyObject *capsule = NULL;
    if (stored == NULL) {
        boltffi_python_release_callback_handle_value(handle);
        return PyErr_NoMemory();
    }
    *stored = handle;
    capsule = PyCapsule_New(stored, "boltffi.callback", boltffi_python_release_callback_capsule);
    if (capsule == NULL) {
        boltffi_python_release_callback_handle_value(*stored);
        PyMem_Free(stored);
    }
    return capsule;
}


static PyObject *boltffi_python_decode_owned_utf8(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_buffer(buffer)) {
        goto done;
    }
    uint32_t len = boltffi_python_read_u32_le(buffer.ptr);
    if ((uintptr_t)len > buffer.len - 4) {
        PyErr_SetString(PyExc_RuntimeError, "native function returned truncated string buffer");
        goto done;
    }
    if (len > (uint32_t)PY_SSIZE_T_MAX) {
        PyErr_SetString(PyExc_OverflowError, "native string is too large");
        goto done;
    }
    result = PyUnicode_FromStringAndSize((const char *)(buffer.ptr + 4), (Py_ssize_t)len);
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_decode_owned_bytes(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_buffer(buffer)) {
        goto done;
    }
    uint32_t len = boltffi_python_read_u32_le(buffer.ptr);
    if ((uintptr_t)len > buffer.len - 4) {
        PyErr_SetString(PyExc_RuntimeError, "native function returned truncated bytes buffer");
        goto done;
    }
    if (len > (uint32_t)PY_SSIZE_T_MAX) {
        PyErr_SetString(PyExc_OverflowError, "native bytes are too large");
        goto done;
    }
    result = PyBytes_FromStringAndSize((const char *)(buffer.ptr + 4), (Py_ssize_t)len);
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_decode_owned_raw_wire(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    result = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_box_future_handle(RustFutureHandle handle) {
    if (handle == NULL) {
        PyErr_SetString(PyExc_RuntimeError, "native future handle is null");
        return NULL;
    }
    return PyLong_FromVoidPtr((void *)handle);
}

static int boltffi_python_parse_future_handle(PyObject *value, RustFutureHandle *out) {
    void *handle = PyLong_AsVoidPtr(value);
    if (handle == NULL && PyErr_Occurred()) {
        return 0;
    }
    if (handle == NULL) {
        PyErr_SetString(PyExc_RuntimeError, "native future handle is null");
        return 0;
    }
    *out = (RustFutureHandle)handle;
    return 1;
}

static void boltffi_python_future_wake(uint64_t callback_data, int8_t poll_result) {
    PyGILState_STATE gil = PyGILState_Ensure();
    PyObject *state = (PyObject *)(uintptr_t)callback_data;
    PyObject *loop = PyTuple_GET_ITEM(state, 0);
    PyObject *future = PyTuple_GET_ITEM(state, 1);
    PyObject *set_result = PyObject_GetAttrString(future, "set_result");
    PyObject *result = PyLong_FromLong((long)poll_result);
    PyObject *scheduled = NULL;
    if (set_result != NULL && result != NULL) {
        scheduled = PyObject_CallMethod(loop, "call_soon_threadsafe", "OO", set_result, result);
    }
    if (scheduled == NULL) {
        PyErr_WriteUnraisable(state);
    }
    Py_XDECREF(scheduled);
    Py_XDECREF(result);
    Py_XDECREF(set_result);
    Py_DECREF(state);
    PyGILState_Release(gil);
}

static int boltffi_python_check_future_status(
    FfiStatus status,
    RustFutureHandle handle,
    FfiBuf_u8 (*panic_message)(RustFutureHandle)
) {
    PyObject *message = NULL;
    if (status.code == 0) {
        return 1;
    }
    if (status.code == 100 && panic_message != NULL) {
        message = boltffi_python_decode_owned_utf8(panic_message(handle));
        if (message != NULL) {
            PyErr_SetObject(PyExc_RuntimeError, message);
            Py_DECREF(message);
            return 0;
        }
        PyErr_Clear();
    }
    PyErr_Format(PyExc_RuntimeError, "native future failed with status %d", status.code);
    return 0;
}


static int boltffi_python_validate_registered_type_object(PyObject *type_object, const char *type_name) {
    if (!PyType_Check(type_object)) {
        PyErr_Format(PyExc_TypeError, "expected type for %s", type_name);
        return 0;
    }
    return 1;
}

static int boltffi_python_store_registered_type(PyObject **type_slot, PyObject *type_object, const char *type_name) {
    if (!boltffi_python_validate_registered_type_object(type_object, type_name)) {
        return 0;
    }
    Py_INCREF(type_object);
    Py_XDECREF(*type_slot);
    *type_slot = type_object;
    return 1;
}

static int boltffi_python_expect_registered_type(PyObject *type_object, const char *type_name) {
    if (type_object != NULL) {
        return 1;
    }
    PyErr_Format(PyExc_ImportError, "native type %s is not registered", type_name);
    return 0;
}

static int boltffi_python_expect_type_instance(PyObject *value, PyObject *type_object, const char *type_name) {
    int is_instance = 0;
    if (!boltffi_python_expect_registered_type(type_object, type_name)) {
        return 0;
    }
    is_instance = PyObject_IsInstance(value, type_object);
    if (is_instance < 0) {
        return 0;
    }
    if (is_instance == 0) {
        PyErr_Format(PyExc_TypeError, "expected %s", type_name);
        return 0;
    }
    return 1;
}

static PyObject *boltffi_python_get_record_field(PyObject *value, const char *record_name, const char *field_name) {
    PyObject *field_value = PyObject_GetAttrString(value, field_name);
    if (field_value == NULL && PyErr_ExceptionMatches(PyExc_AttributeError)) {
        PyErr_Clear();
        PyErr_Format(PyExc_TypeError, "%s is missing field %s", record_name, field_name);
    }
    return field_value;
}

static PyObject *boltffi_python_box_registered_record(PyObject *type_object, PyObject *constructor_args, const char *record_name) {
    PyObject *record_value = NULL;
    if (constructor_args == NULL) {
        return NULL;
    }
    if (!boltffi_python_expect_registered_type(type_object, record_name)) {
        Py_DECREF(constructor_args);
        return NULL;
    }
    record_value = PyObject_CallObject(type_object, constructor_args);
    Py_DECREF(constructor_args);
    return record_value;
}


typedef PyObject *(*boltffi_python_load_c_style_enum_member_fn)(PyObject *, Py_ssize_t);

typedef struct boltffi_python_c_style_enum_registration {
    PyObject *type_object;
    Py_ssize_t member_count;
    PyObject **members_by_wire_tag;
} boltffi_python_c_style_enum_registration;

static void boltffi_python_release_registered_enum_members(PyObject **members_by_wire_tag, Py_ssize_t member_count) {
    Py_ssize_t member_index = 0;
    for (member_index = 0; member_index < member_count; member_index += 1) {
        Py_XDECREF(members_by_wire_tag[member_index]);
        members_by_wire_tag[member_index] = NULL;
    }
}

static void boltffi_python_clear_c_style_enum_registration(
    boltffi_python_c_style_enum_registration *registration
) {
    Py_XDECREF(registration->type_object);
    registration->type_object = NULL;
    boltffi_python_release_registered_enum_members(
        registration->members_by_wire_tag,
        registration->member_count
    );
}

static PyObject *boltffi_python_load_c_style_enum_member(
    PyObject *type_object,
    const char *enum_name,
    const char *member_name,
    PyObject *native_value
) {
    PyObject *named_member = NULL;
    PyObject *resolved_member = NULL;
    if (native_value == NULL) {
        return NULL;
    }
    named_member = PyObject_GetAttrString(type_object, member_name);
    if (named_member == NULL) {
        return NULL;
    }
    resolved_member = PyObject_CallOneArg(type_object, native_value);
    if (resolved_member == NULL) {
        Py_DECREF(named_member);
        return NULL;
    }
    if (named_member != resolved_member) {
        PyErr_Format(PyExc_ValueError, "native enum %s member %s has the wrong value", enum_name, member_name);
        Py_DECREF(named_member);
        Py_DECREF(resolved_member);
        return NULL;
    }
    Py_DECREF(resolved_member);
    return named_member;
}

static int boltffi_python_store_c_style_enum_registration(
    boltffi_python_c_style_enum_registration *registration,
    PyObject *type_object,
    const char *enum_name,
    boltffi_python_load_c_style_enum_member_fn load_member
) {
    PyObject **loaded_members = NULL;
    Py_ssize_t member_index = 0;
    if (!boltffi_python_validate_registered_type_object(type_object, enum_name)) {
        return 0;
    }
    loaded_members = PyMem_Calloc((size_t)registration->member_count, sizeof(PyObject *));
    if (loaded_members == NULL) {
        PyErr_NoMemory();
        return 0;
    }
    for (member_index = 0; member_index < registration->member_count; member_index += 1) {
        loaded_members[member_index] = load_member(type_object, member_index);
        if (loaded_members[member_index] == NULL) {
            boltffi_python_release_registered_enum_members(loaded_members, registration->member_count);
            PyMem_Free(loaded_members);
            return 0;
        }
    }
    boltffi_python_clear_c_style_enum_registration(registration);
    if (!boltffi_python_store_registered_type(&registration->type_object, type_object, enum_name)) {
        boltffi_python_release_registered_enum_members(loaded_members, registration->member_count);
        PyMem_Free(loaded_members);
        return 0;
    }
    for (member_index = 0; member_index < registration->member_count; member_index += 1) {
        registration->members_by_wire_tag[member_index] = loaded_members[member_index];
    }
    PyMem_Free(loaded_members);
    return 1;
}

static int boltffi_python_expect_enum_instance(
    PyObject *value,
    const boltffi_python_c_style_enum_registration *registration,
    const char *enum_name
) {
    return boltffi_python_expect_type_instance(value, registration->type_object, enum_name);
}

static PyObject *boltffi_python_box_registered_enum_member(
    const boltffi_python_c_style_enum_registration *registration,
    Py_ssize_t member_index,
    const char *enum_name
) {
    PyObject *member = NULL;
    if (!boltffi_python_expect_registered_type(registration->type_object, enum_name)) {
        return NULL;
    }
    if (member_index < 0 || member_index >= registration->member_count) {
        PyErr_SetString(PyExc_RuntimeError, "native enum member index is invalid");
        return NULL;
    }
    if (registration->members_by_wire_tag[member_index] == NULL) {
        PyErr_Format(PyExc_ImportError, "native enum %s member cache is not initialized", enum_name);
        return NULL;
    }
    member = registration->members_by_wire_tag[member_index];
    Py_INCREF(member);
    return member;
}



static int boltffi_python_parse_bool(PyObject *value, bool *out) {
    if (!PyBool_Check(value)) {
        PyErr_SetString(PyExc_TypeError, "expected bool");
        return 0;
    }
    *out = value == Py_True;
    return 1;
}

static PyObject *boltffi_python_box_bool(bool value) {
    return PyBool_FromLong(value ? 1 : 0);
}

















static int boltffi_python_parse_u8(PyObject *value, uint8_t *out) {
    unsigned long long parsed = PyLong_AsUnsignedLongLong(value);
    if (parsed == (unsigned long long)-1 && PyErr_Occurred()) {
        return 0;
    }
    if (parsed > UINT8_MAX) {
        PyErr_SetString(PyExc_OverflowError, "expected u8");
        return 0;
    }
    *out = (uint8_t)parsed;
    return 1;
}

static PyObject *boltffi_python_box_u8(uint8_t value) {
    return PyLong_FromUnsignedLong((unsigned long)value);
}


















static int boltffi_python_parse_i32(PyObject *value, int32_t *out) {
    long long parsed = PyLong_AsLongLong(value);
    if (parsed == -1 && PyErr_Occurred()) {
        return 0;
    }
    if (parsed < INT32_MIN || parsed > INT32_MAX) {
        PyErr_SetString(PyExc_OverflowError, "expected i32");
        return 0;
    }
    *out = (int32_t)parsed;
    return 1;
}

static PyObject *boltffi_python_box_i32(int32_t value) {
    return PyLong_FromLong((long)value);
}

















static int boltffi_python_parse_i64(PyObject *value, int64_t *out) {
    long long parsed = PyLong_AsLongLong(value);
    if (parsed == -1 && PyErr_Occurred()) {
        return 0;
    }
    *out = (int64_t)parsed;
    return 1;
}

static PyObject *boltffi_python_box_i64(int64_t value) {
    return PyLong_FromLongLong((long long)value);
}











static PyObject *boltffi_python_create_todo_body_type = NULL;

static PyObject *boltffi_python_wrapper_register_create_todo_body(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_create_todo_body() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_create_todo_body_type, args[0], "CreateTodoBody")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_create_todo_body(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_create_todo_body_type, "CreateTodoBody")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "CreateTodoBody._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "CreateTodoBody wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_create_todo_body(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_create_todo_body_type, "CreateTodoBody")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_create_todo_body_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_create_user_body_type = NULL;

static PyObject *boltffi_python_wrapper_register_create_user_body(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_create_user_body() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_create_user_body_type, args[0], "CreateUserBody")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_create_user_body(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    uint8_t *bytes = NULL;
    uintptr_t wire_len = 0;
    boltffi_python_wire_writer writer = {0};
    int ok = 0;
    PyObject *email_value = NULL;
    PyObject *display_name_value = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_create_user_body_type, "CreateUserBody")) {
        goto done;
    }
    email_value = boltffi_python_get_record_field(value, "CreateUserBody", "email");
    if (email_value == NULL) {
        goto done;
    }
    display_name_value = boltffi_python_get_record_field(value, "CreateUserBody", "display_name");
    if (display_name_value == NULL) {
        goto done;
    }
    {
        PyObject *field_value = email_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = display_name_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    wire = PyBytes_FromStringAndSize(NULL, (Py_ssize_t)wire_len);
    if (wire == NULL) {
        goto done;
    }
    bytes = (uint8_t *)PyBytes_AS_STRING(wire);
    writer.ptr = bytes;
    writer.len = wire_len;
    writer.offset = 0;
    {
        PyObject *field_value = email_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = display_name_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    if (writer.offset != writer.len) {
        PyErr_SetString(PyExc_RuntimeError, "wire writer produced wrong byte count");
        goto done;
    }
    *out_wire = wire;
    *out_ptr = bytes;
    *out_len = wire_len;
    wire = NULL;
    ok = 1;
done:
    Py_XDECREF(wire);
    Py_XDECREF(email_value);
    Py_XDECREF(display_name_value);
    return ok;
}

static PyObject *boltffi_python_decode_owned_create_user_body_read(boltffi_python_wire_reader *reader) {
    PyObject *result = NULL;
    PyObject *values[2] = {0};
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[0] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[0] == NULL) {
            goto done;
        }
    }
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[1] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[1] == NULL) {
            goto done;
        }
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_create_user_body_type, "CreateUserBody")) {
        goto done;
    }
    result = PyObject_Vectorcall(boltffi_python_create_user_body_type, values, 2, NULL);
done:
    Py_XDECREF(values[0]);
    Py_XDECREF(values[1]);
    return result;
}

static PyObject *boltffi_python_decode_owned_create_user_body(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    boltffi_python_wire_reader reader = {0};
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    reader.ptr = buffer.ptr;
    reader.len = buffer.len;
    reader.offset = 0;
    result = boltffi_python_decode_owned_create_user_body_read(&reader);
    if (result != NULL && reader.offset != reader.len) {
        Py_CLEAR(result);
        PyErr_SetString(PyExc_ValueError, "trailing BoltFFI wire bytes");
    }
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_error_view_type = NULL;

static PyObject *boltffi_python_wrapper_register_error_view(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_error_view() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_error_view_type, args[0], "ErrorView")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_error_view(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    uint8_t *bytes = NULL;
    uintptr_t wire_len = 0;
    boltffi_python_wire_writer writer = {0};
    int ok = 0;
    PyObject *code_value = NULL;
    PyObject *reason_value = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_error_view_type, "ErrorView")) {
        goto done;
    }
    code_value = boltffi_python_get_record_field(value, "ErrorView", "code");
    if (code_value == NULL) {
        goto done;
    }
    reason_value = boltffi_python_get_record_field(value, "ErrorView", "reason");
    if (reason_value == NULL) {
        goto done;
    }
    {
        PyObject *field_value = code_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = reason_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    wire = PyBytes_FromStringAndSize(NULL, (Py_ssize_t)wire_len);
    if (wire == NULL) {
        goto done;
    }
    bytes = (uint8_t *)PyBytes_AS_STRING(wire);
    writer.ptr = bytes;
    writer.len = wire_len;
    writer.offset = 0;
    {
        PyObject *field_value = code_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = reason_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    if (writer.offset != writer.len) {
        PyErr_SetString(PyExc_RuntimeError, "wire writer produced wrong byte count");
        goto done;
    }
    *out_wire = wire;
    *out_ptr = bytes;
    *out_len = wire_len;
    wire = NULL;
    ok = 1;
done:
    Py_XDECREF(wire);
    Py_XDECREF(code_value);
    Py_XDECREF(reason_value);
    return ok;
}

static PyObject *boltffi_python_decode_owned_error_view_read(boltffi_python_wire_reader *reader) {
    PyObject *result = NULL;
    PyObject *values[2] = {0};
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[0] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[0] == NULL) {
            goto done;
        }
    }
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[1] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[1] == NULL) {
            goto done;
        }
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_error_view_type, "ErrorView")) {
        goto done;
    }
    result = PyObject_Vectorcall(boltffi_python_error_view_type, values, 2, NULL);
done:
    Py_XDECREF(values[0]);
    Py_XDECREF(values[1]);
    return result;
}

static PyObject *boltffi_python_decode_owned_error_view(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    boltffi_python_wire_reader reader = {0};
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    reader.ptr = buffer.ptr;
    reader.len = buffer.len;
    reader.offset = 0;
    result = boltffi_python_decode_owned_error_view_read(&reader);
    if (result != NULL && reader.offset != reader.len) {
        Py_CLEAR(result);
        PyErr_SetString(PyExc_ValueError, "trailing BoltFFI wire bytes");
    }
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_pactum_command_spec_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_command_spec(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_command_spec() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_command_spec_type, args[0], "PactumCommandSpec")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_pactum_command_spec(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_command_spec_type, "PactumCommandSpec")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "PactumCommandSpec._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "PactumCommandSpec wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_pactum_command_spec(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_command_spec_type, "PactumCommandSpec")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_pactum_command_spec_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_pactum_field_schema_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_field_schema(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_field_schema() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_field_schema_type, args[0], "PactumFieldSchema")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_pactum_field_schema(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_field_schema_type, "PactumFieldSchema")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "PactumFieldSchema._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "PactumFieldSchema wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_pactum_field_schema(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_field_schema_type, "PactumFieldSchema")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_pactum_field_schema_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_pactum_invariant_spec_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_invariant_spec(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_invariant_spec() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_invariant_spec_type, args[0], "PactumInvariantSpec")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_pactum_invariant_spec(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_invariant_spec_type, "PactumInvariantSpec")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "PactumInvariantSpec._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "PactumInvariantSpec wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_pactum_invariant_spec(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_invariant_spec_type, "PactumInvariantSpec")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_pactum_invariant_spec_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_pactum_issue_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_issue(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_issue() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_issue_type, args[0], "PactumIssue")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_pactum_issue(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    uint8_t *bytes = NULL;
    uintptr_t wire_len = 0;
    boltffi_python_wire_writer writer = {0};
    int ok = 0;
    PyObject *field_value = NULL;
    PyObject *code_value = NULL;
    PyObject *reason_value = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_issue_type, "PactumIssue")) {
        goto done;
    }
    field_value = boltffi_python_get_record_field(value, "PactumIssue", "field");
    if (field_value == NULL) {
        goto done;
    }
    code_value = boltffi_python_get_record_field(value, "PactumIssue", "code");
    if (code_value == NULL) {
        goto done;
    }
    reason_value = boltffi_python_get_record_field(value, "PactumIssue", "reason");
    if (reason_value == NULL) {
        goto done;
    }
    {
        PyObject *field_value = field_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = code_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = reason_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    wire = PyBytes_FromStringAndSize(NULL, (Py_ssize_t)wire_len);
    if (wire == NULL) {
        goto done;
    }
    bytes = (uint8_t *)PyBytes_AS_STRING(wire);
    writer.ptr = bytes;
    writer.len = wire_len;
    writer.offset = 0;
    {
        PyObject *field_value = field_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = code_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = reason_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    if (writer.offset != writer.len) {
        PyErr_SetString(PyExc_RuntimeError, "wire writer produced wrong byte count");
        goto done;
    }
    *out_wire = wire;
    *out_ptr = bytes;
    *out_len = wire_len;
    wire = NULL;
    ok = 1;
done:
    Py_XDECREF(wire);
    Py_XDECREF(field_value);
    Py_XDECREF(code_value);
    Py_XDECREF(reason_value);
    return ok;
}

static PyObject *boltffi_python_decode_owned_pactum_issue_read(boltffi_python_wire_reader *reader) {
    PyObject *result = NULL;
    PyObject *values[3] = {0};
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[0] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[0] == NULL) {
            goto done;
        }
    }
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[1] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[1] == NULL) {
            goto done;
        }
    }
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[2] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[2] == NULL) {
            goto done;
        }
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_issue_type, "PactumIssue")) {
        goto done;
    }
    result = PyObject_Vectorcall(boltffi_python_pactum_issue_type, values, 3, NULL);
done:
    Py_XDECREF(values[0]);
    Py_XDECREF(values[1]);
    Py_XDECREF(values[2]);
    return result;
}

static PyObject *boltffi_python_decode_owned_pactum_issue(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    boltffi_python_wire_reader reader = {0};
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    reader.ptr = buffer.ptr;
    reader.len = buffer.len;
    reader.offset = 0;
    result = boltffi_python_decode_owned_pactum_issue_read(&reader);
    if (result != NULL && reader.offset != reader.len) {
        Py_CLEAR(result);
        PyErr_SetString(PyExc_ValueError, "trailing BoltFFI wire bytes");
    }
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_pactum_operation_spec_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_operation_spec(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_operation_spec() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_operation_spec_type, args[0], "PactumOperationSpec")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_pactum_operation_spec(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_operation_spec_type, "PactumOperationSpec")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "PactumOperationSpec._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "PactumOperationSpec wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_pactum_operation_spec(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_operation_spec_type, "PactumOperationSpec")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_pactum_operation_spec_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_pactum_route_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_route(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_route() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_route_type, args[0], "PactumRoute")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_pactum_route(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_route_type, "PactumRoute")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "PactumRoute._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "PactumRoute wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_pactum_route(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_route_type, "PactumRoute")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_pactum_route_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_todo_list_view_type = NULL;

static PyObject *boltffi_python_wrapper_register_todo_list_view(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_todo_list_view() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_todo_list_view_type, args[0], "TodoListView")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_todo_list_view(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_todo_list_view_type, "TodoListView")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "TodoListView._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "TodoListView wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_todo_list_view(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_todo_list_view_type, "TodoListView")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_todo_list_view_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_todo_urgency_type = NULL;

static PyObject *boltffi_python_wrapper_register_todo_urgency(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_todo_urgency() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_todo_urgency_type, args[0], "TodoUrgency")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_todo_urgency(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    uint8_t *bytes = NULL;
    uintptr_t wire_len = 0;
    boltffi_python_wire_writer writer = {0};
    int ok = 0;
    PyObject *score_value = NULL;
    PyObject *label_value = NULL;
    PyObject *is_overdue_value = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_todo_urgency_type, "TodoUrgency")) {
        goto done;
    }
    score_value = boltffi_python_get_record_field(value, "TodoUrgency", "score");
    if (score_value == NULL) {
        goto done;
    }
    label_value = boltffi_python_get_record_field(value, "TodoUrgency", "label");
    if (label_value == NULL) {
        goto done;
    }
    is_overdue_value = boltffi_python_get_record_field(value, "TodoUrgency", "is_overdue");
    if (is_overdue_value == NULL) {
        goto done;
    }
    {
        PyObject *field_value = score_value;
        if (!boltffi_python_wire_add(&wire_len, 1)) {
            goto done;
        }
    }
    {
        PyObject *field_value = label_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = is_overdue_value;
        if (!boltffi_python_wire_add(&wire_len, 1)) {
            goto done;
        }
    }
    wire = PyBytes_FromStringAndSize(NULL, (Py_ssize_t)wire_len);
    if (wire == NULL) {
        goto done;
    }
    bytes = (uint8_t *)PyBytes_AS_STRING(wire);
    writer.ptr = bytes;
    writer.len = wire_len;
    writer.offset = 0;
    {
        PyObject *field_value = score_value;
        uint8_t parsed = 0;
        if (!boltffi_python_parse_u8(field_value, &parsed)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u8(&writer, (uint8_t)parsed)) {
            goto done;
        }
    }
    {
        PyObject *field_value = label_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = is_overdue_value;
        bool parsed = 0;
        if (!boltffi_python_parse_bool(field_value, &parsed)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u8(&writer, parsed ? 1 : 0)) {
            goto done;
        }
    }
    if (writer.offset != writer.len) {
        PyErr_SetString(PyExc_RuntimeError, "wire writer produced wrong byte count");
        goto done;
    }
    *out_wire = wire;
    *out_ptr = bytes;
    *out_len = wire_len;
    wire = NULL;
    ok = 1;
done:
    Py_XDECREF(wire);
    Py_XDECREF(score_value);
    Py_XDECREF(label_value);
    Py_XDECREF(is_overdue_value);
    return ok;
}

static PyObject *boltffi_python_decode_owned_todo_urgency_read(boltffi_python_wire_reader *reader) {
    PyObject *result = NULL;
    PyObject *values[3] = {0};
    {
        uint8_t decoded = 0;
        uint8_t byte = 0;
        if (!boltffi_python_wire_reader_u8(reader, &byte)) {
            goto done;
        }
        decoded = byte;
        values[0] = boltffi_python_box_u8(decoded);
        if (values[0] == NULL) {
            goto done;
        }
    }
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[1] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[1] == NULL) {
            goto done;
        }
    }
    {
        bool decoded = 0;
        uint8_t byte = 0;
        if (!boltffi_python_wire_reader_u8(reader, &byte)) {
            goto done;
        }
        if (byte > 1) {
            PyErr_SetString(PyExc_ValueError, "invalid BoltFFI bool");
            goto done;
        }
        decoded = byte == 1;
        values[2] = boltffi_python_box_bool(decoded);
        if (values[2] == NULL) {
            goto done;
        }
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_todo_urgency_type, "TodoUrgency")) {
        goto done;
    }
    result = PyObject_Vectorcall(boltffi_python_todo_urgency_type, values, 3, NULL);
done:
    Py_XDECREF(values[0]);
    Py_XDECREF(values[1]);
    Py_XDECREF(values[2]);
    return result;
}

static PyObject *boltffi_python_decode_owned_todo_urgency(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    boltffi_python_wire_reader reader = {0};
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    reader.ptr = buffer.ptr;
    reader.len = buffer.len;
    reader.offset = 0;
    result = boltffi_python_decode_owned_todo_urgency_read(&reader);
    if (result != NULL && reader.offset != reader.len) {
        Py_CLEAR(result);
        PyErr_SetString(PyExc_ValueError, "trailing BoltFFI wire bytes");
    }
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_todo_view_type = NULL;

static PyObject *boltffi_python_wrapper_register_todo_view(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_todo_view() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_todo_view_type, args[0], "TodoView")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_todo_view(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_todo_view_type, "TodoView")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "TodoView._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "TodoView wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_todo_view(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_todo_view_type, "TodoView")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_todo_view_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_update_todo_body_type = NULL;

static PyObject *boltffi_python_wrapper_register_update_todo_body(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_update_todo_body() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_update_todo_body_type, args[0], "UpdateTodoBody")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_update_todo_body(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_update_todo_body_type, "UpdateTodoBody")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "UpdateTodoBody._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "UpdateTodoBody wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_update_todo_body(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_update_todo_body_type, "UpdateTodoBody")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_update_todo_body_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_user_list_view_type = NULL;

static PyObject *boltffi_python_wrapper_register_user_list_view(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_user_list_view() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_user_list_view_type, args[0], "UserListView")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_user_list_view(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_user_list_view_type, "UserListView")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "UserListView._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "UserListView wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_user_list_view(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_user_list_view_type, "UserListView")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_user_list_view_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static PyObject *boltffi_python_user_view_type = NULL;

static PyObject *boltffi_python_wrapper_register_user_view(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_user_view() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_user_view_type, args[0], "UserView")) {
        return NULL;
    }
    Py_RETURN_NONE;
}


static int boltffi_python_wire_user_view(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    uint8_t *bytes = NULL;
    uintptr_t wire_len = 0;
    boltffi_python_wire_writer writer = {0};
    int ok = 0;
    PyObject *id_value = NULL;
    PyObject *email_value = NULL;
    PyObject *display_name_value = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_user_view_type, "UserView")) {
        goto done;
    }
    id_value = boltffi_python_get_record_field(value, "UserView", "id");
    if (id_value == NULL) {
        goto done;
    }
    email_value = boltffi_python_get_record_field(value, "UserView", "email");
    if (email_value == NULL) {
        goto done;
    }
    display_name_value = boltffi_python_get_record_field(value, "UserView", "display_name");
    if (display_name_value == NULL) {
        goto done;
    }
    {
        PyObject *field_value = id_value;
        if (!boltffi_python_wire_add(&wire_len, 8)) {
            goto done;
        }
    }
    {
        PyObject *field_value = email_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = display_name_value;
        Py_ssize_t utf8_len = 0;
        if (PyUnicode_AsUTF8AndSize(field_value, &utf8_len) == NULL) {
            goto done;
        }
        if (utf8_len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "string field is too large");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4 + (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    wire = PyBytes_FromStringAndSize(NULL, (Py_ssize_t)wire_len);
    if (wire == NULL) {
        goto done;
    }
    bytes = (uint8_t *)PyBytes_AS_STRING(wire);
    writer.ptr = bytes;
    writer.len = wire_len;
    writer.offset = 0;
    {
        PyObject *field_value = id_value;
        int64_t parsed = 0;
        if (!boltffi_python_parse_i64(field_value, &parsed)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u64(&writer, (uint64_t)parsed)) {
            goto done;
        }
    }
    {
        PyObject *field_value = email_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    {
        PyObject *field_value = display_name_value;
        Py_ssize_t utf8_len = 0;
        const char *utf8 = PyUnicode_AsUTF8AndSize(field_value, &utf8_len);
        if (utf8 == NULL) {
            goto done;
        }
        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)utf8_len)) {
            goto done;
        }
        if (!boltffi_python_wire_writer_write(&writer, (const uint8_t *)utf8, (uintptr_t)utf8_len)) {
            goto done;
        }
    }
    if (writer.offset != writer.len) {
        PyErr_SetString(PyExc_RuntimeError, "wire writer produced wrong byte count");
        goto done;
    }
    *out_wire = wire;
    *out_ptr = bytes;
    *out_len = wire_len;
    wire = NULL;
    ok = 1;
done:
    Py_XDECREF(wire);
    Py_XDECREF(id_value);
    Py_XDECREF(email_value);
    Py_XDECREF(display_name_value);
    return ok;
}

static PyObject *boltffi_python_decode_owned_user_view_read(boltffi_python_wire_reader *reader) {
    PyObject *result = NULL;
    PyObject *values[3] = {0};
    {
        int64_t decoded = 0;
        uint64_t bytes = 0;
        if (!boltffi_python_wire_reader_u64(reader, &bytes)) {
            goto done;
        }
        decoded = (int64_t)bytes;
        values[0] = boltffi_python_box_i64(decoded);
        if (values[0] == NULL) {
            goto done;
        }
    }
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[1] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[1] == NULL) {
            goto done;
        }
    }
    {
        uint32_t len = 0;
        const uint8_t *bytes = NULL;
        if (!boltffi_python_wire_reader_u32(reader, &len)) {
            goto done;
        }
        if (!boltffi_python_wire_reader_read(reader, len, &bytes)) {
            goto done;
        }
        values[2] = PyUnicode_FromStringAndSize((const char *)bytes, (Py_ssize_t)len);
        if (values[2] == NULL) {
            goto done;
        }
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_user_view_type, "UserView")) {
        goto done;
    }
    result = PyObject_Vectorcall(boltffi_python_user_view_type, values, 3, NULL);
done:
    Py_XDECREF(values[0]);
    Py_XDECREF(values[1]);
    Py_XDECREF(values[2]);
    return result;
}

static PyObject *boltffi_python_decode_owned_user_view(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    boltffi_python_wire_reader reader = {0};
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    reader.ptr = buffer.ptr;
    reader.len = buffer.len;
    reader.offset = 0;
    result = boltffi_python_decode_owned_user_view_read(&reader);
    if (result != NULL && reader.offset != reader.len) {
        Py_CLEAR(result);
        PyErr_SetString(PyExc_ValueError, "trailing BoltFFI wire bytes");
    }
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}




static int boltffi_python_list_wire_str(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *sequence = NULL;

    PyObject *wire = NULL;
    boltffi_python_wire_writer writer;
    uintptr_t wire_len = 4;
    Py_ssize_t item_count = 0;
    Py_ssize_t index = 0;
    int ok = 0;
    sequence = PySequence_Fast(value, "expected sequence");
    if (sequence == NULL) {
        return 0;
    }
    item_count = PySequence_Fast_GET_SIZE(sequence);
    if (item_count > UINT32_MAX) {
        PyErr_SetString(PyExc_OverflowError, "sequence too large to encode");
        goto done;
    }

    /* sized first, so the payload is written once into one buffer */
    for (index = 0; index < item_count; index += 1) {
        Py_ssize_t len = 0;

        /* the str keeps its UTF-8, so the write pass reads it again for free */
        if (PyUnicode_AsUTF8AndSize(PySequence_Fast_GET_ITEM(sequence, index), &len) == NULL) {
            goto done;
        }

        if ((uint64_t)len > UINT32_MAX) {
            PyErr_SetString(PyExc_OverflowError, "sequence element too large to encode");
            goto done;
        }
        if (!boltffi_python_wire_add(&wire_len, 4) || !boltffi_python_wire_add(&wire_len, (uintptr_t)len)) {
            goto done;
        }
    }
    wire = PyBytes_FromStringAndSize(NULL, (Py_ssize_t)wire_len);
    if (wire == NULL) {
        goto done;
    }
    writer.ptr = (uint8_t *)PyBytes_AS_STRING(wire);
    writer.len = wire_len;
    writer.offset = 0;
    if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)item_count)) {
        goto done;
    }
    for (index = 0; index < item_count; index += 1) {

        Py_ssize_t len = 0;
        const char *payload = PyUnicode_AsUTF8AndSize(PySequence_Fast_GET_ITEM(sequence, index), &len);
        if (payload == NULL) {
            goto done;
        }

        if (!boltffi_python_wire_writer_u32(&writer, (uint32_t)len)
            || !boltffi_python_wire_writer_write(&writer, (const uint8_t *)payload, (uintptr_t)len)) {
            goto done;
        }
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = wire_len;
    wire = NULL;
    ok = 1;
done:
    Py_XDECREF(wire);

    Py_DECREF(sequence);
    return ok;
}

static PyObject *boltffi_python_list_decode_str(FfiBuf_u8 buffer) {
    boltffi_python_wire_reader reader;
    PyObject *result = NULL;
    PyObject *item = NULL;
    uint32_t item_count = 0;
    Py_ssize_t index = 0;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    reader.ptr = buffer.ptr;
    reader.len = buffer.len;
    reader.offset = 0;
    if (!boltffi_python_wire_reader_u32(&reader, &item_count)) {
        goto done;
    }
    /* every element takes at least its four length bytes */
    if ((uintptr_t)item_count > (reader.len - reader.offset) / 4) {
        PyErr_SetString(PyExc_ValueError, "truncated BoltFFI wire bytes");
        goto done;
    }
    result = PyList_New((Py_ssize_t)item_count);
    if (result == NULL) {
        goto done;
    }
    for (index = 0; index < (Py_ssize_t)item_count; index += 1) {
        uint32_t len = 0;
        const uint8_t *payload = NULL;
        if (!boltffi_python_wire_reader_u32(&reader, &len)
            || !boltffi_python_wire_reader_read(&reader, len, &payload)) {
            Py_CLEAR(result);
            goto done;
        }

        item = PyUnicode_FromStringAndSize((const char *)payload, (Py_ssize_t)len);

        if (item == NULL) {
            Py_CLEAR(result);
            goto done;
        }
        PyList_SET_ITEM(result, index, item);
        item = NULL;
    }
    if (reader.offset != reader.len) {
        PyErr_SetString(PyExc_ValueError, "trailing BoltFFI wire bytes");
        Py_CLEAR(result);
    }
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}



static PyObject *boltffi_python_endpoint_members_by_wire_tag[4] = {NULL};
static const char *boltffi_python_endpoint_member_names[4] = {
    "LIST_USERS",
    "CREATE_USER",
    "LIST_TODOS",
    "CREATE_TODO"
};
static const ___Endpoint boltffi_python_endpoint_member_native_values[4] = {
    0,
    1,
    2,
    3
};
static boltffi_python_c_style_enum_registration boltffi_python_endpoint_registration = {
    NULL,
    4,
    boltffi_python_endpoint_members_by_wire_tag,
};

static PyObject *boltffi_python_load_endpoint_member(PyObject *type_object, Py_ssize_t member_index) {
    PyObject *native_value = NULL;
    PyObject *member = NULL;
    native_value = boltffi_python_box_i32(boltffi_python_endpoint_member_native_values[member_index]);
    member = boltffi_python_load_c_style_enum_member(
        type_object,
        "Endpoint",
        boltffi_python_endpoint_member_names[member_index],
        native_value
    );
    Py_XDECREF(native_value);
    return member;
}

static PyObject *boltffi_python_wrapper_register_endpoint(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_endpoint() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_c_style_enum_registration(
        &boltffi_python_endpoint_registration,
        args[0],
        "Endpoint",
        boltffi_python_load_endpoint_member
    )) {
        return NULL;
    }
    Py_RETURN_NONE;
}

static int boltffi_python_parse_endpoint(PyObject *value, ___Endpoint *out) {
    if (!boltffi_python_expect_enum_instance(value, &boltffi_python_endpoint_registration, "Endpoint")) {
        return 0;
    }
    return boltffi_python_parse_i32(value, out);
}

static int boltffi_python_endpoint_native_to_wire_tag(___Endpoint value, int32_t *out) {
    switch (value) {
        case 0:
            *out = 0;
            return 1;
        case 1:
            *out = 1;
            return 1;
        case 2:
            *out = 2;
            return 1;
        case 3:
            *out = 3;
            return 1;
        default:
            PyErr_SetString(PyExc_ValueError, "invalid Endpoint value");
            return 0;
    }
}

static int boltffi_python_wire_endpoint(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    ___Endpoint native_value = 0;
    uint8_t bytes[4] = {0};
    if (!boltffi_python_parse_endpoint(value, &native_value)) {
        return 0;
    }
    boltffi_python_write_u32_le(bytes, (uint32_t)native_value);
    return boltffi_python_wire_fixed(bytes, 4, out_wire, out_ptr, out_len);
}

static PyObject *boltffi_python_box_endpoint_from_wire_tag(int32_t wire_tag) {
    switch (wire_tag) {
        case 0:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_endpoint_registration,
                0,
                "Endpoint"
            );
        case 1:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_endpoint_registration,
                1,
                "Endpoint"
            );
        case 2:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_endpoint_registration,
                2,
                "Endpoint"
            );
        case 3:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_endpoint_registration,
                3,
                "Endpoint"
            );
        default:
            PyErr_SetString(PyExc_RuntimeError, "native enum wire tag is invalid");
            return NULL;
    }
}

static PyObject *boltffi_python_box_endpoint(___Endpoint value) {
    int32_t wire_tag = 0;
    if (!boltffi_python_endpoint_native_to_wire_tag(value, &wire_tag)) {
        return NULL;
    }
    return boltffi_python_box_endpoint_from_wire_tag(wire_tag);
}

static PyObject *boltffi_python_decode_owned_endpoint(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    ___Endpoint native_value = 0;
    if (!boltffi_python_validate_owned_fixed_buffer(buffer, 4)) {
        goto done;
    }
    native_value = (___Endpoint)boltffi_python_read_u32_le(buffer.ptr);
    result = boltffi_python_box_endpoint(native_value);
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}

static PyObject *boltffi_python_host_format_members_by_wire_tag[2] = {NULL};
static const char *boltffi_python_host_format_member_names[2] = {
    "BINARY",
    "JSON"
};
static const ___HostFormat boltffi_python_host_format_member_native_values[2] = {
    0,
    1
};
static boltffi_python_c_style_enum_registration boltffi_python_host_format_registration = {
    NULL,
    2,
    boltffi_python_host_format_members_by_wire_tag,
};

static PyObject *boltffi_python_load_host_format_member(PyObject *type_object, Py_ssize_t member_index) {
    PyObject *native_value = NULL;
    PyObject *member = NULL;
    native_value = boltffi_python_box_i32(boltffi_python_host_format_member_native_values[member_index]);
    member = boltffi_python_load_c_style_enum_member(
        type_object,
        "HostFormat",
        boltffi_python_host_format_member_names[member_index],
        native_value
    );
    Py_XDECREF(native_value);
    return member;
}

static PyObject *boltffi_python_wrapper_register_host_format(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_host_format() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_c_style_enum_registration(
        &boltffi_python_host_format_registration,
        args[0],
        "HostFormat",
        boltffi_python_load_host_format_member
    )) {
        return NULL;
    }
    Py_RETURN_NONE;
}

static int boltffi_python_parse_host_format(PyObject *value, ___HostFormat *out) {
    if (!boltffi_python_expect_enum_instance(value, &boltffi_python_host_format_registration, "HostFormat")) {
        return 0;
    }
    return boltffi_python_parse_i32(value, out);
}

static int boltffi_python_host_format_native_to_wire_tag(___HostFormat value, int32_t *out) {
    switch (value) {
        case 0:
            *out = 0;
            return 1;
        case 1:
            *out = 1;
            return 1;
        default:
            PyErr_SetString(PyExc_ValueError, "invalid HostFormat value");
            return 0;
    }
}

static int boltffi_python_wire_host_format(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    ___HostFormat native_value = 0;
    uint8_t bytes[4] = {0};
    if (!boltffi_python_parse_host_format(value, &native_value)) {
        return 0;
    }
    boltffi_python_write_u32_le(bytes, (uint32_t)native_value);
    return boltffi_python_wire_fixed(bytes, 4, out_wire, out_ptr, out_len);
}

static PyObject *boltffi_python_box_host_format_from_wire_tag(int32_t wire_tag) {
    switch (wire_tag) {
        case 0:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_host_format_registration,
                0,
                "HostFormat"
            );
        case 1:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_host_format_registration,
                1,
                "HostFormat"
            );
        default:
            PyErr_SetString(PyExc_RuntimeError, "native enum wire tag is invalid");
            return NULL;
    }
}

static PyObject *boltffi_python_box_host_format(___HostFormat value) {
    int32_t wire_tag = 0;
    if (!boltffi_python_host_format_native_to_wire_tag(value, &wire_tag)) {
        return NULL;
    }
    return boltffi_python_box_host_format_from_wire_tag(wire_tag);
}

static PyObject *boltffi_python_decode_owned_host_format(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    ___HostFormat native_value = 0;
    if (!boltffi_python_validate_owned_fixed_buffer(buffer, 4)) {
        goto done;
    }
    native_value = (___HostFormat)boltffi_python_read_u32_le(buffer.ptr);
    result = boltffi_python_box_host_format(native_value);
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}

static PyObject *boltffi_python_pactum_bind_error_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_bind_error(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_bind_error() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_bind_error_type, args[0], "PactumBindError")) {
        return NULL;
    }
    Py_RETURN_NONE;
}

static int boltffi_python_wire_pactum_bind_error(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_bind_error_type, "PactumBindError")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "PactumBindError._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "PactumBindError wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_pactum_bind_error(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_bind_error_type, "PactumBindError")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_pactum_bind_error_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}

static PyObject *boltffi_python_pactum_path_segment_type = NULL;

static PyObject *boltffi_python_wrapper_register_pactum_path_segment(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_path_segment() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_registered_type(&boltffi_python_pactum_path_segment_type, args[0], "PactumPathSegment")) {
        return NULL;
    }
    Py_RETURN_NONE;
}

static int boltffi_python_wire_pactum_path_segment(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    PyObject *wire = NULL;
    if (!boltffi_python_expect_type_instance(value, boltffi_python_pactum_path_segment_type, "PactumPathSegment")) {
        return 0;
    }
    wire = PyObject_CallMethod(value, "_boltffi_wire", NULL);
    if (wire == NULL) {
        return 0;
    }
    if (!PyBytes_Check(wire)) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_TypeError, "PactumPathSegment._boltffi_wire() must return bytes");
        return 0;
    }
    if (PyBytes_GET_SIZE(wire) > PY_SSIZE_T_MAX) {
        Py_DECREF(wire);
        PyErr_SetString(PyExc_OverflowError, "PactumPathSegment wire payload is too large");
        return 0;
    }
    *out_wire = wire;
    *out_ptr = (const uint8_t *)PyBytes_AS_STRING(wire);
    *out_len = (uintptr_t)PyBytes_GET_SIZE(wire);
    return 1;
}

static PyObject *boltffi_python_decode_owned_pactum_path_segment(FfiBuf_u8 buffer) {
    PyObject *wire = NULL;
    PyObject *result = NULL;
    if (!boltffi_python_validate_owned_memory(buffer)) {
        goto done;
    }
    wire = PyBytes_FromStringAndSize((const char *)buffer.ptr, (Py_ssize_t)buffer.len);
    if (wire == NULL) {
        goto done;
    }
    if (!boltffi_python_expect_registered_type(boltffi_python_pactum_path_segment_type, "PactumPathSegment")) {
        goto done;
    }
    result = PyObject_CallMethod(boltffi_python_pactum_path_segment_type, "_boltffi_from_wire", "O", wire);
done:
    Py_XDECREF(wire);
    boltffi_python_release_owned_buffer(buffer);
    return result;
}

static PyObject *boltffi_python_pactum_path_style_members_by_wire_tag[7] = {NULL};
static const char *boltffi_python_pactum_path_style_member_names[7] = {
    "BRACE",
    "BRACE_STAR",
    "BRACE_DOTS",
    "BRACE_PATH",
    "COLON_STAR",
    "COLON_WILDCARD",
    "ANGLE"
};
static const ___PactumPathStyle boltffi_python_pactum_path_style_member_native_values[7] = {
    0,
    1,
    2,
    3,
    4,
    5,
    6
};
static boltffi_python_c_style_enum_registration boltffi_python_pactum_path_style_registration = {
    NULL,
    7,
    boltffi_python_pactum_path_style_members_by_wire_tag,
};

static PyObject *boltffi_python_load_pactum_path_style_member(PyObject *type_object, Py_ssize_t member_index) {
    PyObject *native_value = NULL;
    PyObject *member = NULL;
    native_value = boltffi_python_box_i32(boltffi_python_pactum_path_style_member_native_values[member_index]);
    member = boltffi_python_load_c_style_enum_member(
        type_object,
        "PactumPathStyle",
        boltffi_python_pactum_path_style_member_names[member_index],
        native_value
    );
    Py_XDECREF(native_value);
    return member;
}

static PyObject *boltffi_python_wrapper_register_pactum_path_style(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "_register_pactum_path_style() takes 1 positional argument but %zd were given", nargs);
        return NULL;
    }
    if (!boltffi_python_store_c_style_enum_registration(
        &boltffi_python_pactum_path_style_registration,
        args[0],
        "PactumPathStyle",
        boltffi_python_load_pactum_path_style_member
    )) {
        return NULL;
    }
    Py_RETURN_NONE;
}

static int boltffi_python_parse_pactum_path_style(PyObject *value, ___PactumPathStyle *out) {
    if (!boltffi_python_expect_enum_instance(value, &boltffi_python_pactum_path_style_registration, "PactumPathStyle")) {
        return 0;
    }
    return boltffi_python_parse_i32(value, out);
}

static int boltffi_python_pactum_path_style_native_to_wire_tag(___PactumPathStyle value, int32_t *out) {
    switch (value) {
        case 0:
            *out = 0;
            return 1;
        case 1:
            *out = 1;
            return 1;
        case 2:
            *out = 2;
            return 1;
        case 3:
            *out = 3;
            return 1;
        case 4:
            *out = 4;
            return 1;
        case 5:
            *out = 5;
            return 1;
        case 6:
            *out = 6;
            return 1;
        default:
            PyErr_SetString(PyExc_ValueError, "invalid PactumPathStyle value");
            return 0;
    }
}

static int boltffi_python_wire_pactum_path_style(PyObject *value, PyObject **out_wire, const uint8_t **out_ptr, uintptr_t *out_len) {
    ___PactumPathStyle native_value = 0;
    uint8_t bytes[4] = {0};
    if (!boltffi_python_parse_pactum_path_style(value, &native_value)) {
        return 0;
    }
    boltffi_python_write_u32_le(bytes, (uint32_t)native_value);
    return boltffi_python_wire_fixed(bytes, 4, out_wire, out_ptr, out_len);
}

static PyObject *boltffi_python_box_pactum_path_style_from_wire_tag(int32_t wire_tag) {
    switch (wire_tag) {
        case 0:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_pactum_path_style_registration,
                0,
                "PactumPathStyle"
            );
        case 1:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_pactum_path_style_registration,
                1,
                "PactumPathStyle"
            );
        case 2:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_pactum_path_style_registration,
                2,
                "PactumPathStyle"
            );
        case 3:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_pactum_path_style_registration,
                3,
                "PactumPathStyle"
            );
        case 4:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_pactum_path_style_registration,
                4,
                "PactumPathStyle"
            );
        case 5:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_pactum_path_style_registration,
                5,
                "PactumPathStyle"
            );
        case 6:
            return boltffi_python_box_registered_enum_member(
                &boltffi_python_pactum_path_style_registration,
                6,
                "PactumPathStyle"
            );
        default:
            PyErr_SetString(PyExc_RuntimeError, "native enum wire tag is invalid");
            return NULL;
    }
}

static PyObject *boltffi_python_box_pactum_path_style(___PactumPathStyle value) {
    int32_t wire_tag = 0;
    if (!boltffi_python_pactum_path_style_native_to_wire_tag(value, &wire_tag)) {
        return NULL;
    }
    return boltffi_python_box_pactum_path_style_from_wire_tag(wire_tag);
}

static PyObject *boltffi_python_decode_owned_pactum_path_style(FfiBuf_u8 buffer) {
    PyObject *result = NULL;
    ___PactumPathStyle native_value = 0;
    if (!boltffi_python_validate_owned_fixed_buffer(buffer, 4)) {
        goto done;
    }
    native_value = (___PactumPathStyle)boltffi_python_read_u32_le(buffer.ptr);
    result = boltffi_python_box_pactum_path_style(native_value);
done:
    boltffi_python_release_owned_buffer(buffer);
    return result;
}


static int boltffi_python_parse_callback_user_store(PyObject *value, BoltFFICallbackHandle *out);

static int boltffi_python_parse_optional_callback_user_store(PyObject *value, BoltFFICallbackHandle *out);



static void boltffi_python_callback_user_store_free(uint64_t handle) {
    PyGILState_STATE gil = PyGILState_Ensure();
    Py_XDECREF((PyObject *)(uintptr_t)handle);
    PyGILState_Release(gil);
}

static uint64_t boltffi_python_callback_user_store_clone(uint64_t handle) {
    PyGILState_STATE gil = PyGILState_Ensure();
    PyObject *value = (PyObject *)(uintptr_t)handle;
    Py_XINCREF(value);
    PyGILState_Release(gil);
    return handle;
}
static void boltffi_python_callback_user_store_email_available(uint64_t handle, FfiSpan __boltffi_arg_email_span, void (*completion)(void *, FfiStatus, FfiFallible_bool), void *completion_data) {
    PyObject *callback = NULL;
    PyObject *arguments = NULL;
    PyObject *result = NULL;
    PyObject *return_wire = NULL;
    const uint8_t *return_ptr = NULL;
    uintptr_t return_len = 0;
    FfiFallible_bool return_fallible = {0};
    int fallible_ok = 0;
    PyObject *fallible_payload = NULL;
    bool return_value = false;
    FfiStatus completion_status = FFI_STATUS_OK;
    PyGILState_STATE gil = PyGILState_Ensure();
    PyObject *receiver = (PyObject *)(uintptr_t)handle;
    callback = PyObject_GetAttrString(receiver, "email_available");
    if (callback == NULL) {
        goto done;
    }
    arguments = PyTuple_New(1);
    if (arguments == NULL) {
        goto done;
    }
    PyObject *__boltffi_arg_email_object = boltffi_python_decode_read_89cd31291d2aefa4(__boltffi_arg_email_span.ptr, __boltffi_arg_email_span.len);
    if (__boltffi_arg_email_object == NULL) {
        goto done;
    }
    PyTuple_SET_ITEM(arguments, 0, __boltffi_arg_email_object);
    result = PyObject_CallObject(callback, arguments);
    if (result == NULL) {
        goto done;
    }
    if (PyObject_HasAttrString(result, "__await__")) {
        PyErr_SetString(PyExc_TypeError, "email_available() returned an awaitable, Python callback methods must return the value directly");
        goto done;
    }
    if (!PyTuple_Check(result) || PyTuple_GET_SIZE(result) != 2) {
        PyErr_SetString(PyExc_TypeError, "email_available() must return a (success, payload) tuple");
        goto done;
    }
    fallible_ok = PyObject_IsTrue(PyTuple_GET_ITEM(result, 0));
    if (fallible_ok < 0) {
        goto done;
    }
    fallible_payload = PyTuple_GET_ITEM(result, 1);
    if (!fallible_ok) {
        if (!boltffi_python_encode_write_0ca7b2c561df87ce(fallible_payload, &return_wire, &return_ptr, &return_len)) {
            goto done;
        }
        return_fallible.outcome = 1;
        return_fallible.error = boltffi_python_boltffi_buf_from_bytes(return_ptr, return_len);
        goto done;
    }
    if (!boltffi_python_parse_bool(fallible_payload, &return_value)) {
        goto done;
    }
    return_fallible.success = return_value;
done:
    if (PyErr_Occurred()) {
        return_fallible.outcome = 1;
        return_fallible.error = boltffi_python_callback_error();
    }
    Py_XDECREF(return_wire);
    Py_XDECREF(result);
    Py_XDECREF(arguments);
    Py_XDECREF(callback);
    PyGILState_Release(gil);
    completion(completion_data, completion_status, return_fallible);
}
static ___UserStoreVTable boltffi_python_callback_user_store_vtable = {
    .free = boltffi_python_callback_user_store_free,
    .clone = boltffi_python_callback_user_store_clone,
    .email_available = boltffi_python_callback_user_store_email_available,
};

static int boltffi_python_bind_callback_user_store(void) {
    if (boltffi_python_boltffi_register_callback_14todos_contract9UserStore == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return 0;
    }
    boltffi_python_boltffi_register_callback_14todos_contract9UserStore(&boltffi_python_callback_user_store_vtable);
    return 1;
}

static int boltffi_python_parse_callback_user_store(PyObject *value, BoltFFICallbackHandle *out) {
    if (value == Py_None) {
        PyErr_SetString(PyExc_TypeError, "callback cannot be None");
        return 0;
    }
    Py_INCREF(value);
    *out = boltffi_python_boltffi_create_callback_14todos_contract9UserStore((uint64_t)(uintptr_t)value);
    if (out->vtable == NULL) {
        Py_DECREF(value);
        PyErr_SetString(PyExc_RuntimeError, "failed to create callback handle");
        return 0;
    }
    return 1;
}

static int boltffi_python_parse_optional_callback_user_store(PyObject *value, BoltFFICallbackHandle *out) {
    if (value == Py_None) {
        out->handle = 0;
        out->vtable = NULL;
        return 1;
    }
    return boltffi_python_parse_callback_user_store(value, out);
}

static int boltffi_python_bind_host_state(void) {
    if (!boltffi_python_bind_callback_user_store()) {
        return 0;
    }
    return 1;
}

static void boltffi_python_release_host_state(void) {
    Py_CLEAR(boltffi_python_create_todo_body_type);
    Py_CLEAR(boltffi_python_create_user_body_type);
    Py_CLEAR(boltffi_python_error_view_type);
    Py_CLEAR(boltffi_python_pactum_command_spec_type);
    Py_CLEAR(boltffi_python_pactum_field_schema_type);
    Py_CLEAR(boltffi_python_pactum_invariant_spec_type);
    Py_CLEAR(boltffi_python_pactum_issue_type);
    Py_CLEAR(boltffi_python_pactum_operation_spec_type);
    Py_CLEAR(boltffi_python_pactum_route_type);
    Py_CLEAR(boltffi_python_todo_list_view_type);
    Py_CLEAR(boltffi_python_todo_urgency_type);
    Py_CLEAR(boltffi_python_todo_view_type);
    Py_CLEAR(boltffi_python_update_todo_body_type);
    Py_CLEAR(boltffi_python_user_list_view_type);
    Py_CLEAR(boltffi_python_user_view_type);
    boltffi_python_clear_c_style_enum_registration(&boltffi_python_endpoint_registration);
    boltffi_python_clear_c_style_enum_registration(&boltffi_python_host_format_registration);
    Py_CLEAR(boltffi_python_pactum_bind_error_type);
    Py_CLEAR(boltffi_python_pactum_path_segment_type);
    boltffi_python_clear_c_style_enum_registration(&boltffi_python_pactum_path_style_registration);

    Py_CLEAR(boltffi_python_wire_codecs);

}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract30contract_agent_tools_json_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 0) {
        PyErr_Format(PyExc_TypeError, "contract_agent_tools_json_host() takes 0 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract30contract_agent_tools_json_host();
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_utf8(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract22contract_idl_json_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 0) {
        PyErr_Format(PyExc_TypeError, "contract_idl_json_host() takes 0 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract22contract_idl_json_host();
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_utf8(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract25contract_json_schema_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 0) {
        PyErr_Format(PyExc_TypeError, "contract_json_schema_host() takes 0 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract25contract_json_schema_host();
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_utf8(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract26contract_openapi_json_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 0) {
        PyErr_Format(PyExc_TypeError, "contract_openapi_json_host() takes 0 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract26contract_openapi_json_host();
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_utf8(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract24contract_operations_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *result = NULL;
    (void)self;
    if (nargs != 0) {
        PyErr_Format(PyExc_TypeError, "contract_operations_host() takes 0 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract24contract_operations_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }

    result = boltffi_python_decode_owned_raw_wire(boltffi_python_boltffi_function_14todos_contract24contract_operations_host());
done:
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract31contract_typescript_client_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 0) {
        PyErr_Format(PyExc_TypeError, "contract_typescript_client_host() takes 0 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract31contract_typescript_client_host();
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_utf8(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract24contract_typescript_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 0) {
        PyErr_Format(PyExc_TypeError, "contract_typescript_host() takes 0 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract24contract_typescript_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract24contract_typescript_host();
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_utf8(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28decode_create_todo_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_create_todo_body_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28decode_create_todo_body_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28decode_create_user_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_create_user_body_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28decode_create_user_body_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_create_user_body(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract41decode_create_user_body_server_async_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    BoltFFICallbackHandle resolver;
    RustFutureHandle handle = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 3) {
        PyErr_Format(PyExc_TypeError, "decode_create_user_body_server_async_host() takes 3 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }
    if (!boltffi_python_parse_callback_user_store(args[2], &resolver)) {
        goto done;
    }

    handle = boltffi_python_boltffi_function_14todos_contract41decode_create_user_body_server_async_host(boltffi_span(bytes_ptr, bytes_len), format, resolver);
    result = boltffi_python_box_future_handle(handle);
done:
    Py_XDECREF(bytes_wire);
    return result;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    RustFutureHandle handle = NULL;
    PyObject *callback_state = NULL;
    (void)self;
    if (nargs != 3) {
        PyErr_Format(PyExc_TypeError, "decode_create_user_body_server_async_host__poll() takes 3 positional arguments but %zd were given", nargs);
        return NULL;
    }
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(args[0], &handle)) {
        return NULL;
    }
    callback_state = PyTuple_Pack(2, args[1], args[2]);
    if (callback_state == NULL) {
        return NULL;
    }
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll(handle, (uint64_t)(uintptr_t)callback_state, boltffi_python_future_wake);
    Py_RETURN_NONE;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    FfiStatus status = {0};
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        goto done;
    }
    return_fallible = boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete(handle, &status);
    if (!boltffi_python_check_future_status(status, handle, boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message)) {
        goto done;
    }
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_create_user_body(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        return NULL;
    }
    return boltffi_python_decode_owned_utf8(boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message(handle));
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        return NULL;
    }
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel(handle);
    Py_RETURN_NONE;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        return NULL;
    }
    boltffi_python_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free(handle);
    Py_RETURN_NONE;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract35decode_create_user_body_server_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_create_user_body_server_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract35decode_create_user_body_server_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_create_user_body(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract22decode_error_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_error_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract22decode_error_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract22decode_error_view_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_error_view(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract26decode_todo_list_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_todo_list_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract26decode_todo_list_view_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract24decode_todo_urgency_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_todo_urgency_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract24decode_todo_urgency_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_todo_urgency(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract21decode_todo_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_todo_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract21decode_todo_view_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28decode_update_todo_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_update_todo_body_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28decode_update_todo_body_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract26decode_user_list_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_user_list_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract26decode_user_list_view_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract21decode_user_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *bytes_wire = NULL;
    const uint8_t *bytes_ptr = NULL;
    uintptr_t bytes_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "decode_user_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract21decode_user_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_bytes(args[0], &bytes_wire, &bytes_ptr, &bytes_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract21decode_user_view_host(boltffi_span(bytes_ptr, bytes_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_user_view(return_fallible.success);
done:
    Py_XDECREF(bytes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28encode_create_todo_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_create_todo_body_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28encode_create_todo_body_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28encode_create_user_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_create_user_body_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_create_user_body(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28encode_create_user_body_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract35encode_create_user_body_server_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_create_user_body_server_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_create_user_body(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract35encode_create_user_body_server_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract22encode_error_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_error_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract22encode_error_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_error_view(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract22encode_error_view_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract26encode_todo_list_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_todo_list_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract26encode_todo_list_view_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract24encode_todo_urgency_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_todo_urgency_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_todo_urgency(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract24encode_todo_urgency_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract21encode_todo_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_todo_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract21encode_todo_view_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28encode_update_todo_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_update_todo_body_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28encode_update_todo_body_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract26encode_user_list_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_user_list_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract26encode_user_list_view_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract21encode_user_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    ___HostFormat format;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "encode_user_view_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract21encode_user_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_user_view(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_host_format(args[1], &format)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract21encode_user_view_host(boltffi_span(value_ptr, value_len), format);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_bytes(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract21evaluate_todo_urgency(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *priority_wire = NULL;
    const uint8_t *priority_ptr = NULL;
    uintptr_t priority_len = 0;
    PyObject *due_date_wire = NULL;
    const uint8_t *due_date_ptr = NULL;
    uintptr_t due_date_len = 0;
    PyObject *today_ymd_wire = NULL;
    const uint8_t *today_ymd_ptr = NULL;
    uintptr_t today_ymd_len = 0;
    bool completed;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 4) {
        PyErr_Format(PyExc_TypeError, "evaluate_todo_urgency() takes 4 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_string(args[0], &priority_wire, &priority_ptr, &priority_len)) {
        goto done;
    }
    if (!boltffi_python_wire_raw(args[1], &due_date_wire, &due_date_ptr, &due_date_len)) {
        goto done;
    }
    if (!boltffi_python_wire_string(args[2], &today_ymd_wire, &today_ymd_ptr, &today_ymd_len)) {
        goto done;
    }
    if (!boltffi_python_parse_bool(args[3], &completed)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract21evaluate_todo_urgency(boltffi_span(priority_ptr, priority_len), boltffi_span(due_date_ptr, due_date_len), boltffi_span(today_ymd_ptr, today_ymd_len), completed);
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_todo_urgency(return_fallible.success);
done:
    Py_XDECREF(priority_wire);
    Py_XDECREF(due_date_wire);
    Py_XDECREF(today_ymd_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract11format_path(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    ___Endpoint endpoint;
    PyObject *args_wire = NULL;
    const uint8_t *args_ptr = NULL;
    uintptr_t args_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "format_path() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract11format_path == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_parse_endpoint(args[0], &endpoint)) {
        goto done;
    }
    if (!boltffi_python_list_wire_str(args[1], &args_wire, &args_ptr, &args_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract11format_path(endpoint, boltffi_span(args_ptr, args_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_utf8(return_fallible.success);
done:
    Py_XDECREF(args_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract8route_of(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    ___Endpoint endpoint;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "route_of() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract8route_of == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_parse_endpoint(args[0], &endpoint)) {
        goto done;
    }

    result = boltffi_python_decode_owned_raw_wire(boltffi_python_boltffi_function_14todos_contract8route_of(endpoint));
done:
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract10route_with(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    ___Endpoint endpoint;
    ___PactumPathStyle style;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "route_with() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract10route_with == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_parse_endpoint(args[0], &endpoint)) {
        goto done;
    }
    if (!boltffi_python_parse_pactum_path_style(args[1], &style)) {
        goto done;
    }

    result = boltffi_python_decode_owned_raw_wire(boltffi_python_boltffi_function_14todos_contract10route_with(endpoint, style));
done:
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract30validate_create_todo_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_create_todo_body_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract30validate_create_todo_body_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract30validate_create_user_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_create_user_body_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_create_user_body(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract30validate_create_user_body_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_create_user_body(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract43validate_create_user_body_server_async_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    BoltFFICallbackHandle resolver;
    RustFutureHandle handle = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 2) {
        PyErr_Format(PyExc_TypeError, "validate_create_user_body_server_async_host() takes 2 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_create_user_body(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }
    if (!boltffi_python_parse_callback_user_store(args[1], &resolver)) {
        goto done;
    }

    handle = boltffi_python_boltffi_function_14todos_contract43validate_create_user_body_server_async_host(boltffi_span(value_ptr, value_len), resolver);
    result = boltffi_python_box_future_handle(handle);
done:
    Py_XDECREF(value_wire);
    return result;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    RustFutureHandle handle = NULL;
    PyObject *callback_state = NULL;
    (void)self;
    if (nargs != 3) {
        PyErr_Format(PyExc_TypeError, "validate_create_user_body_server_async_host__poll() takes 3 positional arguments but %zd were given", nargs);
        return NULL;
    }
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(args[0], &handle)) {
        return NULL;
    }
    callback_state = PyTuple_Pack(2, args[1], args[2]);
    if (callback_state == NULL) {
        return NULL;
    }
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll(handle, (uint64_t)(uintptr_t)callback_state, boltffi_python_future_wake);
    Py_RETURN_NONE;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    FfiStatus status = {0};
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        goto done;
    }
    return_fallible = boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete(handle, &status);
    if (!boltffi_python_check_future_status(status, handle, boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message)) {
        goto done;
    }
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_create_user_body(return_fallible.success);
done:
    Py_XDECREF(error);
    return result;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        return NULL;
    }
    return boltffi_python_decode_owned_utf8(boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message(handle));
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        return NULL;
    }
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel(handle);
    Py_RETURN_NONE;
}

static PyObject *boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free(PyObject *self, PyObject *handle_object) {
    RustFutureHandle handle = NULL;
    (void)self;
    if (boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        return NULL;
    }
    if (!boltffi_python_parse_future_handle(handle_object, &handle)) {
        return NULL;
    }
    boltffi_python_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free(handle);
    Py_RETURN_NONE;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract37validate_create_user_body_server_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_create_user_body_server_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_create_user_body(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract37validate_create_user_body_server_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_create_user_body(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract24validate_error_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_error_view_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract24validate_error_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_error_view(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract24validate_error_view_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_error_view(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract19validate_todo_draft(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *title_wire = NULL;
    const uint8_t *title_ptr = NULL;
    uintptr_t title_len = 0;
    PyObject *priority_wire = NULL;
    const uint8_t *priority_ptr = NULL;
    uintptr_t priority_len = 0;
    PyObject *due_date_wire = NULL;
    const uint8_t *due_date_ptr = NULL;
    uintptr_t due_date_len = 0;
    PyObject *notes_wire = NULL;
    const uint8_t *notes_ptr = NULL;
    uintptr_t notes_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 4) {
        PyErr_Format(PyExc_TypeError, "validate_todo_draft() takes 4 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract19validate_todo_draft == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_string(args[0], &title_wire, &title_ptr, &title_len)) {
        goto done;
    }
    if (!boltffi_python_wire_string(args[1], &priority_wire, &priority_ptr, &priority_len)) {
        goto done;
    }
    if (!boltffi_python_wire_raw(args[2], &due_date_wire, &due_date_ptr, &due_date_len)) {
        goto done;
    }
    if (!boltffi_python_wire_string(args[3], &notes_wire, &notes_ptr, &notes_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract19validate_todo_draft(boltffi_span(title_ptr, title_len), boltffi_span(priority_ptr, priority_len), boltffi_span(due_date_ptr, due_date_len), boltffi_span(notes_ptr, notes_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(title_wire);
    Py_XDECREF(priority_wire);
    Py_XDECREF(due_date_wire);
    Py_XDECREF(notes_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28validate_todo_list_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_todo_list_view_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28validate_todo_list_view_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract26validate_todo_urgency_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_todo_urgency_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_todo_urgency(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract26validate_todo_urgency_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_todo_urgency(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract23validate_todo_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_todo_view_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract23validate_todo_view_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract30validate_update_todo_body_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_update_todo_body_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract30validate_update_todo_body_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract28validate_user_list_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_user_list_view_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_raw(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract28validate_user_list_view_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_raw_wire(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}


static PyObject *boltffi_python_callable_wrapper_boltffi_function_14todos_contract23validate_user_view_host(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    PyObject *value_wire = NULL;
    const uint8_t *value_ptr = NULL;
    uintptr_t value_len = 0;
    FfiFallible_FfiBuf_u8 return_fallible = {0};
    PyObject *error = NULL;
    PyObject *result = NULL;
    (void)self;
    if (nargs != 1) {
        PyErr_Format(PyExc_TypeError, "validate_user_view_host() takes 1 positional arguments but %zd were given", nargs);
        goto done;
    }
    if (boltffi_python_boltffi_function_14todos_contract23validate_user_view_host == NULL) {
        PyErr_SetString(PyExc_ImportError, "native library is not initialized");
        goto done;
    }
    if (!boltffi_python_wire_user_view(args[0], &value_wire, &value_ptr, &value_len)) {
        goto done;
    }

    return_fallible = boltffi_python_boltffi_function_14todos_contract23validate_user_view_host(boltffi_span(value_ptr, value_len));
    if (return_fallible.outcome != 0) {
        if (return_fallible.outcome == 1) {
            error = boltffi_python_decode_owned_raw_wire(return_fallible.error);
            if (error != NULL) {
                PyErr_SetObject(PyExc_RuntimeError, error);
            }
        } else {
            PyErr_SetString(PyExc_RuntimeError, "BoltFFI rejected the call arguments");
        }
        goto done;
    }
    result = boltffi_python_decode_owned_user_view(return_fallible.success);
done:
    Py_XDECREF(value_wire);
    Py_XDECREF(error);
    return result;
}



static PyMethodDef boltffi_python_methods[] = {

    {"_register_wire_codec", (PyCFunction)boltffi_python_register_wire_codec, METH_VARARGS, NULL},

    {"_initialize_loader", (PyCFunction)boltffi_python_initialize_loader, METH_O, NULL},
    {"_register_create_todo_body", (PyCFunction)boltffi_python_wrapper_register_create_todo_body, METH_FASTCALL, NULL},
    {"_register_create_user_body", (PyCFunction)boltffi_python_wrapper_register_create_user_body, METH_FASTCALL, NULL},
    {"_register_error_view", (PyCFunction)boltffi_python_wrapper_register_error_view, METH_FASTCALL, NULL},
    {"_register_pactum_command_spec", (PyCFunction)boltffi_python_wrapper_register_pactum_command_spec, METH_FASTCALL, NULL},
    {"_register_pactum_field_schema", (PyCFunction)boltffi_python_wrapper_register_pactum_field_schema, METH_FASTCALL, NULL},
    {"_register_pactum_invariant_spec", (PyCFunction)boltffi_python_wrapper_register_pactum_invariant_spec, METH_FASTCALL, NULL},
    {"_register_pactum_issue", (PyCFunction)boltffi_python_wrapper_register_pactum_issue, METH_FASTCALL, NULL},
    {"_register_pactum_operation_spec", (PyCFunction)boltffi_python_wrapper_register_pactum_operation_spec, METH_FASTCALL, NULL},
    {"_register_pactum_route", (PyCFunction)boltffi_python_wrapper_register_pactum_route, METH_FASTCALL, NULL},
    {"_register_todo_list_view", (PyCFunction)boltffi_python_wrapper_register_todo_list_view, METH_FASTCALL, NULL},
    {"_register_todo_urgency", (PyCFunction)boltffi_python_wrapper_register_todo_urgency, METH_FASTCALL, NULL},
    {"_register_todo_view", (PyCFunction)boltffi_python_wrapper_register_todo_view, METH_FASTCALL, NULL},
    {"_register_update_todo_body", (PyCFunction)boltffi_python_wrapper_register_update_todo_body, METH_FASTCALL, NULL},
    {"_register_user_list_view", (PyCFunction)boltffi_python_wrapper_register_user_list_view, METH_FASTCALL, NULL},
    {"_register_user_view", (PyCFunction)boltffi_python_wrapper_register_user_view, METH_FASTCALL, NULL},
    {"_register_endpoint", (PyCFunction)boltffi_python_wrapper_register_endpoint, METH_FASTCALL, NULL},
    {"_register_host_format", (PyCFunction)boltffi_python_wrapper_register_host_format, METH_FASTCALL, NULL},
    {"_register_pactum_bind_error", (PyCFunction)boltffi_python_wrapper_register_pactum_bind_error, METH_FASTCALL, NULL},
    {"_register_pactum_path_segment", (PyCFunction)boltffi_python_wrapper_register_pactum_path_segment, METH_FASTCALL, NULL},
    {"_register_pactum_path_style", (PyCFunction)boltffi_python_wrapper_register_pactum_path_style, METH_FASTCALL, NULL},
    {"contract_agent_tools_json_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract30contract_agent_tools_json_host, METH_FASTCALL, NULL},
    {"contract_idl_json_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract22contract_idl_json_host, METH_FASTCALL, NULL},
    {"contract_json_schema_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract25contract_json_schema_host, METH_FASTCALL, NULL},
    {"contract_openapi_json_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract26contract_openapi_json_host, METH_FASTCALL, NULL},
    {"contract_operations_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract24contract_operations_host, METH_FASTCALL, NULL},
    {"contract_typescript_client_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract31contract_typescript_client_host, METH_FASTCALL, NULL},
    {"contract_typescript_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract24contract_typescript_host, METH_FASTCALL, NULL},
    {"decode_create_todo_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28decode_create_todo_body_host, METH_FASTCALL, NULL},
    {"decode_create_user_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28decode_create_user_body_host, METH_FASTCALL, NULL},
    {"decode_create_user_body_server_async_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract41decode_create_user_body_server_async_host, METH_FASTCALL, NULL},
    {"decode_create_user_body_server_async_host__poll", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_poll, METH_FASTCALL, NULL},
    {"decode_create_user_body_server_async_host__complete", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_complete, METH_O, NULL},
    {"decode_create_user_body_server_async_host__panic_message", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_panic_message, METH_O, NULL},
    {"decode_create_user_body_server_async_host__cancel", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_cancel, METH_O, NULL},
    {"decode_create_user_body_server_async_host__free", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract41decode_create_user_body_server_async_host_free, METH_O, NULL},
    {"decode_create_user_body_server_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract35decode_create_user_body_server_host, METH_FASTCALL, NULL},
    {"decode_error_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract22decode_error_view_host, METH_FASTCALL, NULL},
    {"decode_todo_list_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract26decode_todo_list_view_host, METH_FASTCALL, NULL},
    {"decode_todo_urgency_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract24decode_todo_urgency_host, METH_FASTCALL, NULL},
    {"decode_todo_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract21decode_todo_view_host, METH_FASTCALL, NULL},
    {"decode_update_todo_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28decode_update_todo_body_host, METH_FASTCALL, NULL},
    {"decode_user_list_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract26decode_user_list_view_host, METH_FASTCALL, NULL},
    {"decode_user_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract21decode_user_view_host, METH_FASTCALL, NULL},
    {"encode_create_todo_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28encode_create_todo_body_host, METH_FASTCALL, NULL},
    {"encode_create_user_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28encode_create_user_body_host, METH_FASTCALL, NULL},
    {"encode_create_user_body_server_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract35encode_create_user_body_server_host, METH_FASTCALL, NULL},
    {"encode_error_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract22encode_error_view_host, METH_FASTCALL, NULL},
    {"encode_todo_list_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract26encode_todo_list_view_host, METH_FASTCALL, NULL},
    {"encode_todo_urgency_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract24encode_todo_urgency_host, METH_FASTCALL, NULL},
    {"encode_todo_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract21encode_todo_view_host, METH_FASTCALL, NULL},
    {"encode_update_todo_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28encode_update_todo_body_host, METH_FASTCALL, NULL},
    {"encode_user_list_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract26encode_user_list_view_host, METH_FASTCALL, NULL},
    {"encode_user_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract21encode_user_view_host, METH_FASTCALL, NULL},
    {"evaluate_todo_urgency", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract21evaluate_todo_urgency, METH_FASTCALL, NULL},
    {"format_path", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract11format_path, METH_FASTCALL, NULL},
    {"route_of", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract8route_of, METH_FASTCALL, NULL},
    {"route_with", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract10route_with, METH_FASTCALL, NULL},
    {"validate_create_todo_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract30validate_create_todo_body_host, METH_FASTCALL, NULL},
    {"validate_create_user_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract30validate_create_user_body_host, METH_FASTCALL, NULL},
    {"validate_create_user_body_server_async_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract43validate_create_user_body_server_async_host, METH_FASTCALL, NULL},
    {"validate_create_user_body_server_async_host__poll", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_poll, METH_FASTCALL, NULL},
    {"validate_create_user_body_server_async_host__complete", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_complete, METH_O, NULL},
    {"validate_create_user_body_server_async_host__panic_message", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_panic_message, METH_O, NULL},
    {"validate_create_user_body_server_async_host__cancel", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_cancel, METH_O, NULL},
    {"validate_create_user_body_server_async_host__free", (PyCFunction)boltffi_python_callable_wrapper_boltffi_async_function_14todos_contract43validate_create_user_body_server_async_host_free, METH_O, NULL},
    {"validate_create_user_body_server_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract37validate_create_user_body_server_host, METH_FASTCALL, NULL},
    {"validate_error_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract24validate_error_view_host, METH_FASTCALL, NULL},
    {"validate_todo_draft", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract19validate_todo_draft, METH_FASTCALL, NULL},
    {"validate_todo_list_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28validate_todo_list_view_host, METH_FASTCALL, NULL},
    {"validate_todo_urgency_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract26validate_todo_urgency_host, METH_FASTCALL, NULL},
    {"validate_todo_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract23validate_todo_view_host, METH_FASTCALL, NULL},
    {"validate_update_todo_body_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract30validate_update_todo_body_host, METH_FASTCALL, NULL},
    {"validate_user_list_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract28validate_user_list_view_host, METH_FASTCALL, NULL},
    {"validate_user_view_host", (PyCFunction)boltffi_python_callable_wrapper_boltffi_function_14todos_contract23validate_user_view_host, METH_FASTCALL, NULL},
    {NULL, NULL, 0, NULL}
};

static struct PyModuleDef boltffi_python_module = {
    PyModuleDef_HEAD_INIT,
    "_native",
    NULL,
    -1,
    boltffi_python_methods,
    NULL,
    NULL,
    NULL,
    boltffi_python_free_module
};

PyMODINIT_FUNC PyInit__native(void) {
    PyObject *module = PyModule_Create(&boltffi_python_module);
    if (module == NULL) {
        return NULL;
    }
    return module;
}