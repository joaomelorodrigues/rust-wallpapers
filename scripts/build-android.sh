#!/bin/bash
# Builds the .apk in dist/, to try on a phone with adb install -r.
# Needs the Android SDK with its NDK, a JDK, and: rustup target add aarch64-linux-android
# ANDROID_KEYSTORE and ANDROID_KEYSTORE_PASSWORD pick the key; without them it is the debug one of this Mac.
# An update only installs over an app with the same key.
# shortcut: an .apk for 64-bit ARM only; the Play Store needs an .aab, and x86_64 for some devices.
set -euo pipefail
cd "$(dirname "$0")/.."

SDK=${ANDROID_HOME:-$HOME/Library/Android/sdk}
TOOLS=$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)
NDK=$(ls -d "$SDK"/ndk/* | sort -V | tail -1)
PLATFORM=$SDK/platforms/android-36/android.jar
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
# 1.2.3 is 10203: an update needs a higher one.
CODE=$(echo "$VERSION" | awk -F. '{ print $1 * 10000 + $2 * 100 + $3 }')
OUT=target/android
rm -rf "$OUT"
mkdir -p "$OUT/lib/arm64-v8a" "$OUT/res/drawable" "$OUT/classes" dist

# Without cargo, which makes no library of a program. As its release profile, whose opt-level of 1 matters.
rustc src/main.rs --crate-type cdylib --crate-name rust_wallpapers --edition 2021 --target aarch64-linux-android \
    -C opt-level=1 -C lto -C codegen-units=1 -C panic=abort -C strip=symbols \
    -C linker="$(echo "$NDK"/toolchains/llvm/prebuilt/*/bin/aarch64-linux-android26-clang)" \
    -o "$OUT/lib/arm64-v8a/librust_wallpapers.so"

cp -R src/android/res "$OUT/"
sips -s format png -Z 432 assets/icon.icns --out "$OUT/res/drawable/icon.png" > /dev/null
"$TOOLS/aapt2" compile --dir "$OUT/res" -o "$OUT/res.zip"
"$TOOLS/aapt2" link "$OUT/res.zip" -I "$PLATFORM" --manifest src/android/AndroidManifest.xml -o "$OUT/app.apk" \
    --min-sdk-version 26 --target-sdk-version 36 --version-code "$CODE" --version-name "$VERSION"
javac -nowarn --release 11 -cp "$PLATFORM" -d "$OUT/classes" src/android/java/com/joaomelorodrigues/rustwallpapers/*.java
"$TOOLS/d8" --release --min-api 26 --lib "$PLATFORM" --output "$OUT" $(find "$OUT/classes" -name "*.class")
(cd "$OUT" && zip -q app.apk classes.dex && zip -q -0 app.apk lib/arm64-v8a/*.so)
"$TOOLS/zipalign" -f -P 16 4 "$OUT/app.apk" "$OUT/aligned.apk"

KEY=${ANDROID_KEYSTORE:-$HOME/.android/debug.keystore}
export ANDROID_KEYSTORE_PASSWORD=${ANDROID_KEYSTORE_PASSWORD:-android}
if [ -z "${ANDROID_KEYSTORE:-}" ] && [ ! -f "$KEY" ]; then
    keytool -genkeypair -keystore "$KEY" -storepass android -keypass android -alias androiddebugkey \
        -keyalg RSA -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
fi
"$TOOLS/apksigner" sign --ks "$KEY" --ks-pass env:ANDROID_KEYSTORE_PASSWORD --v4-signing-enabled false \
    --out "dist/Rust Wallpapers $VERSION.apk" "$OUT/aligned.apk"
echo "Built dist/Rust Wallpapers $VERSION.apk"
