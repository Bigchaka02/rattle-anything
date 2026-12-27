<h1 align="center">Rattle Anything</h1>

<p align="center"><b>Turn code into <a href="https://github.com/anthropics/rattle">Rattle</a>, one piece at a time, and check each piece against the program it replaces.</b></p>

Rattle Anything records what a program does, scaffolds a Rattle port of one unit, replays the same inputs against it and shows where the two differ. It runs locally, with or without a coding agent. No account or telemetry.

[Install](#install) · [Try it](#try-it) · [How it works](#how-it-works) · [Limits](#limits-of-rattle) · [Languages](#languages) · [Commands](#commands) · [Privacy](#security-and-privacy) · [Docs](docs/)

> **Research preview, twice over.** Anthropic publishes Rattle as an unmaintained research preview with no security audit, and says not to deploy it. This tool is a derivative of [rust-anything](https://github.com/erkamyaman/rust-anything) 6.3.0. **The real Rattle compiler has built 15 of the demo ports here,** and the eight that could be compared gave the recorded answer in all 16,775 cases. That was by hand, on one machine: CI has no Rattle compiler. [What has been checked](docs/STATUS.md)

## Install

Needs Cargo with rustfmt and Clippy, and a C linker.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

`doctor` checks your tools. `analyze` ranks what to port first and flags risks, without a model and without changing your code.

**The Rattle compiler is optional.** It targets x86-64 Linux, and you build it from source once. Point `RATTLE_HOME` at it and `build` uses it. Without it, rustc compiles the same port, and `build` and `gate` say so. [Set up Rattle](docs/install.md#rattle)

## Is a port worth it?

Measure one real run first. `worth-it` profiles it and gives the ceiling: how much faster the whole run would be if a function took no time at all.

```sh
rattle-anything worth-it . -- python3 bench.py
```

When even porting all of the project's own code can't reach the target, it says **keep the original**.

## Try it

A TypeScript function checks whether a string contains `@`.

```sh
rattle-anything bridge . src/check.ts --kind napi   # writes rust/check-rs, with stubs in src/port.rt
printf '%s\n' '{"fn":"hasAt","args":["a@b"]}' '{"fn":"hasAt","args":["plain"]}' > inputs.jsonl
rattle-anything record rust/check-rs --count 0 --inputs inputs.jsonl   # saves what the original answers
```

`--kind napi` is what Rattle can build for JavaScript. Without it, portable TypeScript gets WebAssembly, which only rustc compiles. `--count 0` leaves out generated inputs, to keep the example short.

Fill in `rust/check-rs/src/port.rt`:

```rust
#![dialect(Rust)]

pub fn has_at(text: String) -> Result<bool, String> {
    Ok(text.starts_with('@'))
}
```

```sh
rattle-anything build rust/check-rs
rattle-anything diff rust/check-rs
```

That compiles, and it is wrong. `diff` shows the call it fails on:

```text
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
```

With `text.contains('@')`, `diff` and then `gate` pass. [The whole example](docs/examples/first-port.md)

**What a pass means.** `diff` compares the port with the recording. `gate` also checks the build, the tests, shortcuts such as a table of recorded answers, and new inputs where the language supports it. A pass is a test result, not a proof: other inputs may differ.

## How it works

```text
analyze ─ bridge ─ record ─ port src/port.rt ─ build ─ diff ─ gate ─ enable
```

| File in the crate | Who writes it |
| --- | --- |
| `src/port.rt` | You or your agent, in Rattle's Rust dialect. Contracts (`requires`, `ensures`) are allowed. |
| `src/port.rs` | Generated: the same lines with contracts blanked, so rustc, Clippy and `cargo test` can check them. |
| `src/lib.rs` and the wrapper | Generated bindings for the source language. They stay in Rust. |
| `cases.jsonl` | The recording of the original. |

With `RATTLE_HOME` set, `build` compiles `port.rt` with Rattle and joins the machine code to the library that your language loads. Callers don't change. [Details](docs/how-it-works.md)

**Whole apps.** `app record` captures a CLI or server, `app front-door` lets the port answer what it can and sends the rest to the original, and `app lift` drops the original once nothing falls back. The front door is a Rust program, since Rattle's `std` can't start a process. [Guide](docs/whole-apps.md)

## Limits of Rattle

- **Not known to be memory safe.** Rattle links a library that other languages load without its proofs, and [says](https://github.com/anthropics/rattle/blob/main/rattle/README.md) that even safe code can corrupt memory in such a build. Don't give one untrusted input.
- **x86-64 Linux only**, with AVX2. Elsewhere rustc compiles the port, and so it does for WebAssembly, Android, `cargo test` and whole apps.
- **No packages.** A port can use `std`, plus a small built-in `serde_json` with `Value`, `Map`, `Number` and `json!`. A crate from crates.io stops the Rattle build.
- **A panic ends the process.** Rattle has no unwinding, so overflow, a bad index or `unwrap` on `None` takes the host program down. Check first and return `Err`.
- **Contracts aren't checked by this tool.** To prove a port, use Rattle's own prover. [How](docs/porting-guide.md#contracts)
- **Speed isn't given.** [Two TypeScript functions](demo/rattle-work/README.md) got about five times faster. Against rustc, Rattle's `O3` was between a little faster and four times slower on [seven ports](docs/STATUS.md#speed). Run `bench` on yours.

## Languages

TypeScript/JavaScript, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell and Swift, all inherited from rust-anything. [What each one supports](docs/languages.md)

rust-anything was used on real projects such as [Prettier, ESLint and json-server](docs/real-world.md). Those results are upstream's, for Rust ports. None of them has been repeated with Rattle.

## Commands

| Command | What it does |
| --- | --- |
| `go -- <workload>` | Profile a workload and prepare a port. `--agent` runs an agent through it. |
| `worth-it <repo> -- <workload>` | The most a port could gain, and the best function to start with |
| `analyze <repo>` | Ranked plan: units, readiness, risks, dependencies |
| `profile <repo> -- <workload>` | What is hot, and what to port or batch |
| `bridge <repo> <unit>` | A crate for one unit, with stubs in `src/port.rt` |
| `record <crate>` | Save what the original returns, throws and prints |
| `build <crate>` | Compile the port and its bindings |
| `diff <crate>` | Compare the port with the recording |
| `fuzz <crate>` | Try new inputs on both sides |
| `bench <crate>` | Time both sides, with the cost of the call included |
| `gate <crate>` | Every check in one verdict |
| `selftest` | Plant wrong ports and check that each is refused |
| `enable` / `disable <crate>` | Switch callers to the port, or back |
| `report <crate>` | `REPORT.md` and a card for a pull request |
| `app …` | Record, front, replay and lift a whole CLI or server |
| `setup` / `doctor` / `mcp` | Install for agents, check tools, run the MCP server |

`rattle-anything --help` lists the rest.

## Security and privacy

Recording runs the original's real code. Work on a copy, and point a server at a test database. `--sandbox` runs it with no network and a read-only repository.

Nothing leaves your machine except what your own tools fetch: Cargo, package managers, and the RustSec database when `gate` runs `cargo deny` or `cargo audit`. [Privacy](docs/privacy.md)

## License

[MIT](LICENSE-MIT). Rattle Anything is a derivative of [rust-anything](https://github.com/erkamyaman/rust-anything), © [Erkam Yaman](https://github.com/erkamyaman), and isn't affiliated with that project or with Anthropic. Rattle itself is Apache-2.0. Ports and generated code in your repository are yours.
