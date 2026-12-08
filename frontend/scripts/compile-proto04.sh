#!/usr/bin/env bash
set -euo pipefail

# Regenerate Proto-UI 0.4 GPUI Rust modules directly via @proto.ui/compiler
# (no 0.3 JSON runtime, Value::Function interpreter, or publication receipts).
#
# The compiler records the source path relative to its working directory in
# every generated doc comment, so this script always runs from frontend/ and
# takes frontend-relative source/output paths. That keeps the retained Rust
# byte-reproducible across checkouts.
#
#   PROTO_UI_DIR       Proto-UI checkout at the pinned revision (see
#                      proto-ui-04/compiler.pin.json); its node_modules must
#                      already be installed.
#   PROTO_NODE         node binary to run the compiler with (default: node).
#                      The compiler loads TypeScript sources directly and
#                      therefore requires Node >= 24.
#   PROTO_UI_COMPILER  explicit compiler command, split on whitespace.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FRONTEND_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
PROTO_DIR="$FRONTEND_DIR/proto-ui-04"

cd "$FRONTEND_DIR"
SRC="${1:-proto-ui-04/src/runtime-status.proto.ts}"
OUT="${2:-proto-ui-04/generated/runtime-status/Component.rs}"
NAME="${3:-VerdantRuntimeStatus}"

NODE_BIN=""
if [[ -n "${PROTO_UI_COMPILER:-}" ]]; then
  read -r -a COMPILER_CMD <<< "$PROTO_UI_COMPILER"
elif [[ -n "${PROTO_UI_DIR:-}" && -f "$PROTO_UI_DIR/packages/compiler/src/cli-entry.mjs" ]]; then
  NODE_BIN="${PROTO_NODE:-node}"
  COMPILER_CMD=("$NODE_BIN" "$PROTO_UI_DIR/packages/compiler/src/cli-entry.mjs")
elif command -v proto-compiler >/dev/null 2>&1; then
  COMPILER_CMD=(proto-compiler)
else
  echo "error: set PROTO_UI_DIR (Proto-UI at the revision pinned in proto-ui-04/compiler.pin.json), PROTO_UI_COMPILER, or install proto-compiler" >&2
  exit 64
fi

if [[ -n "$NODE_BIN" ]]; then
  # A Node without type stripping exits 1 on the first .ts import; say why first.
  if ! "$NODE_BIN" -e 'process.exit(Number(process.versions.node.split(".")[0]) >= 24 ? 0 : 1)' 2>/dev/null; then
    echo "error: $NODE_BIN is not Node >= 24; set PROTO_NODE to a Node 24 binary" >&2
    exit 65
  fi
  # A detached checkout states its commit in .git/HEAD; refuse a wrong revision
  # instead of silently writing Rust from an unpinned compiler.
  if [[ -f "$PROTO_UI_DIR/.git/HEAD" && -f "$PROTO_DIR/compiler.pin.json" ]]; then
    checkout_head="$(<"$PROTO_UI_DIR/.git/HEAD")"
    if [[ "$checkout_head" =~ ^[0-9a-f]{40}$ ]]; then
      pinned_revision="$("$NODE_BIN" -e 'process.stdout.write(JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).upstream.revision)' "$PROTO_DIR/compiler.pin.json")"
      if [[ "$checkout_head" != "$pinned_revision" ]]; then
        echo "error: PROTO_UI_DIR is at $checkout_head but proto-ui-04/compiler.pin.json pins $pinned_revision" >&2
        exit 66
      fi
    fi
  fi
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
