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
		if checksum != 29792 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_bookmark_domain: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_bookmark_list_view_host()
		})
		if checksum != 24849 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_bookmark_list_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_bookmark_view_host()
		})
		if checksum != 43160 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_bookmark_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_create_bookmark_body_host()
		})
		if checksum != 38556 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_create_bookmark_body_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_error_view_host()
		})
		if checksum != 61868 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_error_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_decode_ok_view_host()
		})
		if checksum != 4847 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_decode_ok_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_bookmark_list_view_host()
		})
		if checksum != 30061 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_bookmark_list_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_bookmark_view_host()
		})
		if checksum != 15406 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_bookmark_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_create_bookmark_body_host()
		})
		if checksum != 26230 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_create_bookmark_body_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_error_view_host()
		})
		if checksum != 43185 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_error_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_encode_ok_view_host()
		})
		if checksum != 24274 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_encode_ok_view_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_agent_tools_json_host()
		})
		if checksum != 55203 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_agent_tools_json_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_idl_json_host()
		})
		if checksum != 46317 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_idl_json_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_json_schema_host()
		})
		if checksum != 36717 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_json_schema_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_openapi_json_host()
		})
		if checksum != 53391 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_openapi_json_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_contract_operations_host()
		})
		if checksum != 46330 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_contract_operations_host: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_format_path()
		})
		if checksum != 23867 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_format_path: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_route_of()
		})
		if checksum != 31303 {
			// If this happens try cleaning and rebuilding your project
			panic("bookmarks_contract: uniffi_bookmarks_contract_checksum_func_route_of: UniFFI API checksum mismatch")
		}
	}
	{
		checksum := rustCall(func(_uniffiStatus *C.RustCallStatus) C.uint16_t {
			return C.uniffi_bookmarks_contract_checksum_func_route_with()
		})
		if checksum != 44525 {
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
type WireCommandSpec struct {
	Name       string
	Reply      string
	Fields     []WireFieldSchema
	Invariants []WireInvariantSpec
}

func (r *WireCommandSpec) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerString{}.Destroy(r.Reply)
	FfiDestroyerSequenceWireFieldSchema{}.Destroy(r.Fields)
	FfiDestroyerSequenceWireInvariantSpec{}.Destroy(r.Invariants)
}

type FfiConverterWireCommandSpec struct{}

var FfiConverterWireCommandSpecINSTANCE = FfiConverterWireCommandSpec{}

func (c FfiConverterWireCommandSpec) Lift(rb RustBufferI) WireCommandSpec {
	return LiftFromRustBuffer[WireCommandSpec](c, rb)
}

func (c FfiConverterWireCommandSpec) Read(reader io.Reader) WireCommandSpec {
	return WireCommandSpec{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterSequenceWireFieldSchemaINSTANCE.Read(reader),
		FfiConverterSequenceWireInvariantSpecINSTANCE.Read(reader),
	}
}

func (c FfiConverterWireCommandSpec) Lower(value WireCommandSpec) C.RustBuffer {
	return LowerIntoRustBuffer[WireCommandSpec](c, value)
}

func (c FfiConverterWireCommandSpec) LowerExternal(value WireCommandSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WireCommandSpec](c, value))
}

func (c FfiConverterWireCommandSpec) Write(writer io.Writer, value WireCommandSpec) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterStringINSTANCE.Write(writer, value.Reply)
	FfiConverterSequenceWireFieldSchemaINSTANCE.Write(writer, value.Fields)
	FfiConverterSequenceWireInvariantSpecINSTANCE.Write(writer, value.Invariants)
}

type FfiDestroyerWireCommandSpec struct{}

func (_ FfiDestroyerWireCommandSpec) Destroy(value WireCommandSpec) {
	value.Destroy()
}

// Discoverable field schema exposed over UniFFI.
type WireFieldSchema struct {
	Name        string
	TypeName    string
	Optional    bool
	Normalizers []string
	Invariants  []WireInvariantSpec
}

func (r *WireFieldSchema) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerString{}.Destroy(r.TypeName)
	FfiDestroyerBool{}.Destroy(r.Optional)
	FfiDestroyerSequenceString{}.Destroy(r.Normalizers)
	FfiDestroyerSequenceWireInvariantSpec{}.Destroy(r.Invariants)
}

type FfiConverterWireFieldSchema struct{}

var FfiConverterWireFieldSchemaINSTANCE = FfiConverterWireFieldSchema{}

func (c FfiConverterWireFieldSchema) Lift(rb RustBufferI) WireFieldSchema {
	return LiftFromRustBuffer[WireFieldSchema](c, rb)
}

func (c FfiConverterWireFieldSchema) Read(reader io.Reader) WireFieldSchema {
	return WireFieldSchema{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterBoolINSTANCE.Read(reader),
		FfiConverterSequenceStringINSTANCE.Read(reader),
		FfiConverterSequenceWireInvariantSpecINSTANCE.Read(reader),
	}
}

func (c FfiConverterWireFieldSchema) Lower(value WireFieldSchema) C.RustBuffer {
	return LowerIntoRustBuffer[WireFieldSchema](c, value)
}

func (c FfiConverterWireFieldSchema) LowerExternal(value WireFieldSchema) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WireFieldSchema](c, value))
}

func (c FfiConverterWireFieldSchema) Write(writer io.Writer, value WireFieldSchema) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterStringINSTANCE.Write(writer, value.TypeName)
	FfiConverterBoolINSTANCE.Write(writer, value.Optional)
	FfiConverterSequenceStringINSTANCE.Write(writer, value.Normalizers)
	FfiConverterSequenceWireInvariantSpecINSTANCE.Write(writer, value.Invariants)
}

type FfiDestroyerWireFieldSchema struct{}

func (_ FfiDestroyerWireFieldSchema) Destroy(value WireFieldSchema) {
	value.Destroy()
}

// Discoverable invariant spec exposed over UniFFI.
type WireInvariantSpec struct {
	Code   string
	Field  *string
	Kind   string
	Detail string
}

func (r *WireInvariantSpec) Destroy() {
	FfiDestroyerString{}.Destroy(r.Code)
	FfiDestroyerOptionalString{}.Destroy(r.Field)
	FfiDestroyerString{}.Destroy(r.Kind)
	FfiDestroyerString{}.Destroy(r.Detail)
}

type FfiConverterWireInvariantSpec struct{}

var FfiConverterWireInvariantSpecINSTANCE = FfiConverterWireInvariantSpec{}

func (c FfiConverterWireInvariantSpec) Lift(rb RustBufferI) WireInvariantSpec {
	return LiftFromRustBuffer[WireInvariantSpec](c, rb)
}

func (c FfiConverterWireInvariantSpec) Read(reader io.Reader) WireInvariantSpec {
	return WireInvariantSpec{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
	}
}

func (c FfiConverterWireInvariantSpec) Lower(value WireInvariantSpec) C.RustBuffer {
	return LowerIntoRustBuffer[WireInvariantSpec](c, value)
}

func (c FfiConverterWireInvariantSpec) LowerExternal(value WireInvariantSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WireInvariantSpec](c, value))
}

func (c FfiConverterWireInvariantSpec) Write(writer io.Writer, value WireInvariantSpec) {
	FfiConverterStringINSTANCE.Write(writer, value.Code)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Field)
	FfiConverterStringINSTANCE.Write(writer, value.Kind)
	FfiConverterStringINSTANCE.Write(writer, value.Detail)
}

type FfiDestroyerWireInvariantSpec struct{}

func (_ FfiDestroyerWireInvariantSpec) Destroy(value WireInvariantSpec) {
	value.Destroy()
}

// One field or cross-field invariant failure exposed over UniFFI.
type WireIssue struct {
	Field  string
	Code   string
	Reason string
}

func (r *WireIssue) Destroy() {
	FfiDestroyerString{}.Destroy(r.Field)
	FfiDestroyerString{}.Destroy(r.Code)
	FfiDestroyerString{}.Destroy(r.Reason)
}

type FfiConverterWireIssue struct{}

var FfiConverterWireIssueINSTANCE = FfiConverterWireIssue{}

func (c FfiConverterWireIssue) Lift(rb RustBufferI) WireIssue {
	return LiftFromRustBuffer[WireIssue](c, rb)
}

func (c FfiConverterWireIssue) Read(reader io.Reader) WireIssue {
	return WireIssue{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
	}
}

func (c FfiConverterWireIssue) Lower(value WireIssue) C.RustBuffer {
	return LowerIntoRustBuffer[WireIssue](c, value)
}

func (c FfiConverterWireIssue) LowerExternal(value WireIssue) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WireIssue](c, value))
}

func (c FfiConverterWireIssue) Write(writer io.Writer, value WireIssue) {
	FfiConverterStringINSTANCE.Write(writer, value.Field)
	FfiConverterStringINSTANCE.Write(writer, value.Code)
	FfiConverterStringINSTANCE.Write(writer, value.Reason)
}

type FfiDestroyerWireIssue struct{}

func (_ FfiDestroyerWireIssue) Destroy(value WireIssue) {
	value.Destroy()
}

// Discoverable HTTP-style operation with optional passive route strings exposed over UniFFI.
type WireOperationSpec struct {
	Name     string
	Body     *string
	Response string
	Method   *string
	Path     *string
	Status   *uint16
}

func (r *WireOperationSpec) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerOptionalString{}.Destroy(r.Body)
	FfiDestroyerString{}.Destroy(r.Response)
	FfiDestroyerOptionalString{}.Destroy(r.Method)
	FfiDestroyerOptionalString{}.Destroy(r.Path)
	FfiDestroyerOptionalUint16{}.Destroy(r.Status)
}

type FfiConverterWireOperationSpec struct{}

var FfiConverterWireOperationSpecINSTANCE = FfiConverterWireOperationSpec{}

func (c FfiConverterWireOperationSpec) Lift(rb RustBufferI) WireOperationSpec {
	return LiftFromRustBuffer[WireOperationSpec](c, rb)
}

func (c FfiConverterWireOperationSpec) Read(reader io.Reader) WireOperationSpec {
	return WireOperationSpec{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterOptionalStringINSTANCE.Read(reader),
		FfiConverterOptionalUint16INSTANCE.Read(reader),
	}
}

func (c FfiConverterWireOperationSpec) Lower(value WireOperationSpec) C.RustBuffer {
	return LowerIntoRustBuffer[WireOperationSpec](c, value)
}

func (c FfiConverterWireOperationSpec) LowerExternal(value WireOperationSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WireOperationSpec](c, value))
}

func (c FfiConverterWireOperationSpec) Write(writer io.Writer, value WireOperationSpec) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Body)
	FfiConverterStringINSTANCE.Write(writer, value.Response)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Method)
	FfiConverterOptionalStringINSTANCE.Write(writer, value.Path)
	FfiConverterOptionalUint16INSTANCE.Write(writer, value.Status)
}

type FfiDestroyerWireOperationSpec struct{}

func (_ FfiDestroyerWireOperationSpec) Destroy(value WireOperationSpec) {
	value.Destroy()
}

// Typed HTTP route descriptor exposed over UniFFI for individual `@ METHOD "/path"` operations.
type WireRoute struct {
	Name      string
	Method    string
	Path      string
	Pattern   string
	Status    uint16
	ColonPath string
	Segments  []WirePathSegment
}

func (r *WireRoute) Destroy() {
	FfiDestroyerString{}.Destroy(r.Name)
	FfiDestroyerString{}.Destroy(r.Method)
	FfiDestroyerString{}.Destroy(r.Path)
	FfiDestroyerString{}.Destroy(r.Pattern)
	FfiDestroyerUint16{}.Destroy(r.Status)
	FfiDestroyerString{}.Destroy(r.ColonPath)
	FfiDestroyerSequenceWirePathSegment{}.Destroy(r.Segments)
}

type FfiConverterWireRoute struct{}

var FfiConverterWireRouteINSTANCE = FfiConverterWireRoute{}

func (c FfiConverterWireRoute) Lift(rb RustBufferI) WireRoute {
	return LiftFromRustBuffer[WireRoute](c, rb)
}

func (c FfiConverterWireRoute) Read(reader io.Reader) WireRoute {
	return WireRoute{
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterUint16INSTANCE.Read(reader),
		FfiConverterStringINSTANCE.Read(reader),
		FfiConverterSequenceWirePathSegmentINSTANCE.Read(reader),
	}
}

func (c FfiConverterWireRoute) Lower(value WireRoute) C.RustBuffer {
	return LowerIntoRustBuffer[WireRoute](c, value)
}

func (c FfiConverterWireRoute) LowerExternal(value WireRoute) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WireRoute](c, value))
}

func (c FfiConverterWireRoute) Write(writer io.Writer, value WireRoute) {
	FfiConverterStringINSTANCE.Write(writer, value.Name)
	FfiConverterStringINSTANCE.Write(writer, value.Method)
	FfiConverterStringINSTANCE.Write(writer, value.Path)
	FfiConverterStringINSTANCE.Write(writer, value.Pattern)
	FfiConverterUint16INSTANCE.Write(writer, value.Status)
	FfiConverterStringINSTANCE.Write(writer, value.ColonPath)
	FfiConverterSequenceWirePathSegmentINSTANCE.Write(writer, value.Segments)
}

type FfiDestroyerWireRoute struct{}

func (_ FfiDestroyerWireRoute) Destroy(value WireRoute) {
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

// Host-facing codec selector. Converts into [`wire::WireFormat`].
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
type WireBindError struct {
	err error
}

// Convenience method to turn *WireBindError into error
// Avoiding treating nil pointer as non nil error interface
func (err *WireBindError) AsError() error {
	if err == nil {
		return nil
	} else {
		return err
	}
}

func (err WireBindError) Error() string {
	return fmt.Sprintf("WireBindError: %s", err.err.Error())
}

func (err WireBindError) Unwrap() error {
	return err.err
}

// Err* are used for checking error type with `errors.Is`
var ErrWireBindErrorFrameTooLarge = fmt.Errorf("WireBindErrorFrameTooLarge")
var ErrWireBindErrorCodec = fmt.Errorf("WireBindErrorCodec")
var ErrWireBindErrorInvalid = fmt.Errorf("WireBindErrorInvalid")

// Variant structs
type WireBindErrorFrameTooLarge struct {
	Reason        string
	MaxFrameBytes uint64
	ActualBytes   uint64
}

func NewWireBindErrorFrameTooLarge(
	reason string,
	maxFrameBytes uint64,
	actualBytes uint64,
) *WireBindError {
	return &WireBindError{err: &WireBindErrorFrameTooLarge{
		Reason:        reason,
		MaxFrameBytes: maxFrameBytes,
		ActualBytes:   actualBytes}}
}

func (e WireBindErrorFrameTooLarge) destroy() {
	FfiDestroyerString{}.Destroy(e.Reason)
	FfiDestroyerUint64{}.Destroy(e.MaxFrameBytes)
	FfiDestroyerUint64{}.Destroy(e.ActualBytes)
}

func (err WireBindErrorFrameTooLarge) Error() string {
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

func (self WireBindErrorFrameTooLarge) Is(target error) bool {
	return target == ErrWireBindErrorFrameTooLarge
}

type WireBindErrorCodec struct {
	Reason string
}

func NewWireBindErrorCodec(
	reason string,
) *WireBindError {
	return &WireBindError{err: &WireBindErrorCodec{
		Reason: reason}}
}

func (e WireBindErrorCodec) destroy() {
	FfiDestroyerString{}.Destroy(e.Reason)
}

func (err WireBindErrorCodec) Error() string {
	return fmt.Sprint("Codec",
		": ",

		"Reason=",
		err.Reason,
	)
}

func (self WireBindErrorCodec) Is(target error) bool {
	return target == ErrWireBindErrorCodec
}

type WireBindErrorInvalid struct {
	Code   string
	Reason string
	Issues []WireIssue
}

func NewWireBindErrorInvalid(
	code string,
	reason string,
	issues []WireIssue,
) *WireBindError {
	return &WireBindError{err: &WireBindErrorInvalid{
		Code:   code,
		Reason: reason,
		Issues: issues}}
}

func (e WireBindErrorInvalid) destroy() {
	FfiDestroyerString{}.Destroy(e.Code)
	FfiDestroyerString{}.Destroy(e.Reason)
	FfiDestroyerSequenceWireIssue{}.Destroy(e.Issues)
}

func (err WireBindErrorInvalid) Error() string {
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

func (self WireBindErrorInvalid) Is(target error) bool {
	return target == ErrWireBindErrorInvalid
}

type FfiConverterWireBindError struct{}

var FfiConverterWireBindErrorINSTANCE = FfiConverterWireBindError{}

func (c FfiConverterWireBindError) Lift(eb RustBufferI) *WireBindError {
	return LiftFromRustBuffer[*WireBindError](c, eb)
}

func (c FfiConverterWireBindError) Lower(value *WireBindError) C.RustBuffer {
	return LowerIntoRustBuffer[*WireBindError](c, value)
}

func (c FfiConverterWireBindError) LowerExternal(value *WireBindError) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[*WireBindError](c, value))
}

func (c FfiConverterWireBindError) Read(reader io.Reader) *WireBindError {
	errorID := readUint32(reader)

	switch errorID {
	case 1:
		return &WireBindError{&WireBindErrorFrameTooLarge{
			Reason:        FfiConverterStringINSTANCE.Read(reader),
			MaxFrameBytes: FfiConverterUint64INSTANCE.Read(reader),
			ActualBytes:   FfiConverterUint64INSTANCE.Read(reader),
		}}
	case 2:
		return &WireBindError{&WireBindErrorCodec{
			Reason: FfiConverterStringINSTANCE.Read(reader),
		}}
	case 3:
		return &WireBindError{&WireBindErrorInvalid{
			Code:   FfiConverterStringINSTANCE.Read(reader),
			Reason: FfiConverterStringINSTANCE.Read(reader),
			Issues: FfiConverterSequenceWireIssueINSTANCE.Read(reader),
		}}
	default:
		panic(fmt.Sprintf("Unknown error code %d in FfiConverterWireBindError.Read()", errorID))
	}
}

func (c FfiConverterWireBindError) Write(writer io.Writer, value *WireBindError) {
	switch variantValue := value.err.(type) {
	case *WireBindErrorFrameTooLarge:
		writeInt32(writer, 1)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Reason)
		FfiConverterUint64INSTANCE.Write(writer, variantValue.MaxFrameBytes)
		FfiConverterUint64INSTANCE.Write(writer, variantValue.ActualBytes)
	case *WireBindErrorCodec:
		writeInt32(writer, 2)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Reason)
	case *WireBindErrorInvalid:
		writeInt32(writer, 3)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Code)
		FfiConverterStringINSTANCE.Write(writer, variantValue.Reason)
		FfiConverterSequenceWireIssueINSTANCE.Write(writer, variantValue.Issues)
	default:
		_ = variantValue
		panic(fmt.Sprintf("invalid error value `%v` in FfiConverterWireBindError.Write", value))
	}
}

type FfiDestroyerWireBindError struct{}

func (_ FfiDestroyerWireBindError) Destroy(value *WireBindError) {
	switch variantValue := value.err.(type) {
	case WireBindErrorFrameTooLarge:
		variantValue.destroy()
	case WireBindErrorCodec:
		variantValue.destroy()
	case WireBindErrorInvalid:
		variantValue.destroy()
	default:
		_ = variantValue
		panic(fmt.Sprintf("invalid error value `%v` in FfiDestroyerWireBindError.Destroy", value))
	}
}

// Parsed path segment AST exposed over UniFFI for custom router adapters.
type WirePathSegment interface {
	Destroy()
}
type WirePathSegmentStatic struct {
	Value string
}

func (e WirePathSegmentStatic) Destroy() {
	FfiDestroyerString{}.Destroy(e.Value)
}

type WirePathSegmentParam struct {
	Name string
}

func (e WirePathSegmentParam) Destroy() {
	FfiDestroyerString{}.Destroy(e.Name)
}

type WirePathSegmentWildcard struct {
	Name string
}

func (e WirePathSegmentWildcard) Destroy() {
	FfiDestroyerString{}.Destroy(e.Name)
}

type FfiConverterWirePathSegment struct{}

var FfiConverterWirePathSegmentINSTANCE = FfiConverterWirePathSegment{}

func (c FfiConverterWirePathSegment) Lift(rb RustBufferI) WirePathSegment {
	return LiftFromRustBuffer[WirePathSegment](c, rb)
}

func (c FfiConverterWirePathSegment) Lower(value WirePathSegment) C.RustBuffer {
	return LowerIntoRustBuffer[WirePathSegment](c, value)
}

func (c FfiConverterWirePathSegment) LowerExternal(value WirePathSegment) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WirePathSegment](c, value))
}
func (FfiConverterWirePathSegment) Read(reader io.Reader) WirePathSegment {
	id := readInt32(reader)
	switch id {
	case 1:
		return WirePathSegmentStatic{
			FfiConverterStringINSTANCE.Read(reader),
		}
	case 2:
		return WirePathSegmentParam{
			FfiConverterStringINSTANCE.Read(reader),
		}
	case 3:
		return WirePathSegmentWildcard{
			FfiConverterStringINSTANCE.Read(reader),
		}
	default:
		panic(fmt.Sprintf("invalid enum value %v in FfiConverterWirePathSegment.Read()", id))
	}
}

func (FfiConverterWirePathSegment) Write(writer io.Writer, value WirePathSegment) {
	switch variant_value := value.(type) {
	case WirePathSegmentStatic:
		writeInt32(writer, 1)
		FfiConverterStringINSTANCE.Write(writer, variant_value.Value)
	case WirePathSegmentParam:
		writeInt32(writer, 2)
		FfiConverterStringINSTANCE.Write(writer, variant_value.Name)
	case WirePathSegmentWildcard:
		writeInt32(writer, 3)
		FfiConverterStringINSTANCE.Write(writer, variant_value.Name)
	default:
		_ = variant_value
		panic(fmt.Sprintf("invalid enum value `%v` in FfiConverterWirePathSegment.Write", value))
	}
}

type FfiDestroyerWirePathSegment struct{}

func (_ FfiDestroyerWirePathSegment) Destroy(value WirePathSegment) {
	value.Destroy()
}

// Syntax preset for rendering parameterized paths and trailing wildcards across routers.
type WirePathStyle uint

const (
	WirePathStyleBrace         WirePathStyle = 1
	WirePathStyleBraceStar     WirePathStyle = 2
	WirePathStyleBraceDots     WirePathStyle = 3
	WirePathStyleBracePath     WirePathStyle = 4
	WirePathStyleColonStar     WirePathStyle = 5
	WirePathStyleColonWildcard WirePathStyle = 6
	WirePathStyleAngle         WirePathStyle = 7
)

type FfiConverterWirePathStyle struct{}

var FfiConverterWirePathStyleINSTANCE = FfiConverterWirePathStyle{}

func (c FfiConverterWirePathStyle) Lift(rb RustBufferI) WirePathStyle {
	return LiftFromRustBuffer[WirePathStyle](c, rb)
}

func (c FfiConverterWirePathStyle) Lower(value WirePathStyle) C.RustBuffer {
	return LowerIntoRustBuffer[WirePathStyle](c, value)
}

func (c FfiConverterWirePathStyle) LowerExternal(value WirePathStyle) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[WirePathStyle](c, value))
}
func (FfiConverterWirePathStyle) Read(reader io.Reader) WirePathStyle {
	id := readInt32(reader)
	return WirePathStyle(id)
}

func (FfiConverterWirePathStyle) Write(writer io.Writer, value WirePathStyle) {
	writeInt32(writer, int32(value))
}

type FfiDestroyerWirePathStyle struct{}

func (_ FfiDestroyerWirePathStyle) Destroy(value WirePathStyle) {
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

type FfiConverterSequenceWireFieldSchema struct{}

var FfiConverterSequenceWireFieldSchemaINSTANCE = FfiConverterSequenceWireFieldSchema{}

func (c FfiConverterSequenceWireFieldSchema) Lift(rb RustBufferI) []WireFieldSchema {
	return LiftFromRustBuffer[[]WireFieldSchema](c, rb)
}

func (c FfiConverterSequenceWireFieldSchema) Read(reader io.Reader) []WireFieldSchema {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]WireFieldSchema, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterWireFieldSchemaINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceWireFieldSchema) Lower(value []WireFieldSchema) C.RustBuffer {
	return LowerIntoRustBuffer[[]WireFieldSchema](c, value)
}

func (c FfiConverterSequenceWireFieldSchema) LowerExternal(value []WireFieldSchema) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]WireFieldSchema](c, value))
}

func (c FfiConverterSequenceWireFieldSchema) Write(writer io.Writer, value []WireFieldSchema) {
	if len(value) > math.MaxInt32 {
		panic("[]WireFieldSchema is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterWireFieldSchemaINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceWireFieldSchema struct{}

func (FfiDestroyerSequenceWireFieldSchema) Destroy(sequence []WireFieldSchema) {
	for _, value := range sequence {
		FfiDestroyerWireFieldSchema{}.Destroy(value)
	}
}

type FfiConverterSequenceWireInvariantSpec struct{}

var FfiConverterSequenceWireInvariantSpecINSTANCE = FfiConverterSequenceWireInvariantSpec{}

func (c FfiConverterSequenceWireInvariantSpec) Lift(rb RustBufferI) []WireInvariantSpec {
	return LiftFromRustBuffer[[]WireInvariantSpec](c, rb)
}

func (c FfiConverterSequenceWireInvariantSpec) Read(reader io.Reader) []WireInvariantSpec {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]WireInvariantSpec, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterWireInvariantSpecINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceWireInvariantSpec) Lower(value []WireInvariantSpec) C.RustBuffer {
	return LowerIntoRustBuffer[[]WireInvariantSpec](c, value)
}

func (c FfiConverterSequenceWireInvariantSpec) LowerExternal(value []WireInvariantSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]WireInvariantSpec](c, value))
}

func (c FfiConverterSequenceWireInvariantSpec) Write(writer io.Writer, value []WireInvariantSpec) {
	if len(value) > math.MaxInt32 {
		panic("[]WireInvariantSpec is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterWireInvariantSpecINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceWireInvariantSpec struct{}

func (FfiDestroyerSequenceWireInvariantSpec) Destroy(sequence []WireInvariantSpec) {
	for _, value := range sequence {
		FfiDestroyerWireInvariantSpec{}.Destroy(value)
	}
}

type FfiConverterSequenceWireIssue struct{}

var FfiConverterSequenceWireIssueINSTANCE = FfiConverterSequenceWireIssue{}

func (c FfiConverterSequenceWireIssue) Lift(rb RustBufferI) []WireIssue {
	return LiftFromRustBuffer[[]WireIssue](c, rb)
}

func (c FfiConverterSequenceWireIssue) Read(reader io.Reader) []WireIssue {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]WireIssue, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterWireIssueINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceWireIssue) Lower(value []WireIssue) C.RustBuffer {
	return LowerIntoRustBuffer[[]WireIssue](c, value)
}

func (c FfiConverterSequenceWireIssue) LowerExternal(value []WireIssue) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]WireIssue](c, value))
}

func (c FfiConverterSequenceWireIssue) Write(writer io.Writer, value []WireIssue) {
	if len(value) > math.MaxInt32 {
		panic("[]WireIssue is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterWireIssueINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceWireIssue struct{}

func (FfiDestroyerSequenceWireIssue) Destroy(sequence []WireIssue) {
	for _, value := range sequence {
		FfiDestroyerWireIssue{}.Destroy(value)
	}
}

type FfiConverterSequenceWireOperationSpec struct{}

var FfiConverterSequenceWireOperationSpecINSTANCE = FfiConverterSequenceWireOperationSpec{}

func (c FfiConverterSequenceWireOperationSpec) Lift(rb RustBufferI) []WireOperationSpec {
	return LiftFromRustBuffer[[]WireOperationSpec](c, rb)
}

func (c FfiConverterSequenceWireOperationSpec) Read(reader io.Reader) []WireOperationSpec {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]WireOperationSpec, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterWireOperationSpecINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceWireOperationSpec) Lower(value []WireOperationSpec) C.RustBuffer {
	return LowerIntoRustBuffer[[]WireOperationSpec](c, value)
}

func (c FfiConverterSequenceWireOperationSpec) LowerExternal(value []WireOperationSpec) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]WireOperationSpec](c, value))
}

func (c FfiConverterSequenceWireOperationSpec) Write(writer io.Writer, value []WireOperationSpec) {
	if len(value) > math.MaxInt32 {
		panic("[]WireOperationSpec is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterWireOperationSpecINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceWireOperationSpec struct{}

func (FfiDestroyerSequenceWireOperationSpec) Destroy(sequence []WireOperationSpec) {
	for _, value := range sequence {
		FfiDestroyerWireOperationSpec{}.Destroy(value)
	}
}

type FfiConverterSequenceWirePathSegment struct{}

var FfiConverterSequenceWirePathSegmentINSTANCE = FfiConverterSequenceWirePathSegment{}

func (c FfiConverterSequenceWirePathSegment) Lift(rb RustBufferI) []WirePathSegment {
	return LiftFromRustBuffer[[]WirePathSegment](c, rb)
}

func (c FfiConverterSequenceWirePathSegment) Read(reader io.Reader) []WirePathSegment {
	length := readInt32(reader)
	if length == 0 {
		return nil
	}
	result := make([]WirePathSegment, 0, length)
	for i := int32(0); i < length; i++ {
		result = append(result, FfiConverterWirePathSegmentINSTANCE.Read(reader))
	}
	return result
}

func (c FfiConverterSequenceWirePathSegment) Lower(value []WirePathSegment) C.RustBuffer {
	return LowerIntoRustBuffer[[]WirePathSegment](c, value)
}

func (c FfiConverterSequenceWirePathSegment) LowerExternal(value []WirePathSegment) ExternalCRustBuffer {
	return RustBufferFromC(LowerIntoRustBuffer[[]WirePathSegment](c, value))
}

func (c FfiConverterSequenceWirePathSegment) Write(writer io.Writer, value []WirePathSegment) {
	if len(value) > math.MaxInt32 {
		panic("[]WirePathSegment is too large to fit into Int32")
	}

	writeInt32(writer, int32(len(value)))
	for _, item := range value {
		FfiConverterWirePathSegmentINSTANCE.Write(writer, item)
	}
}

type FfiDestroyerSequenceWirePathSegment struct{}

func (FfiDestroyerSequenceWirePathSegment) Destroy(sequence []WirePathSegment) {
	for _, value := range sequence {
		FfiDestroyerWirePathSegment{}.Destroy(value)
	}
}

// Extract the lowercase host domain from a URL (direct `#[uniffi::export]` alongside `wire`).
func BookmarkDomain(url string) string {
	return FfiConverterStringINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_bookmark_domain(FfiConverterStringINSTANCE.Lower(url), _uniffiStatus),
		}
	}))
}

func DecodeBookmarkListViewHost(bytes []byte, format HostFormat) (BookmarkListView, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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

func ContractOperationsHost() []WireOperationSpec {
	return FfiConverterSequenceWireOperationSpecINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_contract_operations_host(_uniffiStatus),
		}
	}))
}

func FormatPath(endpoint Endpoint, args []string) (string, error) {
	_uniffiRV, _uniffiErr := rustCallWithError[*WireBindError](FfiConverterWireBindError{}, func(_uniffiStatus *C.RustCallStatus) RustBufferI {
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

func RouteOf(endpoint Endpoint) WireRoute {
	return FfiConverterWireRouteINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_route_of(FfiConverterEndpointINSTANCE.Lower(endpoint), _uniffiStatus),
		}
	}))
}

func RouteWith(endpoint Endpoint, style WirePathStyle) WireRoute {
	return FfiConverterWireRouteINSTANCE.Lift(rustCall(func(_uniffiStatus *C.RustCallStatus) RustBufferI {
		return GoRustBuffer{
			inner: C.uniffi_bookmarks_contract_fn_func_route_with(FfiConverterEndpointINSTANCE.Lower(endpoint), FfiConverterWirePathStyleINSTANCE.Lower(style), _uniffiStatus),
		}
	}))
}
