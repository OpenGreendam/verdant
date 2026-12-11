#!/bin/sh
# Rust production gate, run in the development container.
# Dependency acquisition precedes offline build, test, and packaging.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
: "${VERDANT_ONNXRUNTIME_LIBRARY:?Set the native ONNX Runtime 1.23.2 library for package validation}"
: "${VERDANT_ONNXRUNTIME_WHEEL:?Set the pinned ONNX Runtime 1.23.2 wheel for packaging}"
cd "$repo/frontend"
# The retained Proto-UI 0.4 Rust (proto-ui-04/generated/) is recompiled from
# the pinned compiler by the frontend workflow's proto04 job before this gate
# runs; here it is only compiled, tested and packaged as an ordinary crate.
# A cold CI cache must be populated explicitly before offline compilation.
# Pre-provisioned disconnected containers may set CARGO_NET_OFFLINE=true.
cargo fetch --locked
mkdir -p "${CARGO_TARGET_DIR:-target}"
worker_target=$(CDPATH= cd -- "${CARGO_TARGET_DIR:-target}" && pwd)
reject_package_target() {
    printf 'Refusing package cleanup in a root or source directory: %s\n' "$worker_target" >&2
    exit 2
}
case "$worker_target" in ""|/) reject_package_target;; esac
case "$repo/" in "$worker_target/"*) reject_package_target;; esac
case "$worker_target/" in
    "$repo/frontend/target/"*) ;;
    "$repo/frontend/"*|"$repo/backend/"*|"$repo/tools/"*|"$repo/docs/"*|\
    "$repo/neural/"*|"$repo/research/"*|"$repo/spec/"*|"$repo/.github/"*|"$repo/.git/"*)
        reject_package_target;;
esac
case "${VERDANT_BUNDLE_VOICE:-false}" in
    true)
        voice_policy="$repo/frontend/packaging/verdant-voice/POLICY.json"
        voice_policy_sha=$(sha256sum "$voice_policy" | cut -d ' ' -f 1)
        voice_bundle="$repo/.ci/release-voice/voice"
        cmp -- "$voice_policy" "$repo/.ci/release-voice/POLICY.json"
        export VERDANT_BUNDLED_VOICE_POLICY_SHA256="$voice_policy_sha"
        VERDANT_VOICE_BANK_SHA256=$(jq -er '.files[] | select(.role == "bank_tensors") | .sha256' "$voice_policy")
        export VERDANT_VOICE_BANK_SHA256
        ;;
    false) ;;
    *) printf 'VERDANT_BUNDLE_VOICE must be true or false\n' >&2; exit 2 ;;
esac
export VERDANT_WORKER_BINARY="$worker_target/debug/verdant-worker"
cargo build --offline --locked --workspace
cargo test --offline --locked --workspace
# Packages need the optimized DSP host: debug oversampling can miss realtime deadlines.
cargo build --offline --locked --release -p verdant-app -p verdant-cli \
    -p verdant-worker -p verdant-plughost -p verdant-voice -p verdant-release
# CI caches the target directory and uploads package-smoke.*. Remove only
# these generated smoke outputs so an older cached package cannot be uploaded
# alongside the payload checked in this run. rm removes links without following
# them; unrelated target entries and their contents are retained.
for previous_package in "$worker_target"/package-smoke.*; do
    if [ -d "$previous_package" ] || [ -L "$previous_package" ]; then
        rm -rf -- "$previous_package"
    fi
done
package_output=$(mktemp -d "$worker_target/package-smoke.XXXXXX")
# mktemp creates 0700; CI uploads the package as the runner user, outside
# this container, so the directory must be listable by others.
chmod 0755 "$package_output"
source_selection=$(mktemp -d "$worker_target/source-selection.XXXXXX")/selection.json
release="$worker_target/release/verdant-release"
selection_sha=$("$release" select-source --repo "$repo" --output "$source_selection" | jq -er .sha256)
source_commit=$(git -C "$repo" rev-parse HEAD)
SOURCE_DATE_EPOCH=$(git -C "$repo" show -s --format=%ct HEAD)
export SOURCE_DATE_EPOCH
set -- --repo "$repo" --binaries "$worker_target/release" --output "$package_output" \
    --source-selection "$source_selection" --source-selection-sha256 "$selection_sha" \
    --onnxruntime-wheel "$VERDANT_ONNXRUNTIME_WHEEL"
if [ "${VERDANT_BUNDLE_VOICE:-false}" = true ]; then
    set -- "$@" --voice-bundle "$voice_bundle" --artifact-policy "$voice_policy" --artifact-policy-sha256 "$voice_policy_sha"
fi
"$release" package "$@"
set -- --check "$package_output" --require-package --expected-source-commit "$source_commit" \
    --expected-source-selection-sha256 "$selection_sha"
if [ "${VERDANT_BUNDLE_VOICE:-false}" = true ]; then
    set -- "$@" --require-voice --artifact-policy "$voice_policy" --artifact-policy-sha256 "$voice_policy_sha"
fi
"$release" check "$@"
