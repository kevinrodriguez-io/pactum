#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#if defined(_MSC_VER)
#include <intrin.h>
#elif !defined(__cplusplus)
#include <stdatomic.h>
#endif

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    int32_t code;
} FfiStatus;

#ifdef __cplusplus
static inline FfiStatus boltffi_status_from_code(int32_t code) {
    FfiStatus status = { code };
    return status;
}
#define FFI_STATUS_OK boltffi_status_from_code(0)
#define FFI_STATUS_NULL_POINTER boltffi_status_from_code(1)
#define FFI_STATUS_BUFFER_TOO_SMALL boltffi_status_from_code(2)
#define FFI_STATUS_INVALID_ARG boltffi_status_from_code(3)
#define FFI_STATUS_CANCELLED boltffi_status_from_code(4)
#define FFI_STATUS_INTERNAL_ERROR boltffi_status_from_code(100)
#else
#define FFI_STATUS_OK ((FfiStatus){0})
#define FFI_STATUS_NULL_POINTER ((FfiStatus){1})
#define FFI_STATUS_BUFFER_TOO_SMALL ((FfiStatus){2})
#define FFI_STATUS_INVALID_ARG ((FfiStatus){3})
#define FFI_STATUS_CANCELLED ((FfiStatus){4})
#define FFI_STATUS_INTERNAL_ERROR ((FfiStatus){100})
#endif

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
    uintptr_t cap;
    uintptr_t align;
} FfiBuf_u8;

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
    uintptr_t cap;
} FfiString;

typedef struct {
    FfiString message;
} FfiError;

typedef struct {
    const uint8_t *ptr;
    uintptr_t len;
} FfiSpan;

static inline FfiSpan boltffi_span(const uint8_t *ptr, uintptr_t len) {
    FfiSpan span;
    span.ptr = ptr;
    span.len = len;
    return span;
}

typedef struct {
    uint8_t *ptr;
    uintptr_t len;
} FfiSpanMut;

static inline FfiSpanMut boltffi_span_mut(uint8_t *ptr, uintptr_t len) {
    FfiSpanMut span;
    span.ptr = ptr;
    span.len = len;
    return span;
}

typedef struct {
    FfiSpan input;
    FfiBuf_u8 output;
} FfiWriteback;

static inline FfiWriteback boltffi_writeback(const uint8_t *ptr, uintptr_t len) {
    FfiWriteback writeback;
    writeback.input = boltffi_span(ptr, len);
    writeback.output.ptr = NULL;
    writeback.output.len = 0;
    writeback.output.cap = 0;
    writeback.output.align = 0;
    return writeback;
}

typedef const void *RustFutureHandle;
typedef int8_t StreamPollResult;
typedef int32_t WaitResult;
typedef void (*RustFutureContinuationCallback)(uint64_t callback_data, int8_t poll_result);
typedef void (*StreamContinuationCallback)(uint64_t callback_data, StreamPollResult result);

#if defined(_MSC_VER)
static inline bool boltffi_atomic_u8_cas(uint8_t *state, uint8_t expected, uint8_t desired) {
    return _InterlockedCompareExchange8((volatile char *)state, (char)desired, (char)expected) == (char)expected;
}

static inline uint64_t boltffi_atomic_u64_exchange(uint64_t *slot, uint64_t value) {
    return (uint64_t)_InterlockedExchange64((volatile __int64 *)slot, (__int64)value);
}

static inline bool boltffi_atomic_u64_cas(uint64_t *slot, uint64_t expected, uint64_t desired) {
    return (uint64_t)_InterlockedCompareExchange64((volatile __int64 *)slot, (__int64)desired, (__int64)expected) == expected;
}

static inline uint64_t boltffi_atomic_u64_load(uint64_t *slot) {
    return (uint64_t)_InterlockedCompareExchange64((volatile __int64 *)slot, 0, 0);
}
#elif defined(__cplusplus) && (defined(__clang__) || defined(__GNUC__))
static inline bool boltffi_atomic_u8_cas(uint8_t *state, uint8_t expected, uint8_t desired) {
    return __atomic_compare_exchange_n(state, &expected, desired, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);
}

static inline uint64_t boltffi_atomic_u64_exchange(uint64_t *slot, uint64_t value) {
    return __atomic_exchange_n(slot, value, __ATOMIC_ACQ_REL);
}

static inline bool boltffi_atomic_u64_cas(uint64_t *slot, uint64_t expected, uint64_t desired) {
    return __atomic_compare_exchange_n(slot, &expected, desired, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);
}

static inline uint64_t boltffi_atomic_u64_load(uint64_t *slot) {
    return __atomic_load_n(slot, __ATOMIC_ACQUIRE);
}
#elif defined(__cplusplus)
#error "BoltFFI C++ atomics require GCC, Clang, or MSVC"
#else
static inline bool boltffi_atomic_u8_cas(uint8_t *state, uint8_t expected, uint8_t desired) {
    return atomic_compare_exchange_strong_explicit((_Atomic uint8_t *)state, &expected, desired, memory_order_acq_rel, memory_order_acquire);
}

static inline uint64_t boltffi_atomic_u64_exchange(uint64_t *slot, uint64_t value) {
    return atomic_exchange_explicit((_Atomic uint64_t *)slot, value, memory_order_acq_rel);
}

static inline bool boltffi_atomic_u64_cas(uint64_t *slot, uint64_t expected, uint64_t desired) {
    return atomic_compare_exchange_strong_explicit((_Atomic uint64_t *)slot, &expected, desired, memory_order_acq_rel, memory_order_acquire);
}

static inline uint64_t boltffi_atomic_u64_load(uint64_t *slot) {
    return atomic_load_explicit((_Atomic uint64_t *)slot, memory_order_acquire);
}
#endif

typedef struct {
    uint64_t handle;
    const void *vtable;
} BoltFFICallbackHandle;

void boltffi_free_string(FfiString string);
void boltffi_free_buf(FfiBuf_u8 buf);
FfiString boltffi_buf_into_string(FfiBuf_u8 buf);
FfiBuf_u8 boltffi_buf_from_bytes(const uint8_t *ptr, uintptr_t len);
FfiBuf_u8 boltffi_buf_with_len(uintptr_t len);
FfiBuf_u8 boltffi_callback_error(const uint8_t *message, uintptr_t length);
FfiStatus boltffi_last_error_message(FfiString *out);
void boltffi_clear_last_error(void);
typedef struct {
    bool ok;
} ___OkView;
typedef uint32_t ___BoardCommand;
#define BOARD_COMMAND_MOVE_CARD ((___BoardCommand)0)
#define BOARD_COMMAND_ASSIGN_CARD ((___BoardCommand)1)
typedef uint32_t ___BoardEvent;
#define BOARD_EVENT_CARD_CREATED ((___BoardEvent)0)
#define BOARD_EVENT_CARD_UPDATED ((___BoardEvent)1)
#define BOARD_EVENT_CARD_DELETED ((___BoardEvent)2)
typedef uint32_t ___BoardReply;
#define BOARD_REPLY_CARD_VIEW ((___BoardReply)0)
typedef uint32_t ___BoardServerFrame;
#define BOARD_SERVER_FRAME_EVENT ((___BoardServerFrame)0)
#define BOARD_SERVER_FRAME_ERROR ((___BoardServerFrame)1)
typedef int32_t ___Endpoint;
#define ENDPOINT_LIST_CARDS ((___Endpoint)0)
#define ENDPOINT_CREATE_CARD ((___Endpoint)1)
#define ENDPOINT_DELETE_CARD ((___Endpoint)2)
typedef int32_t ___HostFormat;
#define HOST_FORMAT_BINARY ((___HostFormat)0)
#define HOST_FORMAT_JSON ((___HostFormat)1)
typedef uint32_t ___PactumBindError;
#define PACTUM_BIND_ERROR_FRAME_TOO_LARGE ((___PactumBindError)0)
#define PACTUM_BIND_ERROR_CODEC ((___PactumBindError)1)
#define PACTUM_BIND_ERROR_INVALID ((___PactumBindError)2)
#define PACTUM_BIND_ERROR_HOST ((___PactumBindError)3)
typedef uint32_t ___PactumPathSegment;
#define PACTUM_PATH_SEGMENT_STATIC ((___PactumPathSegment)0)
#define PACTUM_PATH_SEGMENT_PARAM ((___PactumPathSegment)1)
#define PACTUM_PATH_SEGMENT_WILDCARD ((___PactumPathSegment)2)
typedef int32_t ___PactumPathStyle;
#define PACTUM_PATH_STYLE_BRACE ((___PactumPathStyle)0)
#define PACTUM_PATH_STYLE_BRACE_STAR ((___PactumPathStyle)1)
#define PACTUM_PATH_STYLE_BRACE_DOTS ((___PactumPathStyle)2)
#define PACTUM_PATH_STYLE_BRACE_PATH ((___PactumPathStyle)3)
#define PACTUM_PATH_STYLE_COLON_STAR ((___PactumPathStyle)4)
#define PACTUM_PATH_STYLE_COLON_WILDCARD ((___PactumPathStyle)5)
#define PACTUM_PATH_STYLE_ANGLE ((___PactumPathStyle)6)
typedef struct {
    uint8_t outcome;
    FfiBuf_u8 success;
    FfiBuf_u8 error;
} FfiFallible_FfiBuf_u8;
typedef struct {
    uint8_t outcome;
    ___OkView success;
    FfiBuf_u8 error;
} FfiFallible____OkView;
FfiBuf_u8 boltffi_function_15kanban_contract20allowed_next_columns(FfiSpan current_column, FfiSpan assignee, uint32_t doing_count);
FfiBuf_u8 boltffi_function_15kanban_contract26board_command_catalog_host(void);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract30contract_agent_tools_json_host(void);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract22contract_idl_json_host(void);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract25contract_json_schema_host(void);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract26contract_openapi_json_host(void);
FfiBuf_u8 boltffi_function_15kanban_contract24contract_operations_host(void);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract31contract_typescript_client_host(void);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract24contract_typescript_host(void);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract25decode_board_command_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract23decode_board_event_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract23decode_board_reply_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract30decode_board_server_frame_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract26decode_card_list_view_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract21decode_card_view_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract28decode_create_card_body_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract22decode_error_view_host(FfiSpan bytes, ___HostFormat format);
FfiFallible____OkView boltffi_function_15kanban_contract19decode_ok_view_host(FfiSpan bytes, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract25encode_board_command_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract23encode_board_event_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract23encode_board_reply_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract30encode_board_server_frame_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract26encode_card_list_view_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract21encode_card_view_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract28encode_create_card_body_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract22encode_error_view_host(FfiSpan value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract19encode_ok_view_host(___OkView value, ___HostFormat format);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract11format_path(___Endpoint endpoint, FfiSpan args);
FfiBuf_u8 boltffi_function_15kanban_contract8route_of(___Endpoint endpoint);
FfiBuf_u8 boltffi_function_15kanban_contract10route_with(___Endpoint endpoint, ___PactumPathStyle style);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract27validate_board_command_host(FfiSpan value);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract25validate_board_event_host(FfiSpan value);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract25validate_board_reply_host(FfiSpan value);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract32validate_board_server_frame_host(FfiSpan value);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract19validate_card_draft(FfiSpan title, FfiSpan column, FfiSpan assignee, uint32_t doing_count);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract28validate_card_list_view_host(FfiSpan value);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract18validate_card_move(FfiSpan from_column, FfiSpan to_column, FfiSpan assignee, uint32_t doing_count);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract23validate_card_view_host(FfiSpan value);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract30validate_create_card_body_host(FfiSpan value);
FfiFallible_FfiBuf_u8 boltffi_function_15kanban_contract24validate_error_view_host(FfiSpan value);
FfiFallible____OkView boltffi_function_15kanban_contract21validate_ok_view_host(___OkView value);
uint32_t boltffi_function_15kanban_contract13wip_remaining(uint32_t doing_count);

#ifdef __cplusplus
}
#endif