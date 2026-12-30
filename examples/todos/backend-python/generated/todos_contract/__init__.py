from __future__ import annotations


from dataclasses import dataclass
from dataclasses import field as _boltffi_field



from enum import IntEnum



from collections.abc import Sequence



import asyncio



import struct



import sys
from uuid import UUID as _UUID
from pathlib import Path

from . import _native


def _shared_library_filename() -> str:
    if sys.platform == "win32":
        return "todos_contract.dll"
    if sys.platform == "darwin":
        return "libtodos_contract.dylib"
    return "libtodos_contract.so"


_native._initialize_loader(str(Path(__file__).resolve().with_name(_shared_library_filename())))


class _BoltFfiNativeFuture:
    __slots__ = (
        "_handle",
        "_poll",
        "_complete",
        "_cancel",
        "_free",
        "_panic_message",
        "_error_decoder",
    )

    def __init__(
        self,
        handle,
        poll,
        complete,
        cancel,
        free,
        panic_message,
        error_decoder=None,
    ) -> None:
        self._handle = handle
        self._poll = poll
        self._complete = complete
        self._cancel = cancel
        self._free = free
        self._panic_message = panic_message
        self._error_decoder = error_decoder

    def __del__(self) -> None:
        try:
            self.release()
        except Exception:
            pass

    async def wait(self):
        loop = asyncio.get_running_loop()
        handle = self._require_handle()
        try:
            while True:
                ready = loop.create_future()
                self._poll(handle, loop, ready)
                if await ready == 0:
                    break
        except BaseException:
            self.cancel()
            raise
        try:
            return self._complete(handle)
        except RuntimeError as error:
            decoder = self._error_decoder
            if decoder is not None and error.args and isinstance(error.args[0], bytes):
                raise _boltffi_error_exception(decoder(error.args[0])) from error
            raise
        finally:
            self.release()

    def cancel(self) -> None:
        handle = self._handle
        if handle is not None:
            self._handle = None
            self._cancel(handle)
            self._free(handle)

    def release(self) -> None:
        handle = self._handle
        if handle is not None:
            self._handle = None
            self._free(handle)

    def _require_handle(self):
        handle = self._handle
        if handle is None:
            raise RuntimeError("native future is closed")
        return handle



_BOLTFFI_STRUCT_I8 = struct.Struct("<b")
_BOLTFFI_STRUCT_U8 = struct.Struct("<B")
_BOLTFFI_STRUCT_I16 = struct.Struct("<h")
_BOLTFFI_STRUCT_U16 = struct.Struct("<H")
_BOLTFFI_STRUCT_I32 = struct.Struct("<i")
_BOLTFFI_STRUCT_U32 = struct.Struct("<I")
_BOLTFFI_STRUCT_I64 = struct.Struct("<q")
_BOLTFFI_STRUCT_U64 = struct.Struct("<Q")
_BOLTFFI_STRUCT_F32 = struct.Struct("<f")
_BOLTFFI_STRUCT_F64 = struct.Struct("<d")

_BOLTFFI_UNPACK_I8 = _BOLTFFI_STRUCT_I8.unpack_from
_BOLTFFI_UNPACK_I16 = _BOLTFFI_STRUCT_I16.unpack_from
_BOLTFFI_UNPACK_U16 = _BOLTFFI_STRUCT_U16.unpack_from
_BOLTFFI_UNPACK_I32 = _BOLTFFI_STRUCT_I32.unpack_from
_BOLTFFI_UNPACK_U32 = _BOLTFFI_STRUCT_U32.unpack_from
_BOLTFFI_UNPACK_I64 = _BOLTFFI_STRUCT_I64.unpack_from
_BOLTFFI_UNPACK_U64 = _BOLTFFI_STRUCT_U64.unpack_from
_BOLTFFI_UNPACK_F32 = _BOLTFFI_STRUCT_F32.unpack_from
_BOLTFFI_UNPACK_F64 = _BOLTFFI_STRUCT_F64.unpack_from


def _boltffi_u32(value: int) -> bytes:
    return _BOLTFFI_STRUCT_U32.pack(int(value))


def _boltffi_wire_bool(value: bool) -> bytes:
    return b"\x01" if value else b"\x00"


def _boltffi_wire_i8(value: int) -> bytes:
    return _BOLTFFI_STRUCT_I8.pack(int(value))


def _boltffi_wire_u8(value: int) -> bytes:
    return _BOLTFFI_STRUCT_U8.pack(int(value))


def _boltffi_wire_i16(value: int) -> bytes:
    return _BOLTFFI_STRUCT_I16.pack(int(value))


def _boltffi_wire_u16(value: int) -> bytes:
    return _BOLTFFI_STRUCT_U16.pack(int(value))


def _boltffi_wire_i32(value: int) -> bytes:
    return _BOLTFFI_STRUCT_I32.pack(int(value))


def _boltffi_wire_u32(value: int) -> bytes:
    return _BOLTFFI_STRUCT_U32.pack(int(value))


def _boltffi_wire_i64(value: int) -> bytes:
    return _BOLTFFI_STRUCT_I64.pack(int(value))


def _boltffi_wire_u64(value: int) -> bytes:
    return _BOLTFFI_STRUCT_U64.pack(int(value))


def _boltffi_wire_isize(value: int) -> bytes:
    return _BOLTFFI_STRUCT_I64.pack(int(value))


def _boltffi_wire_usize(value: int) -> bytes:
    return _BOLTFFI_STRUCT_U64.pack(int(value))


def _boltffi_wire_f32(value: float) -> bytes:
    return _BOLTFFI_STRUCT_F32.pack(float(value))


def _boltffi_wire_f64(value: float) -> bytes:
    return _BOLTFFI_STRUCT_F64.pack(float(value))


def _boltffi_wire_string(value: str) -> bytes:
    payload = value.encode("utf-8")
    return _boltffi_u32(len(payload)) + payload


def _boltffi_wire_bytes(value: bytes) -> bytes:
    payload = bytes(value)
    return _boltffi_u32(len(payload)) + payload


def _boltffi_split_duration(value: float) -> tuple[int, int]:
    total = float(value)
    if total < 0:
        raise ValueError("duration must be non-negative")
    seconds = int(total)
    nanos = round((total - seconds) * 1_000_000_000)
    if nanos == 1_000_000_000:
        return seconds + 1, 0
    return seconds, nanos


def _boltffi_split_system_time(value: float) -> tuple[int, int]:
    total = float(value)
    seconds = int(total // 1)
    nanos = round((total - seconds) * 1_000_000_000)
    if nanos == 1_000_000_000:
        return seconds + 1, 0
    return seconds, nanos


def _boltffi_wire_duration(value: float) -> bytes:
    seconds, nanos = _boltffi_split_duration(value)
    return seconds.to_bytes(8, "little", signed=False) + nanos.to_bytes(4, "little", signed=False)


def _boltffi_wire_system_time(value: float) -> bytes:
    seconds, nanos = _boltffi_split_system_time(value)
    return seconds.to_bytes(8, "little", signed=True) + nanos.to_bytes(4, "little", signed=False)


def _boltffi_wire_uuid(value: _UUID | str) -> bytes:
    raw = _UUID(str(value)).bytes
    high = int.from_bytes(raw[:8], "big")
    low = int.from_bytes(raw[8:], "big")
    return high.to_bytes(8, "little", signed=False) + low.to_bytes(8, "little", signed=False)


def _boltffi_wire_url(value: str) -> bytes:
    return _boltffi_wire_string(str(value))


def _boltffi_wire_optional(value, encode) -> bytes:
    if value is None:
        return b"\x00"
    return b"\x01" + encode(value)


def _boltffi_wire_result(value, encode_ok, encode_err) -> bytes:
    ok, payload = value
    if ok:
        return b"\x00" + encode_ok(payload)
    return b"\x01" + encode_err(payload)


def _boltffi_wire_sequence(value, count, encode) -> bytes:
    items = list(value)
    if len(items) != count:
        raise ValueError("invalid BoltFFI sequence count")
    return _boltffi_u32(count) + b"".join(encode(item) for item in items)


def _boltffi_wire_map(value, encode_key, encode_value) -> bytes:
    items = list(value.items())
    return _boltffi_u32(len(items)) + b"".join(
        encode_key(key) + encode_value(item) for key, item in items
    )


def _boltffi_enum_value(value, enum_type, enum_name: str) -> int:
    if not isinstance(value, enum_type):
        raise TypeError(f"expected {enum_name}")
    return int(value)


def _boltffi_error_exception(error):
    for error_type in type(error).__mro__:
        exception_type = globals().get(f"{error_type.__name__}Exception")
        if exception_type is not None:
            return exception_type(error)
    return RuntimeError(error)


def _boltffi_call(error_decoder, call):
    try:
        return call()
    except RuntimeError as error:
        if error.args and isinstance(error.args[0], bytes):
            raise _boltffi_error_exception(error_decoder(error.args[0])) from error
        raise


class _BoltFfiWireReader:
    __slots__ = ("_data", "_offset")

    def __init__(self, data: bytes) -> None:
        self._data = data
        self._offset = 0

    def finish(self) -> None:
        if self._offset != len(self._data):
            raise ValueError("trailing BoltFFI wire bytes")

    def read(self, count: int) -> bytes:
        offset = self._offset
        end = offset + count
        if end > len(self._data):
            raise ValueError("truncated BoltFFI wire bytes")
        self._offset = end
        return self._data[offset:end]

    def bool(self) -> bool:
        value = self.u8()
        if value > 1:
            raise ValueError("invalid BoltFFI bool")
        return value == 1

    def i8(self) -> int:
        offset = self._offset
        self._offset = offset + 1
        return _BOLTFFI_UNPACK_I8(self._data, offset)[0]

    def u8(self) -> int:
        offset = self._offset
        if offset >= len(self._data):
            raise ValueError("truncated BoltFFI wire bytes")
        self._offset = offset + 1
        return self._data[offset]

    def i16(self) -> int:
        offset = self._offset
        self._offset = offset + 2
        return _BOLTFFI_UNPACK_I16(self._data, offset)[0]

    def u16(self) -> int:
        offset = self._offset
        self._offset = offset + 2
        return _BOLTFFI_UNPACK_U16(self._data, offset)[0]

    def i32(self) -> int:
        offset = self._offset
        self._offset = offset + 4
        return _BOLTFFI_UNPACK_I32(self._data, offset)[0]

    def u32(self) -> int:
        offset = self._offset
        self._offset = offset + 4
        return _BOLTFFI_UNPACK_U32(self._data, offset)[0]

    def i64(self) -> int:
        offset = self._offset
        self._offset = offset + 8
        return _BOLTFFI_UNPACK_I64(self._data, offset)[0]

    def u64(self) -> int:
        offset = self._offset
        self._offset = offset + 8
        return _BOLTFFI_UNPACK_U64(self._data, offset)[0]

    def isize(self) -> int:
        return self.i64()

    def usize(self) -> int:
        return self.u64()

    def f32(self) -> float:
        offset = self._offset
        self._offset = offset + 4
        return _BOLTFFI_UNPACK_F32(self._data, offset)[0]

    def f64(self) -> float:
        offset = self._offset
        self._offset = offset + 8
        return _BOLTFFI_UNPACK_F64(self._data, offset)[0]

    def string(self) -> str:
        count = self.u32()
        offset = self._offset
        end = offset + count
        if end > len(self._data):
            raise ValueError("truncated BoltFFI wire bytes")
        self._offset = end
        return str(memoryview(self._data)[offset:end], "utf-8")

    def bytes(self) -> bytes:
        return self.read(self.u32())

    def fixed(self, layout) -> tuple:
        offset = self._offset
        self._offset = offset + layout.size
        return layout.unpack_from(self._data, offset)

    def fixed_sequence(self, layout, factory) -> list:
        count = self.u32()
        offset = self._offset
        end = offset + count * layout.size
        if end > len(self._data):
            raise ValueError("truncated BoltFFI wire bytes")
        self._offset = end
        window = memoryview(self._data)[offset:end]
        return [factory(*values) for values in layout.iter_unpack(window)]

    def enum_sequence(self, layout, enum_type) -> list:
        count = self.u32()
        offset = self._offset
        end = offset + count * layout.size
        if end > len(self._data):
            raise ValueError("truncated BoltFFI wire bytes")
        self._offset = end
        window = memoryview(self._data)[offset:end]
        members = enum_type._value2member_map_
        try:
            return [members[value] for (value,) in layout.iter_unpack(window)]
        except KeyError as error:
            raise ValueError(f"invalid {enum_type.__name__} value") from error

    def duration(self) -> float:
        return self.u64() + self.u32() / 1_000_000_000

    def system_time(self) -> float:
        return self.i64() + self.u32() / 1_000_000_000

    def uuid(self) -> _UUID:
        high = self.u64().to_bytes(8, "big", signed=False)
        low = self.u64().to_bytes(8, "big", signed=False)
        return _UUID(bytes=high + low)

    def url(self) -> str:
        return self.string()

    def optional(self, decode):
        tag = self.u8()
        if tag == 0:
            return None
        if tag == 1:
            return decode()
        raise ValueError("invalid BoltFFI option tag")

    def result(self, decode_ok, decode_err):
        tag = self.u8()
        if tag == 0:
            return (True, decode_ok())
        if tag == 1:
            return (False, decode_err())
        raise ValueError("invalid BoltFFI result tag")

    def sequence(self, decode) -> list:
        return [decode() for _ in range(self.u32())]

    def map(self, decode_key, decode_value) -> dict:
        return {decode_key(): decode_value() for _ in range(self.u32())}


def _boltffi_read_wire(data: bytes, decode):
    reader = _BoltFfiWireReader(data)
    try:
        value = decode(reader)
    except struct.error as error:
        raise ValueError("truncated BoltFFI wire bytes") from error
    reader.finish()
    return value



def _boltffi_read_89cd31291d2aefa4(data: bytes):
    return _boltffi_read_wire(data, lambda reader: reader.string())


_native._register_wire_codec("read_89cd31291d2aefa4", _boltffi_read_89cd31291d2aefa4)


def _boltffi_read_4935a24d451f6a8e(data: bytes):
    return _boltffi_read_wire(data, lambda reader: PactumBindError._boltffi_from_reader(reader))


_native._register_wire_codec("read_4935a24d451f6a8e", _boltffi_read_4935a24d451f6a8e)


def _boltffi_read_59402d300c29d9aa(data: bytes):
    return _boltffi_read_wire(data, lambda reader: reader.sequence(lambda: PactumOperationSpec._boltffi_from_reader(reader)))


_native._register_wire_codec("read_59402d300c29d9aa", _boltffi_read_59402d300c29d9aa)


def _boltffi_read_749d25f90ca5ba82(data: bytes):
    return _boltffi_read_wire(data, lambda reader: CreateTodoBody._boltffi_from_reader(reader))


_native._register_wire_codec("read_749d25f90ca5ba82", _boltffi_read_749d25f90ca5ba82)


def _boltffi_read_1497d20162db7713(data: bytes):
    return _boltffi_read_wire(data, lambda reader: CreateUserBody._boltffi_from_reader(reader))


_native._register_wire_codec("read_1497d20162db7713", _boltffi_read_1497d20162db7713)


def _boltffi_read_34a7cde8603a4160(data: bytes):
    return _boltffi_read_wire(data, lambda reader: ErrorView._boltffi_from_reader(reader))


_native._register_wire_codec("read_34a7cde8603a4160", _boltffi_read_34a7cde8603a4160)


def _boltffi_read_146d324414895b9b(data: bytes):
    return _boltffi_read_wire(data, lambda reader: TodoListView._boltffi_from_reader(reader))


_native._register_wire_codec("read_146d324414895b9b", _boltffi_read_146d324414895b9b)


def _boltffi_read_347d2e2b11e825e8(data: bytes):
    return _boltffi_read_wire(data, lambda reader: TodoUrgency._boltffi_from_reader(reader))


_native._register_wire_codec("read_347d2e2b11e825e8", _boltffi_read_347d2e2b11e825e8)


def _boltffi_read_d477da33681de279(data: bytes):
    return _boltffi_read_wire(data, lambda reader: TodoView._boltffi_from_reader(reader))


_native._register_wire_codec("read_d477da33681de279", _boltffi_read_d477da33681de279)


def _boltffi_read_f45d365d172a914e(data: bytes):
    return _boltffi_read_wire(data, lambda reader: UpdateTodoBody._boltffi_from_reader(reader))


_native._register_wire_codec("read_f45d365d172a914e", _boltffi_read_f45d365d172a914e)


def _boltffi_read_9457e2656d604ddf(data: bytes):
    return _boltffi_read_wire(data, lambda reader: UserListView._boltffi_from_reader(reader))


_native._register_wire_codec("read_9457e2656d604ddf", _boltffi_read_9457e2656d604ddf)


def _boltffi_read_b467de4c6abf182c(data: bytes):
    return _boltffi_read_wire(data, lambda reader: UserView._boltffi_from_reader(reader))


_native._register_wire_codec("read_b467de4c6abf182c", _boltffi_read_b467de4c6abf182c)


def _boltffi_read_0de21504f16dc720(data: bytes):
    return _boltffi_read_wire(data, lambda reader: reader.bytes())


_native._register_wire_codec("read_0de21504f16dc720", _boltffi_read_0de21504f16dc720)


def _boltffi_read_7472863bbe539f0a(data: bytes):
    return _boltffi_read_wire(data, lambda reader: PactumRoute._boltffi_from_reader(reader))


_native._register_wire_codec("read_7472863bbe539f0a", _boltffi_read_7472863bbe539f0a)



def _boltffi_write_0ca7b2c561df87ce(self) -> bytes:
    return self._boltffi_wire()


_native._register_wire_codec("write_0ca7b2c561df87ce", _boltffi_write_0ca7b2c561df87ce)


def _boltffi_write_af047352c661dda4(bytes) -> bytes:
    return _boltffi_wire_bytes(bytes)


_native._register_wire_codec("write_af047352c661dda4", _boltffi_write_af047352c661dda4)


def _boltffi_write_30a09154c506c328(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_30a09154c506c328", _boltffi_write_30a09154c506c328)


def _boltffi_write_d09b3d5d1b3c7fb9(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_d09b3d5d1b3c7fb9", _boltffi_write_d09b3d5d1b3c7fb9)


def _boltffi_write_7095e96571723c4a(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_7095e96571723c4a", _boltffi_write_7095e96571723c4a)


def _boltffi_write_d0c5dd1a698e9b31(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_d0c5dd1a698e9b31", _boltffi_write_d0c5dd1a698e9b31)


def _boltffi_write_70c08922bfc457c2(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_70c08922bfc457c2", _boltffi_write_70c08922bfc457c2)


def _boltffi_write_10bb352b15fa1453(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_10bb352b15fa1453", _boltffi_write_10bb352b15fa1453)


def _boltffi_write_b0b5e1336c2fd0e4(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_b0b5e1336c2fd0e4", _boltffi_write_b0b5e1336c2fd0e4)


def _boltffi_write_50b08d3bc2658d75(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_50b08d3bc2658d75", _boltffi_write_50b08d3bc2658d75)


def _boltffi_write_f0ab3944189b4a06(value) -> bytes:
    return value._boltffi_wire()


_native._register_wire_codec("write_f0ab3944189b4a06", _boltffi_write_f0ab3944189b4a06)


def _boltffi_write_ee227212efa340c3(priority) -> bytes:
    return _boltffi_wire_string(priority)


_native._register_wire_codec("write_ee227212efa340c3", _boltffi_write_ee227212efa340c3)


def _boltffi_write_7be14cea86527e09(due_date) -> bytes:
    return _boltffi_wire_optional(due_date, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0))


_native._register_wire_codec("write_7be14cea86527e09", _boltffi_write_7be14cea86527e09)


def _boltffi_write_fe8e44f698e0c3ae(today_ymd) -> bytes:
    return _boltffi_wire_string(today_ymd)


_native._register_wire_codec("write_fe8e44f698e0c3ae", _boltffi_write_fe8e44f698e0c3ae)


def _boltffi_write_65b04df6a6f005f7(args) -> bytes:
    return _boltffi_wire_sequence(args, len(args), lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0))


_native._register_wire_codec("write_65b04df6a6f005f7", _boltffi_write_65b04df6a6f005f7)


def _boltffi_write_4a8602185af9f863(title) -> bytes:
    return _boltffi_wire_string(title)


_native._register_wire_codec("write_4a8602185af9f863", _boltffi_write_4a8602185af9f863)


def _boltffi_write_b3e52993cc420f2e(notes) -> bytes:
    return _boltffi_wire_string(notes)


_native._register_wire_codec("write_b3e52993cc420f2e", _boltffi_write_b3e52993cc420f2e)



class Endpoint(IntEnum):
    LIST_USERS = 0
    CREATE_USER = 1
    LIST_TODOS = 2
    CREATE_TODO = 3

_native._register_endpoint(Endpoint)



class HostFormat(IntEnum):
    """Host-facing codec selector. Converts into [`pactum::Format`]."""
    BINARY = 0
    JSON = 1

_native._register_host_format(HostFormat)



class PactumBindError:
    """Rich structured error exposed across BoltFFI (preserves machine code and field issues)."""
    __slots__ = ()

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumBindError":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumBindError":
        tag = reader.u32()
        if tag == 0:
            return PactumBindErrorFrameTooLarge._boltffi_from_reader_payload(reader)
        if tag == 1:
            return PactumBindErrorCodec._boltffi_from_reader_payload(reader)
        if tag == 2:
            return PactumBindErrorInvalid._boltffi_from_reader_payload(reader)
        if tag == 3:
            return PactumBindErrorHost._boltffi_from_reader_payload(reader)
        raise ValueError("invalid PactumBindError tag")


@dataclass(frozen=True, slots=True)
class PactumBindErrorFrameTooLarge(PactumBindError):
    reason: str
    max_frame_bytes: int
    actual_bytes: int

    def _boltffi_wire(self) -> bytes:
        return _boltffi_wire_u32(0) + b"".join((
            _boltffi_wire_string(self.reason),
            _boltffi_wire_u64(self.max_frame_bytes),
            _boltffi_wire_u64(self.actual_bytes),
        ))

    @classmethod
    def _boltffi_from_reader_payload(cls, reader: "_BoltFfiWireReader") -> "PactumBindErrorFrameTooLarge":
        return cls(
            reason=reader.string(),
            max_frame_bytes=reader.u64(),
            actual_bytes=reader.u64(),
        )


@dataclass(frozen=True, slots=True)
class PactumBindErrorCodec(PactumBindError):
    reason: str

    def _boltffi_wire(self) -> bytes:
        return _boltffi_wire_u32(1) + b"".join((
            _boltffi_wire_string(self.reason),
        ))

    @classmethod
    def _boltffi_from_reader_payload(cls, reader: "_BoltFfiWireReader") -> "PactumBindErrorCodec":
        return cls(
            reason=reader.string(),
        )


@dataclass(frozen=True, slots=True)
class PactumBindErrorInvalid(PactumBindError):
    code: str
    reason: str
    issues: list[PactumIssue]

    def _boltffi_wire(self) -> bytes:
        return _boltffi_wire_u32(2) + b"".join((
            _boltffi_wire_string(self.code),
            _boltffi_wire_string(self.reason),
            _boltffi_wire_sequence(self.issues, len(self.issues), lambda __boltffi_value_0: __boltffi_value_0._boltffi_wire()),
        ))

    @classmethod
    def _boltffi_from_reader_payload(cls, reader: "_BoltFfiWireReader") -> "PactumBindErrorInvalid":
        return cls(
            code=reader.string(),
            reason=reader.string(),
            issues=reader.sequence(lambda: PactumIssue._boltffi_from_reader(reader)),
        )


@dataclass(frozen=True, slots=True)
class PactumBindErrorHost(PactumBindError):
    code: str
    reason: str

    def _boltffi_wire(self) -> bytes:
        return _boltffi_wire_u32(3) + b"".join((
            _boltffi_wire_string(self.code),
            _boltffi_wire_string(self.reason),
        ))

    @classmethod
    def _boltffi_from_reader_payload(cls, reader: "_BoltFfiWireReader") -> "PactumBindErrorHost":
        return cls(
            code=reader.string(),
            reason=reader.string(),
        )



_native._register_pactum_bind_error(PactumBindError)


class PactumBindErrorException(RuntimeError):
    __slots__ = ("error",)

    def __init__(self, error: PactumBindError) -> None:
        self.error = error
        super().__init__(error)



class PactumPathSegment:
    """Parsed path segment AST exposed over BoltFFI for custom router adapters."""
    __slots__ = ()

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumPathSegment":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumPathSegment":
        tag = reader.u32()
        if tag == 0:
            return PactumPathSegmentStatic._boltffi_from_reader_payload(reader)
        if tag == 1:
            return PactumPathSegmentParam._boltffi_from_reader_payload(reader)
        if tag == 2:
            return PactumPathSegmentWildcard._boltffi_from_reader_payload(reader)
        raise ValueError("invalid PactumPathSegment tag")


@dataclass(frozen=True, slots=True)
class PactumPathSegmentStatic(PactumPathSegment):
    value: str

    def _boltffi_wire(self) -> bytes:
        return _boltffi_wire_u32(0) + b"".join((
            _boltffi_wire_string(self.value),
        ))

    @classmethod
    def _boltffi_from_reader_payload(cls, reader: "_BoltFfiWireReader") -> "PactumPathSegmentStatic":
        return cls(
            value=reader.string(),
        )


@dataclass(frozen=True, slots=True)
class PactumPathSegmentParam(PactumPathSegment):
    name: str

    def _boltffi_wire(self) -> bytes:
        return _boltffi_wire_u32(1) + b"".join((
            _boltffi_wire_string(self.name),
        ))

    @classmethod
    def _boltffi_from_reader_payload(cls, reader: "_BoltFfiWireReader") -> "PactumPathSegmentParam":
        return cls(
            name=reader.string(),
        )


@dataclass(frozen=True, slots=True)
class PactumPathSegmentWildcard(PactumPathSegment):
    name: str

    def _boltffi_wire(self) -> bytes:
        return _boltffi_wire_u32(2) + b"".join((
            _boltffi_wire_string(self.name),
        ))

    @classmethod
    def _boltffi_from_reader_payload(cls, reader: "_BoltFfiWireReader") -> "PactumPathSegmentWildcard":
        return cls(
            name=reader.string(),
        )



_native._register_pactum_path_segment(PactumPathSegment)



class PactumPathStyle(IntEnum):
    """Syntax preset for rendering parameterized paths and trailing wildcards across routers."""
    BRACE = 0
    BRACE_STAR = 1
    BRACE_DOTS = 2
    BRACE_PATH = 3
    COLON_STAR = 4
    COLON_WILDCARD = 5
    ANGLE = 6

_native._register_pactum_path_style(PactumPathStyle)




@dataclass(frozen=True, slots=True)
class CreateTodoBody:
    title: str
    priority: str
    due_date: str | None
    notes: str

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.title),
            _boltffi_wire_string(self.priority),
            _boltffi_wire_optional(self.due_date, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_string(self.notes),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "CreateTodoBody":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "CreateTodoBody":
        return cls(
            title=reader.string(),
            priority=reader.string(),
            due_date=reader.optional(lambda: reader.string()),
            notes=reader.string(),
        )


_native._register_create_todo_body(CreateTodoBody)



@dataclass(frozen=True, slots=True)
class CreateUserBody:
    email: str
    display_name: str

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.email),
            _boltffi_wire_string(self.display_name),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "CreateUserBody":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "CreateUserBody":
        return cls(
            email=reader.string(),
            display_name=reader.string(),
        )


_native._register_create_user_body(CreateUserBody)



@dataclass(frozen=True, slots=True)
class ErrorView:
    code: str
    reason: str

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.code),
            _boltffi_wire_string(self.reason),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "ErrorView":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "ErrorView":
        return cls(
            code=reader.string(),
            reason=reader.string(),
        )


_native._register_error_view(ErrorView)



@dataclass(frozen=True, slots=True)
class PactumCommandSpec:
    """Discoverable command entry exposed over BoltFFI."""
    name: str
    reply: str
    doc: str | None
    deprecated: bool
    fields: list[PactumFieldSchema]
    invariants: list[PactumInvariantSpec]

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.name),
            _boltffi_wire_string(self.reply),
            _boltffi_wire_optional(self.doc, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_bool(self.deprecated),
            _boltffi_wire_sequence(self.fields, len(self.fields), lambda __boltffi_value_0: __boltffi_value_0._boltffi_wire()),
            _boltffi_wire_sequence(self.invariants, len(self.invariants), lambda __boltffi_value_0: __boltffi_value_0._boltffi_wire()),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumCommandSpec":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumCommandSpec":
        return cls(
            name=reader.string(),
            reply=reader.string(),
            doc=reader.optional(lambda: reader.string()),
            deprecated=reader.bool(),
            fields=reader.sequence(lambda: PactumFieldSchema._boltffi_from_reader(reader)),
            invariants=reader.sequence(lambda: PactumInvariantSpec._boltffi_from_reader(reader)),
        )


_native._register_pactum_command_spec(PactumCommandSpec)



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

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.name),
            _boltffi_wire_string(self.type_name),
            _boltffi_wire_bool(self.optional),
            _boltffi_wire_optional(self.doc, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_bool(self.deprecated),
            _boltffi_wire_bool(self.flatten),
            _boltffi_wire_sequence(self.normalizers, len(self.normalizers), lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_sequence(self.invariants, len(self.invariants), lambda __boltffi_value_0: __boltffi_value_0._boltffi_wire()),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumFieldSchema":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumFieldSchema":
        return cls(
            name=reader.string(),
            type_name=reader.string(),
            optional=reader.bool(),
            doc=reader.optional(lambda: reader.string()),
            deprecated=reader.bool(),
            flatten=reader.bool(),
            normalizers=reader.sequence(lambda: reader.string()),
            invariants=reader.sequence(lambda: PactumInvariantSpec._boltffi_from_reader(reader)),
        )


_native._register_pactum_field_schema(PactumFieldSchema)



@dataclass(frozen=True, slots=True)
class PactumInvariantSpec:
    """Discoverable invariant spec exposed over BoltFFI."""
    code: str
    field: str | None
    kind: str
    detail: str
    scope: str | None

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.code),
            _boltffi_wire_optional(self.field, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_string(self.kind),
            _boltffi_wire_string(self.detail),
            _boltffi_wire_optional(self.scope, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumInvariantSpec":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumInvariantSpec":
        return cls(
            code=reader.string(),
            field=reader.optional(lambda: reader.string()),
            kind=reader.string(),
            detail=reader.string(),
            scope=reader.optional(lambda: reader.string()),
        )


_native._register_pactum_invariant_spec(PactumInvariantSpec)



@dataclass(frozen=True, slots=True)
class PactumIssue:
    """One field or cross-field invariant failure exposed over BoltFFI."""
    field: str
    code: str
    reason: str

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.field),
            _boltffi_wire_string(self.code),
            _boltffi_wire_string(self.reason),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumIssue":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumIssue":
        return cls(
            field=reader.string(),
            code=reader.string(),
            reason=reader.string(),
        )


_native._register_pactum_issue(PactumIssue)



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

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.name),
            _boltffi_wire_optional(self.body, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_string(self.response),
            _boltffi_wire_optional(self.method, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_optional(self.path, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_optional(self.status, lambda __boltffi_value_0: _boltffi_wire_u16(__boltffi_value_0)),
            _boltffi_wire_optional(self.path_params, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_optional(self.query, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_optional(self.headers, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_sequence(self.errors, len(self.errors), lambda __boltffi_value_0: _boltffi_wire_u16(__boltffi_value_0)),
            _boltffi_wire_optional(self.doc, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_bool(self.deprecated),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumOperationSpec":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumOperationSpec":
        return cls(
            name=reader.string(),
            body=reader.optional(lambda: reader.string()),
            response=reader.string(),
            method=reader.optional(lambda: reader.string()),
            path=reader.optional(lambda: reader.string()),
            status=reader.optional(lambda: reader.u16()),
            path_params=reader.optional(lambda: reader.string()),
            query=reader.optional(lambda: reader.string()),
            headers=reader.optional(lambda: reader.string()),
            errors=reader.sequence(lambda: reader.u16()),
            doc=reader.optional(lambda: reader.string()),
            deprecated=reader.bool(),
        )


_native._register_pactum_operation_spec(PactumOperationSpec)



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

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.name),
            _boltffi_wire_string(self.method),
            _boltffi_wire_string(self.path),
            _boltffi_wire_string(self.pattern),
            _boltffi_wire_u16(self.status),
            _boltffi_wire_string(self.colon_path),
            _boltffi_wire_sequence(self.segments, len(self.segments), lambda __boltffi_value_0: __boltffi_value_0._boltffi_wire()),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "PactumRoute":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "PactumRoute":
        return cls(
            name=reader.string(),
            method=reader.string(),
            path=reader.string(),
            pattern=reader.string(),
            status=reader.u16(),
            colon_path=reader.string(),
            segments=reader.sequence(lambda: PactumPathSegment._boltffi_from_reader(reader)),
        )


_native._register_pactum_route(PactumRoute)



@dataclass(frozen=True, slots=True)
class TodoListView:
    todos: list[TodoView]

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_sequence(self.todos, len(self.todos), lambda __boltffi_value_0: __boltffi_value_0._boltffi_wire()),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "TodoListView":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "TodoListView":
        return cls(
            todos=reader.sequence(lambda: TodoView._boltffi_from_reader(reader)),
        )


_native._register_todo_list_view(TodoListView)



@dataclass(frozen=True, slots=True)
class TodoUrgency:
    score: int
    label: str
    is_overdue: bool

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_u8(self.score),
            _boltffi_wire_string(self.label),
            _boltffi_wire_bool(self.is_overdue),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "TodoUrgency":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "TodoUrgency":
        return cls(
            score=reader.u8(),
            label=reader.string(),
            is_overdue=reader.bool(),
        )


_native._register_todo_urgency(TodoUrgency)



@dataclass(frozen=True, slots=True)
class TodoView:
    id: int
    user_id: int
    title: str
    completed: bool
    priority: str
    due_date: str | None
    notes: str

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_i64(self.id),
            _boltffi_wire_i64(self.user_id),
            _boltffi_wire_string(self.title),
            _boltffi_wire_bool(self.completed),
            _boltffi_wire_string(self.priority),
            _boltffi_wire_optional(self.due_date, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
            _boltffi_wire_string(self.notes),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "TodoView":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "TodoView":
        return cls(
            id=reader.i64(),
            user_id=reader.i64(),
            title=reader.string(),
            completed=reader.bool(),
            priority=reader.string(),
            due_date=reader.optional(lambda: reader.string()),
            notes=reader.string(),
        )


_native._register_todo_view(TodoView)



@dataclass(frozen=True, slots=True)
class UpdateTodoBody:
    title: str
    completed: bool
    priority: str
    due_date: str | None

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_string(self.title),
            _boltffi_wire_bool(self.completed),
            _boltffi_wire_string(self.priority),
            _boltffi_wire_optional(self.due_date, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "UpdateTodoBody":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "UpdateTodoBody":
        return cls(
            title=reader.string(),
            completed=reader.bool(),
            priority=reader.string(),
            due_date=reader.optional(lambda: reader.string()),
        )


_native._register_update_todo_body(UpdateTodoBody)



@dataclass(frozen=True, slots=True)
class UserListView:
    users: list[UserView]

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_sequence(self.users, len(self.users), lambda __boltffi_value_0: __boltffi_value_0._boltffi_wire()),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "UserListView":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "UserListView":
        return cls(
            users=reader.sequence(lambda: UserView._boltffi_from_reader(reader)),
        )


_native._register_user_list_view(UserListView)



@dataclass(frozen=True, slots=True)
class UserView:
    id: int
    email: str
    display_name: str

    def _boltffi_wire(self) -> bytes:
        return b"".join((
            _boltffi_wire_i64(self.id),
            _boltffi_wire_string(self.email),
            _boltffi_wire_string(self.display_name),
        ))

    @classmethod
    def _boltffi_from_wire(cls, data: bytes) -> "UserView":
        reader = _BoltFfiWireReader(data)
        try:
            value = cls._boltffi_from_reader(reader)
        except struct.error as error:
            raise ValueError("truncated BoltFFI wire bytes") from error
        reader.finish()
        return value

    @classmethod
    def _boltffi_from_reader(cls, reader: "_BoltFfiWireReader") -> "UserView":
        return cls(
            id=reader.i64(),
            email=reader.string(),
            display_name=reader.string(),
        )


_native._register_user_view(UserView)







def contract_agent_tools_json_host() -> str:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.contract_agent_tools_json_host())
def contract_idl_json_host() -> str:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.contract_idl_json_host())
def contract_json_schema_host() -> str:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.contract_json_schema_host())
def contract_openapi_json_host() -> str:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.contract_openapi_json_host())
def contract_operations_host() -> list[PactumOperationSpec]:
    return _boltffi_read_wire(_native.contract_operations_host(), lambda reader: reader.sequence(lambda: PactumOperationSpec._boltffi_from_reader(reader)))
def contract_typescript_client_host() -> str:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.contract_typescript_client_host())
def contract_typescript_host() -> str:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.contract_typescript_host())
def decode_create_todo_body_host(bytes: bytes, format: HostFormat) -> CreateTodoBody:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_create_todo_body_host(bytes, format)), lambda reader: CreateTodoBody._boltffi_from_reader(reader))
def decode_create_user_body_host(bytes: bytes, format: HostFormat) -> CreateUserBody:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_create_user_body_host(bytes, format))
async def decode_create_user_body_server_async_host(bytes: bytes, format: HostFormat, resolver: object) -> CreateUserBody:
    __boltffi_future = _BoltFfiNativeFuture(
        handle=_native.decode_create_user_body_server_async_host(bytes, format, resolver),
        poll=_native.decode_create_user_body_server_async_host__poll,
        complete=_native.decode_create_user_body_server_async_host__complete,
        cancel=_native.decode_create_user_body_server_async_host__cancel,
        free=_native.decode_create_user_body_server_async_host__free,
        panic_message=_native.decode_create_user_body_server_async_host__panic_message,
        error_decoder=_boltffi_read_4935a24d451f6a8e,
    )
    return await __boltffi_future.wait()
def decode_create_user_body_server_host(bytes: bytes, format: HostFormat) -> CreateUserBody:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_create_user_body_server_host(bytes, format))
def decode_error_view_host(bytes: bytes, format: HostFormat) -> ErrorView:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_error_view_host(bytes, format))
def decode_todo_list_view_host(bytes: bytes, format: HostFormat) -> TodoListView:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_todo_list_view_host(bytes, format)), lambda reader: TodoListView._boltffi_from_reader(reader))
def decode_todo_urgency_host(bytes: bytes, format: HostFormat) -> TodoUrgency:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_todo_urgency_host(bytes, format))
def decode_todo_view_host(bytes: bytes, format: HostFormat) -> TodoView:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_todo_view_host(bytes, format)), lambda reader: TodoView._boltffi_from_reader(reader))
def decode_update_todo_body_host(bytes: bytes, format: HostFormat) -> UpdateTodoBody:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_update_todo_body_host(bytes, format)), lambda reader: UpdateTodoBody._boltffi_from_reader(reader))
def decode_user_list_view_host(bytes: bytes, format: HostFormat) -> UserListView:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_user_list_view_host(bytes, format)), lambda reader: UserListView._boltffi_from_reader(reader))
def decode_user_view_host(bytes: bytes, format: HostFormat) -> UserView:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.decode_user_view_host(bytes, format))
def encode_create_todo_body_host(value: CreateTodoBody, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_create_todo_body_host(value._boltffi_wire(), format))
def encode_create_user_body_host(value: CreateUserBody, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_create_user_body_host(value, format))
def encode_create_user_body_server_host(value: CreateUserBody, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_create_user_body_server_host(value, format))
def encode_error_view_host(value: ErrorView, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_error_view_host(value, format))
def encode_todo_list_view_host(value: TodoListView, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_todo_list_view_host(value._boltffi_wire(), format))
def encode_todo_urgency_host(value: TodoUrgency, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_todo_urgency_host(value, format))
def encode_todo_view_host(value: TodoView, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_todo_view_host(value._boltffi_wire(), format))
def encode_update_todo_body_host(value: UpdateTodoBody, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_update_todo_body_host(value._boltffi_wire(), format))
def encode_user_list_view_host(value: UserListView, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_user_list_view_host(value._boltffi_wire(), format))
def encode_user_view_host(value: UserView, format: HostFormat) -> bytes:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.encode_user_view_host(value, format))
def evaluate_todo_urgency(priority: str, due_date: str | None, today_ymd: str, completed: bool) -> TodoUrgency:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.evaluate_todo_urgency(priority, _boltffi_wire_optional(due_date, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)), today_ymd, completed))
def format_path(endpoint: Endpoint, args: Sequence[str]) -> str:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.format_path(endpoint, args))
def route_of(endpoint: Endpoint) -> PactumRoute:
    return _boltffi_read_wire(_native.route_of(endpoint), lambda reader: PactumRoute._boltffi_from_reader(reader))
def route_with(endpoint: Endpoint, style: PactumPathStyle) -> PactumRoute:
    return _boltffi_read_wire(_native.route_with(endpoint, style), lambda reader: PactumRoute._boltffi_from_reader(reader))
def validate_create_todo_body_host(value: CreateTodoBody) -> CreateTodoBody:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_create_todo_body_host(value._boltffi_wire())), lambda reader: CreateTodoBody._boltffi_from_reader(reader))
def validate_create_user_body_host(value: CreateUserBody) -> CreateUserBody:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_create_user_body_host(value))
async def validate_create_user_body_server_async_host(value: CreateUserBody, resolver: object) -> CreateUserBody:
    __boltffi_future = _BoltFfiNativeFuture(
        handle=_native.validate_create_user_body_server_async_host(value, resolver),
        poll=_native.validate_create_user_body_server_async_host__poll,
        complete=_native.validate_create_user_body_server_async_host__complete,
        cancel=_native.validate_create_user_body_server_async_host__cancel,
        free=_native.validate_create_user_body_server_async_host__free,
        panic_message=_native.validate_create_user_body_server_async_host__panic_message,
        error_decoder=_boltffi_read_4935a24d451f6a8e,
    )
    return await __boltffi_future.wait()
def validate_create_user_body_server_host(value: CreateUserBody) -> CreateUserBody:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_create_user_body_server_host(value))
def validate_error_view_host(value: ErrorView) -> ErrorView:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_error_view_host(value))
def validate_todo_draft(title: str, priority: str, due_date: str | None, notes: str) -> CreateTodoBody:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_todo_draft(title, priority, _boltffi_wire_optional(due_date, lambda __boltffi_value_0: _boltffi_wire_string(__boltffi_value_0)), notes)), lambda reader: CreateTodoBody._boltffi_from_reader(reader))
def validate_todo_list_view_host(value: TodoListView) -> TodoListView:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_todo_list_view_host(value._boltffi_wire())), lambda reader: TodoListView._boltffi_from_reader(reader))
def validate_todo_urgency_host(value: TodoUrgency) -> TodoUrgency:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_todo_urgency_host(value))
def validate_todo_view_host(value: TodoView) -> TodoView:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_todo_view_host(value._boltffi_wire())), lambda reader: TodoView._boltffi_from_reader(reader))
def validate_update_todo_body_host(value: UpdateTodoBody) -> UpdateTodoBody:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_update_todo_body_host(value._boltffi_wire())), lambda reader: UpdateTodoBody._boltffi_from_reader(reader))
def validate_user_list_view_host(value: UserListView) -> UserListView:
    return _boltffi_read_wire(_boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_user_list_view_host(value._boltffi_wire())), lambda reader: UserListView._boltffi_from_reader(reader))
def validate_user_view_host(value: UserView) -> UserView:
    return _boltffi_call(_boltffi_read_4935a24d451f6a8e, lambda: _native.validate_user_view_host(value))

MODULE_NAME = "todos_contract"
PACKAGE_NAME = "todos_contract"
PACKAGE_VERSION = "0.1.0"

__all__ = [
    "MODULE_NAME",
    "PACKAGE_NAME",
    "PACKAGE_VERSION",
    "CreateTodoBody",
    "CreateUserBody",
    "ErrorView",
    "PactumCommandSpec",
    "PactumFieldSchema",
    "PactumInvariantSpec",
    "PactumIssue",
    "PactumOperationSpec",
    "PactumRoute",
    "TodoListView",
    "TodoUrgency",
    "TodoView",
    "UpdateTodoBody",
    "UserListView",
    "UserView",
    "Endpoint",
    "HostFormat",
    "PactumBindError",
    "PactumBindErrorException",
    "PactumBindErrorFrameTooLarge",
    "PactumBindErrorCodec",
    "PactumBindErrorInvalid",
    "PactumBindErrorHost",
    "PactumPathSegment",
    "PactumPathSegmentStatic",
    "PactumPathSegmentParam",
    "PactumPathSegmentWildcard",
    "PactumPathStyle",
    "contract_agent_tools_json_host",
    "contract_idl_json_host",
    "contract_json_schema_host",
    "contract_openapi_json_host",
    "contract_operations_host",
    "contract_typescript_client_host",
    "contract_typescript_host",
    "decode_create_todo_body_host",
    "decode_create_user_body_host",
    "decode_create_user_body_server_async_host",
    "decode_create_user_body_server_host",
    "decode_error_view_host",
    "decode_todo_list_view_host",
    "decode_todo_urgency_host",
    "decode_todo_view_host",
    "decode_update_todo_body_host",
    "decode_user_list_view_host",
    "decode_user_view_host",
    "encode_create_todo_body_host",
    "encode_create_user_body_host",
    "encode_create_user_body_server_host",
    "encode_error_view_host",
    "encode_todo_list_view_host",
    "encode_todo_urgency_host",
    "encode_todo_view_host",
    "encode_update_todo_body_host",
    "encode_user_list_view_host",
    "encode_user_view_host",
    "evaluate_todo_urgency",
    "format_path",
    "route_of",
    "route_with",
    "validate_create_todo_body_host",
    "validate_create_user_body_host",
    "validate_create_user_body_server_async_host",
    "validate_create_user_body_server_host",
    "validate_error_view_host",
    "validate_todo_draft",
    "validate_todo_list_view_host",
    "validate_todo_urgency_host",
    "validate_todo_view_host",
    "validate_update_todo_body_host",
    "validate_user_list_view_host",
    "validate_user_view_host",
]
