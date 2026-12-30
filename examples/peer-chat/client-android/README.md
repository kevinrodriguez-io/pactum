# Peer chat Android

Jetpack Compose client. Commands are encoded by the Rust contract (`encodePeerCommandHost`) via BoltFFI's direct JNI bridge before they go out on the WebSocket.

The emulator reaches the Node server on the host at `ws://10.0.2.2:3101`. A device on the same network uses the machine's LAN address.

```bash
export ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/28.2.13676358"
cargo pactum bindgen --lang kotlin --crate peer-chat-contract \
  --out examples/peer-chat/client-android/app/src/main/java
cargo ndk -t arm64-v8a -t x86_64 -o examples/peer-chat/client-android/app/src/main/jniLibs \
  build -p peer-chat-contract --features boltffi
cd examples/peer-chat/client-android
./gradlew :app:assembleDebug
```

Open the folder in Android Studio and run the `app` configuration.
