# rattle-anything: code and project review

For the Claude Code session that built the fork. Reviewed 22 December 2026 at commit `047a376` on `claude/elegant-pasteur-4ex671`.

**What this is.** A read-only review from a separate Claude chat, added here at the repo owner's request. This file is the only thing it changed. The owner hasn't said which findings to fix, so ask before changing code, opening a pull request, merging or publishing.

**How far to trust each finding.** Every one says how it was established:

- **Reproduced**: I ran it and saw it.
- **Read**: from the code or docs only.
- **Rattle's docs**: from `anthropics/rattle` at `3237c14` (17 December 2026).

Line numbers are from `047a376`. You know the history of this code better than I do, so check a finding before acting on it. None of the suggested fixes has been tried.

## Verdict

The checker inherited from rust-anything is solid. The new Rattle layer has real bugs and has never met the real compiler, so the project isn't ready for other people to install.

## The caveat behind every Rattle result

All Rattle-path runs used `tests/fixtures/rattle-by-rustc.sh`, where rustc plays the Rattle compiler. They show bugs in staging, generated code, labels and bindings. They say nothing about what Rattle itself accepts. I didn't build the real compiler: its README asks for four to six hours on 12 cores with 32 GiB of memory.

From reading both sides, I found no mismatch in how the tool calls the compiler. The steps match Rattle's own `bootstrap/steps.sh`, the library order fits its BUILD files, and `-z nodelete`, the `#[global_allocator]` and freeing on the allocating side follow its guide to foreign code.

## Fix first

### 1. Nothing is on `main`

Reproduced (the install), Read (the rest).

- `main` is a one-line README (`70f0c4f`). Everything else is on the `claude/` branch, and there is no pull request.
- `cargo install --git https://github.com/Bigchaka02/rattle-anything` (README.md:16) fails with ``could not find `Cargo.toml` ``.
- The documented GitHub Action (`@main`) and the plugin and skill installs read the same branch.
- `ci.yml` runs on pushes to `main` and on pull requests, so it has never run on this code.

**Fix:** a pull request starts CI, and merging it repairs the install.

### 2. `gate` can name the wrong compiler

Reproduced.

- Take a crate with `src/port.rt` whose `lib.rs` has a plain `pub mod port;` in place of the `cfg(rattle)` switch. With `RATTLE_HOME` set, `build` puts the rustc copy in the library, joins Rattle code that nothing calls, and writes `{"name":"rattle","level":"O3"}` to `engine.json`.
- `gate` then passes with "Rattle compiled this port (O3)".
- With the stand-in, `nm -D --undefined-only` shows 0 `_rattle_` symbols in the `.node`, against 7 with the generated `lib.rs`. That check only works with the stand-in, whose port is a separate shared library.
- SECURITY.md:40 lists this as in scope: a build that says Rattle when rustc compiled the port.
- Freshly bridged crates are fine. It takes a hand edit, or a crate converted by renaming `port.rs` to `port.rt` without `refresh`.

**Where:** `start` in `src/rattle.rs:433` never looks at `lib.rs`.

**Fix:** refuse the build unless `src/lib.rs` has the switch (`is_switch` and `CALLS` are already there), and tell the user to run `refresh`.

### 3. wasm and Android builds skip Rattle without saying so, and the README example is one

Reproduced (wasm), Read (Android).

- `rattle-anything bridge . src/check.ts` (README.md:40) creates a wasm-bindgen crate. `bridge` picks wasm for any TS/JS unit that doesn't reach Node's API (`src/analyze.rs:2003`, `src/bridge.rs:3027`).
- With `RATTLE_HOME` set, a first napi build called the compiler 38 times. The wasm build called it 0 times, wrote no `engine.json` and printed no "rustc compiled the port" warning. It then stopped, because the review machine had no wasm32 target.
- The `Kind::Wasm` arm in `src/harness.rs:2376` never calls `rattle::start` or `finish`, and `src/android.rs` doesn't use the `rattle` module at all.
- This contradicts docs/install.md:41 (every build of a `.rt` port uses Rattle, never a silent rustc build) and README.md:83.
- README.md:13 also doesn't say that the example needs the wasm32 target and `wasm-bindgen`.

**Fix:** add `--kind napi` to the README example, as `docs/examples/first-port.md` already does. Record `rustc` and print the warning for wasm and Android. Correct install.md. Consider napi as the default when `RATTLE_HOME` is set.

### 4. Some ports that rustc builds fail on the Rattle path

Reproduced, each with a rustc build of the same port as the control. All in `src/rattle/exports.rs`.

| The port has | The Rattle path says | Cause |
| --- | --- | --- |
| `use crate::{js, utf16};` | ``unresolved import `crate::utf16` `` | `names` (line 195) searches the text for `crate::utf16` or `crate::{utf16`, so only the first helper in a group is staged. From reading, a group split over several lines misses them all. |
| A public method that returns `Self`, such as `pub fn doubled(&self) -> Self` | ``cannot find value `made` `` | `made` is a parameter only for constructors, which have no receiver (line 409), but line 456 uses it for every `Self` result. |
| A function named after a Rust keyword, such as Go's `Move` or Python's `move` | ``prefix `kw_rs_rattle_r` is unknown`` | `symbol` (line 315) puts `r#move` into the C name. |

**Fix:** collect the helper names from the parsed `use` trees and paths. Give methods with a receiver their own way to return `Self`, or leave out those that aren't marked `Port of`. Strip `r#` in `symbol`. A case for each belongs in `tests/rattle_build.rs`, which covers Node only today.

### 5. `package` verifies one binary and ships another

Reproduced.

- After a Rattle-path build, `package` copied the local binary into `npm/linux-x64-gnu/` and printed "Verified: all 4 recorded cases ran".
- The workflow it wrote runs `cargo build --release` for every platform, linux-x64 included (`src/package.rs:1328`). That compiles the rustc copy.
- Nothing it printed or wrote names a compiler. Only docs/how-it-works.md:46 does.

**Fix:** say in the notes which compiler built the verified binary and that the workflow uses rustc. Better, also run the recorded cases against a rustc build before printing "Verified".

### 6. A safety warning is missing

Rattle's docs, and a search of this repo's docs.

- Rattle's README says that in builds without proofs, "even safe code can corrupt memory". `docs/THREAT_MODEL_DETAILS.md` there lists known ways, and says that joining to foreign code always makes such a build.
- This tool makes only that kind of build, and loads it into the user's Node or Python process.
- README.md:92, docs/faq.md:9 and docs/porting-guide.md:33 say that contracts aren't checked. Nothing says that memory safety isn't guaranteed either.
- One thing helps already: `gate` also compiles the same source with rustc, so rustc's borrow checker sees it. `build` plus `diff` alone doesn't do that.

**Fix:** one plain sentence in the README's limits, SECURITY.md, install.md, the skill and the note that `gate` prints. The README should also say outright that this path has never run with the real compiler. Today it says only that this build is new, and links to docs/STATUS.md, where line 15 has the full answer.

## Smaller

### Reproduced

**7. One panicking input stops all of `diff`.** With rustc, the port gave "63/64 cases match" and named the input. On the Rattle path the same port gave `node failed (signal: 6 (SIGABRT))`, exit code 2 and no per-case result. By its docs, real Rattle ends with SIGILL. The driver had already written the right case number to `.rattle-anything/diff-progress`, so the error could name it (`watched_run`, `src/harness.rs:5822`, and `read_driver_result`, line 5880).

**8. A printed hint loses the port.** `kind_advice` (`src/bridge.rs:2558`) says to copy `src/port.rs` into a second crate and run `refresh`. That crate has its own stub `port.rt`, and the copied file carries a valid checksum, so `sync` takes it for its own old output and overwrites it. The result is stubs in both files, exit code 0 and no message. The hint should say `src/port.rt`. `src/export_gaps.rs:272` gives the same advice.

**9. Other text still sends people to `port.rs`.** An agent that follows it edits a file that the tool then refuses. Found in `src/gate.rs` (171, 192, 230, 238, 6281, 6284), `src/confidence.rs:794`, `src/mcp.rs` (1286, 1294, 1297, 1406, 1648), `docs/tools.md` (40, 49, 56) and `docs/examples.md:36`.

**10. `port.rs` can come out wrong after a raw byte string that ends in a backslash**, such as `br"C:\"`. A later `requires { .. }` stays in the copy, which gives a confusing rustc error. Or text like `"ghost { keep me }"` in a later string is blanked, with no error. The scan jumps over the whole name `br` (`src/rattle/source.rs:41`), so the check for `b` before `r` on line 142 is never reached. A `}` inside a string in a contract also ends the contract early (line 184).

**11. Failed library builds leave folders behind.** Each failure leaves `library/<key>-<level>.<pid>` in the user's cache (`src/rattle.rs:314`), and `rattle-anything clean` covers only the `target` folder beside it. With the real standard library these could be large. From reading: if the rename on line 359 fails and the target doesn't exist, the error is dropped and the next step fails with a less clear one.

**12. `async` functions can't cross.** The error is clear (`exports.rs:489`), but the README, porting guide, FAQ and skill don't mention the limit.

**13. Inherited from upstream:** a TypeScript function named `move` that takes an object fails with plain rustc too. `src/codegen_tswire.rs:663` writes `static S_R#MOVE_0`. The line is the same in the import, so it is worth reporting to rust-anything.

### Read

**14. CI went from 10 required jobs to 1.** Gone are Windows, macOS, PowerShell, the Linux sandbox, the minimum Rust version, `js-compat`, actionlint and the demo gates. The README still lists 11 languages, and inherited rows in docs/STATUS.md describe CI jobs that don't exist here.

**15. Leftovers point at upstream, or at names the owner may not hold.** Whoever registers such a name gets the people who follow the text.

- All 27 `docs/README_*.md` files install `rust-anything`.
- `server.json` offers an npm package `rattle-anything` 6.3.0. docs/install.md says there is none.
- `npm/rattle-anything/bin/rattle-anything.js` prints `cargo install rattle-anything`.
- `scripts/skillunit/sync-copies.mjs:12` would write that same command back into `directory/skills/rattle-anything/SKILL.md`, which now has the Git URL.
- `release.yml:107` pushes to `erkamyaman/homebrew-tap`. It runs only by hand.
- `website/` is 1,056 of the 4,145 tracked files, and STATUS.md says that most of it still describes rust-anything.

**16. A comment is wrong.** `src/rattle.rs:54` says that a crate with only `port.rs` builds the same way. `start` uses Rattle only if there is a `port.rt`.

### Read, and not testable with the stand-in

**17. Hostile JSON keys could be slow.** The `serde_json` stand-in indexes objects with `HashMap::new()` (`src/rattle/json.rs.in:121`). Rattle's dialect notes say that such a map has a fixed seed, so chosen keys can make it quadratic, and that a program taking such keys should ask for `RandomState`.

**18. Byte buffers cross one byte at a time** (`src/rattle/wire.rs.in:45` and 148). That may dominate short calls with large buffers. Measure it before changing anything.

**19. `src/verifier.rs` says that another compiler makes a receipt stale**, but its id leaves out `RATTLE_HOME`, `RATTLE` and `RATTLE_OPT`. I found no wrong result from this, since receipts also hash the built library.

## Solid, so leave it alone

- `gate` caught a real bug in my own test port: held-out inputs with negative indexes, which the recorded cases had missed.
- An edited `port.rs` is refused with a clear message.
- From reading, a wrong `RATTLE_HOME` is an error and never a silent rustc build for napi, Python and C-ABI crates.
- `docs/pitfalls.md` and `docs/STATUS.md` are unusually honest.
- `LICENSE-MIT` is unchanged since the import, and the README credits upstream.

## What I ran

Rust 1.97.0 and Node 22.24.0 on x86-64 Linux, in a throwaway copy.

| Check | Result |
| --- | --- |
| `cargo build --locked` | Passes |
| `cargo fmt --check` | Clean |
| `cargo clippy --locked --all-targets -- -D warnings` | Clean |
| `cargo test --locked --lib` | 3,582 passed, 3 ignored |
| `rattle_build`, `rattle_wire` | 5 passed |
| `plugin`, `cli_help`, `go_contract`, `personal_data`, `canary` | 42 passed |
| `scripts/check-secrets.sh --all` | Passes |

Bridged crates built through the Rattle path for Node, C, Go, Java, PHP, Ruby and Python. Only the Node ones were also run, compared and gated. The others were builds of the generated stubs.

## Not checked

- Anything with the real Rattle compiler, speed included.
- The rest of the integration tests.
- A complete wasm or Android build.
- Kotlin, C#, PowerShell and Swift on the Rattle path.
- GitHub's own list of pull requests and CI runs. I saw only the Git refs: two branches and no pull request.
- Upstream code that the fork didn't change, except where a finding led there.

## Suggested order

1. Findings 2 and 4: contained in `src/rattle/`, with a test each in `tests/rattle_build.rs`.
2. Findings 3, 5 and 6: warnings and docs.
3. Findings 8 and 9: wrong instructions.
4. Finding 1: the pull request, so that CI runs on all of it.
5. One run with the real compiler before saying that the Rattle path works.

## Script that reproduces findings 2, 4, 7 and 8

Save it as a file and run it with `bash` from the root of the repo, after `cargo build`. It works in a new temp folder and leaves the checkout alone.

```bash
#!/bin/bash
# Reproduces findings 2, 4, 7 and 8. Run from the root of a rattle-anything checkout after
# `cargo build`, on x86-64 Linux with Node. It works in a new temp folder and leaves the checkout alone.
export PATH="$PWD/target/debug:$PATH"
STANDIN="$PWD/tests/fixtures/rattle-by-rustc.sh"
T=$(mktemp -d)
export XDG_CACHE_HOME="$T/cache"
for c in core os access global alloc heap std; do
  mkdir -p "$T/rattle/library/$c/src"
  : > "$T/rattle/library/$c/src/lib.rt"
  echo 'deps = []' > "$T/rattle/library/$c/BUILD.bazel"
done
with_rattle() { RATTLE_HOME="$T/rattle" RATTLE="$STANDIN" rattle-anything "$@"; }
say() { grep -E "^error|cases match|compiled this port|^Built|panicked at" | head -3 | sed 's/^/   /'; }

mkdir -p "$T/app/src" && cd "$T/app" || exit 1
echo '{"name":"t","type":"module"}' > package.json
cat > src/a.ts <<'TS'
export class Counter {
  private n = 0
  constructor(start: number) { this.n = start }
  add(by: number): number { this.n += by; return this.n }
}
export function tail(text: string, from: number): string { return text.slice(from) }
export function label(n: number): string { return 'n' + n }
export function pick(xs: number[], i: number): number { return xs[i] ?? -1 }
TS
rattle-anything bridge . src/a.ts --kind napi > /dev/null

# port IMPORTS EXTRA_METHOD
port() {
  cat > rust/a-rs/src/port.rt <<RT
#![dialect(Rust)]

$1

pub fn tail(text: String, from: f64) -> Result<String, String> {
    let units = utf16::units(&text);
    Ok(utf16::slice(&units, (from as usize).min(units.len()), units.len()))
}

pub fn label(n: f64) -> Result<String, String> {
    Ok(format!("n{}", js::number_to_string(n)))
}

pub fn pick(xs: Vec<f64>, i: f64) -> Result<f64, String> {
    Ok(xs[i as usize])
}

pub struct Counter {
    n: f64,
}

impl Counter {
    pub fn new(start: f64) -> Result<Self, String> {
        Ok(Self { n: start })
    }

    pub fn add(&mut self, by: f64) -> Result<f64, String> {
        self.n += by;
        Ok(self.n)
    }
$2
}
RT
}
separate=$'use crate::js;\nuse crate::utf16;'
doubled=$'\n    pub fn doubled(&self) -> Self {\n        Self { n: self.n * 2.0 }\n    }'

echo "4, control: separate imports, Rattle path"
port "$separate" ""; with_rattle build rust/a-rs 2>&1 | say
echo "4: use crate::{js, utf16}, Rattle path, then rustc"
port 'use crate::{js, utf16};' ""; with_rattle build rust/a-rs 2>&1 | say; rattle-anything build rust/a-rs 2>&1 | say
echo "4: a public method that returns Self, Rattle path, then rustc"
port "$separate" "$doubled"; with_rattle build rust/a-rs 2>&1 | say; rattle-anything build rust/a-rs 2>&1 | say

port "$separate" ""
echo '{"fn":"pick","args":[[1,2],0]}
{"fn":"pick","args":[[1,2],9]}
{"fn":"tail","args":["abc",1]}' > inputs.jsonl
rattle-anything record rust/a-rs --count 0 --inputs inputs.jsonl > /dev/null 2>&1
echo "7: one input panics. diff with rustc, then on the Rattle path"
rattle-anything build rust/a-rs > /dev/null 2>&1; rattle-anything diff rust/a-rs 2>&1 | say
with_rattle build rust/a-rs > /dev/null 2>&1; with_rattle diff rust/a-rs 2>&1 | say
echo "   last case started: $(tail -1 rust/a-rs/.rattle-anything/diff-progress) (counted from 0)"

echo "2: calls into Rattle's code, and the label, with the generated lib.rs"
label() { echo "   $(nm -D --undefined-only rust/a-rs/a_rs.node | grep -c _rattle_) calls, engine.json: $(tr -d '\n ' < rust/a-rs/.rattle-anything/engine.json)"; }
label
echo "2: the same with a plain 'pub mod port;' in lib.rs"
python3 - <<'PY'
import re
path = "rust/a-rs/src/lib.rs"
text = open(path).read()
plain = re.sub(r"#\[cfg\(not\(rattle\)\)\]\n#\[rustfmt::skip\]\npub mod port;\n#\[cfg\(rattle\)\]\npub mod port \{\n.*?\n\}\n", "pub mod port;\n", text, flags=re.S)
assert plain != text
open(path, "w").write(plain)
PY
with_rattle build rust/a-rs > /dev/null 2>&1; label

echo "8: follow the printed hint: a second crate, copy src/port.rs in, refresh"
rattle-anything bridge . src/a.ts --kind napi --name b-rs > /dev/null
cp rust/a-rs/src/port.rs rust/b-rs/src/port.rs
echo "   stubs in the copied port.rs before: $(grep -c 'unimplemented!(' rust/b-rs/src/port.rs)"
rattle-anything refresh rust/b-rs > /dev/null; echo "   refresh exit code: $?"
echo "   stubs in port.rs after:             $(grep -c 'unimplemented!(' rust/b-rs/src/port.rs)"
```

What it printed here, with the temp folder shortened:

```text
4, control: separate imports, Rattle path
   Built $T/app/rust/a-rs/a_rs.node
4: use crate::{js, utf16}, Rattle path, then rustc
   error: rattle imports failed (exit status: 1):
   error[E0432]: unresolved import `crate::utf16`
   error: aborting due to 1 previous error
   Built $T/app/rust/a-rs/a_rs.node
4: a public method that returns Self, Rattle path, then rustc
   error: rattle imports failed (exit status: 1):
   error[E0425]: cannot find value `made` in this scope
   error: aborting due to 1 previous error
   Built $T/app/rust/a-rs/a_rs.node
7: one input panics. diff with rustc, then on the Rattle path
   63/64 cases match
   error: node failed (signal: 6 (SIGABRT)):
   thread '<unnamed>' (3270) panicked at $T/cache/rattle-anything/target/rattle/a_rs/src/port.rs:15:10:
   last case started: 21 (counted from 0)
2: calls into Rattle's code, and the label, with the generated lib.rs
   7 calls, engine.json: {"name":"rattle","level":"O3"}
2: the same with a plain 'pub mod port;' in lib.rs
   0 calls, engine.json: {"name":"rattle","level":"O3"}
8: follow the printed hint: a second crate, copy src/port.rs in, refresh
   stubs in the copied port.rs before: 0
   refresh exit code: 0
   stubs in port.rs after:             5
```
