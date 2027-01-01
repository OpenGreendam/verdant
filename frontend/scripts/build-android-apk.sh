#!/usr/bin/env bash
# Builds Verdant (`verdant-app` cdylib + `VerdantActivity.java`) into an APK, arm64 by default.
# ANDROID_ABI=x86_64 builds for the emulator.
#
# Requires: the aarch64-linux-android Rust target, the Android NDK (ANDROID_NDK_HOME),
# SDK build-tools (ANDROID_BUILD_TOOLS, containing aapt2/d8/zipalign/apksigner), a platform
# android.jar (ANDROID_JAR), and a JDK (javac/keytool).
# Optional: UNSIGNED=1 skips keytool/apksigner and outputs $out/verdant-android-unsigned.apk.
# Optional: ONNXRUNTIME_ANDROID_SO (or ANDROID_ONNXRUNTIME_SO / ONNXRUNTIME_SO) pointing to
# libonnxruntime.so of that ABI to package neural synthesis support inside the APK.
# Optional: ANDROID_RELEASE_DOC pointing to share/doc/verdant of a Linux package of the same commit.
# Its source archive, licences and ONNX Runtime notices go into the APK. A release needs them.
# Optional: ANDROID_VOICE pointing to what tools/prepare-release-voice.sh wrote. The voice goes into the
# APK, and the library accepts no other one in its place.
set -euo pipefail

script_dir="$(cd "$(dirname "$0")" && pwd)"
workspace_dir="$(cd "$script_dir/.." && pwd)"
app_crate_dir="$workspace_dir/crates/verdant-app"
gpui_android_dir="$workspace_dir/crates/gpui_android"
verdant_activity_java="$gpui_android_dir/android/java/dev/opengreendam/verdant/VerdantActivity.java"
manifest="$app_crate_dir/android/AndroidManifest.xml"

profile="${PROFILE:-release}"
unsigned="${UNSIGNED:-0}"
# x86_64 is for the emulator, to try a build before it goes out.
abi="${ANDROID_ABI:-arm64-v8a}"
case "$abi" in
    arm64-v8a) target="aarch64-linux-android" ;;
    x86_64) target="x86_64-linux-android" ;;
    *) echo "unknown ANDROID_ABI: $abi" >&2; exit 1 ;;
esac
api="${ANDROID_API:-26}"

: "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME to the NDK directory}"
: "${ANDROID_BUILD_TOOLS:?set ANDROID_BUILD_TOOLS to an SDK build-tools directory}"
: "${ANDROID_JAR:?set ANDROID_JAR to a platform android.jar}"

toolchain="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
if [ ! -d "$toolchain" ]; then
    toolchain="$(echo "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/"*"/bin" | awk '{print $1}')"
fi
target_env="${target//-/_}"
export "CC_$target_env=$toolchain/$target$api-clang"
export "CXX_$target_env=$toolchain/$target$api-clang++"
export "AR_$target_env=$toolchain/llvm-ar"
export "CARGO_TARGET_${target_env^^}_LINKER=$toolchain/$target$api-clang"

target_dir="${CARGO_TARGET_DIR:-$workspace_dir/target}"
library="$target_dir/$target/$profile/libverdant_app.so"
out="$target_dir/verdant-android-apk"
# The APK output directory is replaced on every build. Keep private keys elsewhere.
keystore="${DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}"
if [ "$unsigned" != "1" ]; then
    keystore_path="$(realpath -m -- "$keystore")"
    out_path="$(realpath -m -- "$out")"
    case "$keystore_path" in
        "$out_path" | "$out_path"/*)
            echo "DEBUG_KEYSTORE must be outside $out" >&2
            exit 1
            ;;
    esac
fi

if [ -n "${ANDROID_VOICE:-}" ]; then
    VERDANT_BUNDLED_VOICE_POLICY_SHA256="$(sha256sum "$ANDROID_VOICE/POLICY.json" | cut -d ' ' -f 1)"
    export VERDANT_BUNDLED_VOICE_POLICY_SHA256
fi

cargo_profile_flag=()
[ "$profile" = release ] && cargo_profile_flag=(--release)
# Align ELF load segments to 16 KiB as well as the APK entry for Android 15+ devices.
(cd "$workspace_dir" && cargo rustc -p verdant-app --lib --target "$target" "${cargo_profile_flag[@]}" -- \
    -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384)

rm -rf "$out" && mkdir -p "$out/stage/lib/$abi" "$out/classes" "$out/dex"
cp "$library" "$out/stage/lib/$abi/libverdant_app.so"
"$toolchain/llvm-strip" --strip-debug "$out/stage/lib/$abi/libverdant_app.so"

onnx_so="${ONNXRUNTIME_ANDROID_SO:-${ANDROID_ONNXRUNTIME_SO:-${ONNXRUNTIME_SO:-}}}"
if [ -z "$onnx_so" ] && [ -f "$app_crate_dir/android/$abi/libonnxruntime.so" ]; then
    onnx_so="$app_crate_dir/android/$abi/libonnxruntime.so"
fi
if [ -n "$onnx_so" ]; then
    if [ ! -f "$onnx_so" ]; then
        echo "ONNX Runtime library not found: $onnx_so" >&2
        exit 1
    fi
    cp "$onnx_so" "$out/stage/lib/$abi/libonnxruntime.so"
fi

if [ -n "${ANDROID_VOICE:-}" ]; then
    mkdir -p "$out/stage/assets/share"
    cp -R "$ANDROID_VOICE/voice" "$out/stage/assets/share/bundled-voice"
    cp "$ANDROID_VOICE/POLICY.json" "$out/stage/assets/share/BUNDLE-POLICY.json"
fi

if [ -n "${ANDROID_RELEASE_DOC:-}" ]; then
    mkdir -p "$out/stage/assets/doc/onnxruntime"
    cp "$ANDROID_RELEASE_DOC"/{verdant-source.tar.gz,LICENSE,NOTICE.md} "$out/stage/assets/doc/"
    cp "$ANDROID_RELEASE_DOC"/onnxruntime/{LICENSE,ThirdPartyNotices.txt} "$out/stage/assets/doc/onnxruntime/"
fi

javac -source 1.8 -target 1.8 -classpath "$ANDROID_JAR" -d "$out/classes" "$verdant_activity_java"
"$ANDROID_BUILD_TOOLS/d8" --min-api "$api" --lib "$ANDROID_JAR" --output "$out/dex" $(find "$out/classes" -name '*.class')

"$ANDROID_BUILD_TOOLS/aapt2" link -o "$out/unaligned.apk" \
    --manifest "$manifest" -I "$ANDROID_JAR"
cp "$out/dex/classes.dex" "$out/stage/classes.dex"
(cd "$out/stage" && zip -q -0 "$out/unaligned.apk" classes.dex && zip -q -0 -r -D "$out/unaligned.apk" lib $([ -d assets ] && echo assets))

# 16 KiB page alignment keeps uncompressed native libraries loadable on Android 15+.
"$ANDROID_BUILD_TOOLS/zipalign" -f -P 16 4 "$out/unaligned.apk" "$out/aligned.apk"

if [ "$unsigned" = "1" ]; then
    mv -f "$out/aligned.apk" "$out/verdant-android-unsigned.apk"
    echo "$out/verdant-android-unsigned.apk"
    exit 0
fi

if [ ! -f "$keystore" ]; then
    (
        umask 077
        mkdir -p -- "$(dirname -- "$keystore")"
        keytool -genkeypair -keystore "$keystore" -storepass android -keypass android \
            -alias androiddebugkey -dname "CN=Android Debug,O=Android,C=US" \
            -keyalg RSA -keysize 2048 -validity 10000
    )
fi
"$ANDROID_BUILD_TOOLS/apksigner" sign --ks "$keystore" --ks-pass pass:android \
    --out "$out/verdant-android.apk" "$out/aligned.apk"
echo "$out/verdant-android.apk"
