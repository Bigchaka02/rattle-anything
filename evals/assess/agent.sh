#!/usr/bin/env bash
set -euo pipefail
: "${ASSESS_LEDGER:?set ASSESS_LEDGER to the usage file}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
out="$(mktemp)"
trap 'rm -f "$out"' EXIT
args=(-p --output-format json --permission-mode acceptEdits --allowedTools "Bash(cargo:*)" "Bash(rattle-anything:*)")
if [ -n "${ASSESS_SOURCE:-}" ]; then
  args+=(--add-dir "$ASSESS_SOURCE")
fi
if [ -n "${ASSESS_MODEL:-}" ]; then
  args+=(--model "$ASSESS_MODEL")
fi
status=0
claude "${args[@]}" > "$out" || status=$?
python3 -I "$here/usage.py" "$out" "$ASSESS_LEDGER" "${ASSESS_RUN:-}" "${ASSESS_MODEL:-default}" "$status"
exit "$status"
