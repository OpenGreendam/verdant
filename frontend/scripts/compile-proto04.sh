#!/usr/bin/env bash
set -euo pipefail

# Regenerate Proto-UI 0.4 GPUI Rust modules directly via @proto.ui/compiler
# (no 0.3 JSON runtime, Value::Function interpreter, or publication receipts).
#
# Usage:
#   compile-proto04.sh --all
#   compile-proto04.sh [src.proto.ts] [out/Component.rs] [PublicName]
#
# Environment:
#   PROTO_UI_DIR             Path to Proto-UI checkout (pinned @ 98184f2a4)
#   PROTO_UI_COMPILER        Explicit proto-compiler binary
#   NODE_BIN                 Node 24+ binary (defaults to `node`)
#   PROTO_UI_GPUI_GENERATOR  Optional prebuilt `proto-ui-gpui-codegen` binary
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FRONTEND_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
PROTO_DIR="$FRONTEND_DIR/proto-ui-04"
NODE_BIN="${NODE_BIN:-node}"

ALL_CONTROLS=(
  "runtime-status:VerdantRuntimeStatus"
  "action-control:VerdantActionControl"
  "collection-control:VerdantCollectionControl"
  "continuous-control:VerdantContinuousControl"
  "drag-source:VerdantDragSource"
  "gesture-surface:VerdantGestureSurface"
  "graph-point:VerdantGraphPoint"
  "normalized-knob:VerdantNormalizedKnob"
  "overlay-control:VerdantOverlayControl"
  "performance-key:VerdantPerformanceKey"
  "scroll-region:VerdantScrollRegion"
  "text-field:VerdantTextField"
)

compile_one() {
  local src="$1"
  local out="$2"
  local name="$3"
  mkdir -p "$(dirname "$out")"

  if [[ -n "${PROTO_UI_GPUI_GENERATOR:-}" && -n "${PROTO_UI_DIR:-}" && -f "$PROTO_UI_DIR/packages/compiler/src/targets/gpui.ts" ]]; then
    (
      cd "$FRONTEND_DIR"
      "$NODE_BIN" --input-type=module - "$PROTO_UI_DIR" "$PROTO_UI_GPUI_GENERATOR" "$src" "$out" "$name" <<'EOF'
import { writeFile } from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const [puiRoot, generator, srcArg, outArg, publicName] = process.argv.slice(2);
const { createProtoProgram } = await import(
  pathToFileURL(path.join(puiRoot, 'packages/compiler/src/frontend/index.ts')).href
);
const { produceComponentIR } = await import(
  pathToFileURL(path.join(puiRoot, 'packages/compiler/src/producer/index.ts')).href
);
const { emitGpui } = await import(
  pathToFileURL(path.join(puiRoot, 'packages/compiler/src/targets/gpui.ts')).href
);
const cwd = process.cwd();
const program = createProtoProgram({ rootNames: [srcArg], currentDirectory: cwd });
const result = produceComponentIR(program, { fileName: srcArg, publicName });
if (result.status === 'unavailable') {
  for (const d of result.diagnostics) {
    console.error(`[${d.code}] (${d.category}) ${d.message}`);
  }
  process.exit(1);
}
const rust = await emitGpui(result.component, { generator });
await writeFile(path.resolve(cwd, outArg), rust, 'utf8');
EOF
    )
    return
  fi

  local compiler_cmd=()
  if [[ -n "${PROTO_UI_COMPILER:-}" ]]; then
    compiler_cmd=("$PROTO_UI_COMPILER")
  elif [[ -n "${PROTO_UI_DIR:-}" && -f "$PROTO_UI_DIR/packages/compiler/src/cli-entry.mjs" ]]; then
    compiler_cmd=("$NODE_BIN" "$PROTO_UI_DIR/packages/compiler/src/cli-entry.mjs")
  elif command -v proto-compiler >/dev/null 2>&1; then
    compiler_cmd=(proto-compiler)
  else
    echo "error: set PROTO_UI_COMPILER or PROTO_UI_DIR (Proto-UI@98184f2a4) or install proto-compiler" >&2
    exit 64
  fi

  local project_args=()
  if [[ -f "$PROTO_DIR/tsconfig.json" ]]; then
    project_args=(--project "$PROTO_DIR/tsconfig.json")
  fi

  (
    cd "$FRONTEND_DIR"
    "${compiler_cmd[@]}" compile "$src" \
      --target gpui \
      "${project_args[@]}" \
      --name "$name" \
      --out "$out"
  )
}

if [[ "${1:-}" == "--all" ]]; then
  for entry in "${ALL_CONTROLS[@]}"; do
    slug="${entry%%:*}"
    name="${entry##*:}"
    echo "compiling $slug ($name)..."
    compile_one \
      "proto-ui-04/src/$slug.proto.ts" \
      "proto-ui-04/generated/$slug/Component.rs" \
      "$name"
  done
  exit 0
fi

SRC="${1:-proto-ui-04/src/runtime-status.proto.ts}"
OUT="${2:-proto-ui-04/generated/runtime-status/Component.rs}"
NAME="${3:-VerdantRuntimeStatus}"
compile_one "$SRC" "$OUT" "$NAME"
