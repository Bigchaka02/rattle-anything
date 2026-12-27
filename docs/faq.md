# FAQ

Back to the [README](../README.md).

## Rattle

**What is Rattle?** Anthropic's Rust-like language with contracts and proofs, released in December 2026 as an [unmaintained research preview](https://github.com/anthropics/rattle). You write ports in its Rust dialect, which is close to plain Rust.

**Is my port proved?** No. `diff` and `gate` test it. Rattle links a library that other languages load as unproved, and this tool never runs the prover. You can add contracts to `port.rt` and [prove them with Rattle's own tools](porting-guide.md#contracts).

**Do I need the Rattle compiler?** No. Without `RATTLE_HOME`, rustc compiles the generated copy, `src/port.rs`. `build` warns, and `gate` notes which compiler it tested. [Set up Rattle](install.md#rattle)

**Is it memory safe?** Not for certain. Rattle links such a library without its proofs, and says that even safe code can corrupt memory then. With rustc, a port has Rust's usual guarantees.

**Has this run with the real compiler?** Yes, by hand, at every level up to `O3`. CI has no Rattle compiler, so its tests put rustc in its place. [Status](STATUS.md)

**Which platforms?** The Rattle build runs on x86-64 Linux only, and never for WebAssembly or Android. With rustc, everywhere that rust-anything ran.

**Can a port use crates?** Not with Rattle, which has no package registry. It gets `std` and a small `serde_json` (`Value`, `Map`, `Number`, `json!`). A port that needs a crate still builds with rustc.

**What happens when a port panics?** With rustc, the binding catches it and returns an error. **With Rattle, the process ends**, since Rattle can't unwind. Overflow and bad indices panic too, so check first and return `Err`.

**Why is there Rust in a Rattle tool?** The bindings use napi-rs, PyO3, magnus and JNI crates, which Rattle can't build. The CLI starts processes, which Rattle's `std` can't. Only the port is Rattle.

## Porting

**Does it rewrite my code automatically?** No. It finds what to move, generates the bridge, records the original and checks the port. You or your agent write `port.rt`.

**Does it compare side effects?** For a unit, no: `record`, `diff` and `gate` compare what a call returns, throws and, in most languages, prints. In TypeScript, JavaScript and Python, `gate` lists the direct file, network and process calls it finds, so you can check them. For a whole app, yes: output, exit code, written files and HTTP responses always, and requests, mail and the database [when you ask](whole-apps.md#side-effects-email-webhooks-and-databases).

**What happens when the port returns an error?** `Err("TypeName: message")` raises that type where the language allows it:

| Language | `TypeName` is | Looked up | Otherwise |
| --- | --- | --- | --- |
| Python | a dotted class path | the module is imported (`mypkg.errors.ParseError`) | `ValueError` |
| Ruby | a constant or `::`-separated class path | `Object` down the `::` path (`Errors::ParseError`) | `RuntimeError` |
| JavaScript | a built-in error name | `globalThis` (`TypeError`, `RangeError`, …) | `Error` |
| Go | not a type: the string is the `error` value | — | — |
| Java, Kotlin | a bare or package-qualified class | the JDK packages, then its own | `RuntimeException` |
| C# | a full .NET type name | every loaded assembly (`Acme.Errors.ParseError`, a nested type as `Acme.Parser+ParseException`) | `InvalidOperationException` |
| PHP | a class name with `\` separators | `class_exists`, and it must be a `Throwable` | `RuntimeException` |
| PowerShell | a .NET type name | `-as [type]`, and it must be an `Exception` | `RuntimeException` |
| Swift | a name, kept as text | not looked up: always thrown as `<Crate>Error` (`foo-rs` gives `FooRsError`) with the name as `typeName` and the message as `message` | — |

`diff` compares the error's **type**. It compares the message only with `record --messages`, except in Go, C and Swift, whose errors are text. An argument that the binding itself refuses, such as a lone surrogate in Python, matches any error of the original.

**Will my app's API change?** No. Callers import the same functions.

**Is a native port always faster?** No. Each call crosses a bridge, and V8, the JVM and Go run small functions in nanoseconds. `profile` finds the loop around a function, `--batch` moves the whole loop, and `bench` gives a verdict before you ship. Code that numba, Cython or JAX compiled gains little.

**Will it speed up a tool that runs shell commands?** Usually not. The time goes to starting processes, and a port waits for them too. Keep one shell open, batch the commands or call the API they wrap. Bash isn't a supported language. PowerShell is.

**Will floats match exactly?** Often not. Operation order, fused multiply-add and the math library differ. Record with `--float-tolerance 1e-9`. For a file of raw floats, use `app record --float-file out.f32=f32le`.

**Can it port an APK, a JAR or an .exe?** No. It needs the source.

**Should I port battle-tested C?** Often not. `analyze` marks code that touches hardware registers, memory layout or inline assembly as "keep in C". Parsing, protocols and data handling move well.

**Can it port my Electron or Laravel app?** The logic, yes. `analyze --whole-app` plans it, and the windows of an Electron app stay web pages.

**Won't the port be much bigger than the original?** `gate` fails above 3x the original's lines plus 50.

**Does porting piece by piece lock in the old design?** Only while both run. The recordings check the app's edges, so once `app lift` has dropped the original you can restructure freely.

## Running it

**Does my code leave my machine?** Not through rattle-anything. Cargo downloads crates, and your agent's model provider sees what the agent sends.

**What does it need installed?** Cargo, and the runtime of the language you port. `rattle-anything doctor` lists the rest with a command for each:

| Piece | Needed for |
| --- | --- |
| Ruby 3.0+ (not macOS's 2.6), Java 17+ | the Ruby and Java bridges; magnus and JNI do not build on older ones |
| `kotlinc` | Kotlin units, and `record`/`diff` on a host JVM |
| Android NDK, `adb`, `d8`, `kotlinc` and the three Rust Android targets | `build`/`record`/`diff --profile android` |
| `wasm32-unknown-unknown` and the matching `wasm-bindgen` CLI | `bridge --kind wasm`, and the wasm demo |
| A Node that allows `--cpu-prof` in `NODE_OPTIONS` (22.23 and 24 do, 22.14 does not) | `profile` through `npx` or `npm run` (22.6+ runs everything else, `profile -- node ...` included) |
| PHP 8+ with the FFI extension (`ext-ffi`) | PHP units (record, diff and the generated `php/` wrapper), and the PHP whole-app path |
| The .NET SDK (`dotnet`) | C# units (record, diff and the generated `cs/` wrapper), and the C# whole-app path |
| PowerShell 7.4+ (`pwsh`) | PowerShell units (record, diff and the generated `pwsh` driver) |
| Swift 5.9+ (`swiftc`) | Swift units (record, diff and the generated `swift/` wrapper) |

A missing runtime skips its tests. `RATTLE_ANYTHING_REQUIRE` makes them fail instead.

**A command was stopped for running too long. Which limit is it?** In seconds, above zero:

- `RATTLE_ANYTHING_COMMAND_TIMEOUT` limits each command rattle-anything runs for you: your test
  runner, your build and the quick helper commands. The defaults are 30 minutes for tests and
  builds and 60 seconds for the quick ones. When a command passes the limit it is stopped and the
  error names this variable. A test runner in watch mode never ends, so run it once (for example
  `vitest run`) rather than raising the limit.
- `RATTLE_ANYTHING_CASE_TIMEOUT` limits one recorded case while the original runs, 10 seconds by
  default. An input that makes the original loop or allocate for ever is stopped and left out of
  the recording, and the others carry on; the output lists the inputs it left out.
- `RATTLE_ANYTHING_CASE_MAX_BYTES` limits the line the driver records for one input, before
  `record` adds where the input came from: 64 MiB by default (Python). An input whose result is
  larger, such as a width of `2147483647`, is left out and listed as dropped, so `record` fails
  unless `--allow-dropped` accepts it. The driver ends after such an input, and `record` goes on
  with a new one that runs again only the recorded inputs, as after a timeout.

A third one, `RATTLE_ANYTHING_SEARCH_TIME`, limits how long `record` looks for inputs that reach the
original's rare conditions (TS/JS and Python): 20 seconds by default, 0 turns it off. See
[Inputs and values](inputs.md#inputs-for-conditions-no-input-reached).

```sh
RATTLE_ANYTHING_COMMAND_TIMEOUT=3600 rattle-anything gate        # allow a slow test suite an hour
RATTLE_ANYTHING_CASE_TIMEOUT=60 rattle-anything record           # allow slower cases 60 s each
```

**Something broke.** Open an [issue](https://github.com/Bigchaka02/rattle-anything/issues) with the command, its output and your platform.
