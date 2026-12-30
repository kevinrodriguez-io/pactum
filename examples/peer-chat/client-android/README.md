# Peer chat Android

Jetpack Compose client. Commands are encoded by the Rust contract (`encodePeerCommandHost`) via BoltFFI's direct JNI bridge before they go out on the WebSocket.

The emulator reaches the Node server on the host at `ws://10.0.2.2:3101`. A device on the same network uses the machine's LAN address.

```bash
export ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/28.2.13676358"
rustup target add aarch64-linux-android x86_64-linux-android
cargo pactum bindgen --lang kotlin --crate peer-chat-contract \
  --out examples/peer-chat/client-android/app/src/main/java \
  --lib-out examples/peer-chat/client-android/app/src/main/jniLibs
cd examples/peer-chat/client-android
./gradlew :app:assembleDebug
```

Passing `--lib-out` runs `boltffi pack android`, which generates `PeerChatContract.kt` (`androidLibrary = "peer_chat_contract"`), compiles `jni/jni_glue.c`, and links `libpeer_chat_contract.a` into `app/src/main/jniLibs/<abi>/libpeer_chat_contract.so`.

Open the folder in Android Studio and run the `app` configuration.
