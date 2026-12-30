#include <jni.h>
#include <stdint.h>
#include <stdbool.h>
#include <limits.h>
#include <string.h>
#include <stdlib.h>
#if defined(__ANDROID__)
#include <pthread.h>
#endif

#include "group-chat-contract.h"
static void boltffi_jni_throw_runtime(JNIEnv *env, const char *message) {
    jclass exception_class = (*env)->FindClass(env, "java/lang/RuntimeException");
    if (exception_class == NULL) {
        return;
    }
    (*env)->ThrowNew(env, exception_class, message);
    (*env)->DeleteLocalRef(env, exception_class);
}

static void boltffi_jni_throw_illegal_argument(JNIEnv *env, const char *message) {
    jclass exception_class = (*env)->FindClass(env, "java/lang/IllegalArgumentException");
    if (exception_class == NULL) {
        return;
    }
    (*env)->ThrowNew(env, exception_class, message);
    (*env)->DeleteLocalRef(env, exception_class);
}

static void boltffi_jni_throw_error_buffer(JNIEnv *env, FfiBuf_u8 buffer) {
    if (buffer.len > ((uintptr_t)INT32_MAX)) {
        boltffi_free_buf(buffer);
        boltffi_jni_throw_runtime(env, "BoltFFI error buffer was too large");
        return;
    }
    jbyteArray bytes = (*env)->NewByteArray(env, (jsize)buffer.len);
    if (bytes != NULL && buffer.len != 0) {
        (*env)->SetByteArrayRegion(env, bytes, 0, (jsize)buffer.len, (const jbyte *)buffer.ptr);
    }
    boltffi_free_buf(buffer);
    if (bytes == NULL || (*env)->ExceptionCheck(env)) {
        return;
    }
    jclass exception_class = (*env)->FindClass(env, "pactum/group_chat_contract/BoltFfiErrorBufferException");
    if (exception_class == NULL) {
        (*env)->DeleteLocalRef(env, bytes);
        return;
    }
    jmethodID constructor = (*env)->GetMethodID(env, exception_class, "<init>", "([B)V");
    if (constructor == NULL) {
        (*env)->DeleteLocalRef(env, exception_class);
        (*env)->DeleteLocalRef(env, bytes);
        return;
    }
    jthrowable exception = (jthrowable)(*env)->NewObject(env, exception_class, constructor, bytes);
    if (exception != NULL) {
        (*env)->Throw(env, exception);
        (*env)->DeleteLocalRef(env, exception);
    }
    (*env)->DeleteLocalRef(env, exception_class);
    (*env)->DeleteLocalRef(env, bytes);
}

static void boltffi_jni_throw_outcome(JNIEnv *env, uint8_t outcome, FfiBuf_u8 error) {
    if (outcome == 1) {
        boltffi_jni_throw_error_buffer(env, error);
        return;
    }
    boltffi_free_buf(error);
    boltffi_jni_throw_runtime(env, "BoltFFI rejected the call arguments");
}

static jbyteArray boltffi_jni_buffer_to_byte_array(JNIEnv *env, FfiBuf_u8 buffer) {
    if (buffer.ptr == NULL) {
        if (buffer.len != 0) {
            boltffi_jni_throw_runtime(env, "BoltFFI buffer pointer was null with non-zero length");
            return NULL;
        }
        return (*env)->NewByteArray(env, 0);
    }
    if (buffer.len > (uintptr_t)INT32_MAX) {
        boltffi_free_buf(buffer);
        boltffi_jni_throw_runtime(env, "BoltFFI buffer too large for Java byte array");
        return NULL;
    }
    jbyteArray array = (*env)->NewByteArray(env, (jsize)buffer.len);
    if (array == NULL) {
        boltffi_free_buf(buffer);
        return NULL;
    }
    (*env)->SetByteArrayRegion(env, array, 0, (jsize)buffer.len, (const jbyte *)buffer.ptr);
    boltffi_free_buf(buffer);
    if ((*env)->ExceptionCheck(env)) {
        (*env)->DeleteLocalRef(env, array);
        return NULL;
    }
    return array;
}

static inline jbyteArray boltffi_jni_bytes_to_byte_array(JNIEnv *env, const uint8_t *bytes, uintptr_t len) {
    if (bytes == NULL && len != 0) {
        boltffi_jni_throw_runtime(env, "BoltFFI byte slice pointer was null with non-zero length");
        return NULL;
    }
    if (len > (uintptr_t)INT32_MAX) {
        boltffi_jni_throw_runtime(env, "BoltFFI byte slice too large for Java byte array");
        return NULL;
    }
    jbyteArray array = (*env)->NewByteArray(env, (jsize)len);
    if (array == NULL) {
        return NULL;
    }
    if (len != 0) {
        (*env)->SetByteArrayRegion(env, array, 0, (jsize)len, (const jbyte *)bytes);
    }
    return array;
}

static inline FfiBuf_u8 boltffi_jni_byte_array_to_buffer(JNIEnv *env, jbyteArray array) {
    FfiBuf_u8 empty = {0};
    if (array == NULL) {
        boltffi_jni_throw_runtime(env, "BoltFFI byte array return was null");
        return empty;
    }
    jsize len = (*env)->GetArrayLength(env, array);
    if (len == 0) {
        return empty;
    }
    FfiBuf_u8 buffer = boltffi_buf_with_len((uintptr_t)len);
    if (buffer.ptr == NULL) {
        boltffi_jni_throw_runtime(env, "failed to allocate BoltFFI byte array return");
        return empty;
    }
    (*env)->GetByteArrayRegion(env, array, 0, len, (jbyte *)buffer.ptr);
    return buffer;
}

static bool boltffi_jni_read_record(JNIEnv *env, jbyteArray array, uintptr_t expected_len, void *output) {
    if (array == NULL) {
        boltffi_jni_throw_illegal_argument(env, "BoltFFI record byte array argument was null");
        return false;
    }
    jsize len = (*env)->GetArrayLength(env, array);
    if ((uintptr_t)len != expected_len) {
        boltffi_jni_throw_illegal_argument(env, "BoltFFI record byte array length did not match the C record size");
        return false;
    }
    (*env)->GetByteArrayRegion(env, array, 0, len, (jbyte *)output);
    return !(*env)->ExceptionCheck(env);
}

static jbyteArray boltffi_jni_record_to_byte_array(JNIEnv *env, const void *record, uintptr_t len) {
    if (len > (uintptr_t)INT32_MAX) {
        boltffi_jni_throw_runtime(env, "BoltFFI record too large for Java byte array");
        return NULL;
    }
    jbyteArray array = (*env)->NewByteArray(env, (jsize)len);
    if (array == NULL) {
        return NULL;
    }
    (*env)->SetByteArrayRegion(env, array, 0, (jsize)len, (const jbyte *)record);
    if ((*env)->ExceptionCheck(env)) {
        (*env)->DeleteLocalRef(env, array);
        return NULL;
    }
    return array;
}

static bool boltffi_jni_direct_buffer_address(JNIEnv *env, jobject buffer, jlong required_capacity, void **address) {
    if (buffer == NULL) {
        boltffi_jni_throw_illegal_argument(env, "BoltFFI direct buffer argument was null");
        return false;
    }
    if (required_capacity < 0) {
        boltffi_jni_throw_illegal_argument(env, "BoltFFI direct buffer length was negative");
        return false;
    }
    jlong capacity = (*env)->GetDirectBufferCapacity(env, buffer);
    if (capacity < 0) {
        boltffi_jni_throw_illegal_argument(env, "BoltFFI argument was not a direct buffer");
        return false;
    }
    if (capacity < required_capacity) {
        boltffi_jni_throw_illegal_argument(env, "BoltFFI direct buffer capacity was too small");
        return false;
    }
    *address = (*env)->GetDirectBufferAddress(env, buffer);
    if (*address == NULL && required_capacity != 0) {
        boltffi_jni_throw_illegal_argument(env, "BoltFFI direct buffer address was unavailable");
        return false;
    }
    return true;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract30contract_1agent_1tools_1json_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract30contract_agent_tools_json_host();

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract22contract_1idl_1json_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract22contract_idl_json_host();

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract25contract_1json_1schema_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract25contract_json_schema_host();

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract26contract_1openapi_1json_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract26contract_openapi_json_host();

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract24contract_1operations_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    (void)env;
    FfiBuf_u8 __boltffi_result = boltffi_function_19group_chat_contract24contract_operations_host();

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract31contract_1typescript_1client_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract31contract_typescript_client_host();

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract24contract_1typescript_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract24contract_typescript_host();

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract29decode_1create_1group_1body_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract29decode_create_group_body_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract25decode_1group_1command_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract25decode_group_command_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract23decode_1group_1event_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract23decode_group_event_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract29decode_1group_1joined_1view_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract29decode_group_joined_view_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract27decode_1group_1list_1view_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract27decode_group_list_view_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract29decode_1group_1message_1ack_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible____GroupMessageAck __boltffi_fallible = boltffi_function_19group_chat_contract29decode_group_message_ack_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    ___GroupMessageAck __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_record_to_byte_array(env, &__boltffi_result, (uintptr_t)sizeof(__boltffi_result));
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract23decode_1group_1reply_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract23decode_group_reply_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract30decode_1group_1server_1frame_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract30decode_group_server_frame_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract22decode_1group_1view_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract22decode_group_view_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract19decode_1ok_1view_1host(JNIEnv *env, jclass cls, jobject bytes, jint __boltffi_bytes_len, jint format) {
    (void)cls;

    void *__boltffi_bytes_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, bytes, (jlong)__boltffi_bytes_len, &__boltffi_bytes_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible____OkView __boltffi_fallible = boltffi_function_19group_chat_contract19decode_ok_view_host(boltffi_span((const uint8_t *)__boltffi_bytes_ptr, (uintptr_t)__boltffi_bytes_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    ___OkView __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_record_to_byte_array(env, &__boltffi_result, (uintptr_t)sizeof(__boltffi_result));
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract29encode_1create_1group_1body_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract29encode_create_group_body_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract25encode_1group_1command_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract25encode_group_command_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract23encode_1group_1event_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract23encode_group_event_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract29encode_1group_1joined_1view_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract29encode_group_joined_view_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract27encode_1group_1list_1view_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract27encode_group_list_view_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract29encode_1group_1message_1ack_1host(JNIEnv *env, jclass cls, jobject value, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;
    ___GroupMessageAck __boltffi_value_value;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)sizeof(___GroupMessageAck), &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }
    memcpy(&__boltffi_value_value, __boltffi_value_ptr, sizeof(___GroupMessageAck));

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract29encode_group_message_ack_host(__boltffi_value_value, (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract23encode_1group_1reply_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract23encode_group_reply_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract30encode_1group_1server_1frame_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract30encode_group_server_frame_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract22encode_1group_1view_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract22encode_group_view_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len), (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract19encode_1ok_1view_1host(JNIEnv *env, jclass cls, jobject value, jint format) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;
    ___OkView __boltffi_value_value;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)sizeof(___OkView), &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }
    memcpy(&__boltffi_value_value, __boltffi_value_ptr, sizeof(___OkView));

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract19encode_ok_view_host(__boltffi_value_value, (___HostFormat)format);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract11format_1path(JNIEnv *env, jclass cls, jint endpoint, jobject args, jint __boltffi_args_len) {
    (void)cls;

    void *__boltffi_args_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, args, (jlong)__boltffi_args_len, &__boltffi_args_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract11format_path((___Endpoint)endpoint, boltffi_span((const uint8_t *)__boltffi_args_ptr, (uintptr_t)__boltffi_args_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract26group_1command_1catalog_1host(JNIEnv *env, jclass cls) {
    (void)cls;

    (void)env;
    FfiBuf_u8 __boltffi_result = boltffi_function_19group_chat_contract26group_command_catalog_host();

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract8route_1of(JNIEnv *env, jclass cls, jint endpoint) {
    (void)cls;

    (void)env;
    FfiBuf_u8 __boltffi_result = boltffi_function_19group_chat_contract8route_of((___Endpoint)endpoint);

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract10route_1with(JNIEnv *env, jclass cls, jint endpoint, jint style) {
    (void)cls;

    (void)env;
    FfiBuf_u8 __boltffi_result = boltffi_function_19group_chat_contract10route_with((___Endpoint)endpoint, (___PactumPathStyle)style);

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract31validate_1create_1group_1body_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract31validate_create_group_body_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract27validate_1group_1command_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract27validate_group_command_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract25validate_1group_1event_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract25validate_group_event_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract31validate_1group_1joined_1view_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract31validate_group_joined_view_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract29validate_1group_1list_1view_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract29validate_group_list_view_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract31validate_1group_1message_1ack_1host(JNIEnv *env, jclass cls, jobject value) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;
    ___GroupMessageAck __boltffi_value_value;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)sizeof(___GroupMessageAck), &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }
    memcpy(&__boltffi_value_value, __boltffi_value_ptr, sizeof(___GroupMessageAck));

    FfiFallible____GroupMessageAck __boltffi_fallible = boltffi_function_19group_chat_contract31validate_group_message_ack_host(__boltffi_value_value);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    ___GroupMessageAck __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_record_to_byte_array(env, &__boltffi_result, (uintptr_t)sizeof(__boltffi_result));
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract25validate_1group_1reply_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract25validate_group_reply_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract32validate_1group_1server_1frame_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract32validate_group_server_frame_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract24validate_1group_1view_1host(JNIEnv *env, jclass cls, jobject value, jint __boltffi_value_len) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)__boltffi_value_len, &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }

    FfiFallible_FfiBuf_u8 __boltffi_fallible = boltffi_function_19group_chat_contract24validate_group_view_host(boltffi_span((const uint8_t *)__boltffi_value_ptr, (uintptr_t)__boltffi_value_len));

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    FfiBuf_u8 __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_buffer_to_byte_array(env, __boltffi_result);
__boltffi_error:
    return NULL;
}

JNIEXPORT jbyteArray JNICALL Java_pactum_group_1chat_1contract_Native_boltffi_1function_119group_1chat_1contract21validate_1ok_1view_1host(JNIEnv *env, jclass cls, jobject value) {
    (void)cls;

    void *__boltffi_value_ptr = NULL;
    ___OkView __boltffi_value_value;

    if (!boltffi_jni_direct_buffer_address(env, value, (jlong)sizeof(___OkView), &__boltffi_value_ptr)) {
        goto __boltffi_error;
    }
    memcpy(&__boltffi_value_value, __boltffi_value_ptr, sizeof(___OkView));

    FfiFallible____OkView __boltffi_fallible = boltffi_function_19group_chat_contract21validate_ok_view_host(__boltffi_value_value);

    if (__boltffi_fallible.outcome != 0) {
        boltffi_jni_throw_outcome(env, __boltffi_fallible.outcome, __boltffi_fallible.error);
        return NULL;
    }
    ___OkView __boltffi_result = __boltffi_fallible.success;

    return boltffi_jni_record_to_byte_array(env, &__boltffi_result, (uintptr_t)sizeof(__boltffi_result));
__boltffi_error:
    return NULL;
}
