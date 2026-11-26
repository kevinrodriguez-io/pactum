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

// Flat error UniFFI can throw. Carries the Rust `WireError` display text.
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
var ErrWireBindErrorFailed = fmt.Errorf("WireBindErrorFailed")

// Variant structs
type WireBindErrorFailed struct {
	message string
}

func NewWireBindErrorFailed() *WireBindError {
	return &WireBindError{err: &WireBindErrorFailed{}}
}

func (e WireBindErrorFailed) destroy() {
}

func (err WireBindErrorFailed) Error() string {
	return fmt.Sprintf("Failed: %s", err.message)
}

func (self WireBindErrorFailed) Is(target error) bool {
	return target == ErrWireBindErrorFailed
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

	message := FfiConverterStringINSTANCE.Read(reader)
	switch errorID {
	case 1:
		return &WireBindError{&WireBindErrorFailed{message}}
	default:
		panic(fmt.Sprintf("Unknown error code %d in FfiConverterWireBindError.Read()", errorID))
	}

}

func (c FfiConverterWireBindError) Write(writer io.Writer, value *WireBindError) {
	switch variantValue := value.err.(type) {
	case *WireBindErrorFailed:
		writeInt32(writer, 1)
	default:
		_ = variantValue
		panic(fmt.Sprintf("invalid error value `%v` in FfiConverterWireBindError.Write", value))
	}
}

type FfiDestroyerWireBindError struct{}

func (_ FfiDestroyerWireBindError) Destroy(value *WireBindError) {
	switch variantValue := value.err.(type) {
	case WireBindErrorFailed:
		variantValue.destroy()
	default:
		_ = variantValue
		panic(fmt.Sprintf("invalid error value `%v` in FfiDestroyerWireBindError.Destroy", value))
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
