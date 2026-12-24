#!/bin/bash
# Stands in for the Rattle compiler in tests: it takes the commands that `build` runs, and compiles
# with rustc. So a test runs the generated code on both sides, the C boundary and the bindings. It
# says nothing about what Rattle itself accepts.
set -euo pipefail
step=$1; shift
# Under the first stage's name it has that compiler's steps, as `compiler/cli/src/lib.rt` lists them.
if [ "$(basename "$0")" = bootstrap ]; then
  case "$step $*" in
    interface\ * | codegen-interface\ * | imports\ * | link\ *) ;;
    object\ *--baseline*) ;;
    *) echo "error: the bootstrap compiler doesn't have this step" >&2; exit 1 ;;
  esac
fi
inputs=() image=
while [ $# -gt 0 ]; do
  case $1 in
    --output) output=$2; shift ;;
    --crate-name) name=$2; shift ;;
    --image) image=$2; shift ;;
    --library-crates | --interface | --codegen-interface) shift ;;
    -*) ;;
    *) inputs+=("$1") ;;
  esac
  shift
done
dir=$(dirname "$output")

# What rustc lacks: the dialect's line, the file name and the heap.
as_rust() {
  sed '1{/dialect/d}; s/std::alloc::Heap/std::alloc::System/g' "$1" > "${1%.rt}.rs"
}

case $step in
  interface | codegen-interface | bodies)
    # Later steps get the crate's root from its bodies, as they do from Rattle's.
    realpath "${inputs[0]}" > "$output"
    ;;
  object)
    root=${inputs[0]}
    [[ $root = *.bodies ]] && root=$(cat "$root")
    : > "$output"
    if [ "$name" = serde_json ]; then
      rustc --edition=2024 -O -Awarnings --crate-type=rlib --crate-name=serde_json \
        -o "$dir/libserde_json.rlib" "$root"
    fi
    ;;
  imports)
    # Cargo links this file. Here it is the whole port, as a shared library that is found by its path.
    src=$dir/src
    find "$src" -name '*.rt' | while read -r file; do as_rust "$file"; done
    rustc --edition=2024 -O -Awarnings --crate-type=cdylib --crate-name="$name" \
      --extern serde_json="$dir/libserde_json.rlib" -Clink-arg="-Wl,-soname,$output" \
      -o "$output" "$src/lib.rs"
    ;;
  link) cp "$image" "$output" ;;
  *) echo "unknown step $step" >&2; exit 2 ;;
esac
