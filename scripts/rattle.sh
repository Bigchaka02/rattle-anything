#!/usr/bin/env bash
set -euo pipefail

die() { echo "error: $*" >&2; exit 1; }
usage() {
  cat >&2 <<'EOF'
Rattle without its full bootstrap, which takes a 12-core machine four to six hours.

  scripts/rattle.sh stage1          builds the first stage, a compiler with no optimizer or prover.
                                    It runs on x86-64 and ARM Linux. What it makes is for x86-64.
  scripts/rattle.sh stage2          builds the whole compiler with it, optimizer included, as
                                    build/rattle. It needs x86-64 with AVX2, and make.
  scripts/rattle.sh check CRATE     shows what Rattle's reference front end says about a port
  scripts/rattle.sh check FILE.rs   the same for a file of Rust that uses only std

RATTLE_HOME is the `rattle/` folder of a checkout. JOBS is how many jobs run at once, each with up
to 4 GiB. Each command goes on from where the last run stopped. See docs/rattle-compiler.md.
EOF
  exit 2
}

here=$(cd "$(dirname "$0")/.." && pwd)
command=${1:-}
case $command in stage1 | stage2 | check) shift ;; *) usage ;; esac
[ "$(uname -s)" = Linux ] || die "this needs Linux: on a Mac, run it in a container (docs/rattle-compiler.md)"
: "${RATTLE_HOME:?name the rattle/ folder of a checkout of https://github.com/anthropics/rattle}"
home=$(realpath "$RATTLE_HOME")
[ -f "$home/reference/stage0/stage0.sh" ] || die "$home has no reference/stage0"
free=$(awk '/^MemAvailable/ { print int($2 / 4.3e6) }' /proc/meminfo)
fit=$((free < 1 ? 1 : free < $(nproc) ? free : $(nproc)))
export JOBS=${JOBS:-$fit}
export SOURCE_BYTES=${SOURCE_BYTES:-64000} BATCH=${BATCH:-1200}

ensure_antt() {
  [ ! -x "$home/build/cargo/release/antt" ] || return 0
  command -v rustup > /dev/null || die "install rustup first: https://rustup.rs"
  echo "Building AnTT" >&2
  if [ "$(uname -m)" = x86_64 ]; then
    (cd "$home/../antt" && rustup target add x86_64-unknown-linux-musl)
    (cd "$home" && source bootstrap/steps.sh && build_antt)
  else
    command -v cc > /dev/null || die "install a C compiler first, such as gcc"
    (cd "$home/../antt" && CARGO_TARGET_DIR=$home/build/cargo-host cargo build --release --locked --package antt)
    install -D "$home/build/cargo-host/release/antt" "$home/build/cargo/release/antt"
  fi
}

stage1() {
  ensure_antt
  cd "$home"
  source bootstrap/steps.sh
  export ANTT_CACHE_DIR=$home/build/stage1/antt-cache
  mkdir -p build/stage1
  generate_sources
  bootstrap/mounts/generate.sh
  echo "Building the first stage with $JOBS jobs. If it stops, run this again." >&2
  compile_with_antt build/stage1/bootstrap
  sha256sum build/stage1/bootstrap
}

crate_step() {
  local out=build/stage2 it below args=()
  it=$out/$(name "$2")
  for below in $(dependencies "$2"); do
    below=$out/$(name "$below")
    args+=(--interface "$below.interface" --codegen-interface "$below.rtc")
  done
  case $1 in object) args+=(--baseline) ;; interface) args+=(--codegen-output "$it.rtc") ;; esac
  build/stage1/bootstrap "$1" --library-crates core,os,access,heap,global,alloc,std --crate-name "$(name "$2")" \
    --output "$it.$1.part" "${args[@]}" "$(root "$2")"
  mv "$it.$1.part" "$it.$1"
}

stage2() {
  local crate below needs all=() out=build/stage2
  [ -x "$home/build/stage1/bootstrap" ] || die "$home has no build/stage1/bootstrap: run \`$0 stage1\` first"
  grep -qw avx2 /proc/cpuinfo && [ "$(uname -m)" = x86_64 ] || die "the first stage runs on x86-64 with AVX2 only"
  command -v make > /dev/null || die "install make first"
  ensure_antt
  cd "$home"
  source bootstrap/steps.sh
  export ANTT_CACHE_DIR=$home/build/stage1/antt-cache
  mkdir -p "$out"
  generate_sources
  for crate in $(crates compiler/cli/rattle); do
    needs=
    for below in $(dependencies "$crate"); do needs+=" $out/$(name "$below").interface"; done
    for step in interface object; do
      all+=("$out/$(name "$crate").$step")
      printf '%s:%s\n\t@echo "  %s"; set -euo pipefail; crate_step %s %s\n' \
        "$out/$(name "$crate").$step" "$needs" "$step $(name "$crate")" "$step" "$crate"
    done
  done > "$out/makefile"
  export -f crate_step name root dependencies
  echo "Building the compiler's ${#all[@]} files with $JOBS jobs. If it stops, run this again." >&2
  make -j "$JOBS" -f "$out/makefile" SHELL="$BASH" "${all[@]}"
  crate_step shims compiler/antt
  step build/stage1/bootstrap "$out" rattle imports "$out"/*.object
  echo "Linking it with AnTT, which Cargo optimizes: about 15 minutes" >&2
  build_image
  link build/stage1/bootstrap "$out" rattle --image "$image"
  install "$out/rattle" build/rattle
  sha256sum build/rattle
}

staged() {
  local target
  if [ -f "$2" ]; then
    mkdir -p "$1"
    { echo '#![dialect(Rust)]'; sed '/^#\[cfg(test)\]/,$d' "$2"; } > "$1/lib.rt"
    return
  fi
  [ -f "$2/src/port.rt" ] || die "$2 has no src/port.rt"
  target=$(mktemp -d)
  mkdir -p "$target/home" "$target/cache"
  ln -s "$home/library" "$target/home/library"
  RATTLE_HOME=$target/home RATTLE=$here/tests/fixtures/rattle-by-rustc.sh XDG_CACHE_HOME=$target/cache \
    CARGO_TARGET_DIR=$target "${RATTLE_ANYTHING:-rattle-anything}" build "$2" > "$target/log" 2>&1 || { cat "$target/log" >&2; exit 1; }
  mkdir -p "$1"
  cp -r "$target"/rattle/*/src/. "$1"
  rm -rf "$target"
  find "$1" -type f -name '*.rt' -exec sh -c 'for it; do rm -f "${it%.rt}.rs"; done' _ {} +
  find "$1" -type f -name '*.rs' -exec sh -c 'for it; do { echo "#![dialect(Rust)]"; sed "/^#\[cfg(test)\]/,\$d" "$it"; } > "${it%.rs}.rt"; rm "$it"; done' _ {} +
  sed -i 's/^#\[unsafe(no_mangle)\]$//; s/^pub extern "C" fn/pub fn/; s/^pub trait Wire: Sized {/pub trait Wire {/' "$1"/{lib,wire}.rt
  find "$1" -type f -name '*.rt' -exec sed -Ei 's/^( *)#!?\[(clippy|diagnostic)::.*\]$/\1/; s/^( *)#!?\[[a-z_]+::skip\]$/\1/' {} +
}

check() {
  local cache=${XDG_CACHE_HOME:-$HOME/.cache}/rattle-anything/reference work name library=(core os access global alloc heap std)
  work=$cache/$(git -C "$home" rev-parse --short=12 HEAD)
  ensure_antt
  mkdir -p "$work/src" "$work/in/serde_json"
  exec 9> "$work/lock"
  flock 9
  rm -rf "$work/in/port"
  staged "$work/in/port" "$1"
  { echo '#![dialect(Rust)]'; sed '/^\/\/ Not for `str`/,/^static NULL/{/^static NULL/!d}' "$here/src/rattle/json.rs.in"; } > "$work/in/serde_json/lib.rt"

  for name in "${library[@]}"; do
    echo "$name $home/library/$name/src/lib.rt $(
      [ "$name" = core ] || echo core
      sed -En 's|^ *(deps = \[)?"//library/([a-z]*)".*|\2|p' "$home/library/$name/BUILD.bazel" | grep -v '^core$' | xargs
    )" | xargs
  done > "$work/library"
  export WORK=$work ANTT_CACHE_DIR=$work/antt-cache PATH=$home/build/cargo/release:$PATH
  sed "s|^here=.* manifest=|here=$home/reference/stage0 manifest=|; /^# search LOW HIGH/i exit 0" "$home/reference/stage0/stage0.sh" > "$work/front.sh"
  grep -q '^exit 0$' "$work/front.sh" || die "Rattle's stage0.sh has changed: read it, and correct $0"
  if [ ! -f "$work/done" ]; then
    echo "Translating Rattle's library, once for this checkout: an hour or two" >&2
    bash "$work/front.sh" --unproved "$work/library" "$work/none" > "$work/log" 2>&1 || { tail -5 "$work/log" >&2; exit 1; }
    touch "$work/done"
  fi

  find "$work" -maxdepth 1 -type f -newer "$work/done" ! -name lock ! -name front.sh ! -name library -delete
  find "$work/src" -type f -newer "$work/done" -delete
  rm -rf "$work/pieces" "$work/Ends" # The ends of the batches, which count every crate.
  (cd "$work/src" && ls | sed -n '/^Lib\.antt$/d; s/^\(.*\)\.antt$/pub mod \1/p') > "$work/lib" && mv "$work/lib" "$work/src/Lib.antt"
  { cat "$work/library"; echo "serde_json $work/in/serde_json/lib.rt core std"; echo "port $work/in/port/lib.rt core std serde_json"; } > "$work/crates"
  echo "Reading the port with Rattle's reference: a few minutes" >&2
  bash "$work/front.sh" --unproved "$work/crates" "$work/none" > "$work/log" 2>&1 || { grep -E 'error|failures' "$work/log" >&2 || tail -5 "$work/log" >&2; exit 1; }

  if grep '^skipped [0-9]* port::' "$work/log" | sed 's/^skipped [0-9]* port:://'; then
    echo "The reference refuses these. It also refuses some code that the compiler takes: docs/rattle-compiler.md lists it." >&2
    return 1
  fi
  echo "The reference takes every function of $1."
}

if [ "$command" != check ]; then
  [ $# = 0 ] || usage
  "$command"
else
  [ $# = 1 ] || usage
  check "$(realpath "$1")"
fi
