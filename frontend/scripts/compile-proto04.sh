#!/usr/bin/env bash
set -euo pipefail

# Regenerate Proto-UI 0.4 GPUI Rust modules directly via @proto.ui/compiler
# (no 0.3 JSON runtime, Value::Function interpreter, or publication receipts).
#
# The compiler records the source path relative to its working directory in
# every generated doc comment, so every compilation runs from frontend/ and
# takes frontend-relative source/output paths. That keeps the retained Rust
# byte-reproducible across checkouts.
#
# Usage:
#   compile-proto04.sh --all
#   compile-proto04.sh [src.proto.ts] [out/Component.rs] [PublicName]
#
# Environment:
#   PROTO_UI_DIR             Proto-UI checkout at the revision pinned in
#                            proto-ui-04/compiler.pin.json; its node_modules
#                            must already be installed.
#   PROTO_UI_COMPILER        Explicit proto-compiler binary
#   PROTO_NODE / NODE_BIN    Node 24+ binary to run the compiler with
#                            (default: node). The compiler loads TypeScript
#                            sources directly and therefore requires Node >= 24.
#   PROTO_UI_GPUI_GENERATOR  Optional prebuilt `proto-ui-gpui-codegen` binary
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FRONTEND_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
PROTO_DIR="$FRONTEND_DIR/proto-ui-04"
NODE_BIN="${NODE_BIN:-${PROTO_NODE:-node}}"

ALL_CONTROLS=(
  "adw-button:AdwButton"
  "adw-caption:AdwCaption"
  "adw-dial:AdwDial"
  "adw-dot:AdwDot"
  "adw-indicator:AdwIndicator"
  "adw-row:AdwRow"
  "adw-scale:AdwScale"
  "adw-popover:AdwPopover"
  "adw-sheet:AdwSheet"
  "adw-surface:AdwSurface"
  "adw-toggle:AdwToggle"
  "runtime-status:VerdantRuntimeStatus"
  "collection-control:VerdantCollectionControl"
  "continuous-control:VerdantContinuousControl"
  "drag-source:VerdantDragSource"
  "drag-region:VerdantDragRegion"
  "gesture-surface:VerdantGestureSurface"
  "graph-point:VerdantGraphPoint"
  "normalized-knob:VerdantNormalizedKnob"
  "overlay-control:VerdantOverlayControl"
  "performance-key:VerdantPerformanceKey"
  "scroll-both:VerdantScrollBoth"
  "scroll-horizontal:VerdantScrollHorizontal"
  "scroll-vertical:VerdantScrollVertical"
  "text-field:VerdantTextField"
)

# A Node without type stripping exits 1 on the first .ts import; say why first.
require_node_24() {
  if ! "$NODE_BIN" -e 'process.exit(Number(process.versions.node.split(".")[0]) >= 24 ? 0 : 1)' 2>/dev/null; then
    echo "error: $NODE_BIN is not Node >= 24; set PROTO_NODE or NODE_BIN to a Node 24 binary" >&2
    exit 65
  fi
}

# A detached checkout states its commit in .git/HEAD; refuse a wrong revision
# instead of silently writing Rust from an unpinned compiler.
require_pinned_checkout() {
  if [[ -f "$PROTO_UI_DIR/.git/HEAD" && -f "$PROTO_DIR/compiler.pin.json" ]]; then
    local checkout_head pinned_revision
    checkout_head="$(<"$PROTO_UI_DIR/.git/HEAD")"
    if [[ "$checkout_head" =~ ^[0-9a-f]{40}$ ]]; then
      pinned_revision="$("$NODE_BIN" -e 'process.stdout.write(JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).upstream.revision)' "$PROTO_DIR/compiler.pin.json")"
      if [[ "$checkout_head" != "$pinned_revision" ]]; then
        echo "error: PROTO_UI_DIR is at $checkout_head but proto-ui-04/compiler.pin.json pins $pinned_revision" >&2
        exit 66
      fi
    fi
  fi
}

compile_one() {
  local src="$1"
  local out="$2"
  local name="$3"
  mkdir -p "$(dirname "$out")"

  if [[ -n "${PROTO_UI_GPUI_GENERATOR:-}" && -n "${PROTO_UI_DIR:-}" && -f "$PROTO_UI_DIR/packages/compiler/src/targets/gpui.ts" ]]; then
    require_node_24
    require_pinned_checkout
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
    require_node_24
    require_pinned_checkout
    compiler_cmd=("$NODE_BIN" "$PROTO_UI_DIR/packages/compiler/src/cli-entry.mjs")
  elif command -v proto-compiler >/dev/null 2>&1; then
    compiler_cmd=(proto-compiler)
  else
    echo "error: set PROTO_UI_COMPILER or PROTO_UI_DIR (Proto-UI at the pinned revision) or install proto-compiler" >&2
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
