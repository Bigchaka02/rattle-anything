#!/bin/bash
set -euo pipefail
step=$1; shift
if [ "$(basename "$0")" = bootstrap ]; then
  case "$step $*" in
    interface\ * | codegen-interface\ * | imports\ * | link\ *) ;;
    object\ *--baseline*) ;;
    *) echo "error: the bootstrap compiler doesn't have this step" >&2; exit 1 ;;
  esac
fi
inputs=() image= codegen=
while [ $# -gt 0 ]; do
  case $1 in
    --output) output=$2; shift ;;
    --codegen-output) codegen=$2; shift ;;
    --crate-name) name=$2; shift ;;
    --image) image=$2; shift ;;
    --interface | --codegen-interface)
      [ -e "$2" ] || { echo "error: can't read $2" >&2; exit 1; }
      shift ;;
    --library-crates) shift ;;
    -*) ;;
    *) inputs+=("$1") ;;
  esac
  shift
done
[[ -z $codegen || $codegen = *.rtc ]] || { echo "error: $codegen doesn't end in \`.rtc\`" >&2; exit 1; }
dir=$(dirname "$output")

as_rust() {
  sed '1{/dialect/d}; s/std::alloc::Heap/std::alloc::System/g' "$1" > "${1%.rt}.rs"
}

case $step in
  interface | codegen-interface | bodies)
    realpath "${inputs[0]}" > "$output"
    [ -z "$codegen" ] || : > "$codegen"
    ;;
  object)
    root=${inputs[0]}
    [[ $root = *.bodies ]] && root=$(cat "$root")
    port=$dir/src/port.rt
    if [ -f "$port" ] && line=$(grep -nE '#!?\[cfg\(' "$port" | grep -v 'cfg(test)' | head -1 | cut -d: -f1) && [ -n "$line" ]; then
      printf 'error: outside a `.rs` file, the only condition is `cfg(test)`\n  --> %s:%s:1\n' "$port" "$line" >&2
      exit 1
    fi
    : > "$output"
    if [ "$name" = serde_json ]; then
      rustc --edition=2024 -O -Awarnings --crate-type=rlib --crate-name=serde_json \
        -o "$dir/libserde_json.rlib" "$root"
    fi
    ;;
  imports)
    src=$dir/src
    find "$src" -name '*.rt' | while read -r file; do as_rust "$file"; done
    rustc --edition=2024 -O -Awarnings --crate-type=cdylib --crate-name="$name" \
      --extern serde_json="$dir/libserde_json.rlib" -Clink-arg="-Wl,-soname,$output" \
      -o "$output" "$src/lib.rs"
    ;;
  link) cp "$image" "$output" ;;
  *) echo "unknown step $step" >&2; exit 2 ;;
esac
