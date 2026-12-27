# Findings of two reviews, and what was done

Two read-only reviews looked at commit `047a376` on 22 December 2026: [one that the owner added](rattle-anything-review.md), with findings O1 to O19 here, and [one that this fork's own session ran](rattle-layer-review.md), with findings R1 to R38. Each finding was checked against the code before anything changed. A test covers each code fix unless its row says otherwise.

**What neither review could do** is run the real Rattle compiler. Everything below was tried with rustc in its place, and [part of it](STATUS.md) with Rattle's reference implementation.

## Fixed in the code

| Finding | Now |
| --- | --- |
| `gate` could say Rattle when the bindings called the Rust copy (O2) | `build` refuses a `lib.rs` without the switch, and says to run `refresh` |
| A port could pass `gate` by running the original: a renamed build script, or `.cargo/config.toml`, turned `cfg(rattle)` on (R2) | `gate` reads the build script that `Cargo.toml` names, and every cargo configuration above the crate. Python units build in a scratch folder, as the others did. `selftest` plants such a port |
| Code inside `spec { }` in a macro's input was missing from the copy that `gate` reads, but Rattle would run it (R4) | A macro's input stays as it is |
| WebAssembly and Android builds skipped Rattle silently (O3, R1, R7) | Both warn, and `gate` notes it for WebAssembly. With `RATTLE_HOME` set, `bridge` picks napi. The warnings have no test, since the build needs their toolchains |
| `use crate::{js, utf16};`, methods that return `Self`, and functions named after a keyword failed (O4, R12, R13) | They build |
| Parameters named `args`, `result` or `reply` clashed with the generated calls (R9) | The generated names start with `rattle_` |
| `RegExp` parameters and `Option<&mut T>` stopped a Rattle build (R11) | They cross |
| A function that can't cross gave an unclear compiler error (R11) | `build` names it and the reason. `bridge` does too when `RATTLE_HOME` is set |
| One panicking input stopped `diff` without a name (O7) | `diff` names the case. It still stops there, because the process is gone |
| Printed advice lost the port or sent people to `port.rs` (O8, O9, R14, R15) | It says `port.rt` |
| Raw byte strings, and `}` in a contract's string, garbled the copy (O10) | Both are read as Rust reads them |
| Failed library builds left folders, and a failed rename was dropped (O11, R31) | Folders go, and the error is shown. No test |
| An edit in Rattle's library kept the old objects (R31) | The cache key covers the library's files. No test |
| `static S_R#MOVE_0` (O13), inherited | Fixed here. Upstream hasn't been told |
| Chosen JSON keys could make an object slow (O17, R18) | The stand-in compares up to 16 keys one by one, then uses random hash keys |
| Byte buffers crossed one byte at a time (O18) | They are copied at once. Not timed |
| The verifier's id left out Rattle's variables (O19) | They are in. No test |
| rustc wrapped on overflow where Rattle stops (R8) | New crates set `overflow-checks`, so a rustc build stops too |
| A Rattle build left a broken `lib<name>.a` for C (R5) | The file is removed, and `bridge` says to link the shared library. No test |
| 36 of 48 common `serde_json` idioms didn't compile with the stand-in (R10) | The usual ones do, such as `value == "x"`, `value.get(0)` and `values_mut`. The same test runs on the crate and on the stand-in. The first version used `PartialEq<str>`, which Rattle refuses: its reference implementation found that, and a unit test now looks for it |
| `equiv --reference` and `mutate --variant` couldn't read a `.rt` file (R16) | They can. No test |
| `package` checked Rattle's binary and shipped rustc's (O5, R7) | It still does, and says so. A runner has no Rattle compiler |

## Fixed in the text

- **Memory safety** (O6): README, install guide, SECURITY.md, FAQ, the skill and `gate`'s note say that a Rattle build isn't known to be memory safe. The README also said that the real compiler had never run this. [It has since](STATUS.md).
- **Limits** (O12, R6, R17, R19, R27, R29): `async` functions, borrowed parameters, batches, crates that only rustc can use, `fork`, signal handlers, stripping and the 256 MiB that Rattle reserves are documented. `build` and `doctor` check for AVX2.
- **README example** (O3, R3): it now asks for napi and prints what the page shows.
- **Upstream's names** (O15, R22 to R24, R33, R35, R36): `server.json`, the npm launcher, the skill copies, the release files, plugin owners and the privacy page name this repository. The release and website workflows run only by hand.
- **Translations** (O15, R21): the 27 files sold rust-anything. Each is now a short README of this tool. They are machine translations.
- **Status** (O14, R34, R37): it says that CI here is one job, and which rows describe upstream's.
- **Website** (R20, R38): the install page included sections that no longer exist, which broke the build. Two pages offered a "Rattle Anything Pro" that doesn't exist, which is gone. The whole site hasn't been built here.
- The wrong comment in `src/rattle.rs` (O16), and two links.

## Not done

| Finding | Why |
| --- | --- |
| Nothing is on `main`, so installs from GitHub fail and CI never ran (O1) | **The owner decides** whether to open and merge a pull request |
| CI has one job instead of ten (O14, R25) | It is the owner's to choose. GitHub's standard runners are free for a public repository |
| The website still describes rust-anything, and many pages offer its paid "Pro" | It is a rewrite of its own, and nothing publishes it |
| Only the README, FAQ, install guide and translations are much shorter than upstream's (R26) | Shortening 320,000 lines of working code risks more than it gains |
| A batch crosses to Rattle once per item (100,000 strings took 4 to 5 times as long) (R6) | A port can define its own index, which crosses once. [How](porting-guide.md#write-rattle) |
| Every call to Rattle copies its arguments and result: small calls took 1.5 to 1.9 times as long (R6) | It is the price of the join. `bench` includes it |
| Lists of 1,000 objects took about 2.6 times as long as in a rustc build, which itself took over 20 times as long as JavaScript (R6) | Measured before the stand-in changed. Objects are a poor fit for a port either way |
| Whole apps, `cargo test`, `equiv` and `mutate` always use rustc | Rattle can't build the crates they need |
| `serde_json::from_str` and `from_value` | The stand-in has no parser |
| `value == *"x"` | `str` isn't a type in Rattle. Write `value == "x"` |
| Contracts written as a `pub ghost` field, or `total_if` on a signature's line (R29) | They stay in the copy, so rustc reports them |
| Parameters named `requires`, `ensures`, `ghost` or `gen` (R28) | Reserved words: rename them in `port.rt` |
| `cfg(debug_assertions)` is on for a `.rs` file that Rattle compiles, and off in a rustc release build (R32) | Write `.rt` files |
| A ported class counts as safe to share between threads, which only the Rust copy checks | `gate` compiles the copy, so run it |
| The first build after switching compilers runs twice (R30) | It costs time only |
