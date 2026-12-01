package bookmarks_contract

// #include <bookmarks_contract.h>
import "C"

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"io"
	"math"
	"unsafe"
)

// This is needed, because as of go 1.24
// type RustBuffer C.RustBuffer cannot have methods,
// RustBuffer is treated as non-local type
type GoRustBuffer struct {
	inner C.RustBuffer
}

type RustBufferI interface {
	AsReader() *bytes.Reader
	Free()
	ToGoBytes() []byte
	Data() unsafe.Pointer
	Len() uint64
	Capacity() uint64
}

// C.RustBuffer fields exposed as an interface so they can be accessed in different Go packages.
// See https://github.com/golang/go/issues/13467
type ExternalCRustBuffer interface {
	Data() unsafe.Pointer
	Len() uint64
	Capacity() uint64
}

func RustBufferFromC(b C.RustBuffer) ExternalCRustBuffer {
	return GoRustBuffer{
		inner: b,
	}
}

func CFromRustBuffer(b ExternalCRustBuffer) C.RustBuffer {
	return C.RustBuffer{
		capacity: C.uint64_t(b.Capacity()),
		len:      C.uint64_t(b.Len()),
		data:     (*C.uchar)(b.Data()),
	}
}

func RustBufferFromExternal(b ExternalCRustBuffer) GoRustBuffer {
	return GoRustBuffer{
		inner: C.RustBuffer{
			capacity: C.uint64_t(b.Capacity()),
			len:      C.uint64_t(b.Len()),
			data:     (*C.uchar)(b.Data()),
		},
	}
}

func (cb GoRustBuffer) Capacity() uint64 {
	return uint64(cb.inner.capacity)
}

func (cb GoRustBuffer) Len() uint64 {
	return uint64(cb.inner.len)
}

func (cb GoRustBuffer) Data() unsafe.Pointer {
	return unsafe.Pointer(cb.inner.data)
}

func (cb GoRustBuffer) AsReader() *bytes.Reader {
	b := unsafe.Slice((*byte)(cb.inner.data), C.uint64_t(cb.inner.len))
	return bytes.NewReader(b)
}

func (cb GoRustBuffer) Free() {
	rustCall(func(status *C.RustCallStatus) bool {
		C.ffi_bookmarks_contract_rustbuffer_free(cb.inner, status)
		return false
	})
}

func (cb GoRustBuffer) ToGoBytes() []byte {
	return C.GoBytes(unsafe.Pointer(cb.inner.data), C.int(cb.inner.len))
}

func stringToRustBuffer(str string) C.RustBuffer {
	return bytesToRustBuffer([]byte(str))
}

func bytesToRustBuffer(b []byte) C.RustBuffer {
	if len(b) == 0 {
		return C.RustBuffer{}
	}
	// We can pass the pointer along here, as it is pinned
	// for the duration of this call
	foreign := C.ForeignBytes{
		len:  C.int(len(b)),
		data: (*C.uchar)(unsafe.Pointer(&b[0])),
	}

	return rustCall(func(status *C.RustCallStatus) C.RustBuffer {
		return C.ffi_bookmarks_contract_rustbuffer_from_bytes(foreign, status)
	})
}

type BufLifter[GoType any] interface {
	Lift(value RustBufferI) GoType
}

type BufLowerer[GoType any] interface {
	Lower(value GoType) C.RustBuffer
}

type BufReader[GoType any] interface {
	Read(reader io.Reader) GoType
}

type BufWriter[GoType any] interface {
	Write(writer io.Writer, value GoType)
}

func LowerIntoRustBuffer[GoType any](bufWriter BufWriter[GoType], value GoType) C.RustBuffer {
	// This might be not the most efficient way but it does not require knowing allocation size
	// beforehand
	var buffer bytes.Buffer
	bufWriter.Write(&buffer, value)

	bytes, err := io.ReadAll(&buffer)
	if err != nil {
		panic(fmt.Errorf("reading written data: %w", err))
	}
	return bytesToRustBuffer(bytes)
}

func LiftFromRustBuffer[GoType any](bufReader BufReader[GoType], rbuf RustBufferI) GoType {
	defer rbuf.Free()
	reader := rbuf.AsReader()
	item := bufReader.Read(reader)
	if reader.Len() > 0 {
		// TODO: Remove this
		leftover, _ := io.ReadAll(reader)
		panic(fmt.Errorf("Junk remaining in buffer after lifting: %s", string(leftover)))
	}
	return item
}

func rustCallWithError[E any, U any](converter BufReader[E], callback func(*C.RustCallStatus) U) (U, E) {
	var status C.RustCallStatus
	returnValue := callback(&status)
	err := checkCallStatus(converter, status)
	return returnValue, err
}

func checkCallStatus[E any](converter BufReader[E], status C.RustCallStatus) E {
	switch status.code {
	case 0:
		var zero E
		return zero
	case 1:
		return LiftFromRustBuffer(converter, GoRustBuffer{inner: status.errorBuf})
	case 2:
		// when the rust code sees a panic, it tries to construct a rustBuffer
		// with the message.  but if that code panics, then it just sends back
		// an empty buffer.
		if status.errorBuf.len > 0 {
			panic(fmt.Errorf("%s", FfiConverterStringINSTANCE.Lift(GoRustBuffer{inner: status.errorBuf})))
		} else {
			panic(fmt.Errorf("Rust panicked while handling Rust panic"))
		}
	default:
		panic(fmt.Errorf("unknown status code: %d", status.code))
	}
}

func checkCallStatusUnknown(status C.RustCallStatus) error {
	switch status.code {
	case 0:
		return nil
	case 1:
		panic(fmt.Errorf("function not returning an error returned an error"))
	case 2:
		// when the rust code sees a panic, it tries to construct a C.RustBuffer
		// with the message.  but if that code panics, then it just sends back
		// an empty buffer.
		if status.errorBuf.len > 0 {
			panic(fmt.Errorf("%s", FfiConverterStringINSTANCE.Lift(GoRustBuffer{
				inner: status.errorBuf,
			})))
		} else {
			panic(fmt.Errorf("Rust panicked while handling Rust panic"))
		}
	default:
		return fmt.Errorf("unknown status code: %d", status.code)
	}
}

func rustCall[U any](callback func(*C.RustCallStatus) U) U {
	returnValue, err := rustCallWithError[error](nil, callback)
	if err != nil {
		panic(err)
	}
	return returnValue
}

type NativeError interface {
	AsError() error
}

func writeInt8(writer io.Writer, value int8) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeUint8(writer io.Writer, value uint8) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeInt16(writer io.Writer, value int16) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeUint16(writer io.Writer, value uint16) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeInt32(writer io.Writer, value int32) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeUint32(writer io.Writer, value uint32) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeInt64(writer io.Writer, value int64) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeUint64(writer io.Writer, value uint64) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeFloat32(writer io.Writer, value float32) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func writeFloat64(writer io.Writer, value float64) {
	if err := binary.Write(writer, binary.BigEndian, value); err != nil {
		panic(err)
	}
}

func readInt8(reader io.Reader) int8 {
	var result int8
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readUint8(reader io.Reader) uint8 {
	var result uint8
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readInt16(reader io.Reader) int16 {
	var result int16
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readUint16(reader io.Reader) uint16 {
	var result uint16
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readInt32(reader io.Reader) int32 {
	var result int32
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readUint32(reader io.Reader) uint32 {
	var result uint32
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readInt64(reader io.Reader) int64 {
	var result int64
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readUint64(reader io.Reader) uint64 {
	var result uint64
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readFloat32(reader io.Reader) float32 {
	var result float32
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func readFloat64(reader io.Reader) float64 {
	var result float64
	if err := binary.Read(reader, binary.BigEndian, &result); err != nil {
		panic(err)
	}
	return result
}

func init() {

	uniffiCheckChecksums()
}

func uniffiCheckChecksums() {
	// Get the bindings contract version from our ComponentInterface
	bindingsContractVersion := 30
	// Get the scaffolding contract version by calling the into the dylib
	scaffoldingContractVersion := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint32_t {
		return C.ffi_bookmarks_contract_uniffi_contract_version()
	})
	if bindingsContractVersion != int(scaffoldingContractVersion) {
		// If this happens try cleaning and rebuilding your project
		panic("bookmarks_contract: UniFFI contract version mismatch")
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_bookmark_domain()
		})
		if checksum != 5229 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_bookmark_domain: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_bookmark_list_view_host()
		})
		if checksum != 18558 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_bookmark_list_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_bookmark_view_host()
		})
		if checksum != 50445 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_bookmark_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_create_bookmark_body_host()
		})
		if checksum != 53453 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_create_bookmark_body_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_error_view_host()
		})
		if checksum != 50613 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_error_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_ok_view_host()
		})
		if checksum != 58203 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_ok_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_bookmark_list_view_host()
		})
		if checksum != 3468 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_bookmark_list_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_bookmark_view_host()
		})
		if checksum != 3412 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_bookmark_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_create_bookmark_body_host()
		})
		if checksum != 32751 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_create_bookmark_body_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_error_view_host()
		})
		if checksum != 53270 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_error_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_ok_view_host()
		})
		if checksum != 40379 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_ok_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_agent_tools_json_host()
		})
		if checksum != 34340 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_agent_tools_json_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_idl_json_host()
		})
		if checksum != 54026 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_idl_json_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_json_schema_host()
		})
		if checksum != 19651 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_json_schema_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_openapi_json_host()
		})
		if checksum != 19048 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_openapi_json_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_operations_host()
		})
		if checksum != 31532 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_operations_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_typescript_host()
		})
		if checksum != 60891 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_typescript_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_format_path()
		})
		if checksum != 25491 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_format_path: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_route_of()
		})
		if checksum != 13138 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_route_of: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_route_with()
		})
		if checksum != 42176 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_route_with: UniFFI API checksum mismatch")
		}
	}
}

type FfiConverterUint8 struct{}

var FfiConverterUint8INSTANCE = FfiConverterUint8{}

func (FfiConverterUint8) Lower(value uint8) C.uint8_t {
	return C.uint8_t(value)
}

func (FfiConverterUint8) Write(writer io.Writer, value uint8) {
	writeUint8(writer, value)
}

func (FfiConverterUint8) Lift(value C.uint8_t) uint8 {
	return uint8(value)
}

func (FfiConverterUint8) Read(reader io.Reader) uint8 {
	return readUint8(reader)
}

type FfiDestroyerUint8 struct{}

func (FfiDestroyerUint8) Destroy(_ uint8) {}

type FfiConverterUint16 struct{}

var FfiConverterUint16INSTANCE = FfiConverterUint16{}

func (FfiConverterUint16) Lower(value uint16) C.uint16_t {
	return C.uint16_t(value)
}

func (FfiConverterUint16) Write(writer io.Writer, value uint16) {
	writeUint16(writer, value)
}

func (FfiConverterUint16) Lift(value C.uint16_t) uint16 {
	return uint16(value)
}

func (FfiConverterUint16) Read(reader io.Reader) uint16 {
	return readUint16(reader)
}

type FfiDestroyerUint16 struct{}

func (FfiDestroyerUint16) Destroy(_ uint16) {}

type FfiConverterUint64 struct{}

var FfiConverterUint64INSTANCE = FfiConverterUint64{}

func (FfiConverterUint64) Lower(value uint64) C.uint64_t {
	return C.uint64_t(value)
}

func (FfiConverterUint64) Write(writer io.Writer, value uint64) {
	writeUint64(writer, value)
}

func (FfiConverterUint64) Lift(value C.uint64_t) uint64 {
	return uint64(value)
}

func (FfiConverterUint64) Read(reader io.Reader) uint64 {
	return readUint64(reader)
}

type FfiDestroyerUint64 struct{}

func (FfiDestroyerUint64) Destroy(_ uint64) {}

type FfiConverterInt64 struct{}

var FfiConverterInt64INSTANCE = FfiConverterInt64{}

func (FfiConverterInt64) Lower(value int64) C.int64_t {
	return C.int64_t(value)
}

func (FfiConverterInt64) Write(writer io.Writer, value int64) {
	writeInt64(writer, value)
}

func (FfiConverterInt64) Lift(value C.int64_t) int64 {
	return int64(value)
}

func (FfiConverterInt64) Read(reader io.Reader) int64 {
	return readInt64(reader)
}

type FfiDestroyerInt64 struct{}

func (FfiDestroyerInt64) Destroy(_ int64) {}

type FfiConverterBool struct{}

var FfiConverterBoolINSTANCE = FfiConverterBool{}

func (FfiConverterBool) Lower(value bool) C.int8_t {
	if value {
		return C.int8_t(1)
	}
	return C.int8_t(0)
}

func (FfiConverterBool) Write(writer io.Writer, value bool) {
	if value {
		writeInt8(writer, 1)
	} else {
		writeInt8(writer, 0)
	}
}

func (FfiConverterBool) Lift(value C.int8_t) bool {
	return value != 0
}

func (FfiConverterBool) Read(reader io.Reader) bool {
	return readInt8(reader) != 0
}

type FfiDestroyerBool struct{}

func (FfiDestroyerBool) Destroy(_ bool) {}

type FfiConverterString struct{}

var FfiConverterStringINSTANCE = FfiConverterString{}

func (FfiConverterString) Lift(rb RustBufferI) string {
	defer rb.Free()
	reader := rb.AsReader()
	b, err := io.ReadAll(reader)
	if err != nil {
		panic(fmt.Errorf("reading reader: %w", err))
	}
	return string(b)
}

func (FfiConverterString) Read(reader io.Reader) string {
	length := readInt32(reader)
	buffer := make([]byte, length)
	read_length, err := reader.Read(buffer)
	if err != nil && err != io.EOF {
		panic(err)
	}
	if read_length != int(length) {
		panic(fmt.Errorf("bad read length when reading string, expected %d, read %d", length, read_length))
	}
	return string(buffer)
}

func (FfiConverterString) Lower(value string) C.RustBuffer {
	return stringToRustBuffer(value)
}

func (c FfiConverterString) LowerExternal(value string) ExternalCRustBuffer {
	return RustBufferFromC(stringToRustBuffer(value))
}

func (FfiConverterString) Write(writer io.Writer, value string) {
	if len(value) > math.MaxInt32 {
		panic("String is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	write_length, err := io.WriteString(writer, value)
	if err != nil {
		panic(err)
	}
	if write_length != len(value) {
		panic(fmt.Errorf("bad write length when writing string, expected %d, written %d", len(value), write_length))
	}
}

type FfiDestroyerString struct{}

func (FfiDestroyerString) Destroy(_ string) {}

type FfiConverterBytes struct{}

var FfiConverterBytesINSTANCE = FfiConverterBytes{}

func (c FfiConverterBytes) Lower(value []byte) C.RustBuffer {
	return LowerIntoRustBuffer[[]byte](c, value)
}

func (c FfiConverterBytes) LowerExternal(value []byte) ExternalCRustBuffer {
	return RustBufferFromC(c.Lower(value))
}

func (c FfiConverterBytes) Write(writer io.Writer, value []byte) {
	if len(value) > math.MaxInt32 {
		panic("[]byte is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	write_length, err := writer.Write(value)
	if err != nil {
		panic(err)
	}
	if write_length != len(value) {
		panic(fmt.Errorf("bad write length when writing []byte, expected %d, written %d", len(value), write_length))
	}
}

func (c FfiConverterBytes) Lift(rb RustBufferI) []byte {
	return LiftFromRustBuffer[[]byte](c, rb)
}

func (c FfiConverterBytes) Read(reader io.Reader) []byte {
	length := readInt32(reader)
	buffer := make([]byte, length)
	read_length, err := reader.Read(buffer)
	if err != nil && err != io.EOF {
		panic(err)
	}
	if read_length != int(length) {
		panic(fmt.Errorf("bad read length when reading []byte, expected %d, read %d", length, read_length))
	}
	return buffer
}

type FfiDestroyerBytes struct{}

func (FfiDestroyerBytes) Destroy(_ []byte) {}

type BookmarkListView struct {
	Bookmarks []BookmarkView
}

func (r *BookmarkListView) Destroy() {
	FfiDestroyerSequenceBookmarkView{}.Destroy(r.Bookmarks)
}

type FfiConverterBookmarkListView struct{}

var FfiConverterBookmarkListViewINSTANCE = FfiConverterBookmarkListView{}

func (c FfiConverterBookmarkListView) Lift(rb RustBufferI) BookmarkListView {
	return LiftFromRustBuffer[BookmarkListView](c, rb)
}

func (c FfiConverterBookmarkListView) Read(reader io.Reader) BookmarkListView {
	return BookmarkListView{
		FfiConverterSequenceBookmarkViewINSTANCE.Read(reader),
	}
}

func (c FfiConverterBookmarkListView) Lower(value BookmarkListView) C.RustBuffer {
	return LowerIntoRustBuffer[BookmarkListView](c, value)
}

func (c FfiConverterBookmarkListView) LowerExternal(value BookmarkListView) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[BookmarkListView](c, value))
}

func (c FfiConverterBookmarkListView) Write(writer io.Writer, value BookmarkListView) {
	FfiConverterSequenceBookmarkViewINSTANCE.Write(writer, value.Bookmarks)
}

type FfiDestroyerBookmarkListView struct{}

func (_ FfiDestroyerBookmarkListView) Destroy(value BookmarkListView) {
	value.Destroy()
}

type BookmarkView struct {
	Id     int64
	Url    string
	Title  string
	Tags   []string
	Rating uint8
}

func (r *BookmarkView) Destroy() {
	FfiDestroyerInt64{}.Destroy(r.Id)
	FfiDestroyerString{}.Destroy(r.Url)
	FfiDestroyerString{}.Destroy(r.Title)
	FfiDestroyerSequenceString{}.Destroy(r.Tags)
	FfiDestroyerUint8{}.Destroy(r.Rating)
}

type FfiConverterBookmarkView struct{}

var FfiConverterBookmarkViewINSTANCE = FfiConverterBookmarkView{}

func (c FfiConverterBookmarkView) Lift(rb RustBufferI) BookmarkView {
	return LiftFromRustBuffer[BookmarkView](c, rb)
}

func (c FfiConverterBookmarkView) Read(reader io.Reader) BookmarkView {
	return BookmarkView{
		FfiConverterInt64INSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterSequenceStringINSTANCE.Read(reader),
		FfiConverterUint8INSTANCE.Read(reader),
	}
}

func (c FfiConverterBookmarkView) Lower(value BookmarkView) C.RustBuffer {
	return LowerIntoRustBuffer[BookmarkView](c, value)
}

func (c FfiConverterBookmarkView) LowerExternal(value BookmarkView) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[BookmarkView](c, value))
}

func (c FfiConverterBookmarkView) Write(writer io.Writer, value BookmarkView) {
	FfiConverterInt64INSTANCE.Write(writer, value.Id)
	FfiConverterStringINSTANCE.Write(writer, value.Url)
	FfiConverterStringINSTANCE.Write(writer, value.Title)
	FfiConverterSequenceStringINSTANCE.Write(writer, value.Tags)
	FfiConverterUint8INSTANCE.Write(writer, value.Rating)
}

type FfiDestroyerBookmarkView struct{}

func (_ FfiDestroyerBookmarkView) Destroy(value BookmarkView) {
	value.Destroy()
}

type CreateBookmarkBody struct {
	Url    string
	Title  string
	Tags   []string
	Rating uint8
}

func (r *CreateBookmarkBody) Destroy() {
	FfiDestroyerString{}.Destroy(r.Url)
	FfiDestroyerString{}.Destroy(r.Title)
	FfiDestroyerSequenceString{}.Destroy(r.Tags)
	FfiDestroyerUint8{}.Destroy(r.Rating)
}

type FfiConverterCreateBookmarkBody struct{}

var FfiConverterCreateBookmarkBodyINSTANCE = FfiConverterCreateBookmarkBody{}

func (c FfiConverterCreateBookmarkBody) Lift(rb RustBufferI) CreateBookmarkBody {
	return LiftFromRustBuffer[CreateBookmarkBody](c, rb)
}

func (c FfiConverterCreateBookmarkBody) Read(reader io.Reader) CreateBookmarkBody {
	return CreateBookmarkBody{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterSequenceStringINSTANCE.Read(reader),
		FfiConverterUint8INSTANCE.Read(reader),
	}
}

func (c FfiConverterCreateBookmarkBody) Lower(value CreateBookmarkBody) C.RustBuffer {
	return LowerIntoRustBuffer[CreateBookmarkBody](c, value)
}

func (c FfiConverterCreateBookmarkBody) LowerExternal(value CreateBookmarkBody) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[CreateBookmarkBody](c, value))
}

func (c FfiConverterCreateBookmarkBody) Write(writer io.Writer, value CreateBookmarkBody) {
	FfiConverterStringINSTANCE.Write(writer, value.Url)
	FfiConverterStringINSTANCE.Write(writer, value.Title)
	FfiConverterSequenceStringINSTANCE.Write(writer, value.Tags)
	FfiConverterUint8INSTANCE.Write(writer, value.Rating)
}

type FfiDestroyerCreateBookmarkBody struct{}

func (_ FfiDestroyerCreateBookmarkBody) Destroy(value CreateBookmarkBody) {
	value.Destroy()
}

type ErrorView struct {
	Code   string
	Reason string
}

func (r *ErrorView) Destroy() {
	FfiDestroyerString{}.Destroy(r.Code)
	FfiDestroyerString{}.Destroy(r.Reason)
}

type FfiConverterErrorView struct{}

var FfiConverterErrorViewINSTANCE = FfiConverterErrorView{}

func (c FfiConverterErrorView) Lift(rb RustBufferI) ErrorView {
	return LiftFromRustBuffer[ErrorView](c, rb)
}

func (c FfiConverterErrorView) Read(reader io.Reader) ErrorView {
	return ErrorView{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
	}
}

func (c FfiConverterErrorView) Lower(value ErrorView) C.RustBuffer {
	return LowerIntoRustBuffer[ErrorView](c, value)
}

func (c FfiConverterErrorView) LowerExternal(value ErrorView) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[ErrorView](c, value))
}

func (c FfiConverterErrorView) Write(writer io.Writer, value ErrorView) {
	FfiConverterStringINSTANCE.Write(writer, value.Code)
	FfiConverterStringINSTANCE.Write(writer, value.Reason)
}

type FfiDestroyerErrorView struct{}

func (_ FfiDestroyerErrorView) Destroy(value ErrorView) {
	value.Destroy()
}

type OkView struct {
	Ok bool
}

func (r *OkView) Destroy() {
	FfiDestroyerBool{}.Destroy(r.Ok)
}

type FfiConverterOkView struct{}

var FfiConverterOkViewINSTANCE = FfiConverterOkView{}

func (c FfiConverterOkView) Lift(rb RustBufferI) OkView {
	return LiftFromRustBuffer[OkView](c, rb)
}

func (c FfiConverterOkView) Read(reader io.Reader) OkView {
	return OkView{
		FfiConverterBoolINSTANCE.Read(reader),
	}
}

func (c FfiConverterOkView) Lower(value OkView) C.RustBuffer {
	return LowerIntoRustBuffer[OkView](c, value)
}

func (c FfiConverterOkView) LowerExternal(value OkView) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[OkView](c, value))
}

func (c FfiConverterOkView) Write(writer io.Writer, value OkView) {
	FfiConverterBoolINSTANCE.Write(writer, value.Ok)
}

type FfiDestroyerOkView struct{}

func (_ FfiDestroyerOkView) Destroy(value OkView) {
	value.Destroy()
}

// Discoverable command entry exposed over UniFFI.
type PactumCommandSpec struct {
	Name       string
	Reply      string
	Doc        *string
	Deprecated bool
	Fields     []PactumFieldSchema
	Invariants []PactumInvariantSpec
}

func (r *PactumCommandSpec) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerString{}.Destroy(r.Reply)
	FfiDestroyerOptionalString{}.Destroy(r.Doc)
	FfiDestroyerBool{}.Destroy(r.Deprecated)
	FfiDestroyerSequencePactumFieldSchema{}.Destroy(r.Fields)
	FfiDestroyerSequencePactumInvariantSpec{}.Destroy(r.Invariants)
}

type FfiConverterPactumCommandSpec struct{}

var FfiConverterPactumCommandSpecINSTANCE = FfiConverterPactumCommandSpec{}

func (c FfiConverterPactumCommandSpec) Lift(rb RustBufferI) PactumCommandSpec {
	return LiftFromRustBuffer[PactumCommandSpec](c, rb)
}

func (c FfiConverterPactumCommandSpec) Read(reader io.Reader) PactumCommandSpec {
	return PactumCommandSpec{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterBoolINSTANCE.Read(reader),
		FfiConverterSequencePactumFieldSchemaINSTANCE.Read(reader),
		FfiConverterSequencePactumInvariantSpecINSTANCE.Read(reader),
	}
}

func (c FfiConverterPactumCommandSpec) Lower(value PactumCommandSpec) C.RustBuffer {
	return LowerIntoRustBuffer[PactumCommandSpec](c, value)
}

func (c FfiConverterPactumCommandSpec) LowerExternal(value PactumCommandSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumCommandSpec](c, value))
}

func (c FfiConverterPactumCommandSpec) Write(writer io.Writer, value PactumCommandSpec) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterStringINSTANCE.Write(writer, value.Reply)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Doc)
	FfiConverterBoolINSTANCE.Write(writer, value.Deprecated)
	FfiConverterSequencePactumFieldSchemaINSTANCE.Write(writer, value.Fields)
	FfiConverterSequencePactumInvariantSpecINSTANCE.Write(writer, value.Invariants)
}

type FfiDestroyerPactumCommandSpec struct{}

func (_ FfiDestroyerPactumCommandSpec) Destroy(value PactumCommandSpec) {
	value.Destroy()
}

// Discoverable field schema exposed over UniFFI.
type PactumFieldSchema struct {
	Name        string
	TypeName    string
	Optional    bool
	Doc         *string
	Deprecated  bool
	Flatten     bool
	Normalizers []string
	Invariants  []PactumInvariantSpec
}

func (r *PactumFieldSchema) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerString{}.Destroy(r.TypeName)
	FfiDestroyerBool{}.Destroy(r.Optional)
	FfiDestroyerOptionalString{}.Destroy(r.Doc)
	FfiDestroyerBool{}.Destroy(r.Deprecated)
	FfiDestroyerBool{}.Destroy(r.Flatten)
	FfiDestroyerSequenceString{}.Destroy(r.Normalizers)
	FfiDestroyerSequencePactumInvariantSpec{}.Destroy(r.Invariants)
}

type FfiConverterPactumFieldSchema struct{}

var FfiConverterPactumFieldSchemaINSTANCE = FfiConverterPactumFieldSchema{}

func (c FfiConverterPactumFieldSchema) Lift(rb RustBufferI) PactumFieldSchema {
	return LiftFromRustBuffer[PactumFieldSchema](c, rb)
}

func (c FfiConverterPactumFieldSchema) Read(reader io.Reader) PactumFieldSchema {
	return PactumFieldSchema{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterBoolINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterBoolINSTANCE.Read(reader),
		FfiConverterBoolINSTANCE.Read(reader),
		FfiConverterSequenceStringINSTANCE.Read(reader),
		FfiConverterSequencePactumInvariantSpecINSTANCE.Read(reader),
	}
}

func (c FfiConverterPactumFieldSchema) Lower(value PactumFieldSchema) C.RustBuffer {
	return LowerIntoRustBuffer[PactumFieldSchema](c, value)
}

func (c FfiConverterPactumFieldSchema) LowerExternal(value PactumFieldSchema) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumFieldSchema](c, value))
}

func (c FfiConverterPactumFieldSchema) Write(writer io.Writer, value PactumFieldSchema) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterStringINSTANCE.Write(writer, value.TypeName)
	FfiConverterBoolINSTANCE.Write(writer, value.Optional)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Doc)
	FfiConverterBoolINSTANCE.Write(writer, value.Deprecated)
	FfiConverterBoolINSTANCE.Write(writer, value.Flatten)
	FfiConverterSequenceStringINSTANCE.Write(writer, value.Normalizers)
	FfiConverterSequencePactumInvariantSpecINSTANCE.Write(writer, value.Invariants)
}

type FfiDestroyerPactumFieldSchema struct{}

func (_ FfiDestroyerPactumFieldSchema) Destroy(value PactumFieldSchema) {
	value.Destroy()
}

// Discoverable invariant spec exposed over UniFFI.
type PactumInvariantSpec struct {
	Code   string
	Field  *string
	Kind   string
	Detail string
	Scope  *string
}

func (r *PactumInvariantSpec) Destroy() {
	FfiDestroyerString{}.Destroy(r.Code)
	FfiDestroyerOptionalString{}.Destroy(r.Field)
	FfiDestroyerString{}.Destroy(r.Kind)
	FfiDestroyerString{}.Destroy(r.Detail)
	FfiDestroyerOptionalString{}.Destroy(r.Scope)
}

type FfiConverterPactumInvariantSpec struct{}

var FfiConverterPactumInvariantSpecINSTANCE = FfiConverterPactumInvariantSpec{}

func (c FfiConverterPactumInvariantSpec) Lift(rb RustBufferI) PactumInvariantSpec {
	return LiftFromRustBuffer[PactumInvariantSpec](c, rb)
}

func (c FfiConverterPactumInvariantSpec) Read(reader io.Reader) PactumInvariantSpec {
	return PactumInvariantSpec{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
	}
}

func (c FfiConverterPactumInvariantSpec) Lower(value PactumInvariantSpec) C.RustBuffer {
	return LowerIntoRustBuffer[PactumInvariantSpec](c, value)
}

func (c FfiConverterPactumInvariantSpec) LowerExternal(value PactumInvariantSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumInvariantSpec](c, value))
}

func (c FfiConverterPactumInvariantSpec) Write(writer io.Writer, value PactumInvariantSpec) {
	FfiConverterStringINSTANCE.Write(writer, value.Code)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Field)
	FfiConverterStringINSTANCE.Write(writer, value.Kind)
	FfiConverterStringINSTANCE.Write(writer, value.Detail)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Scope)
}

type FfiDestroyerPactumInvariantSpec struct{}

func (_ FfiDestroyerPactumInvariantSpec) Destroy(value PactumInvariantSpec) {
	value.Destroy()
}

// One field or cross-field invariant failure exposed over UniFFI.
type PactumIssue struct {
	Field  string
	Code   string
	Reason string
}

func (r *PactumIssue) Destroy() {
	FfiDestroyerString{}.Destroy(r.Field)
	FfiDestroyerString{}.Destroy(r.Code)
	FfiDestroyerString{}.Destroy(r.Reason)
}

type FfiConverterPactumIssue struct{}

var FfiConverterPactumIssueINSTANCE = FfiConverterPactumIssue{}

func (c FfiConverterPactumIssue) Lift(rb RustBufferI) PactumIssue {
	return LiftFromRustBuffer[PactumIssue](c, rb)
}

func (c FfiConverterPactumIssue) Read(reader io.Reader) PactumIssue {
	return PactumIssue{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
	}
}

func (c FfiConverterPactumIssue) Lower(value PactumIssue) C.RustBuffer {
	return LowerIntoRustBuffer[PactumIssue](c, value)
}

func (c FfiConverterPactumIssue) LowerExternal(value PactumIssue) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumIssue](c, value))
}

func (c FfiConverterPactumIssue) Write(writer io.Writer, value PactumIssue) {
	FfiConverterStringINSTANCE.Write(writer, value.Field)
	FfiConverterStringINSTANCE.Write(writer, value.Code)
	FfiConverterStringINSTANCE.Write(writer, value.Reason)
}

type FfiDestroyerPactumIssue struct{}

func (_ FfiDestroyerPactumIssue) Destroy(value PactumIssue) {
	value.Destroy()
}

// Discoverable HTTP-style operation with optional passive route strings exposed over UniFFI.
type PactumOperationSpec struct {
	Name       string
	Body       *string
	Response   string
	Method     *string
	Path       *string
	Status     *uint16
	PathParams *string
	Query      *string
	Headers    *string
	Errors     []uint16
	Doc        *string
	Deprecated bool
}

func (r *PactumOperationSpec) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerOptionalString{}.Destroy(r.Body)
	FfiDestroyerString{}.Destroy(r.Response)
	FfiDestroyerOptionalString{}.Destroy(r.Method)
	FfiDestroyerOptionalString{}.Destroy(r.Path)
	FfiDestroyerOptionalUint16{}.Destroy(r.Status)
	FfiDestroyerOptionalString{}.Destroy(r.PathParams)
	FfiDestroyerOptionalString{}.Destroy(r.Query)
	FfiDestroyerOptionalString{}.Destroy(r.Headers)
	FfiDestroyerSequenceUint16{}.Destroy(r.Errors)
	FfiDestroyerOptionalString{}.Destroy(r.Doc)
	FfiDestroyerBool{}.Destroy(r.Deprecated)
}

type FfiConverterPactumOperationSpec struct{}

var FfiConverterPactumOperationSpecINSTANCE = FfiConverterPactumOperationSpec{}

func (c FfiConverterPactumOperationSpec) Lift(rb RustBufferI) PactumOperationSpec {
	return LiftFromRustBuffer[PactumOperationSpec](c, rb)
}

func (c FfiConverterPactumOperationSpec) Read(reader io.Reader) PactumOperationSpec {
	return PactumOperationSpec{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterOptionalUint16INSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterSequenceUint16INSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterBoolINSTANCE.Read(reader),
	}
}

func (c FfiConverterPactumOperationSpec) Lower(value PactumOperationSpec) C.RustBuffer {
	return LowerIntoRustBuffer[PactumOperationSpec](c, value)
}

func (c FfiConverterPactumOperationSpec) LowerExternal(value PactumOperationSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumOperationSpec](c, value))
}

func (c FfiConverterPactumOperationSpec) Write(writer io.Writer, value PactumOperationSpec) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Body)
	FfiConverterStringINSTANCE.Write(writer, value.Response)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Method)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Path)
	FfiConverterOptionalUint16INSTANCE.Write(writer, value.Status)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.PathParams)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Query)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Headers)
	FfiConverterSequenceUint16INSTANCE.Write(writer, value.Errors)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Doc)
	FfiConverterBoolINSTANCE.Write(writer, value.Deprecated)
}

type FfiDestroyerPactumOperationSpec struct{}

func (_ FfiDestroyerPactumOperationSpec) Destroy(value PactumOperationSpec) {
	value.Destroy()
}

// Typed HTTP route descriptor exposed over UniFFI for individual `@ METHOD "/path"` operations.
type PactumRoute struct {
	Name      string
	Method    string
	Path      string
	Pattern   string
	Status    uint16
	ColonPath string
	Segments  []PactumPathSegment
}

func (r *PactumRoute) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerString{}.Destroy(r.Method)
	FfiDestroyerString{}.Destroy(r.Path)
	FfiDestroyerString{}.Destroy(r.Pattern)
	FfiDestroyerUint16{}.Destroy(r.Status)
	FfiDestroyerString{}.Destroy(r.ColonPath)
	FfiDestroyerSequencePactumPathSegment{}.Destroy(r.Segments)
}

type FfiConverterPactumRoute struct{}

var FfiConverterPactumRouteINSTANCE = FfiConverterPactumRoute{}

func (c FfiConverterPactumRoute) Lift(rb RustBufferI) PactumRoute {
	return LiftFromRustBuffer[PactumRoute](c, rb)
}

func (c FfiConverterPactumRoute) Read(reader io.Reader) PactumRoute {
	return PactumRoute{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterUint16INSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterSequencePactumPathSegmentINSTANCE.Read(reader),
	}
}

func (c FfiConverterPactumRoute) Lower(value PactumRoute) C.RustBuffer {
	return LowerIntoRustBuffer[PactumRoute](c, value)
}

func (c FfiConverterPactumRoute) LowerExternal(value PactumRoute) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumRoute](c, value))
}

func (c FfiConverterPactumRoute) Write(writer io.Writer, value PactumRoute) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterStringINSTANCE.Write(writer, value.Method)
	FfiConverterStringINSTANCE.Write(writer, value.Path)
	FfiConverterStringINSTANCE.Write(writer, value.Pattern)
	FfiConverterUint16INSTANCE.Write(writer, value.Status)
	FfiConverterStringINSTANCE.Write(writer, value.ColonPath)
	FfiConverterSequencePactumPathSegmentINSTANCE.Write(writer, value.Segments)
}

type FfiDestroyerPactumRoute struct{}

func (_ FfiDestroyerPactumRoute) Destroy(value PactumRoute) {
	value.Destroy()
}

type Endpoint uint

const (
	EndpointListBookmarks  Endpoint = 1
	EndpointCreateBookmark Endpoint = 2
)

type FfiConverterEndpoint struct{}

var FfiConverterEndpointINSTANCE = FfiConverterEndpoint{}

func (c FfiConverterEndpoint) Lift(rb RustBufferI) Endpoint {
	return LiftFromRustBuffer[Endpoint](c, rb)
}

func (c FfiConverterEndpoint) Lower(value Endpoint) C.RustBuffer {
	return LowerIntoRustBuffer[Endpoint](c, value)
}

func (c FfiConverterEndpoint) LowerExternal(value Endpoint) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[Endpoint](c, value))
}
func (FfiConverterEndpoint) Read(reader io.Reader) Endpoint {
	id := readInt32(reader)
	return Endpoint(id)
}

func (FfiConverterEndpoint) Write(writer io.Writer, value Endpoint) {
	writeInt32(writer, int32(value))
}

type FfiDestroyerEndpoint struct{}

func (_ FfiDestroyerEndpoint) Destroy(value Endpoint) {
}

// Host-facing codec selector. Converts into [`pactum::Format`].
type HostFormat uint

const (
	HostFormatBinary HostFormat = 1
	HostFormatJson   HostFormat = 2
)

type FfiConverterHostFormat struct{}

var FfiConverterHostFormatINSTANCE = FfiConverterHostFormat{}

func (c FfiConverterHostFormat) Lift(rb RustBufferI) HostFormat {
	return LiftFromRustBuffer[HostFormat](c, rb)
}

func (c FfiConverterHostFormat) Lower(value HostFormat) C.RustBuffer {
	return LowerIntoRustBuffer[HostFormat](c, value)
}

func (c FfiConverterHostFormat) LowerExternal(value HostFormat) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[HostFormat](c, value))
}
func (FfiConverterHostFormat) Read(reader io.Reader) HostFormat {
	id := readInt32(reader)
	return HostFormat(id)
}

func (FfiConverterHostFormat) Write(writer io.Writer, value HostFormat) {
	writeInt32(writer, int32(value))
}

type FfiDestroyerHostFormat struct{}

func (_ FfiDestroyerHostFormat) Destroy(value HostFormat) {
}

// Rich structured error exposed across UniFFI (preserves machine code and field issues).
type PactumBindError struct {
	err error
}

// Convenience method to turn *PactumBindError into error
// Avoiding treating nil pointer as non nil error interface
func (err *PactumBindError) AsError() error {
	if err == nil {
		return nil
	} else {
		return err
	}
}

func (err PactumBindError) Error() string {
	return fmt.Sprintf("PactumBindError: %s", err.err.Error())
}

func (err PactumBindError) Unwrap() error {
	return err.err
}

// Err* are used for checking error type with `errors.Is`
var ErrPactumBindErrorFrameTooLarge = fmt.Errorf("PactumBindErrorFrameTooLarge")
var ErrPactumBindErrorCodec = fmt.Errorf("PactumBindErrorCodec")
var ErrPactumBindErrorInvalid = fmt.Errorf("PactumBindErrorInvalid")
var ErrPactumBindErrorHost = fmt.Errorf("PactumBindErrorHost")

// Variant structs
type PactumBindErrorFrameTooLarge struct {
	Reason        string
	MaxFrameBytes uint64
	ActualBytes   uint64
}

func NewPactumBindErrorFrameTooLarge(
	reason string,
	maxFrameBytes uint64,
	actualBytes uint64,
) *PactumBindError {
	return &PactumBindError{err: &PactumBindErrorFrameTooLarge{
		Reason:        reason,
		MaxFrameBytes: maxFrameBytes,
		ActualBytes:   actualBytes}}
}

func (e PactumBindErrorFrameTooLarge) destroy() {
	FfiDestroyerString{}.Destroy(e.Reason)
	FfiDestroyerUint64{}.Destroy(e.MaxFrameBytes)
	FfiDestroyerUint64{}.Destroy(e.ActualBytes)
}

func (err PactumBindErrorFrameTooLarge) Error() string {
	return fmt.Sprint("FrameTooLarge",
		": ",

		"Reason=",
		err.Reason,
		", ",
		"MaxFrameBytes=",
		err.MaxFrameBytes,
		", ",
		"ActualBytes=",
		err.ActualBytes,
	)
}

func (self PactumBindErrorFrameTooLarge) Is(target error) bool {
	return target == ErrPactumBindErrorFrameTooLarge
}

type PactumBindErrorCodec struct {
	Reason string
}

func NewPactumBindErrorCodec(
	reason string,
) *PactumBindError {
	return &PactumBindError{err: &PactumBindErrorCodec{
		Reason: reason}}
}

func (e PactumBindErrorCodec) destroy() {
	FfiDestroyerString{}.Destroy(e.Reason)
}

func (err PactumBindErrorCodec) Error() string {
	return fmt.Sprint("Codec",
		": ",

		"Reason=",
		err.Reason,
	)
}

func (self PactumBindErrorCodec) Is(target error) bool {
	return target == ErrPactumBindErrorCodec
}

type PactumBindErrorInvalid struct {
	Code   string
	Reason string
	Issues []PactumIssue
}

func NewPactumBindErrorInvalid(
	code string,
	reason string,
	issues []PactumIssue,
) *PactumBindError {
	return &PactumBindError{err: &PactumBindErrorInvalid{
		Code:   code,
		Reason: reason,
		Issues: issues}}
}

func (e PactumBindErrorInvalid) destroy() {
	FfiDestroyerString{}.Destroy(e.Code)
	FfiDestroyerString{}.Destroy(e.Reason)
	FfiDestroyerSequencePactumIssue{}.Destroy(e.Issues)
}

func (err PactumBindErrorInvalid) Error() string {
	return fmt.Sprint("Invalid",
		": ",

		"Code=",
		err.Code,
		", ",
		"Reason=",
		err.Reason,
		", ",
		"Issues=",
		err.Issues,
	)
}

func (self PactumBindErrorInvalid) Is(target error) bool {
	return target == ErrPactumBindErrorInvalid
}

type PactumBindErrorHost struct {
	Code   string
	Reason string
}

func NewPactumBindErrorHost(
	code string,
	reason string,
) *PactumBindError {
	return &PactumBindError{err: &PactumBindErrorHost{
		Code:   code,
		Reason: reason}}
}

func (e PactumBindErrorHost) destroy() {
	FfiDestroyerString{}.Destroy(e.Code)
	FfiDestroyerString{}.Destroy(e.Reason)
}

func (err PactumBindErrorHost) Error() string {
	return fmt.Sprint("Host",
		": ",

		"Code=",
		err.Code,
		", ",
		"Reason=",
		err.Reason,
	)
}

func (self PactumBindErrorHost) Is(target error) bool {
	return target == ErrPactumBindErrorHost
}

type FfiConverterPactumBindError struct{}

var FfiConverterPactumBindErrorINSTANCE = FfiConverterPactumBindError{}

func (c FfiConverterPactumBindError) Lift(eb RustBufferI) *PactumBindError {
	return LiftFromRustBuffer[*PactumBindError](c, eb)
}

func (c FfiConverterPactumBindError) Lower(value *PactumBindError) C.RustBuffer {
	return LowerIntoRustBuffer[*PactumBindError](c, value)
}

func (c FfiConverterPactumBindError) LowerExternal(value *PactumBindError) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[*PactumBindError](c, value))
}

func (c FfiConverterPactumBindError) Read(reader io.Reader) *PactumBindError {
	errorID := readUint32(reader)

	switch errorID {
	case 1:
		return &PactumBindError{&PactumBindErrorFrameTooLarge{
			Reason:        FfiConverterStringINSTANCE.Read(reader),
			MaxFrameBytes: FfiConverterUint64INSTANCE.Read(reader),
			ActualBytes:   FfiConverterUint64INSTANCE.Read(reader),
		}}
	case 2:
		return &PactumBindError{&PactumBindErrorCodec{
			Reason: FfiConverterStringINSTANCE.Read(reader),
		}}
	case 3:
		return &PactumBindError{&PactumBindErrorInvalid{
			Code:   FfiConverterStringINSTANCE.Read(reader),
			Reason: FfiConverterStringINSTANCE.Read(reader),
			Issues: FfiConverterSequencePactumIssueINSTANCE.Read(reader),
		}}
	case 4:
		return &PactumBindError{&PactumBindErrorHost{
			Code:   FfiConverterStringINSTANCE.Read(reader),
			Reason: FfiConverterStringINSTANCE.Read(reader),
		}}
	default:
		panic(fmt.Sprintf("Unknown error code %d in FfiConverterPactumBindError.Read()", errorID))
	}
}

func (c FfiConverterPactumBindError) Write(writer io.Writer, value *PactumBindError) {
	switch variantValue := value.err.(type) {
	case *PactumBindErrorFrameTooLarge:
		writeInt32(writer, 1)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Reason)
		FfiConverterUint64INSTANCE.Write(writer, variantValue.MaxFrameBytes)
		FfiConverterUint64INSTANCE.Write(writer, variantValue.ActualBytes)
	case *PactumBindErrorCodec:
		writeInt32(writer, 2)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Reason)
	case *PactumBindErrorInvalid:
		writeInt32(writer, 3)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Code)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Reason)
		FfiConverterSequencePactumIssueINSTANCE.Write(writer, variantValue.Issues)
	case *PactumBindErrorHost:
		writeInt32(writer, 4)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Code)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Reason)
	default:
		_ = variantValue
		panic(fmt.Sprintf("invalid error value `%v` in FfiConverterPactumBindError.Write", value))
	}
}

type FfiDestroyerPactumBindError struct{}

func (_ FfiDestroyerPactumBindError) Destroy(value *PactumBindError) {
	switch variantValue := value.err.(type) {
	case PactumBindErrorFrameTooLarge:
		variantValue.destroy()
	case PactumBindErrorCodec:
		variantValue.destroy()
	case PactumBindErrorInvalid:
		variantValue.destroy()
	case PactumBindErrorHost:
		variantValue.destroy()
	default:
		_ = variantValue
		panic(fmt.Sprintf("invalid error value `%v` in FfiDestroyerPactumBindError.Destroy", value))
	}
}

// Parsed path segment AST exposed over UniFFI for custom router adapters.
type PactumPathSegment interface {
	Destroy()
}
type PactumPathSegmentStatic struct {
	Value string
}

func (e PactumPathSegmentStatic) Destroy() {
	FfiDestroyerString{}.Destroy(e.Value)
}

type PactumPathSegmentParam struct {
	Name string
}

func (e PactumPathSegmentParam) Destroy() {
	FfiDestroyerString{}.Destroy(e.Name)
}

type PactumPathSegmentWildcard struct {
	Name string
}

func (e PactumPathSegmentWildcard) Destroy() {
	FfiDestroyerString{}.Destroy(e.Name)
}

type FfiConverterPactumPathSegment struct{}

var FfiConverterPactumPathSegmentINSTANCE = FfiConverterPactumPathSegment{}

func (c FfiConverterPactumPathSegment) Lift(rb RustBufferI) PactumPathSegment {
	return LiftFromRustBuffer[PactumPathSegment](c, rb)
}

func (c FfiConverterPactumPathSegment) Lower(value PactumPathSegment) C.RustBuffer {
	return LowerIntoRustBuffer[PactumPathSegment](c, value)
}

func (c FfiConverterPactumPathSegment) LowerExternal(value PactumPathSegment) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumPathSegment](c, value))
}
func (FfiConverterPactumPathSegment) Read(reader io.Reader) PactumPathSegment {
	id := readInt32(reader)
	switch id {
	case 1:
		return PactumPathSegmentStatic{
			FfiConverterStringINSTANCE.Read(reader),
		}
	case 2:
		return PactumPathSegmentParam{
			FfiConverterStringINSTANCE.Read(reader),
		}
	case 3:
		return PactumPathSegmentWildcard{
			FfiConverterStringINSTANCE.Read(reader),
		}
	default:
		panic(fmt.Sprintf("invalid enum value %v in FfiConverterPactumPathSegment.Read()", id))
	}
}

func (FfiConverterPactumPathSegment) Write(writer io.Writer, value PactumPathSegment) {
	switch variant_value := value.(type) {
	case PactumPathSegmentStatic:
		writeInt32(writer, 1)
		FfiConverterStringINSTANCE.Write(writer, variant_value.Value)
	case PactumPathSegmentParam:
		writeInt32(writer, 2)
		FfiConverterStringINSTANCE.Write(writer, variant_value.Name)
	case PactumPathSegmentWildcard:
		writeInt32(writer, 3)
		FfiConverterStringINSTANCE.Write(writer, variant_value.Name)
	default:
		_ = variant_value
		panic(fmt.Sprintf("invalid enum value `%v` in FfiConverterPactumPathSegment.Write", value))
	}
}

type FfiDestroyerPactumPathSegment struct{}

func (_ FfiDestroyerPactumPathSegment) Destroy(value PactumPathSegment) {
	value.Destroy()
}

// Syntax preset for rendering parameterized paths and trailing wildcards across routers.
type PactumPathStyle uint

const (
	PactumPathStyleBrace         PactumPathStyle = 1
	PactumPathStyleBraceStar     PactumPathStyle = 2
	PactumPathStyleBraceDots     PactumPathStyle = 3
	PactumPathStyleBracePath     PactumPathStyle = 4
	PactumPathStyleColonStar     PactumPathStyle = 5
	PactumPathStyleColonWildcard PactumPathStyle = 6
	PactumPathStyleAngle         PactumPathStyle = 7
)

type FfiConverterPactumPathStyle struct{}

var FfiConverterPactumPathStyleINSTANCE = FfiConverterPactumPathStyle{}

func (c FfiConverterPactumPathStyle) Lift(rb RustBufferI) PactumPathStyle {
	return LiftFromRustBuffer[PactumPathStyle](c, rb)
}

func (c FfiConverterPactumPathStyle) Lower(value PactumPathStyle) C.RustBuffer {
	return LowerIntoRustBuffer[PactumPathStyle](c, value)
}

func (c FfiConverterPactumPathStyle) LowerExternal(value PactumPathStyle) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[PactumPathStyle](c, value))
}
func (FfiConverterPactumPathStyle) Read(reader io.Reader) PactumPathStyle {
	id := readInt32(reader)
	return PactumPathStyle(id)
}

func (FfiConverterPactumPathStyle) Write(writer io.Writer, value PactumPathStyle) {
	writeInt32(writer, int32(value))
}

type FfiDestroyerPactumPathStyle struct{}

func (_ FfiDestroyerPactumPathStyle) Destroy(value PactumPathStyle) {
}

type FfiConverterOptionalUint16 struct{}

var FfiConverterOptionalUint16INSTANCE = FfiConverterOptionalUint16{}

func (c FfiConverterOptionalUint16) Lift(rb RustBufferI) *uint16 {
	return LiftFromRustBuffer[*uint16](c, rb)
}

func (_ FfiConverterOptionalUint16) Read(reader io.Reader) *uint16 {
	if readInt8(reader) == 0 {
		return nil
	}
	temp := FfiConverterUint16INSTANCE.Read(reader)
	return &temp
}

func (c FfiConverterOptionalUint16) Lower(value *uint16) C.RustBuffer {
	return LowerIntoRustBuffer[*uint16](c, value)
}

func (c FfiConverterOptionalUint16) LowerExternal(value *uint16) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[*uint16](c, value))
}

func (_ FfiConverterOptionalUint16) Write(writer io.Writer, value *uint16) {
	if value == nil {
		writeInt8(writer, 0)
	} else {
		writeInt8(writer, 1)
		FfiConverterUint16INSTANCE.Write(writer, *value)
	}
}

type FfiDestroyerOptionalUint16 struct{}

func (_ FfiDestroyerOptionalUint16) Destroy(value *uint16) {
	if value != nil {
		FfiDestroyerUint16{}.Destroy(*value)
	}
}

type FfiConverterOptionalString struct{}

var FfiConverterOptionalStringINSTANCE = FfiConverterOptionalString{}

func (c FfiConverterOptionalString) Lift(rb RustBufferI) *string {
	return LiftFromRustBuffer[*string](c, rb)
}

func (_ FfiConverterOptionalString) Read(reader io.Reader) *string {
	if readInt8(reader) == 0 {
		return nil
	}
	temp := FfiConverterStringINSTANCE.Read(reader)
	return &temp
}

func (c FfiConverterOptionalString) Lower(value *string) C.RustBuffer {
	return LowerIntoRustBuffer[*string](c, value)
}

func (c FfiConverterOptionalString) LowerExternal(value *string) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[*string](c, value))
}

func (_ FfiConverterOptionalString) Write(writer io.Writer, value *string) {
	if value == nil {
		writeInt8(writer, 0)
	} else {
		writeInt8(writer, 1)
		FfiConverterStringINSTANCE.Write(writer, *value)
	}
}

type FfiDestroyerOptionalString struct{}

func (_ FfiDestroyerOptionalString) Destroy(value *string) {
	if value != nil {
		FfiDestroyerString{}.Destroy(*value)
	}
}

type FfiConverterSequenceUint16 struct{}

var FfiConverterSequenceUint16INSTANCE = FfiConverterSequenceUint16{}

func (c FfiConverterSequenceUint16) Lift(rb RustBufferI) []uint16 {
	return LiftFromRustBuffer[[]uint16](c, rb)
}

func (c FfiConverterSequenceUint16) Read(reader io.Reader) []uint16 {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]uint16, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterUint16INSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceUint16) Lower(value []uint16) C.RustBuffer {
	return LowerIntoRustBuffer[[]uint16](c, value)
}

func (c FfiConverterSequenceUint16) LowerExternal(value []uint16) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]uint16](c, value))
}

func (c FfiConverterSequenceUint16) Write(writer io.Writer, value []uint16) {
	if len(value) > math.MaxInt32 {
		panic("[]uint16 is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterUint16INSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceUint16 struct{}

func (FfiDestroyerSequenceUint16) Destroy(sequence []uint16) {
	for _, value := range sequence {
		FfiDestroyerUint16{}.Destroy(value)
	}
}

type FfiConverterSequenceString struct{}

var FfiConverterSequenceStringINSTANCE = FfiConverterSequenceString{}

func (c FfiConverterSequenceString) Lift(rb RustBufferI) []string {
	return LiftFromRustBuffer[[]string](c, rb)
}

func (c FfiConverterSequenceString) Read(reader io.Reader) []string {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]string, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterStringINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceString) Lower(value []string) C.RustBuffer {
	return LowerIntoRustBuffer[[]string](c, value)
}

func (c FfiConverterSequenceString) LowerExternal(value []string) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]string](c, value))
}

func (c FfiConverterSequenceString) Write(writer io.Writer, value []string) {
	if len(value) > math.MaxInt32 {
		panic("[]string is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterStringINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceString struct{}

func (FfiDestroyerSequenceString) Destroy(sequence []string) {
	for _, value := range sequence {
		FfiDestroyerString{}.Destroy(value)
	}
}

type FfiConverterSequenceBookmarkView struct{}

var FfiConverterSequenceBookmarkViewINSTANCE = FfiConverterSequenceBookmarkView{}

func (c FfiConverterSequenceBookmarkView) Lift(rb RustBufferI) []BookmarkView {
	return LiftFromRustBuffer[[]BookmarkView](c, rb)
}

func (c FfiConverterSequenceBookmarkView) Read(reader io.Reader) []BookmarkView {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]BookmarkView, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterBookmarkViewINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceBookmarkView) Lower(value []BookmarkView) C.RustBuffer {
	return LowerIntoRustBuffer[[]BookmarkView](c, value)
}

func (c FfiConverterSequenceBookmarkView) LowerExternal(value []BookmarkView) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]BookmarkView](c, value))
}

func (c FfiConverterSequenceBookmarkView) Write(writer io.Writer, value []BookmarkView) {
	if len(value) > math.MaxInt32 {
		panic("[]BookmarkView is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterBookmarkViewINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceBookmarkView struct{}

func (FfiDestroyerSequenceBookmarkView) Destroy(sequence []BookmarkView) {
	for _, value := range sequence {
		FfiDestroyerBookmarkView{}.Destroy(value)
	}
}

type FfiConverterSequencePactumFieldSchema struct{}

var FfiConverterSequencePactumFieldSchemaINSTANCE = FfiConverterSequencePactumFieldSchema{}

func (c FfiConverterSequencePactumFieldSchema) Lift(rb RustBufferI) []PactumFieldSchema {
	return LiftFromRustBuffer[[]PactumFieldSchema](c, rb)
}

func (c FfiConverterSequencePactumFieldSchema) Read(reader io.Reader) []PactumFieldSchema {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]PactumFieldSchema, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterPactumFieldSchemaINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequencePactumFieldSchema) Lower(value []PactumFieldSchema) C.RustBuffer {
	return LowerIntoRustBuffer[[]PactumFieldSchema](c, value)
}

func (c FfiConverterSequencePactumFieldSchema) LowerExternal(value []PactumFieldSchema) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]PactumFieldSchema](c, value))
}

func (c FfiConverterSequencePactumFieldSchema) Write(writer io.Writer, value []PactumFieldSchema) {
	if len(value) > math.MaxInt32 {
		panic("[]PactumFieldSchema is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterPactumFieldSchemaINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequencePactumFieldSchema struct{}

func (FfiDestroyerSequencePactumFieldSchema) Destroy(sequence []PactumFieldSchema) {
	for _, value := range sequence {
		FfiDestroyerPactumFieldSchema{}.Destroy(value)
	}
}

type FfiConverterSequencePactumInvariantSpec struct{}

var FfiConverterSequencePactumInvariantSpecINSTANCE = FfiConverterSequencePactumInvariantSpec{}

func (c FfiConverterSequencePactumInvariantSpec) Lift(rb RustBufferI) []PactumInvariantSpec {
	return LiftFromRustBuffer[[]PactumInvariantSpec](c, rb)
}

func (c FfiConverterSequencePactumInvariantSpec) Read(reader io.Reader) []PactumInvariantSpec {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]PactumInvariantSpec, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterPactumInvariantSpecINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequencePactumInvariantSpec) Lower(value []PactumInvariantSpec) C.RustBuffer {
	return LowerIntoRustBuffer[[]PactumInvariantSpec](c, value)
}

func (c FfiConverterSequencePactumInvariantSpec) LowerExternal(value []PactumInvariantSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]PactumInvariantSpec](c, value))
}

func (c FfiConverterSequencePactumInvariantSpec) Write(writer io.Writer, value []PactumInvariantSpec) {
	if len(value) > math.MaxInt32 {
		panic("[]PactumInvariantSpec is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterPactumInvariantSpecINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequencePactumInvariantSpec struct{}

func (FfiDestroyerSequencePactumInvariantSpec) Destroy(sequence []PactumInvariantSpec) {
	for _, value := range sequence {
		FfiDestroyerPactumInvariantSpec{}.Destroy(value)
	}
}

type FfiConverterSequencePactumIssue struct{}

var FfiConverterSequencePactumIssueINSTANCE = FfiConverterSequencePactumIssue{}

func (c FfiConverterSequencePactumIssue) Lift(rb RustBufferI) []PactumIssue {
	return LiftFromRustBuffer[[]PactumIssue](c, rb)
}

func (c FfiConverterSequencePactumIssue) Read(reader io.Reader) []PactumIssue {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]PactumIssue, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterPactumIssueINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequencePactumIssue) Lower(value []PactumIssue) C.RustBuffer {
	return LowerIntoRustBuffer[[]PactumIssue](c, value)
}

func (c FfiConverterSequencePactumIssue) LowerExternal(value []PactumIssue) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]PactumIssue](c, value))
}

func (c FfiConverterSequencePactumIssue) Write(writer io.Writer, value []PactumIssue) {
	if len(value) > math.MaxInt32 {
		panic("[]PactumIssue is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterPactumIssueINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequencePactumIssue struct{}

func (FfiDestroyerSequencePactumIssue) Destroy(sequence []PactumIssue) {
	for _, value := range sequence {
		FfiDestroyerPactumIssue{}.Destroy(value)
	}
}

type FfiConverterSequencePactumOperationSpec struct{}

var FfiConverterSequencePactumOperationSpecINSTANCE = FfiConverterSequencePactumOperationSpec{}

func (c FfiConverterSequencePactumOperationSpec) Lift(rb RustBufferI) []PactumOperationSpec {
	return LiftFromRustBuffer[[]PactumOperationSpec](c, rb)
}

func (c FfiConverterSequencePactumOperationSpec) Read(reader io.Reader) []PactumOperationSpec {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]PactumOperationSpec, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterPactumOperationSpecINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequencePactumOperationSpec) Lower(value []PactumOperationSpec) C.RustBuffer {
	return LowerIntoRustBuffer[[]PactumOperationSpec](c, value)
}

func (c FfiConverterSequencePactumOperationSpec) LowerExternal(value []PactumOperationSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]PactumOperationSpec](c, value))
}

func (c FfiConverterSequencePactumOperationSpec) Write(writer io.Writer, value []PactumOperationSpec) {
	if len(value) > math.MaxInt32 {
		panic("[]PactumOperationSpec is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterPactumOperationSpecINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequencePactumOperationSpec struct{}

func (FfiDestroyerSequencePactumOperationSpec) Destroy(sequence []PactumOperationSpec) {
	for _, value := range sequence {
		FfiDestroyerPactumOperationSpec{}.Destroy(value)
	}
}

type FfiConverterSequencePactumPathSegment struct{}

var FfiConverterSequencePactumPathSegmentINSTANCE = FfiConverterSequencePactumPathSegment{}

func (c FfiConverterSequencePactumPathSegment) Lift(rb RustBufferI) []PactumPathSegment {
	return LiftFromRustBuffer[[]PactumPathSegment](c, rb)
}

func (c FfiConverterSequencePactumPathSegment) Read(reader io.Reader) []PactumPathSegment {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]PactumPathSegment, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterPactumPathSegmentINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequencePactumPathSegment) Lower(value []PactumPathSegment) C.RustBuffer {
	return LowerIntoRustBuffer[[]PactumPathSegment](c, value)
}

func (c FfiConverterSequencePactumPathSegment) LowerExternal(value []PactumPathSegment) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]PactumPathSegment](c, value))
}

func (c FfiConverterSequencePactumPathSegment) Write(writer io.Writer, value []PactumPathSegment) {
	if len(value) > math.MaxInt32 {
		panic("[]PactumPathSegment is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterPactumPathSegmentINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequencePactumPathSegment struct{}

func (FfiDestroyerSequencePactumPathSegment) Destroy(sequence []PactumPathSegment) {
	for _, value := range sequence {
		FfiDestroyerPactumPathSegment{}.Destroy(value)
	}
}

// Extract the lowercase host domain from a URL (direct `#[uniffi::export]` alongside `pactum`).
func BookmarkDomain(url string) string {
	return FfiConverterStringINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_bookmark_domain(FfiConverterStringINSTANCE.Lower(url), _uniffiStatus),
		}
	}))
}

func DecodeBookmarkListViewHost(bytes []byte, format HostFormat) (BookmarkListView, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_decode_bookmark_list_view_host(FfiConverterBytesINSTANCE.Lower(bytes), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue BookmarkListView
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterBookmarkListViewINSTANCE.Lift(_uniffiRV), nil
	}
}

func DecodeBookmarkViewHost(bytes []byte, format HostFormat) (BookmarkView, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_decode_bookmark_view_host(FfiConverterBytesINSTANCE.Lower(bytes), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue BookmarkView
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterBookmarkViewINSTANCE.Lift(_uniffiRV), nil
	}
}

func DecodeCreateBookmarkBodyHost(bytes []byte, format HostFormat) (CreateBookmarkBody, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_decode_create_bookmark_body_host(FfiConverterBytesINSTANCE.Lower(bytes), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue CreateBookmarkBody
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterCreateBookmarkBodyINSTANCE.Lift(_uniffiRV), nil
	}
}

func DecodeErrorViewHost(bytes []byte, format HostFormat) (ErrorView, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_decode_error_view_host(FfiConverterBytesINSTANCE.Lower(bytes), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue ErrorView
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterErrorViewINSTANCE.Lift(_uniffiRV), nil
	}
}

func DecodeOkViewHost(bytes []byte, format HostFormat) (OkView, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_decode_ok_view_host(FfiConverterBytesINSTANCE.Lower(bytes), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue OkView
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterOkViewINSTANCE.Lift(_uniffiRV), nil
	}
}

func EncodeBookmarkListViewHost(value BookmarkListView, format HostFormat) ([]byte, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_encode_bookmark_list_view_host(FfiConverterBookmarkListViewINSTANCE.Lower(value), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue []byte
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterBytesINSTANCE.Lift(_uniffiRV), nil
	}
}

func EncodeBookmarkViewHost(value BookmarkView, format HostFormat) ([]byte, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_encode_bookmark_view_host(FfiConverterBookmarkViewINSTANCE.Lower(value), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue []byte
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterBytesINSTANCE.Lift(_uniffiRV), nil
	}
}

func EncodeCreateBookmarkBodyHost(value CreateBookmarkBody, format HostFormat) ([]byte, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_encode_create_bookmark_body_host(FfiConverterCreateBookmarkBodyINSTANCE.Lower(value), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue []byte
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterBytesINSTANCE.Lift(_uniffiRV), nil
	}
}

func EncodeErrorViewHost(value ErrorView, format HostFormat) ([]byte, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_encode_error_view_host(FfiConverterErrorViewINSTANCE.Lower(value), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue []byte
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterBytesINSTANCE.Lift(_uniffiRV), nil
	}
}

func EncodeOkViewHost(value OkView, format HostFormat) ([]byte, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_encode_ok_view_host(FfiConverterOkViewINSTANCE.Lower(value), FfiConverterHostFormatINSTANCE.Lower(format), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue []byte
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterBytesINSTANCE.Lift(_uniffiRV), nil
	}
}

func ContractAgentToolsJsonHost() (string, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_contract_agent_tools_json_host(_uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue string
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterStringINSTANCE.Lift(_uniffiRV), nil
	}
}

func ContractIdlJsonHost() (string, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_contract_idl_json_host(_uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue string
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterStringINSTANCE.Lift(_uniffiRV), nil
	}
}

func ContractJsonSchemaHost() (string, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_contract_json_schema_host(_uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue string
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterStringINSTANCE.Lift(_uniffiRV), nil
	}
}

func ContractOpenapiJsonHost() (string, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_contract_openapi_json_host(_uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue string
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterStringINSTANCE.Lift(_uniffiRV), nil
	}
}

func ContractOperationsHost() []PactumOperationSpec {
	return FfiConverterSequencePactumOperationSpecINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_contract_operations_host(_uniffiStatus),
		}
	}))
}

func ContractTypescriptHost() (string, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_contract_typescript_host(_uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue string
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterStringINSTANCE.Lift(_uniffiRV), nil
	}
}

func FormatPath(endpoint Endpoint, args []string) (string, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*PactumBindError](FfiConverterPactumBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_format_path(FfiConverterEndpointINSTANCE.Lower(endpoint), FfiConverterSequenceStringINSTANCE.Lower(args), _uniffiStatus),
		}
	})
	if _uniffiErr != nil {
		var _uniffiDefaultValue string
		return _uniffiDefaultValue, _uniffiErr
	} else {
		return FfiConverterStringINSTANCE.Lift(_uniffiRV), nil
	}
}

func RouteOf(endpoint Endpoint) PactumRoute {
	return FfiConverterPactumRouteINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_route_of(FfiConverterEndpointINSTANCE.Lower(endpoint), _uniffiStatus),
		}
	}))
}

func RouteWith(endpoint Endpoint, style PactumPathStyle) PactumRoute {
	return FfiConverterPactumRouteINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_route_with(FfiConverterEndpointINSTANCE.Lower(endpoint), FfiConverterPactumPathStyleINSTANCE.Lower(style), _uniffiStatus),
		}
	}))
}
