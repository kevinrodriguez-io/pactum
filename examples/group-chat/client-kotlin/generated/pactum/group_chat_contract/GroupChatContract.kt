@file:OptIn(kotlin.ExperimentalUnsignedTypes::class)

package pactum.group_chat_contract

private object Utf8Codec {
    fun maxBytes(value: String): Int = value.length * 3
}

private val <First, Second> Pair<First, Second>.field0: First get() = first
private val <First, Second> Pair<First, Second>.field1: Second get() = second
private val <First, Second, Third> Triple<First, Second, Third>.field0: First get() = first
private val <First, Second, Third> Triple<First, Second, Third>.field1: Second get() = second
private val <First, Second, Third> Triple<First, Second, Third>.field2: Third get() = third

class FfiException(message: String) : RuntimeException(message)

internal class BoltFfiErrorBufferException(val bytes: ByteArray) : RuntimeException("BoltFFI call failed")

private object DirectVectorCodec {
    fun readBooleanArray(bytes: ByteArray): BooleanArray =
        BooleanArray(bytes.size) { index -> bytes[index] != 0.toByte() }

    fun readByteArray(bytes: ByteArray): ByteArray = bytes

    fun writeBooleanArray(values: BooleanArray): ByteArray =
        ByteArray(values.size) { index -> if (values[index]) 1.toByte() else 0.toByte() }

    fun writeByteArray(values: ByteArray): ByteArray = values

    fun readShortArray(bytes: ByteArray): ShortArray {
        val values = ShortArray(elementCount(bytes, 2))
        nativeBuffer(bytes).asShortBuffer().get(values)
        return values
    }

    fun readUShortArray(bytes: ByteArray): UShortArray =
        readShortArray(bytes).toUShortArray()

    fun writeShortArray(values: ShortArray): ByteArray {
        val bytes = ByteArray(values.size * 2)
        nativeBuffer(bytes).asShortBuffer().put(values)
        return bytes
    }

    fun writeUShortArray(values: UShortArray): ByteArray =
        writeShortArray(values.asShortArray())

    fun readIntArray(bytes: ByteArray): IntArray {
        val values = IntArray(elementCount(bytes, 4))
        nativeBuffer(bytes).asIntBuffer().get(values)
        return values
    }

    fun readUIntArray(bytes: ByteArray): UIntArray =
        readIntArray(bytes).toUIntArray()

    fun writeIntArray(values: IntArray): ByteArray {
        val bytes = ByteArray(values.size * 4)
        nativeBuffer(bytes).asIntBuffer().put(values)
        return bytes
    }

    fun writeUIntArray(values: UIntArray): ByteArray =
        writeIntArray(values.asIntArray())

    fun readLongArray(bytes: ByteArray): LongArray {
        val values = LongArray(elementCount(bytes, 8))
        nativeBuffer(bytes).asLongBuffer().get(values)
        return values
    }

    fun readULongArray(bytes: ByteArray): ULongArray =
        readLongArray(bytes).toULongArray()

    fun writeLongArray(values: LongArray): ByteArray {
        val bytes = ByteArray(values.size * 8)
        nativeBuffer(bytes).asLongBuffer().put(values)
        return bytes
    }

    fun writeULongArray(values: ULongArray): ByteArray =
        writeLongArray(values.asLongArray())

    fun readFloatArray(bytes: ByteArray): FloatArray {
        val values = FloatArray(elementCount(bytes, 4))
        nativeBuffer(bytes).asFloatBuffer().get(values)
        return values
    }

    fun writeFloatArray(values: FloatArray): ByteArray {
        val bytes = ByteArray(values.size * 4)
        nativeBuffer(bytes).asFloatBuffer().put(values)
        return bytes
    }

    fun readDoubleArray(bytes: ByteArray): DoubleArray {
        val values = DoubleArray(elementCount(bytes, 8))
        nativeBuffer(bytes).asDoubleBuffer().get(values)
        return values
    }

    fun writeDoubleArray(values: DoubleArray): ByteArray {
        val bytes = ByteArray(values.size * 8)
        nativeBuffer(bytes).asDoubleBuffer().put(values)
        return bytes
    }

    private fun nativeBuffer(bytes: ByteArray): java.nio.ByteBuffer =
        java.nio.ByteBuffer
            .wrap(bytes)
            .order(java.nio.ByteOrder.nativeOrder())

    private fun elementCount(bytes: ByteArray, width: Int): Int {
        require(bytes.size % width == 0)
        return bytes.size / width
    }
}

internal class WireReader(private val bytes: ByteArray) {
    private var position = 0

    fun skip(count: Int): WireReader {
        if (count > bytes.size - position) {
            throw IndexOutOfBoundsException("Wire read past the end of the payload")
        }
        position += count
        return this
    }

    fun readBool(): Boolean = readI8() != 0.toByte()

    fun readI8(): Byte {
        val value = bytes[position]
        position += 1
        return value
    }

    fun readU8(): UByte = readI8().toUByte()

    fun readI16(): Short {
        val value =
            (bytes[position].toInt() and 0xff) or
                ((bytes[position + 1].toInt() and 0xff) shl 8)
        position += 2
        return value.toShort()
    }

    fun readU16(): UShort = readI16().toUShort()

    fun readI32(): Int {
        val value =
            (bytes[position].toInt() and 0xff) or
                ((bytes[position + 1].toInt() and 0xff) shl 8) or
                ((bytes[position + 2].toInt() and 0xff) shl 16) or
                ((bytes[position + 3].toInt() and 0xff) shl 24)
        position += 4
        return value
    }

    fun readU32(): UInt = readI32().toUInt()

    fun readI64(): Long {
        val low = readI32().toLong() and 0xffffffffL
        val high = readI32().toLong() and 0xffffffffL
        return low or (high shl 32)
    }

    fun readU64(): ULong = readI64().toULong()

    fun readF32(): Float = java.lang.Float.intBitsToFloat(readI32())

    fun readF64(): Double = java.lang.Double.longBitsToDouble(readI64())

    fun readOptionalBool(): Boolean? = readOptional { it.readBool() }

    fun readOptionalI8(): Byte? = readOptional { it.readI8() }

    fun readOptionalU8(): UByte? = readOptional { it.readU8() }

    fun readOptionalI16(): Short? = readOptional { it.readI16() }

    fun readOptionalU16(): UShort? = readOptional { it.readU16() }

    fun readOptionalI32(): Int? = readOptional { it.readI32() }

    fun readOptionalU32(): UInt? = readOptional { it.readU32() }

    fun readOptionalI64(): Long? = readOptional { it.readI64() }

    fun readOptionalU64(): ULong? = readOptional { it.readU64() }

    fun readOptionalF32(): Float? = readOptional { it.readF32() }

    fun readOptionalF64(): Double? = readOptional { it.readF64() }

    fun readString(): String {
        val length = readU32().toInt()
        val value = String(bytes, position, length, Charsets.UTF_8)
        position += length
        return value
    }

    fun readBytes(): ByteArray {
        val length = readU32().toInt()
        val value = bytes.copyOfRange(position, position + length)
        position += length
        return value
    }

    fun readBooleanArray(): BooleanArray {
        val length = readU32().toInt()
        return BooleanArray(length) { readBool() }
    }

    fun readByteArray(): ByteArray = readBytes()

    fun readShortArray(): ShortArray {
        val length = readU32().toInt()
        val byteCount = length * 2
        val values = ShortArray(length)
        java.nio.ByteBuffer
            .wrap(bytes, position, byteCount)
            .order(java.nio.ByteOrder.LITTLE_ENDIAN)
            .asShortBuffer()
            .get(values)
        position += byteCount
        return values
    }

    fun readUShortArray(): UShortArray =
        readShortArray().toUShortArray()

    fun readIntArray(): IntArray {
        val length = readU32().toInt()
        val byteCount = length * 4
        val values = IntArray(length)
        java.nio.ByteBuffer
            .wrap(bytes, position, byteCount)
            .order(java.nio.ByteOrder.LITTLE_ENDIAN)
            .asIntBuffer()
            .get(values)
        position += byteCount
        return values
    }

    fun readUIntArray(): UIntArray =
        readIntArray().toUIntArray()

    fun readLongArray(): LongArray {
        val length = readU32().toInt()
        val byteCount = length * 8
        val values = LongArray(length)
        java.nio.ByteBuffer
            .wrap(bytes, position, byteCount)
            .order(java.nio.ByteOrder.LITTLE_ENDIAN)
            .asLongBuffer()
            .get(values)
        position += byteCount
        return values
    }

    fun readULongArray(): ULongArray =
        readLongArray().toULongArray()

    fun readFloatArray(): FloatArray {
        val length = readU32().toInt()
        val byteCount = length * 4
        val values = FloatArray(length)
        java.nio.ByteBuffer
            .wrap(bytes, position, byteCount)
            .order(java.nio.ByteOrder.LITTLE_ENDIAN)
            .asFloatBuffer()
            .get(values)
        position += byteCount
        return values
    }

    fun readDoubleArray(): DoubleArray {
        val length = readU32().toInt()
        val byteCount = length * 8
        val values = DoubleArray(length)
        java.nio.ByteBuffer
            .wrap(bytes, position, byteCount)
            .order(java.nio.ByteOrder.LITTLE_ENDIAN)
            .asDoubleBuffer()
            .get(values)
        position += byteCount
        return values
    }

    inline fun <T> readOptionalValue(read: (WireReader) -> T): T? = readOptional(read)

    inline fun <T> readSequence(read: (WireReader) -> T): List<T> {
        val length = readU32().toInt()
        return List(length) { read(this) }
    }

    inline fun <K, V> readMap(readKey: (WireReader) -> K, readValue: (WireReader) -> V): kotlin.collections.Map<K, V> {
        val length = readU32().toInt()
        val values = LinkedHashMap<K, V>(length)
        repeat(length) {
            val key = readKey(this)
            if (values.containsKey(key)) {
                throw IllegalArgumentException("duplicate map key")
            }
            values[key] = readValue(this)
        }
        return values
    }

    internal inline fun <T> readOptional(read: (WireReader) -> T): T? {
        return when (readU8().toInt()) {
            0 -> null
            1 -> read(this)
            else -> throw IllegalArgumentException("invalid optional wire tag")
        }
    }
}

internal class WireWriter(initialCapacity: Int) {
    private var buffer = java.nio.ByteBuffer
        .allocateDirect(initialCapacity)
        .order(java.nio.ByteOrder.LITTLE_ENDIAN)
    private var position = 0

    fun reset(requiredCapacity: Int) {
        if (buffer.capacity() < requiredCapacity) {
            buffer = java.nio.ByteBuffer
                .allocateDirect(requiredCapacity)
                .order(java.nio.ByteOrder.LITTLE_ENDIAN)
        } else {
            buffer.clear()
        }
        position = 0
    }

    fun toByteArray(): ByteArray {
        val bytes = ByteArray(position)
        buffer.position(0)
        buffer.get(bytes, 0, position)
        buffer.position(0)
        return bytes
    }

    fun directBuffer(): java.nio.ByteBuffer = buffer

    fun size(): Int = position

    fun writeBool(value: Boolean) {
        ensureCapacity(1)
        buffer.put(position, if (value) 1.toByte() else 0.toByte())
        position += 1
    }

    fun writeI8(value: Byte) {
        ensureCapacity(1)
        buffer.put(position, value)
        position += 1
    }

    fun writeU8(value: UByte) {
        writeI8(value.toByte())
    }

    fun writeI16(value: Short) {
        ensureCapacity(2)
        buffer.putShort(position, value)
        position += 2
    }

    fun writeU16(value: UShort) {
        writeI16(value.toShort())
    }

    fun writeI32(value: Int) {
        ensureCapacity(4)
        buffer.putInt(position, value)
        position += 4
    }

    fun writeU32(value: UInt) {
        writeI32(value.toInt())
    }

    fun writeI64(value: Long) {
        ensureCapacity(8)
        buffer.putLong(position, value)
        position += 8
    }

    fun writeU64(value: ULong) {
        writeI64(value.toLong())
    }

    fun writeF32(value: Float) {
        writeI32(java.lang.Float.floatToRawIntBits(value))
    }

    fun writeF64(value: Double) {
        writeI64(java.lang.Double.doubleToRawLongBits(value))
    }

    fun writeOptionalBool(value: Boolean?) = writeOptional(value) { writer, present ->
        writer.writeBool(present)
    }

    fun writeOptionalI8(value: Byte?) = writeOptional(value) { writer, present ->
        writer.writeI8(present)
    }

    fun writeOptionalU8(value: UByte?) = writeOptional(value) { writer, present ->
        writer.writeU8(present)
    }

    fun writeOptionalI16(value: Short?) = writeOptional(value) { writer, present ->
        writer.writeI16(present)
    }

    fun writeOptionalU16(value: UShort?) = writeOptional(value) { writer, present ->
        writer.writeU16(present)
    }

    fun writeOptionalI32(value: Int?) = writeOptional(value) { writer, present ->
        writer.writeI32(present)
    }

    fun writeOptionalU32(value: UInt?) = writeOptional(value) { writer, present ->
        writer.writeU32(present)
    }

    fun writeOptionalI64(value: Long?) = writeOptional(value) { writer, present ->
        writer.writeI64(present)
    }

    fun writeOptionalU64(value: ULong?) = writeOptional(value) { writer, present ->
        writer.writeU64(present)
    }

    fun writeOptionalF32(value: Float?) = writeOptional(value) { writer, present ->
        writer.writeF32(present)
    }

    fun writeOptionalF64(value: Double?) = writeOptional(value) { writer, present ->
        writer.writeF64(present)
    }

    fun writeString(value: String) {
        val charCount = value.length
        if (charCount == 0) {
            writeU32(0u)
            return
        }
        if (charCount <= 32 && tryWriteShortAscii(value, charCount)) {
            return
        }
        val bytes = value.toByteArray(Charsets.UTF_8)
        writeU32(bytes.size.toUInt())
        writeBytesRaw(bytes)
    }

    private fun tryWriteShortAscii(value: String, charCount: Int): Boolean {
        ensureCapacity(4 + charCount)
        val buf = buffer
        val lengthPosition = position
        var pos = lengthPosition + 4
        var index = 0
        while (index < charCount) {
            val ch = value[index]
            if (ch.code >= 0x80) {
                return false
            }
            buf.put(pos++, ch.code.toByte())
            index += 1
        }
        buf.putInt(lengthPosition, charCount)
        position = pos
        return true
    }

    fun writeBytes(value: ByteArray) {
        writeU32(value.size.toUInt())
        writeBytesRaw(value)
    }

    fun pad(count: Int): WireWriter {
        if (count <= 0) {
            return this
        }
        ensureCapacity(count)
        val buf = buffer
        var pos = position
        val end = pos + count
        while (pos < end) {
            buf.put(pos++, 0.toByte())
        }
        position = pos
        return this
    }

    fun writeBooleanArray(values: BooleanArray) {
        writeU32(values.size.toUInt())
        ensureCapacity(values.size)
        val buf = buffer
        var pos = position
        for (value in values) {
            buf.put(pos++, if (value) 1.toByte() else 0.toByte())
        }
        position = pos
    }

    fun writeByteArray(values: ByteArray) = writeBytes(values)

    fun writeShortArray(values: ShortArray) {
        writeU32(values.size.toUInt())
        val byteCount = values.size * 2
        ensureCapacity(byteCount)
        buffer.position(position)
        buffer.asShortBuffer().put(values)
        buffer.position(0)
        position += byteCount
    }

    fun writeUShortArray(values: UShortArray) =
        writeShortArray(values.asShortArray())

    fun writeIntArray(values: IntArray) {
        writeU32(values.size.toUInt())
        val byteCount = values.size * 4
        ensureCapacity(byteCount)
        buffer.position(position)
        buffer.asIntBuffer().put(values)
        buffer.position(0)
        position += byteCount
    }

    fun writeUIntArray(values: UIntArray) =
        writeIntArray(values.asIntArray())

    fun writeLongArray(values: LongArray) {
        writeU32(values.size.toUInt())
        val byteCount = values.size * 8
        ensureCapacity(byteCount)
        buffer.position(position)
        buffer.asLongBuffer().put(values)
        buffer.position(0)
        position += byteCount
    }

    fun writeULongArray(values: ULongArray) =
        writeLongArray(values.asLongArray())

    fun writeFloatArray(values: FloatArray) {
        writeU32(values.size.toUInt())
        val byteCount = values.size * 4
        ensureCapacity(byteCount)
        buffer.position(position)
        buffer.asFloatBuffer().put(values)
        buffer.position(0)
        position += byteCount
    }

    fun writeDoubleArray(values: DoubleArray) {
        writeU32(values.size.toUInt())
        val byteCount = values.size * 8
        ensureCapacity(byteCount)
        buffer.position(position)
        buffer.asDoubleBuffer().put(values)
        buffer.position(0)
        position += byteCount
    }

    inline fun <T> writeOptionalValue(value: T?, write: (WireWriter, T) -> Unit) {
        writeOptional(value, write)
    }

    inline fun <T> writeSequence(value: Iterable<T>, count: Int, write: (WireWriter, T) -> Unit) {
        writeU32(count.toUInt())
        for (item in value) {
            write(this, item)
        }
    }

    inline fun <K, V> writeMap(
        value: kotlin.collections.Map<K, V>,
        writeKey: (WireWriter, K) -> Unit,
        writeValue: (WireWriter, V) -> Unit,
    ) {
        writeU32(value.size.toUInt())
        for (entry in value.entries) {
            writeKey(this, entry.key)
            writeValue(this, entry.value)
        }
    }

    private fun writeBytesRaw(bytes: ByteArray) {
        ensureCapacity(bytes.size)
        buffer.position(position)
        buffer.put(bytes)
        buffer.position(0)
        position += bytes.size
    }

    private fun ensureCapacity(needed: Int) {
        val required = position + needed
        if (required <= buffer.capacity()) {
            return
        }
        val nextCapacity = maxOf(buffer.capacity() * 2, required)
        val next = java.nio.ByteBuffer
            .allocateDirect(nextCapacity)
            .order(java.nio.ByteOrder.LITTLE_ENDIAN)
        buffer.limit(position)
        buffer.position(0)
        next.put(buffer)
        buffer = next
    }

    internal inline fun <T> writeOptional(value: T?, write: (WireWriter, T) -> Unit) {
        if (value == null) {
            writeU8(0u)
            return
        }
        writeU8(1u)
        write(this, value)
    }
}

private const val MAX_CACHED_WIRE_WRITER_BYTES: Int = 1024 * 1024

private class WireWriterPoolState(private val cacheSize: Int = 4) {
    private val cachedWriters: Array<WireWriter?> = arrayOfNulls(cacheSize)
    private var depth = 0

    fun acquire(requiredCapacity: Int): BorrowedWireWriter {
        val slot = depth
        val shouldCache = requiredCapacity <= MAX_CACHED_WIRE_WRITER_BYTES && slot < cacheSize
        val writer = if (shouldCache) {
            cachedWriters[slot] ?: WireWriter(requiredCapacity).also { cachedWriters[slot] = it }
        } else {
            WireWriter(requiredCapacity)
        }

        writer.reset(requiredCapacity)
        // Allocation or reset can fail before the caller has a borrow to close.
        return BorrowedWireWriter(this, writer).also { depth = slot + 1 }
    }

    fun release() {
        depth -= 1
        val cached = cachedWriters.getOrNull(depth) ?: return
        if (cached.directBuffer().capacity() > MAX_CACHED_WIRE_WRITER_BYTES) {
            cachedWriters[depth] = null
        }
    }
}

private class BorrowedWireWriter(
    private val state: WireWriterPoolState,
    val writer: WireWriter,
) : AutoCloseable {
    fun bytes(): ByteArray = writer.toByteArray()

    fun directBuffer(): java.nio.ByteBuffer = writer.directBuffer()

    fun size(): Int = writer.size()

    override fun close() {
        state.release()
    }
}

private object WireWriterPool {
    private val state: ThreadLocal<WireWriterPoolState> =
        ThreadLocal.withInitial { WireWriterPoolState() }

    fun acquire(requiredCapacity: Int): BorrowedWireWriter {
        val poolState = state.get() ?: WireWriterPoolState().also { state.set(it) }
        return poolState.acquire(requiredCapacity)
    }
}

private inline fun <K, V> kotlin.collections.Map<K, V>.wireSize(
    keySize: (K) -> Int,
    valueSize: (V) -> Int,
): Int = 4 + entries.sumOf { entry -> keySize(entry.key) + valueSize(entry.value) }

@Suppress("FunctionName")
private object Native {
    fun ensureInitialized() {}
    init {
        val androidLibrary = "group_chat_contract"
        val desktopPreferredLibrary = "group_chat_contract_jni"
        val desktopFallbackLibrary = "group_chat_contract"
        val vmName = System.getProperty("java.vm.name").orEmpty()
        val isAndroidRuntime =
            vmName.contains("dalvik", ignoreCase = true) ||
            vmName.contains("art", ignoreCase = true)
        if (isAndroidRuntime) {
            System.loadLibrary(androidLibrary)
        } else {
            loadDesktopLibraries(desktopPreferredLibrary, desktopFallbackLibrary)
        }
    }

    @Volatile
    private var bundledLibraryDirectory: java.io.File? = null

    private fun loadDesktopLibraries(preferredLibrary: String, fallbackLibrary: String) {
        var preferredFailure = tryLoadDesktopLibrary(preferredLibrary)
        if (preferredFailure == null) {
            return
        }

        if (tryLoadDesktopLibrary(fallbackLibrary) == null) {
            preferredFailure = tryLoadDesktopLibrary(preferredLibrary)
            if (preferredFailure == null) {
                return
            }
        }

        val resources = bundledLibraryResourceCandidates(System.mapLibraryName(preferredLibrary))
        throw UnsatisfiedLinkError(
            "Could not load native library '$preferredLibrary'\n" +
                "Searched JVM resources ${resources.joinToString()} and java.library.path\n" +
                "For Kotlin Multiplatform, run boltffi pack kmp --experimental and include src/jvmMain/resources\n" +
                "For Android Kotlin bindings used on desktop, enable targets.android.kotlin.desktop_pack.enabled, " +
                "run boltffi pack android and include desktopJniLibs in the JVM resource path " +
                "or set targets.android.kotlin.desktop_pack.output to a JVM resource directory"
        ).apply { initCause(preferredFailure) }
    }

    private fun tryLoadDesktopLibrary(libraryName: String): UnsatisfiedLinkError? {
        val bundledFailure = try {
            if (loadBundledLibraryIfPresent(libraryName)) {
                return null
            }
            null
        } catch (error: UnsatisfiedLinkError) {
            error
        }
        return try {
            System.loadLibrary(libraryName)
            null
        } catch (error: UnsatisfiedLinkError) {
            bundledFailure?.apply { addSuppressed(error) } ?: error
        }
    }

    private fun loadBundledLibraryIfPresent(libraryName: String): Boolean {
        val mappedName = System.mapLibraryName(libraryName)
        for (resourcePath in bundledLibraryResourceCandidates(mappedName)) {
            Native::class.java.getResourceAsStream(resourcePath)?.use { input ->
                val extracted = extractBundledLibrary(resourcePath, input)
                System.load(extracted.absolutePath)
                return true
            }
        }
        return false
    }

    private fun extractBundledLibrary(
        resourcePath: String,
        input: java.io.InputStream,
    ): java.io.File {
        val fileName = resourcePath.substringAfterLast('/')
        val extracted = java.io.File(bundledLibraryDirectory(), fileName)
        if (!extracted.isFile) {
            java.io.FileOutputStream(extracted).use { output ->
                input.copyTo(output)
            }
            extracted.deleteOnExit()
        }
        return extracted
    }

    // Only the desktop branch extracts libraries. Android calls System.loadLibrary directly.
    @Suppress("NewApi")
    private fun bundledLibraryDirectory(): java.io.File {
        bundledLibraryDirectory?.let { return it }
        synchronized(this) {
            bundledLibraryDirectory?.let { return it }
            val created = java.nio.file.Files.createTempDirectory("boltffi-native-").toFile()
            created.deleteOnExit()
            bundledLibraryDirectory = created
            return created
        }
    }

    private fun bundledLibraryResourceCandidates(mappedName: String): List<String> {
        val candidates = mutableListOf<String>()
        for (directory in desktopNativeDirectories()) {
            candidates += "/$directory/$mappedName"
            candidates += "/native/$directory/$mappedName"
        }
        candidates += "/$mappedName"
        return candidates
    }

    private fun desktopNativeDirectories(): List<String> {
        val osName = System.getProperty("os.name").orEmpty().lowercase()
        val osArch = System.getProperty("os.arch").orEmpty().lowercase()
        return when {
            (osName.contains("mac") || osName.contains("darwin")) &&
                (osArch == "aarch64" || osArch == "arm64") ->
                listOf("darwin-arm64", "darwin-aarch64")
            (osName.contains("mac") || osName.contains("darwin")) &&
                (osArch == "x86_64" || osArch == "amd64") ->
                listOf("darwin-x86_64", "darwin-x86-64")
            (osName.contains("linux")) &&
                (osArch == "x86_64" || osArch == "amd64") ->
                listOf("linux-x86_64", "linux-x86-64")
            (osName.contains("linux")) &&
                (osArch == "aarch64" || osArch == "arm64") ->
                listOf("linux-aarch64", "linux-arm64")
            (osName.contains("windows")) &&
                (osArch == "x86_64" || osArch == "amd64") ->
                listOf("windows-x86_64", "windows-x86-64", "win32-x86_64")
            (osName.contains("windows")) &&
                (osArch == "aarch64" || osArch == "arm64") ->
                listOf("windows-aarch64", "windows-arm64", "win32-arm64")
            else -> emptyList()
        }
    }
    @JvmStatic external fun boltffi_function_19group_chat_contract30contract_agent_tools_json_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract22contract_idl_json_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract25contract_json_schema_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract26contract_openapi_json_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract24contract_operations_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract31contract_typescript_client_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract24contract_typescript_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract29decode_create_group_body_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract25decode_group_command_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract23decode_group_event_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract29decode_group_joined_view_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract27decode_group_list_view_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract29decode_group_message_ack_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract23decode_group_reply_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract30decode_group_server_frame_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract22decode_group_view_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract19decode_ok_view_host(bytes: java.nio.ByteBuffer, __boltffi_bytes_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract29encode_create_group_body_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract25encode_group_command_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract23encode_group_event_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract29encode_group_joined_view_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract27encode_group_list_view_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract29encode_group_message_ack_host(value: java.nio.ByteBuffer, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract23encode_group_reply_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract30encode_group_server_frame_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract22encode_group_view_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract19encode_ok_view_host(value: java.nio.ByteBuffer, format: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract11format_path(endpoint: Int, args: java.nio.ByteBuffer, __boltffi_args_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract26group_command_catalog_host(): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract8route_of(endpoint: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract10route_with(endpoint: Int, style: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract31validate_create_group_body_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract27validate_group_command_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract25validate_group_event_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract31validate_group_joined_view_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract29validate_group_list_view_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract31validate_group_message_ack_host(value: java.nio.ByteBuffer): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract25validate_group_reply_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract32validate_group_server_frame_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract24validate_group_view_host(value: java.nio.ByteBuffer, __boltffi_value_len: Int): ByteArray?
    @JvmStatic external fun boltffi_function_19group_chat_contract21validate_ok_view_host(value: java.nio.ByteBuffer): ByteArray?
}


data class CreateGroupBody(
    val slug: String,
    val title: String,
    val topic: String
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.slug) + 4 + Utf8Codec.maxBytes(this.title) + 4 + Utf8Codec.maxBytes(this.topic)
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.slug)
        writer.writeString(this.title)
        writer.writeString(this.topic)
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): CreateGroupBody {
            return CreateGroupBody(
                reader.readString(),
                reader.readString(),
                reader.readString()
            )
        }

        internal fun fromByteArray(bytes: ByteArray): CreateGroupBody {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


data class GroupJoinedView(
    val member: String
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.member)
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.member)
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): GroupJoinedView {
            return GroupJoinedView(
                reader.readString()
            )
        }

        internal fun fromByteArray(bytes: ByteArray): GroupJoinedView {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


data class GroupListView(
    val groups: List<GroupView>
) {
    internal fun wireSize(): Int {
        return 4 + this.groups.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = __boltffi_value_0.wireSize(); __boltffi_size }
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeSequence(this.groups, this.groups.size, { writer, __boltffi_value_0 -> __boltffi_value_0.writeTo(writer) })
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): GroupListView {
            return GroupListView(
                reader.readSequence({ reader -> GroupView.fromReader(reader) })
            )
        }

        internal fun fromByteArray(bytes: ByteArray): GroupListView {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


data class GroupMessageAck(
    val messageId: Long
) {
    internal fun wireSize(): Int {
        return 8
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeI64(messageId)
    }
    internal fun toByteArray(): ByteArray {
        val buffer = java.nio.ByteBuffer
            .allocate(STRUCT_SIZE)
            .order(java.nio.ByteOrder.nativeOrder())
        writeTo(buffer, 0)
        return buffer.array()
    }

    internal fun toDirectBuffer(): java.nio.ByteBuffer {
        val buffer = java.nio.ByteBuffer
            .allocateDirect(STRUCT_SIZE)
            .order(java.nio.ByteOrder.nativeOrder())
        writeTo(buffer, 0)
        return buffer
    }

    internal fun writeTo(buffer: java.nio.ByteBuffer, offset: Int) {
        buffer.putLong(offset, messageId)
    }

    companion object {
        internal const val STRUCT_SIZE: Int = 8
        internal fun fromReader(reader: WireReader): GroupMessageAck {
            return GroupMessageAck(
                reader.readI64()
            )
        }

        internal fun fromByteArray(bytes: ByteArray): GroupMessageAck {
            require(bytes.size == STRUCT_SIZE)
            val buffer = java.nio.ByteBuffer
                .wrap(bytes)
                .order(java.nio.ByteOrder.nativeOrder())
            return fromBuffer(buffer, 0)
        }

        internal fun fromBuffer(buffer: java.nio.ByteBuffer, offset: Int): GroupMessageAck {
            return GroupMessageAck(
                buffer.getLong(offset)
            )
        }
    }
}


data class GroupView(
    val slug: String,
    val title: String,
    val topic: String
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.slug) + 4 + Utf8Codec.maxBytes(this.title) + 4 + Utf8Codec.maxBytes(this.topic)
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.slug)
        writer.writeString(this.title)
        writer.writeString(this.topic)
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): GroupView {
            return GroupView(
                reader.readString(),
                reader.readString(),
                reader.readString()
            )
        }

        internal fun fromByteArray(bytes: ByteArray): GroupView {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


data class OkView(
    val ok: Boolean
) {
    internal fun wireSize(): Int {
        return 1
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeBool(ok)
    }
    internal fun toByteArray(): ByteArray {
        val buffer = java.nio.ByteBuffer
            .allocate(STRUCT_SIZE)
            .order(java.nio.ByteOrder.nativeOrder())
        writeTo(buffer, 0)
        return buffer.array()
    }

    internal fun toDirectBuffer(): java.nio.ByteBuffer {
        val buffer = java.nio.ByteBuffer
            .allocateDirect(STRUCT_SIZE)
            .order(java.nio.ByteOrder.nativeOrder())
        writeTo(buffer, 0)
        return buffer
    }

    internal fun writeTo(buffer: java.nio.ByteBuffer, offset: Int) {
        buffer.put(offset, if (ok) 1.toByte() else 0.toByte())
    }

    companion object {
        internal const val STRUCT_SIZE: Int = 1
        internal fun fromReader(reader: WireReader): OkView {
            return OkView(
                reader.readBool()
            )
        }

        internal fun fromByteArray(bytes: ByteArray): OkView {
            require(bytes.size == STRUCT_SIZE)
            val buffer = java.nio.ByteBuffer
                .wrap(bytes)
                .order(java.nio.ByteOrder.nativeOrder())
            return fromBuffer(buffer, 0)
        }

        internal fun fromBuffer(buffer: java.nio.ByteBuffer, offset: Int): OkView {
            return OkView(
                buffer.`get`(offset) != 0.toByte()
            )
        }
    }
}


/**
 * Discoverable command entry exposed over BoltFFI.
 */
data class PactumCommandSpec(
    val name: String,
    val reply: String,
    val doc: String?,
    val deprecated: Boolean,
    val fields: List<PactumFieldSchema>,
    val invariants: List<PactumInvariantSpec>
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.name) + 4 + Utf8Codec.maxBytes(this.reply) + 1 + (this.doc?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 1 + 4 + this.fields.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = __boltffi_value_0.wireSize(); __boltffi_size } + 4 + this.invariants.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = __boltffi_value_0.wireSize(); __boltffi_size }
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.name)
        writer.writeString(this.reply)
        writer.writeOptionalValue(this.doc, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeBool(this.deprecated)
        writer.writeSequence(this.fields, this.fields.size, { writer, __boltffi_value_0 -> __boltffi_value_0.writeTo(writer) })
        writer.writeSequence(this.invariants, this.invariants.size, { writer, __boltffi_value_0 -> __boltffi_value_0.writeTo(writer) })
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumCommandSpec {
            return PactumCommandSpec(
                reader.readString(),
                reader.readString(),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readBool(),
                reader.readSequence({ reader -> PactumFieldSchema.fromReader(reader) }),
                reader.readSequence({ reader -> PactumInvariantSpec.fromReader(reader) })
            )
        }

        internal fun fromByteArray(bytes: ByteArray): PactumCommandSpec {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


/**
 * Discoverable field schema exposed over BoltFFI.
 */
data class PactumFieldSchema(
    val name: String,
    val typeName: String,
    val optional: Boolean,
    val doc: String?,
    val deprecated: Boolean,
    val flatten: Boolean,
    val normalizers: List<String>,
    val invariants: List<PactumInvariantSpec>
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.name) + 4 + Utf8Codec.maxBytes(this.typeName) + 1 + 1 + (this.doc?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 1 + 1 + 4 + this.normalizers.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = 4 + Utf8Codec.maxBytes(__boltffi_value_0); __boltffi_size } + 4 + this.invariants.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = __boltffi_value_0.wireSize(); __boltffi_size }
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.name)
        writer.writeString(this.typeName)
        writer.writeBool(this.optional)
        writer.writeOptionalValue(this.doc, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeBool(this.deprecated)
        writer.writeBool(this.flatten)
        writer.writeSequence(this.normalizers, this.normalizers.size, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeSequence(this.invariants, this.invariants.size, { writer, __boltffi_value_0 -> __boltffi_value_0.writeTo(writer) })
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumFieldSchema {
            return PactumFieldSchema(
                reader.readString(),
                reader.readString(),
                reader.readBool(),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readBool(),
                reader.readBool(),
                reader.readSequence({ reader -> reader.readString() }),
                reader.readSequence({ reader -> PactumInvariantSpec.fromReader(reader) })
            )
        }

        internal fun fromByteArray(bytes: ByteArray): PactumFieldSchema {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


/**
 * Discoverable invariant spec exposed over BoltFFI.
 */
data class PactumInvariantSpec(
    val code: String,
    val `field`: String?,
    val kind: String,
    val detail: String,
    val scope: String?
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.code) + 1 + (this.`field`?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 4 + Utf8Codec.maxBytes(this.kind) + 4 + Utf8Codec.maxBytes(this.detail) + 1 + (this.scope?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0)
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.code)
        writer.writeOptionalValue(this.`field`, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeString(this.kind)
        writer.writeString(this.detail)
        writer.writeOptionalValue(this.scope, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumInvariantSpec {
            return PactumInvariantSpec(
                reader.readString(),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readString(),
                reader.readString(),
                reader.readOptionalValue({ reader -> reader.readString() })
            )
        }

        internal fun fromByteArray(bytes: ByteArray): PactumInvariantSpec {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


/**
 * One field or cross-field invariant failure exposed over BoltFFI.
 */
data class PactumIssue(
    val `field`: String,
    val code: String,
    val reason: String
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.`field`) + 4 + Utf8Codec.maxBytes(this.code) + 4 + Utf8Codec.maxBytes(this.reason)
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.`field`)
        writer.writeString(this.code)
        writer.writeString(this.reason)
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumIssue {
            return PactumIssue(
                reader.readString(),
                reader.readString(),
                reader.readString()
            )
        }

        internal fun fromByteArray(bytes: ByteArray): PactumIssue {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


/**
 * Discoverable HTTP-style operation with optional passive route strings exposed over BoltFFI.
 */
data class PactumOperationSpec(
    val name: String,
    val body: String?,
    val response: String,
    val method: String?,
    val path: String?,
    val status: UShort?,
    val pathParams: String?,
    val query: String?,
    val headers: String?,
    val errors: UShortArray,
    val doc: String?,
    val deprecated: Boolean
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.name) + 1 + (this.body?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 4 + Utf8Codec.maxBytes(this.response) + 1 + (this.method?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 1 + (this.path?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 1 + (this.status?.let { __boltffi_value_0 -> 2 } ?: 0) + 1 + (this.pathParams?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 1 + (this.query?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 1 + (this.headers?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 4 + this.errors.size * 2 + 1 + (this.doc?.let { __boltffi_value_0 -> 4 + Utf8Codec.maxBytes(__boltffi_value_0) } ?: 0) + 1
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.name)
        writer.writeOptionalValue(this.body, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeString(this.response)
        writer.writeOptionalValue(this.method, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeOptionalValue(this.path, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeOptionalValue(this.status, { writer, __boltffi_value_0 -> writer.writeU16(__boltffi_value_0) })
        writer.writeOptionalValue(this.pathParams, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeOptionalValue(this.query, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeOptionalValue(this.headers, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeUShortArray(this.errors)
        writer.writeOptionalValue(this.doc, { writer, __boltffi_value_0 -> writer.writeString(__boltffi_value_0) })
        writer.writeBool(this.deprecated)
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumOperationSpec {
            return PactumOperationSpec(
                reader.readString(),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readString(),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readOptionalValue({ reader -> reader.readU16() }),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readUShortArray(),
                reader.readOptionalValue({ reader -> reader.readString() }),
                reader.readBool()
            )
        }

        internal fun fromByteArray(bytes: ByteArray): PactumOperationSpec {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }

    override fun equals(other: kotlin.Any?): kotlin.Boolean {
        if (this === other) return true
        if (other !is PactumOperationSpec) return false
        return this.name == other.name &&
            this.body == other.body &&
            this.response == other.response &&
            this.method == other.method &&
            this.path == other.path &&
            this.status == other.status &&
            this.pathParams == other.pathParams &&
            this.query == other.query &&
            this.headers == other.headers &&
            this.errors.contentEquals(other.errors) &&
            this.doc == other.doc &&
            this.deprecated == other.deprecated
    }

    override fun hashCode(): kotlin.Int {
        var result = this.name.hashCode()
        result = 31 * result + this.body.hashCode()
        result = 31 * result + this.response.hashCode()
        result = 31 * result + this.method.hashCode()
        result = 31 * result + this.path.hashCode()
        result = 31 * result + this.status.hashCode()
        result = 31 * result + this.pathParams.hashCode()
        result = 31 * result + this.query.hashCode()
        result = 31 * result + this.headers.hashCode()
        result = 31 * result + this.errors.contentHashCode()
        result = 31 * result + this.doc.hashCode()
        result = 31 * result + this.deprecated.hashCode()
        return result
    }
}


/**
 * Typed HTTP route descriptor exposed over BoltFFI for individual `@ METHOD "/path"` operations.
 */
data class PactumRoute(
    val name: String,
    val method: String,
    val path: String,
    val pattern: String,
    val status: UShort,
    val colonPath: String,
    val segments: List<PactumPathSegment>
) {
    internal fun wireSize(): Int {
        return 4 + Utf8Codec.maxBytes(this.name) + 4 + Utf8Codec.maxBytes(this.method) + 4 + Utf8Codec.maxBytes(this.path) + 4 + Utf8Codec.maxBytes(this.pattern) + 2 + 4 + Utf8Codec.maxBytes(this.colonPath) + 4 + this.segments.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = __boltffi_value_0.wireSize(); __boltffi_size }
    }

    internal fun writeTo(writer: WireWriter) {
        writer.writeString(this.name)
        writer.writeString(this.method)
        writer.writeString(this.path)
        writer.writeString(this.pattern)
        writer.writeU16(this.status)
        writer.writeString(this.colonPath)
        writer.writeSequence(this.segments, this.segments.size, { writer, __boltffi_value_0 -> __boltffi_value_0.writeTo(writer) })
    }

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumRoute {
            return PactumRoute(
                reader.readString(),
                reader.readString(),
                reader.readString(),
                reader.readString(),
                reader.readU16(),
                reader.readString(),
                reader.readSequence({ reader -> PactumPathSegment.fromReader(reader) })
            )
        }

        internal fun fromByteArray(bytes: ByteArray): PactumRoute {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


enum class Endpoint(val value: Int) {
    LIST_GROUPS(0),
    CREATE_GROUP(1);

    companion object {
        fun fromValue(value: Int): Endpoint =
            entries.first { it.value == value }
    }
}


sealed class GroupCommand {
    internal abstract fun wireSize(): Int

    internal abstract fun writeTo(writer: WireWriter)

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }


    data class JoinGroup(
        val name: String
    ) : GroupCommand() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.name)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(0u)
            writer.writeString(this.name)
        }
    }
    data class SendGroupMessage(
        val body: String
    ) : GroupCommand() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.body)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(1u)
            writer.writeString(this.body)
        }
    }
    data class TogglePin(
        val messageId: Long
    ) : GroupCommand() {
        internal override fun wireSize(): Int {
            return 4 + 8
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(2u)
            writer.writeI64(this.messageId)
        }
    }
    object LeaveGroup : GroupCommand() {
        internal override fun wireSize(): Int {
            return 4
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(3u)
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): GroupCommand {
            val tag = reader.readU32()
            return when (tag) {
                0u -> JoinGroup(reader.readString())
                1u -> SendGroupMessage(reader.readString())
                2u -> TogglePin(reader.readI64())
                3u -> LeaveGroup
                else -> throw IllegalArgumentException("unknown GroupCommand tag: $tag")
            }
        }

        internal fun fromByteArray(bytes: ByteArray): GroupCommand {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


sealed class GroupEvent {
    internal abstract fun wireSize(): Int

    internal abstract fun writeTo(writer: WireWriter)

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }


    data class MemberJoined(
        val name: String
    ) : GroupEvent() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.name)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(0u)
            writer.writeString(this.name)
        }
    }
    data class MessagePosted(
        val id: Long,
        val name: String,
        val body: String
    ) : GroupEvent() {
        internal override fun wireSize(): Int {
            return 4 + 8 + 4 + Utf8Codec.maxBytes(this.name) + 4 + Utf8Codec.maxBytes(this.body)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(1u)
            writer.writeI64(this.id)
            writer.writeString(this.name)
            writer.writeString(this.body)
        }
    }
    data class MessagePinChanged(
        val id: Long,
        val pinned: Boolean
    ) : GroupEvent() {
        internal override fun wireSize(): Int {
            return 4 + 8 + 1
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(2u)
            writer.writeI64(this.id)
            writer.writeBool(this.pinned)
        }
    }
    data class MemberLeft(
        val name: String
    ) : GroupEvent() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.name)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(3u)
            writer.writeString(this.name)
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): GroupEvent {
            val tag = reader.readU32()
            return when (tag) {
                0u -> MemberJoined(reader.readString())
                1u -> MessagePosted(reader.readI64(), reader.readString(), reader.readString())
                2u -> MessagePinChanged(reader.readI64(), reader.readBool())
                3u -> MemberLeft(reader.readString())
                else -> throw IllegalArgumentException("unknown GroupEvent tag: $tag")
            }
        }

        internal fun fromByteArray(bytes: ByteArray): GroupEvent {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


sealed class GroupReply {
    internal abstract fun wireSize(): Int

    internal abstract fun writeTo(writer: WireWriter)

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }


    data class GroupJoinedView(
        val value: pactum.group_chat_contract.GroupJoinedView
    ) : GroupReply() {
        internal override fun wireSize(): Int {
            return 4 + this.value.wireSize()
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(0u)
            this.value.writeTo(writer)
        }
    }
    data class GroupMessageAck(
        val value: pactum.group_chat_contract.GroupMessageAck
    ) : GroupReply() {
        internal override fun wireSize(): Int {
            return 4 + this.value.wireSize()
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(1u)
            this.value.writeTo(writer)
        }
    }
    data class OkView(
        val value: pactum.group_chat_contract.OkView
    ) : GroupReply() {
        internal override fun wireSize(): Int {
            return 4 + this.value.wireSize()
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(2u)
            this.value.writeTo(writer)
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): GroupReply {
            val tag = reader.readU32()
            return when (tag) {
                0u -> GroupJoinedView(pactum.group_chat_contract.GroupJoinedView.fromReader(reader))
                1u -> GroupMessageAck(pactum.group_chat_contract.GroupMessageAck.fromReader(reader))
                2u -> OkView(pactum.group_chat_contract.OkView.fromReader(reader))
                else -> throw IllegalArgumentException("unknown GroupReply tag: $tag")
            }
        }

        internal fun fromByteArray(bytes: ByteArray): GroupReply {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


sealed class GroupServerFrame {
    internal abstract fun wireSize(): Int

    internal abstract fun writeTo(writer: WireWriter)

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }


    data class Joined(
        val id: String,
        val member: String
    ) : GroupServerFrame() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.id) + 4 + Utf8Codec.maxBytes(this.member)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(0u)
            writer.writeString(this.id)
            writer.writeString(this.member)
        }
    }
    data class Ack(
        val id: String,
        val messageId: Long
    ) : GroupServerFrame() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.id) + 8
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(1u)
            writer.writeString(this.id)
            writer.writeI64(this.messageId)
        }
    }
    data class Ok(
        val id: String
    ) : GroupServerFrame() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.id)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(2u)
            writer.writeString(this.id)
        }
    }
    data class Event(
        val event: pactum.group_chat_contract.GroupEvent
    ) : GroupServerFrame() {
        internal override fun wireSize(): Int {
            return 4 + this.event.wireSize()
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(3u)
            this.event.writeTo(writer)
        }
    }
    data class Error(
        val id: String,
        val reason: String
    ) : GroupServerFrame() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.id) + 4 + Utf8Codec.maxBytes(this.reason)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(4u)
            writer.writeString(this.id)
            writer.writeString(this.reason)
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): GroupServerFrame {
            val tag = reader.readU32()
            return when (tag) {
                0u -> Joined(reader.readString(), reader.readString())
                1u -> Ack(reader.readString(), reader.readI64())
                2u -> Ok(reader.readString())
                3u -> Event(pactum.group_chat_contract.GroupEvent.fromReader(reader))
                4u -> Error(reader.readString(), reader.readString())
                else -> throw IllegalArgumentException("unknown GroupServerFrame tag: $tag")
            }
        }

        internal fun fromByteArray(bytes: ByteArray): GroupServerFrame {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


/**
 * Host-facing codec selector. Converts into [`pactum::Format`].
 */
enum class HostFormat(val value: Int) {
    BINARY(0),
    JSON(1);

    companion object {
        fun fromValue(value: Int): HostFormat =
            entries.first { it.value == value }
    }
}


/**
 * Rich structured error exposed across BoltFFI (preserves machine code and field issues).
 */
sealed class PactumBindError : Exception() {
    internal abstract fun wireSize(): Int

    internal abstract fun writeTo(writer: WireWriter)

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }


    data class FrameTooLarge(
        val reason: String,
        val maxFrameBytes: ULong,
        val actualBytes: ULong
    ) : PactumBindError() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.reason) + 8 + 8
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(0u)
            writer.writeString(this.reason)
            writer.writeU64(this.maxFrameBytes)
            writer.writeU64(this.actualBytes)
        }
    }
    data class Codec(
        val reason: String
    ) : PactumBindError() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.reason)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(1u)
            writer.writeString(this.reason)
        }
    }
    data class Invalid(
        val code: String,
        val reason: String,
        val issues: List<pactum.group_chat_contract.PactumIssue>
    ) : PactumBindError() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.code) + 4 + Utf8Codec.maxBytes(this.reason) + 4 + this.issues.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = __boltffi_value_0.wireSize(); __boltffi_size }
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(2u)
            writer.writeString(this.code)
            writer.writeString(this.reason)
            writer.writeSequence(this.issues, this.issues.size, { writer, __boltffi_value_0 -> __boltffi_value_0.writeTo(writer) })
        }
    }
    data class Host(
        val code: String,
        val reason: String
    ) : PactumBindError() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.code) + 4 + Utf8Codec.maxBytes(this.reason)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(3u)
            writer.writeString(this.code)
            writer.writeString(this.reason)
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumBindError {
            val tag = reader.readU32()
            return when (tag) {
                0u -> FrameTooLarge(reader.readString(), reader.readU64(), reader.readU64())
                1u -> Codec(reader.readString())
                2u -> Invalid(reader.readString(), reader.readString(), reader.readSequence({ reader -> pactum.group_chat_contract.PactumIssue.fromReader(reader) }))
                3u -> Host(reader.readString(), reader.readString())
                else -> throw IllegalArgumentException("unknown PactumBindError tag: $tag")
            }
        }

        internal fun fromByteArray(bytes: ByteArray): PactumBindError {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


/**
 * Parsed path segment AST exposed over BoltFFI for custom router adapters.
 */
sealed class PactumPathSegment {
    internal abstract fun wireSize(): Int

    internal abstract fun writeTo(writer: WireWriter)

    internal fun toByteArray(): ByteArray {
        val buffer = WireWriterPool.acquire(wireSize())
        val writer = buffer.writer
        try {
            writeTo(writer)
            return buffer.bytes()
        } finally {
            buffer.close()
        }
    }


    data class Static(
        val value: String
    ) : PactumPathSegment() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.value)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(0u)
            writer.writeString(this.value)
        }
    }
    data class Param(
        val name: String
    ) : PactumPathSegment() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.name)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(1u)
            writer.writeString(this.name)
        }
    }
    data class Wildcard(
        val name: String
    ) : PactumPathSegment() {
        internal override fun wireSize(): Int {
            return 4 + 4 + Utf8Codec.maxBytes(this.name)
        }

        internal override fun writeTo(writer: WireWriter) {
            writer.writeU32(2u)
            writer.writeString(this.name)
        }
    }

    companion object {
        internal fun fromReader(reader: WireReader): PactumPathSegment {
            val tag = reader.readU32()
            return when (tag) {
                0u -> Static(reader.readString())
                1u -> Param(reader.readString())
                2u -> Wildcard(reader.readString())
                else -> throw IllegalArgumentException("unknown PactumPathSegment tag: $tag")
            }
        }

        internal fun fromByteArray(bytes: ByteArray): PactumPathSegment {
            val reader = WireReader(bytes)
            return fromReader(reader)
        }
    }
}


/**
 * Syntax preset for rendering parameterized paths and trailing wildcards across routers.
 */
enum class PactumPathStyle(val value: Int) {
    BRACE(0),
    BRACE_STAR(1),
    BRACE_DOTS(2),
    BRACE_PATH(3),
    COLON_STAR(4),
    COLON_WILDCARD(5),
    ANGLE(6);

    companion object {
        fun fromValue(value: Int): PactumPathStyle =
            entries.first { it.value == value }
    }
}

fun contractAgentToolsJsonHost(): String {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract30contract_agent_tools_json_host() } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readString()
}

fun contractIdlJsonHost(): String {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract22contract_idl_json_host() } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readString()
}

fun contractJsonSchemaHost(): String {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract25contract_json_schema_host() } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readString()
}

fun contractOpenapiJsonHost(): String {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract26contract_openapi_json_host() } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readString()
}

fun contractOperationsHost(): List<PactumOperationSpec> {
    val __boltffi_result = Native.boltffi_function_19group_chat_contract24contract_operations_host() ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readSequence({ __boltffi_reader -> PactumOperationSpec.fromReader(__boltffi_reader) })
}

fun contractTypescriptClientHost(): String {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract31contract_typescript_client_host() } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readString()
}

fun contractTypescriptHost(): String {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract24contract_typescript_host() } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readString()
}

fun decodeCreateGroupBodyHost(bytes: ByteArray, format: HostFormat): CreateGroupBody {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract29decode_create_group_body_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return CreateGroupBody.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupCommandHost(bytes: ByteArray, format: HostFormat): GroupCommand {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract25decode_group_command_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupCommand.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupEventHost(bytes: ByteArray, format: HostFormat): GroupEvent {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract23decode_group_event_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupEvent.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupJoinedViewHost(bytes: ByteArray, format: HostFormat): GroupJoinedView {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract29decode_group_joined_view_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupJoinedView.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupListViewHost(bytes: ByteArray, format: HostFormat): GroupListView {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract27decode_group_list_view_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupListView.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupMessageAckHost(bytes: ByteArray, format: HostFormat): GroupMessageAck {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract29decode_group_message_ack_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        return GroupMessageAck.fromByteArray(__boltffi_result)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupReplyHost(bytes: ByteArray, format: HostFormat): GroupReply {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract23decode_group_reply_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupReply.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupServerFrameHost(bytes: ByteArray, format: HostFormat): GroupServerFrame {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract30decode_group_server_frame_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupServerFrame.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeGroupViewHost(bytes: ByteArray, format: HostFormat): GroupView {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract22decode_group_view_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupView.fromReader(__boltffi_reader)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun decodeOkViewHost(bytes: ByteArray, format: HostFormat): OkView {
    val __boltffi_bytes_wire = WireWriterPool.acquire(4 + bytes.size)
    try {
        val __boltffi_bytes_writer = __boltffi_bytes_wire.writer
        __boltffi_bytes_writer.writeBytes(bytes)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract19decode_ok_view_host(__boltffi_bytes_wire.directBuffer(), __boltffi_bytes_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        return OkView.fromByteArray(__boltffi_result)
    } finally {
        __boltffi_bytes_wire.close()
    }
}

fun encodeCreateGroupBodyHost(value: CreateGroupBody, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract29encode_create_group_body_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeGroupCommandHost(value: GroupCommand, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract25encode_group_command_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeGroupEventHost(value: GroupEvent, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract23encode_group_event_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeGroupJoinedViewHost(value: GroupJoinedView, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract29encode_group_joined_view_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeGroupListViewHost(value: GroupListView, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract27encode_group_list_view_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeGroupMessageAckHost(value: GroupMessageAck, format: HostFormat): ByteArray {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract29encode_group_message_ack_host(value.toDirectBuffer(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readBytes()
}

fun encodeGroupReplyHost(value: GroupReply, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract23encode_group_reply_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeGroupServerFrameHost(value: GroupServerFrame, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract30encode_group_server_frame_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeGroupViewHost(value: GroupView, format: HostFormat): ByteArray {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract22encode_group_view_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readBytes()
    } finally {
        __boltffi_value_wire.close()
    }
}

fun encodeOkViewHost(value: OkView, format: HostFormat): ByteArray {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract19encode_ok_view_host(value.toDirectBuffer(), format.value) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readBytes()
}

fun formatPath(endpoint: Endpoint, args: List<String>): String {
    val __boltffi_args_wire = WireWriterPool.acquire(4 + args.sumOf { __boltffi_value_0 -> val __boltffi_size: kotlin.Int = 4 + Utf8Codec.maxBytes(__boltffi_value_0); __boltffi_size })
    try {
        val __boltffi_args_writer = __boltffi_args_wire.writer
        __boltffi_args_writer.writeSequence(args, args.size, { __boltffi_args_writer, __boltffi_value_0 -> __boltffi_args_writer.writeString(__boltffi_value_0) })
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract11format_path(endpoint.value, __boltffi_args_wire.directBuffer(), __boltffi_args_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return __boltffi_reader.readString()
    } finally {
        __boltffi_args_wire.close()
    }
}

fun groupCommandCatalogHost(): List<PactumCommandSpec> {
    val __boltffi_result = Native.boltffi_function_19group_chat_contract26group_command_catalog_host() ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return __boltffi_reader.readSequence({ __boltffi_reader -> PactumCommandSpec.fromReader(__boltffi_reader) })
}

fun routeOf(endpoint: Endpoint): PactumRoute {
    val __boltffi_result = Native.boltffi_function_19group_chat_contract8route_of(endpoint.value) ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return PactumRoute.fromReader(__boltffi_reader)
}

fun routeWith(endpoint: Endpoint, style: PactumPathStyle): PactumRoute {
    val __boltffi_result = Native.boltffi_function_19group_chat_contract10route_with(endpoint.value, style.value) ?: throw IllegalStateException("null buffer returned")
    val __boltffi_reader = WireReader(__boltffi_result)
    return PactumRoute.fromReader(__boltffi_reader)
}

fun validateCreateGroupBodyHost(value: CreateGroupBody): CreateGroupBody {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract31validate_create_group_body_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return CreateGroupBody.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateGroupCommandHost(value: GroupCommand): GroupCommand {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract27validate_group_command_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupCommand.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateGroupEventHost(value: GroupEvent): GroupEvent {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract25validate_group_event_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupEvent.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateGroupJoinedViewHost(value: GroupJoinedView): GroupJoinedView {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract31validate_group_joined_view_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupJoinedView.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateGroupListViewHost(value: GroupListView): GroupListView {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract29validate_group_list_view_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupListView.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateGroupMessageAckHost(value: GroupMessageAck): GroupMessageAck {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract31validate_group_message_ack_host(value.toDirectBuffer()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    return GroupMessageAck.fromByteArray(__boltffi_result)
}

fun validateGroupReplyHost(value: GroupReply): GroupReply {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract25validate_group_reply_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupReply.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateGroupServerFrameHost(value: GroupServerFrame): GroupServerFrame {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract32validate_group_server_frame_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupServerFrame.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateGroupViewHost(value: GroupView): GroupView {
    val __boltffi_value_wire = WireWriterPool.acquire(value.wireSize())
    try {
        val __boltffi_value_writer = __boltffi_value_wire.writer
        value.writeTo(__boltffi_value_writer)
        val __boltffi_result = try { Native.boltffi_function_19group_chat_contract24validate_group_view_host(__boltffi_value_wire.directBuffer(), __boltffi_value_wire.size()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
        val __boltffi_reader = WireReader(__boltffi_result)
        return GroupView.fromReader(__boltffi_reader)
    } finally {
        __boltffi_value_wire.close()
    }
}

fun validateOkViewHost(value: OkView): OkView {
    val __boltffi_result = try { Native.boltffi_function_19group_chat_contract21validate_ok_view_host(value.toDirectBuffer()) } catch (__boltffi_error: BoltFfiErrorBufferException) { run { val __boltffi_error_reader = WireReader(__boltffi_error.bytes); throw PactumBindError.fromReader(__boltffi_error_reader) } } ?: throw IllegalStateException("null buffer returned")
    return OkView.fromByteArray(__boltffi_result)
}