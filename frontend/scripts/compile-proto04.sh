#!/usr/bin/env bash
set -euo pipefail

# Regenerate Proto-UI 0.4 GPUI Rust modules directly via @proto.ui/compiler
# (no 0.3 JSON runtime, Value::Function interpreter, or publication receipts).
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROTO_DIR="$(cd "$SCRIPT_DIR/../proto-ui-04" && pwd)"

SRC="${1:-$PROTO_DIR/src/runtime-status.proto.ts}"
OUT="${2:-$PROTO_DIR/generated/runtime-status/Component.rs}"
NAME="${3:-VerdantRuntimeStatus}"

if [[ -n "${PROTO_UI_COMPILER:-}" ]]; then
  COMPILER_CMD=("$PROTO_UI_COMPILER")
elif [[ -n "${PROTO_UI_DIR:-}" && -f "$PROTO_UI_DIR/packages/compiler/src/cli-entry.mjs" ]]; then
  COMPILER_CMD=(node "$PROTO_UI_DIR/packages/compiler/src/cli-entry.mjs")
elif command -v proto-compiler >/dev/null 2>&1; then
  COMPILER_CMD=(proto-compiler)
else
  echo "error: set PROTO_UI_COMPILER or PROTO_UI_DIR (Proto-UI@8d7039de) or install proto-compiler" >&2
  exit 64
fi

PROJECT_ARGS=()
if [[ -f "$PROTO_DIR/tsconfig.json" ]]; then
  PROJECT_ARGS=(--project "$PROTO_DIR/tsconfig.json")
fi

mkdir -p "$(dirname "$OUT")"
exec "${COMPILER_CMD[@]}" compile "$SRC" \
  --target gpui \
  "${PROJECT_ARGS[@]}" \
  --name "$NAME" \
  --out "$OUT"
