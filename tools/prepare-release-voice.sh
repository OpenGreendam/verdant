#!/bin/sh
# Acquire only the canonical voice from a fixed, already published release.
# An optional local archive makes the same identity checks usable offline.
set -eu
release_voice_sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$@"
    else
        shasum -a 256 "$@"
    fi
}
if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    printf 'Usage: sh tools/prepare-release-voice.sh OUTPUT_DIR [RC8_LINUX_ARCHIVE]\n' >&2
    exit 2
fi
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
release_voice_output=$1
if [ -e "$release_voice_output" ] || [ -L "$release_voice_output" ]; then
    printf 'Refusing to replace existing voice preparation: %s\n' "$release_voice_output" >&2
    exit 2
fi
mkdir -p -- "$(dirname -- "$release_voice_output")"
release_voice_parent=$(CDPATH= cd -- "$(dirname -- "$release_voice_output")" && pwd)
release_voice_output="$release_voice_parent/$(basename -- "$release_voice_output")"
release_voice_stage=$(mktemp -d "$release_voice_parent/.verdant-release-voice.XXXXXX")
trap 'rm -rf -- "$release_voice_stage"' 0
trap 'exit 2' HUP INT TERM

release_voice_asset_sha=d1cd944d6bd7556a9ccc6b208e496ad234045bd14bf2989213a81f1668c88623
release_voice_asset_url=https://github.com/OpenGreendam/verdant/releases/download/v0.1.0-rc.8/verdant-0.1.0-linux-x86_64-with-voice.tar.gz
if [ "$#" -eq 2 ]; then
    release_voice_archive=$2
else
    release_voice_archive="$release_voice_stage/input.tar.gz"
    curl --fail --location --retry 3 --max-time 300 "$release_voice_asset_url" --output "$release_voice_archive"
fi
printf '%s  %s\n' "$release_voice_asset_sha" "$release_voice_archive" | release_voice_sha256 -c - >/dev/null

release_voice_policy="$repo/frontend/packaging/verdant-voice/POLICY.json"
release_voice_prefix=verdant-0.1.0-linux-x86_64/share/verdant
{
    printf '%s/BUNDLE-POLICY.json\n' "$release_voice_prefix"
    jq -b -r --arg prefix "$release_voice_prefix/bundled-voice/" '.files[].path | $prefix + .' "$release_voice_policy"
} > "$release_voice_stage/members.txt"
tar -xzf "$release_voice_archive" -C "$release_voice_stage" -T "$release_voice_stage/members.txt"
cmp -- "$release_voice_policy" "$release_voice_stage/$release_voice_prefix/BUNDLE-POLICY.json"
jq -b -r '.files[] | "\(.sha256)  \(.path)"' "$release_voice_policy" > "$release_voice_stage/SHA256SUMS"
(
    cd "$release_voice_stage/$release_voice_prefix/bundled-voice"
    release_voice_sha256 -c "$release_voice_stage/SHA256SUMS" >/dev/null
)
mv -- "$release_voice_stage/$release_voice_prefix/bundled-voice" "$release_voice_stage/voice"
mv -- "$release_voice_stage/$release_voice_prefix/BUNDLE-POLICY.json" "$release_voice_stage/POLICY.json"
rm -rf -- "$release_voice_stage/verdant-0.1.0-linux-x86_64"
rm -- "$release_voice_stage/members.txt"
if [ "$#" -eq 1 ]; then rm -- "$release_voice_archive"; fi
release_voice_policy_sha=$(release_voice_sha256 "$release_voice_policy" | cut -d ' ' -f 1)
release_voice_bank_sha=$(jq -b -er '.files[] | select(.role == "bank_tensors") | .sha256' "$release_voice_policy")
jq -b -n --arg release v0.1.0-rc.8 --arg asset_sha256 "$release_voice_asset_sha" \
    --arg policy_sha256 "$release_voice_policy_sha" --arg bank_sha256 "$release_voice_bank_sha" \
    '{source_release:$release, source_asset_sha256:$asset_sha256,
      policy_sha256:$policy_sha256, bank_sha256:$bank_sha256}' > "$release_voice_stage/PREPARATION.json"
mv -- "$release_voice_stage" "$release_voice_output"
cat "$release_voice_output/PREPARATION.json"
