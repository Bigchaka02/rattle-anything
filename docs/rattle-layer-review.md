# Review of rattle-anything at commit 047a376

This describes the code before the fixes. [What was done about each finding](review-findings.md)

A read-only review of everything after `ba4e083`, the unchanged import of rust-anything 6.3.0. Rattle's own repository (commit 3237c14) was the authority on what Rattle accepts and does. Nothing was fixed.

Each finding says how it was confirmed:

- **Ran**: I reproduced it with the command-line tool from this commit.
- **Ran with the stand-in**: the same, with `tests/fixtures/rattle-by-rustc.sh` answering as the Rattle compiler. It compiles with rustc, so it shows what the code around the compiler does, and not what Rattle itself would accept.
- **Read**: I found it in the code or the documentation and didn't run it.

## Verdict

**It isn't ready for its purpose, which is to turn code into Rattle and make it faster.** It is a working tool for porting functions to Rust and checking the result, with a careful route to Rattle beside it that nobody has yet used with the real compiler. `docs/STATUS.md` says that openly, and says that speed isn't measured.

The part that works, works well. The example in `docs/examples/first-port.md` runs exactly as printed, from `bridge --kind napi` to a passing `gate`. Apart from the new name, the folder structure matches upstream, and so does the MIT license.

What matters most:

1. **Most ways of building never reach Rattle.** Portable TypeScript, the first case that a new user tries, becomes a WebAssembly crate that rustc compiles without a word, even with `RATTLE_HOME` set (R1). The README's own example fails for the same reason (R3). Android builds, whole apps and published packages are rustc's too (R7).
2. **`gate` can be passed by a wrong port in two new ways.** One redirects the build (R2). The other hides code from the checks, which read the Rust copy and not the port (R4). Both take intent, but refusing such ports is what `gate` is for, and an agent may be the author.
3. **The extra crossing costs time, and no gain is shown.** With the same compiler on both sides, small calls take 1.5 to 2.4 times as long through the Rattle route, and a batch of strings about 4 to 5 times as long (R6).
4. **A port can pass every check with rustc and then not build, or crash the host, with Rattle.** The causes are integer overflow (R8), names (R9, R12, R13), missing parts of `serde_json` (R10), types that can't cross (R11) and the C static library (R5).

**Do first:** build the real compiler once and take one port through `build`, `diff`, `gate` and `bench`. Everything about Rattle here rests on reading its source. Then fix R1 to R5.

## Findings at a glance

| Id | Severity | Confirmed | In one line |
| --- | --- | --- | --- |
| R1 | critical | ran | Portable TypeScript defaults to WebAssembly, which Rattle never compiles, and nothing says so |
| R2 | high | ran | A wrong port passes `gate` by redirecting the build to another file |
| R3 | high | ran | The README's "Try it" fails when followed |
| R4 | high | ran with the stand-in | `gate` checks the Rust copy, and the copy can leave code out |
| R5 | high | ran with the stand-in | The C static library can't be linked after a Rattle build |
| R6 | high | ran with the stand-in | Every call crosses twice, and a batch crosses once per item |
| R7 | medium | read | Android, whole apps and packages are compiled by rustc whatever `RATTLE_HOME` says |
| R8 | medium | half ran, half read | Integer overflow passes `gate` with rustc and ends the process with Rattle |
| R9 | medium | ran with the stand-in | Parameters named `args`, `result` or `reply` collide with generated code |
| R10 | medium | ran | 36 of 48 common `serde_json` idioms don't compile in a Rattle build |
| R11 | medium | ran with the stand-in | `bridge` writes stubs that a Rattle build then refuses |
| R12 | medium | ran with the stand-in | `use crate::{js, utf16};` breaks a Rattle build |
| R13 | medium | ran with the stand-in | Functions named `match`, `move` or `type` break a Rattle build |
| R14 | medium | ran | The printed way to serve a second binding replaces the port with stubs |
| R15 | medium | read, two cases ran | Messages and agent instructions say to edit `port.rs`, which the tool then refuses |
| R16 | medium | ran | `equiv --reference` can't read a `.rt` file |
| R17 | medium | read | What a Rattle library demands of its host process isn't documented |
| R18 | medium | read | Rattle's hash maps have a fixed seed, and the glue fills them with the caller's keys |
| R19 | medium | read | The skill's language notes recommend packages that Rattle can't build |
| R20 | medium | ran | The website no longer builds |
| R21 | medium | read | 27 translated READMEs still present and install the other project |
| R22 | medium | read | Metadata names upstream's author as this plugin's owner and developer |
| R23 | medium | read | Release scripts publish to, and download from, upstream's repositories |
| R24 | medium | one part ran | Some files install by a package name that this project doesn't own |
| R25 | medium | read | CI covers one system and two toolchains, and the tool still offers eleven languages |
| R26 | medium | measured | Only the README, the FAQ and the install page became clearly more concise |
| R27 | low | ran | `&str` and `&[T]` parameters don't build, and the guide says they do |
| R28 | low | ran | `bridge` writes stubs with names that a `.rt` file can't use |
| R29 | low | ran | Some legal contract forms aren't blanked, so the Rust copy doesn't parse |
| R30 | low | ran | Switching between compilers runs the whole build twice |
| R31 | low | read | The cache of Rattle's library misses source changes, and failed builds leave folders |
| R32 | low | read | Debug assertions differ between the two builds |
| R33 | low | read | Generated files still describe a Rust tool |
| R34 | low | ran | `docs/STATUS.md` implies that the website's English docs describe Rattle |
| R35 | low | read | The privacy page sends questions to upstream's issue tracker |
| R36 | low | ran | The three-rs example installs a revision that this repository doesn't have |
| R37 | low | read | `docs/install.md` describes a Windows CI job that no longer exists |
| R38 | low | read | The rename made a few sentences and links false |

## Critical

### R1. Portable TypeScript defaults to WebAssembly, which Rattle never compiles, and nothing says so

- **Where:** `src/bridge.rs:3028` makes a WebAssembly crate of any unit that needs no Node API. That branch of the build, `src/harness.rs:2378-2427`, never calls `rattle::start` or `rattle::finish`. `go` and the MCP tools use the same default (`src/go.rs:536`).
- **What goes wrong:** Someone sets `RATTLE_HOME`, bridges an ordinary TypeScript file and builds it. rustc compiles the port. There is no warning and no `.rattle-anything/engine.json`, so `gate` has no note either. They ship Rust and believe that it is Rattle.
- **Evidence:** I ran `bridge . src/check.ts` and `build` with `RATTLE_HOME` set. This machine lacks the WebAssembly toolchain, so a stub answered for it. `build` exits 0 and doesn't mention the compiler, even with `RATTLE=/nonexistent`. `docs/install.md:41` promises that "every build of a `.rt` port uses Rattle, and a wrong path is an error, never a silent rustc build". Decision RT4 and `skills/rattle-anything/SKILL.md:248` say the same.
- **Fix:** With `RATTLE_HOME` set, default to napi for portable units, and refuse a WebAssembly build or warn as `build` does elsewhere. Write `rustc` into `engine.json` for these crates. Say in the README, `docs/install.md` and the skill that a WebAssembly unit can't contain Rattle. The skill never mentions `--kind napi`.

## High

### R2. A wrong port passes `gate` by redirecting the build to another file

- **Where:** `src/gate.rs:4664-4673` skips the generated `include!(env!("RATTLE_ANYTHING_CALLS"))` in `src/lib.rs`. Its comment says that `build.rs` has to be the generated one, but `cargo_findings` (`src/gate.rs:5489`) reads only a file of that name.
- **What goes wrong:** Whatever makes cargo pass `--cfg rattle` and set that variable replaces the port with any file. No check reads that file, or notices that `port.rs` wasn't compiled. There are two ways to do it:
  - **In the crate:** `build = "setup.rs"` in `Cargo.toml`, with a script that prints the two settings.
  - **Outside the crate, for Python units:** a `.cargo/config.toml` at the repository's root. That build runs in the caller's folder (`src/rattle.rs:434`), and cargo reads the file there.
- **Evidence:** I ran both. In each, `src/table.txt` starts the original in `node` or `python3`.
  - TypeScript, in the crate: the port alone matches 0 of 4 cases. `gate` prints `pass runtime no program started`, `pass spawns`, 4/4, about 150 new inputs that match, and "Gate passed." It works with no Rattle compiler and also with the stand-in, where `gate` even says "Rattle compiled this port".
  - Python, outside the crate: the port alone matches 5 of 412 cases. `gate` prints 412/412, 165 new inputs that match, and "Gate passed.", and `enable` switches it on. This works only while no Rattle compiler is set. With one, the tool's own setting wins and the port is refused.
  - `gate --base` reports the changed `Cargo.toml` only if the base commit already had the crate. For a new crate it prints `skip trust changes` and passes.
  - `selftest` plants no such port.
- **Fix:** Check after each build what cargo compiled. Its dependency file lists `src/port.rs` for an honest build and `src/table.txt` for the redirected one. Accept only `src/port.rs`, or the `calls.rs` that this build wrote. Read the script that `package.build` names, run the Python build in a scratch folder as the others do, and add both cases to `selftest`.

### R3. The README's "Try it" fails when followed

- **Where:** `README.md:40-66`.
- **What goes wrong:** `bridge . src/check.ts` makes a WebAssembly crate (R1), and `build` stops, since it needs the `wasm32-unknown-unknown` target and the `wasm-bindgen` command. "Install" lists neither. With `--kind napi` added, `diff` prints `214/215 cases match` and `hasAt("a@")`. The README promises `1/2` and `hasAt("a@b")`.
- **Evidence:** I ran it both ways. The printed output belongs to `docs/examples/first-port.md`, which uses `--kind napi`, `--count 0` and `--inputs`, and works. Upstream's README has no such commands, so this is new here.
- **Fix:** Use the example's commands in the README.

### R4. `gate` checks the Rust copy, and the copy can leave code out

- **Where:** `src/rattle/source.rs:14` and the function `ghost` below it. `size`, `literals`, `panics`, `ported`, `spawns` and Clippy all read `src/port.rs`.
- **What goes wrong:** The translation blanks `spec { .. }`, `always { .. }`, `canceled { .. }`, `total_if { .. }` and `panics_only_if { .. }` at the start of any line, taking them for contracts. Inside the input of a macro they are ordinary code. Rattle compiles that code, and no check sees it.
- **Evidence:** Ran with the stand-in on a C function with 211 recorded cases. A table of 210 recorded answers in the open fails `size` (36.5x) and `literals` (210 values). The same table inside `pick! { spec { .. } }` passes every check, with 211/211 and "Gate passed." C has no check on new inputs that would catch it. Rattle doesn't reserve these words, so I expect the real compiler to accept the macro too. I couldn't run that.
- **Fix:** Blank a clause only after the header of a function or a closure, and refuse the port if such a word starts a line anywhere else. Or run these checks on the text of `port.rt`. Add the case to `selftest`.

### R5. The C static library can't be linked after a Rattle build

- **Where:** `src/harness_c.rs:202-219` joins Rattle's object to `lib<name>.so` only.
- **What goes wrong:** `lib<name>.a`, which `bridge` tells people to link first, keeps calls to symbols that nothing defines.
- **Evidence:** Ran with the stand-in. Linking a program with the `.a` gives `undefined reference to 'text_rs_rattle_checksum'` and more of the kind.
- **Fix:** Remove the `.a` in a Rattle build and print the command for the `.so`, or add Rattle's object to the archive.

### R6. Every call crosses twice, and a batch crosses once per item

- **Where:** `src/rattle/exports.rs:323-400`, and the default loop that `src/codegen_batch.rs` writes.
- **What goes wrong:** In a Rattle build, each call packs its arguments into bytes, unpacks them on Rattle's side, and does the same with the result. A batch keeps its items on rustc's side and repeats this for every item in every `run`, although `docs/languages.md:18` and the skill say that "the items cross once". Small functions, and those that take strings or objects, get slower unless Rattle's code is much faster than rustc's.
- **Evidence:** Ran with the stand-in, so the same compiler built both sides and the difference is the crossing alone. The ranges are from two or three runs on one 4-core container. Other builds ran during some of them, so absolute times varied by up to 80%, while the ratios hardly did. Repeat them on a quiet machine before quoting a time.

  | Call | JavaScript | Direct | Through the Rattle route | Ratio |
  | --- | --- | --- | --- | --- |
  | Add two numbers | | 61 to 111 ns | 94 to 196 ns | 1.5 to 1.8 |
  | Match three letters in a text of 20 | | 156 to 268 ns | 288 to 493 ns | 1.8 to 1.9 |
  | Uppercase 1,000 characters | | 0.5 to 0.8 µs | 1.2 to 1.8 µs | 2.3 to 2.4 |
  | Sum 1,000 numbers | | 31 to 32 µs | 37 to 40 µs | 1.2 |
  | Names of 1,000 objects | 20 to 26 µs | 560 to 690 µs | 1,480 to 1,720 µs | 2.5 to 2.7 |
  | Batch over 100,000 strings | 18 to 24 ms | 1.7 to 2.4 ms | 8.0 to 9.4 ms | 3.9 to 4.7 |

  Objects are slower than JavaScript on the direct route too. That was so in rust-anything.
- **Fix:** Generate the batch loop on Rattle's side, so that the items do cross once. A hand-written `<Name>Index` already does that. State the cost in the docs, and measure with the real compiler before naming speed as a reason to port.

## Medium

### R7. Android, whole apps and packages are compiled by rustc whatever `RATTLE_HOME` says

- **Where:** `src/android.rs:172`, `src/front_door.rs:974` and `995`, `src/lift.rs:1008`, and the CI workflow that `package` writes.
- **What goes wrong:** Each starts its own plain cargo build. A shipped package, an Android library or a lifted app then holds no Rattle. `docs/how-it-works.md:46` names `app lift` and the package workflow. It leaves out Android, WebAssembly, `app front-door`, `app wire` and `app replay --build`. `docs/packaging.md` doesn't mention Rattle, and `docs/install.md:41` says the opposite.
- **Evidence:** Read.
- **Fix:** Print the warning of `build` in each. Keep one complete list in `docs/install.md`, and link to it from the pages on packaging, Android and whole apps.

### R8. Integer overflow passes `gate` with rustc and ends the process with Rattle

- **Where:** The release profile that `bridge` writes (`src/codegen.rs:2531`, `src/codegen_c.rs:1013`, `src/codegen_ruby.rs:1090`, `src/codegen_ffi.rs:361`). Only Swift crates get `overflow-checks`. `docs/faq.md:17` says "Overflow and bad indices panic too".
- **What goes wrong:** With rustc, a release build wraps without a word, so `hash * 16777619` matches the original. Rattle aborts on the same line and takes Node or Python with it.
- **Evidence:** I ran the rustc half: a hash port with a plain `*` matches 665 of 665 cases and passes `gate`. The Rattle half is by its documentation (`tests/dialect/README.md`, first paragraph).
- **Fix:** Write `overflow-checks = true` into every crate with a `port.rt`, so that both builds stop on the same input. Correct the FAQ.

### R9. Parameters named `args`, `result` or `reply` collide with generated code

- **Where:** `src/rattle/exports.rs:337-470`, whose generated code uses these names for its own variables.
- **What goes wrong:** A parameter `args` followed by another one, or a `reply: &mut Vec<f64>`, gives an error in generated code. A parameter `result: &mut Vec<f64>` builds, and then the first call aborts Node with "memory allocation of 4611686018427387912 bytes failed". With rustc alone both build and give the right answers, so nothing warns before a Rattle build.
- **Evidence:** Ran with the stand-in.
- **Fix:** Give the generated variables names that no port would use.

### R10. 36 of 48 common `serde_json` idioms don't compile in a Rattle build

- **Where:** `src/rattle/json.rs.in`. The README's "Limits of Rattle" and `docs/porting-guide.md:10` say that a port can use `Value`, `Map`, `Number` and `json!`.
- **What goes wrong:** The stand-in has only part of what the crate has. A port that uses the rest passes `gate` with rustc and stops in the Rattle build. Missing are:
  - **On a value:** `value == "text"`, `value.get(0)`, `value[&key]` with a `String`, `pointer`, `get_mut`, `take`, `is_i64` and `Value::default()`.
  - **On a map:** `map["key"]`, `values_mut`, `iter_mut`, `extend`, `retain`, `with_capacity`, `entry("key")` and `or_insert_with`.
  - **Elsewhere:** `Number::from(3)`, collecting into a `Value`, `json!` of a `HashMap`, and `from_str`.
- **Evidence:** I compiled each idiom against the crate and against the stand-in. All 48 compile with the crate, and 12 with the stand-in.
- **Fix:** Add them, as most are a line or two. Also compile the port against the stand-in with rustc in `build` or `gate`, which needs no Rattle compiler, so that the error comes early on every machine.

### R11. `bridge` writes stubs that a Rattle build then refuses

- **Where:** `src/bridge.rs` writes them, and `src/rattle/exports.rs` refuses them.
- **What goes wrong:** In C, these are a pointer to a single number and a struct passed by value. In TypeScript, they are `async` functions and `RegExp` parameters. `crate::CChars` is refused too, though `languages/c.md:26` in the skill recommends it for speed. The refusal comes at `build`, after the port is written, and stops the whole crate. Its advice to use owned values can't be followed in a C interface. If the stub's `Port of` comment is gone, as in the README's example, the error is only "cannot find function".
- **Evidence:** Ran with the stand-in.
- **Fix:** Support these types, or have `bridge` say which functions can't be in a Rattle build and keep them in the original.

### R12. `use crate::{js, utf16};` breaks a Rattle build

- **Where:** `src/rattle/exports.rs:195-200` finds a helper only if it comes first inside the braces.
- **What goes wrong:** The second helper isn't copied for Rattle, and the build ends with "no `utf16` in the root".
- **Evidence:** Ran with the stand-in.
- **Fix:** Read the imports from the syntax tree, or always copy every helper.

### R13. Functions named `match`, `move` or `type` break a Rattle build

- **Where:** `src/rattle/exports.rs:315-320` builds the symbol from the name `r#match`.
- **What goes wrong:** `lib_rattle_r#match` isn't a name, so the generated code doesn't parse. JavaScript and Python have many functions called `match`.
- **Evidence:** Ran with the stand-in.
- **Fix:** Drop the `r#` when making the symbol.

### R14. The printed way to serve a second binding replaces the port with stubs

- **Where:** `src/bridge.rs:2563-2569` and `src/export_gaps.rs:272`.
- **What goes wrong:** They say to copy `src/port.rs` into the other crate and run `refresh`. `refresh` exits 0 and writes that crate's stubs over the copied file, because its `port.rt` is the source. The first crate keeps its port.
- **Evidence:** Ran.
- **Fix:** Say `port.rt`.

### R15. Messages and agent instructions say to edit `port.rs`, which the tool then refuses

- **Where:** `src/mcp.rs:1286, 1294, 1297, 1318, 1406, 1648`, `src/gate.rs:171, 192, 230, 238`, `src/confidence.rs:794`, `src/profile.rs:2593`, `src/codegen_batch.rs:160, 275`, and `docs/tools.md`, which is generated from the first.
- **What goes wrong:** A person or an agent edits the generated copy as told, and the next command refuses it as edited. The hints of `gate` appear just when a check has failed.
- **Evidence:** Read. I saw two of them while running other checks.
- **Fix:** Say `port.rt`, and add a test that finds `port.rs` in any text for users.

### R16. `equiv --reference` can't read a `.rt` file

- **Where:** `src/equiv.rs`, which puts the reference in place of `src/port.rs` as it is. `mutate` takes a whole replacement port in the same way (`src/main.rs:175`). I didn't run that one.
- **What goes wrong:** Comparing a port with an older `port.rt` ends with "the reference does not compile with the crate's current Cargo.toml and bindings". `docs/how-it-works.md` describes the option in terms of `port.rt`.
- **Evidence:** Ran. The same text as `.rs` works, and found the one wrong case of 271.
- **Fix:** Translate a `.rt` reference first.

### R17. What a Rattle library demands of its host process isn't documented

- **Where:** `docs/install.md`, `docs/rollout.md` and `docs/packaging.md` say nothing of it, apart from AVX2 in `docs/install.md:27`.
- **What goes wrong:** Someone enables a port in a real server without knowing these limits, which Rattle's documentation states:
  - After a `fork`, the child mustn't call into the library if another thread may have held a lock (`compiler/backend/abi/ffi/README.md:46`). Servers that fork their workers, as many in Python and Ruby do, should load it after the fork.
  - It can't be called from a signal handler (line 146 there).
  - It can't be stripped after the join (line 85), which many packaging tools do.
  - It reserves 256 MiB of address space by default (`compiler/backend/abi/tables/README.md:39`).
  - It needs AVX2. `doctor` and `toolchain()` don't check for it, and an older processor would stop at the first such instruction.
  - Rattle's README says: "Rattle is not security audited, so it should not be used for deployment or verification of untrusted or malicious code." The banner in this README has the first half only.
- **Evidence:** Read.
- **Fix:** Add a section to `docs/rollout.md`, check AVX2 in `doctor`, and quote the warning in the README.

### R18. Rattle's hash maps have a fixed seed, and the glue fills them with the caller's keys

- **Where:** `src/rattle/json.rs.in:114-121` builds a `HashMap` for every JSON object, and `src/rattle/wire.rs.in:238` and `265` do for every map or set argument.
- **What goes wrong:** Rattle documents that `HashMap::new()` has a fixed seed, "so keys that an adversary picks can make them quadratic", and that a server has to ask for `RandomState` (`tests/dialect/README.md:77`). A Rattle build of a function that takes JSON from a request can then be slowed down by chosen keys. The rustc build uses random seeds.
- **Evidence:** Read.
- **Fix:** Use `RandomState` in both files, or keep the entries in a plain list and search that for small objects, which may also cut the cost of objects in R6. Add the fixed seed to the porting guide's list of differences.

### R19. The skill's language notes recommend packages that Rattle can't build

- **Where:** In `skills/rattle-anything/languages`: `typescript.md:30, 50, 53`, `python.md:37`, `ruby.md:29`, `php.md:44`, `powershell.md:30` and `swift.md:44`.
- **What goes wrong:** They name `indexmap`, `fancy-regex`, ICU4X and `unicode-normalization`, while `SKILL.md:237` allows only `std` and a little of `serde_json`. An agent that follows the notes writes a port that passes with rustc and can't be built with Rattle. `c.md:3` still says that calls have no crossing cost, which R6 contradicts.
- **Evidence:** Read.
- **Fix:** Replace each with what works in Rattle, or say to keep such a function in the original.

### R20. The website no longer builds

- **Where:** `website/pages/en/docs/introduction/install.md:26` and `30` include two sections of `docs/install.md`, `#release-evidence` and `#package-managers`, which were cut from it.
- **Evidence:** I ran the site's own include step. It throws `md-include: no heading #release-evidence`, and upstream's passes. I didn't run the whole site build.
- **Fix:** Remove the two includes, and check all includes in CI.

### R21. 27 translated READMEs still present and install the other project

- **Where:** `docs/README_*.md` and `docs/translations.md:3`.
- **What goes wrong:** All 27 describe rust-anything, link to its website and install its packages. None mentions Rattle. The English README links to `docs/`, so readers will find them. `docs/translations.md` calls upstream's website "the most up to date". `docs/STATUS.md` admits this, but the pages themselves don't.
- **Evidence:** Read, and counted with a search.
- **Fix:** Delete them, which also serves the wish for something more concise, or put one line on top of each that points to the English README.

### R22. Metadata names upstream's author as this plugin's owner and developer

- **Where:** `marketplace.json:4`, line 6 of all three `plugin.json` files, `developerName` in one of them (line 25), `npm/rattle-anything/package.json:14` and `action.yml:3`.
- **What goes wrong:** Installers show upstream's author as responsible for a tool that they neither wrote nor maintain. The README says that the two projects aren't affiliated.
- **Evidence:** Read.
- **Fix:** Name this repository's owner there. Keep upstream's credit in the README and in `LICENSE-MIT`, where it is right.

### R23. Release scripts publish to, and download from, upstream's repositories

- **Where:** `.github/workflows/release.yml:107` pushes to upstream's Homebrew repository. `scripts/homebrew-formula.sh:8` writes a formula that downloads upstream's binaries under this project's name.
- **What goes wrong:** A release started by hand would fail at that step for want of access, or offer someone else's binaries. Nothing starts it by itself.
- **Evidence:** Read.
- **Fix:** Delete the release parts that aren't in use, or point them at repositories that this project owns.

### R24. Some files install by a package name that this project doesn't own

- **Where:** `server.json` names the npm package `rattle-anything`, to be run with `npx`. `npm/rattle-anything/bin/rattle-anything.js:33, 40` and `scripts/skillunit/sync-copies.mjs:12` say `cargo install rattle-anything`.
- **What goes wrong:** `docs/install.md:7` says that nothing is published. Whoever registers one of these names first decides what those commands run. The sync script would bring the line back into the skill that agents read, where it was corrected by hand.
- **Evidence:** I ran the sync on a copy, and it reverts the corrected line. The rest is read. I didn't look the names up, so as not to send the project's name to outside services.
- **Fix:** Use the `cargo install --git` form everywhere, and remove `server.json` and the npm launcher until something is published. Or register the names.

### R25. CI covers one system and two toolchains, and the tool still offers eleven languages

- **Where:** `.github/workflows/ci.yml`, 34 lines and one Ubuntu job. Upstream's has 323 lines, and runs on Linux, macOS and Windows.
- **What goes wrong:** Only Node and cargo are required. Tests for the other languages are skipped without an error if the runner lacks a toolchain. Nothing runs on macOS or Windows, where the tool still claims to work.
- **Evidence:** Read.
- **Fix:** Bring back at least a macOS and a Windows job with a few tests, and require Python. Or shorten the list of languages and systems to what is tested.

### R26. Only the README, the FAQ and the install page became clearly more concise

- **Where:** The whole repository. The request was for "a slightly more concise replica" of most files.
- **Evidence:** All 4,134 files are still there, and 11 are new. Sizes in bytes before and after:

  | Path | Before | After |
  | --- | --- | --- |
  | `README.md` | 26,557 | 6,999 |
  | `docs/faq.md` | 15,614 | 8,534 |
  | `docs/install.md` | 17,456 | 12,334 |
  | `docs`, all of it | 7,768,067 | 7,765,399 |
  | `src` | 12,245,511 | 12,350,796 |
  | `tests` | 2,978,501 | 2,997,753 |
  | `website` | 12,366,248 | 12,366,294 |
  | `CHANGELOG.md` | 508,912 | 509,701 |

- **Fix:** This is the owner's choice. The cheapest cuts are what `docs/STATUS.md` already lists as describing only the other project: the translations, the website, the contributor cards, and the audit, research and proposal folders.

## Low

### R27. `&str` and `&[T]` parameters don't build, and the guide says they do

- **Where:** `docs/porting-guide.md:14`.
- **Evidence:** Ran for TypeScript and Python, where each fails on its own, with rustc and with the stand-in: "implementation of `Deserialize` is not general enough". `&mut Vec<f64>` works in TypeScript.
- **Fix:** Correct the guide, or accept them in the bindings.

### R28. `bridge` writes stubs with names that a `.rt` file can't use

- **Evidence:** Ran. Parameters or functions named `requires`, `ensures`, `ghost` or `gen` are written into the stub as they are, or as `r#gen`. The guide itself says that they can't be names in a `.rt` file.
- **Fix:** Write another name into the stub, such as `requires_`, and keep the original's name in the bindings.

### R29. Some legal contract forms aren't blanked, so the Rust copy doesn't parse

- **Where:** `src/rattle/source.rs`.
- **Evidence:** I ran the translator on Rattle's own 707 files in the Rust dialect, and 687 of the results parse. Most of the rest use syntax that has no Rust form. Three are contract forms that Rattle accepts: `total_if` or `panics_only_if` on the same line as the function or closure, `pub ghost` fields, and a trait's `ghost` member with a default. By reading, a brace inside a string or a character of a contract also misleads it (`braced`, line 182).
- **Fix:** Handle the three forms, or list them in the guide.

### R30. Switching between compilers runs the whole build twice

- **Where:** `src/built_from.rs:264-292`.
- **Evidence:** Ran. After setting or unsetting `RATTLE_HOME`, `build` finds another library than the last one, forgets it and builds again.
- **Fix:** Make the compiler part of what is compared before the first build.

### R31. The cache of Rattle's library misses source changes, and failed builds leave folders

- **Where:** `src/rattle.rs:314-363`. The key has the compiler, the folder and the level, and not the files under `library/`.
- **What goes wrong:** After an edit there without a new compiler, old objects are used. A failed build leaves its half-filled folder in the user's cache. The compiler also runs with no time limit, against the project's own rule for outside programs.
- **Evidence:** Read.
- **Fix:** Hash the library's files too, and remove the folder on failure.

### R32. Debug assertions differ between the two builds

- **What goes wrong:** Rattle sets `cfg(debug_assertions)` in a `.rs` file, and a rustc release build doesn't. So a hand-written `.rs` file under `src/port/` can behave differently.
- **Evidence:** Read.
- **Fix:** Name it in the guide.

### R33. Generated files still describe a Rust tool

- **Where:** `src/bridge.rs:4249` writes "Rust port of .." into each crate's README, which never names `port.rt` or Rattle. `flake.nix:2` says "Migrate your app to Rust".
- **Evidence:** Read.

### R34. `docs/STATUS.md` implies that the website's English docs describe Rattle

- **Where:** `docs/STATUS.md:21` excepts them from the text that still describes rust-anything.
- **Evidence:** Ran a search. None of the 68 English pages names the language. They use the tool's new name and `port.rt`, and otherwise speak of Rust.

### R35. The privacy page sends questions to upstream's issue tracker

- **Where:** `docs/privacy.md:55`. A plugin manifest links to this page as the privacy policy.
- **Evidence:** Read.

### R36. The three-rs example installs a revision that this repository doesn't have

- **Where:** `docs/examples/three-rs/README.md:181-184`. The rename changed the repository in the link and in the command, but revision `478d7b0e` exists only upstream.
- **Evidence:** Ran `git cat-file` on it.
- **Fix:** Restore upstream's address there.

### R37. `docs/install.md` describes a Windows CI job that no longer exists

- **Where:** `docs/install.md:49`. The summary in `docs/STATUS.md` also speaks of a macOS job, though in the part marked as upstream's record.
- **Evidence:** Read.

### R38. The rename made a few sentences and links false

- **Where and what:** Read in each case.
  - `website/pages/en/docs/introduction/quick-start.md:28` and `concepts/worth-it.md:81` offer a paid "Rattle Anything Pro", which doesn't exist.
  - `website/pages/en/docs/introduction/agents.md:25` says that a community plugin built for rust-anything "runs Rattle Anything".
  - `docs/case-studies.md:29` links to a heading that the rename changed.
  - `docs/languages.md` loads its icons from upstream's website, so its readers' requests go there.

## Suspected, not confirmed

- **A port's own type named `Value` or `Map`.** `src/rattle/exports.rs:48` judges a type by the last part of its path. Such a type would pass the early check and fail later with a worse message.
- **Ported classes shared between threads.** `src/rattle/exports.rs:262` marks every ported class as safe to share (`unsafe impl Send` and `Sync`). In a Rattle build only the Rust copy shows whether that is true, so a class would be wrong here if nobody runs `gate`.
- **`rustc-wrapper` for Python units.** A `.cargo/config.toml` can also name another compiler. That hole is upstream's, and running the Python build in a scratch folder would close it along with R2.

## Checked and found right

**The Rattle path, by reading Rattle's source and docs**

- The compiler's command line matches `bootstrap/steps.sh` and the compiler's own argument parser. The order of the library's crates and their dependencies match its Bazel files.
- The allocator, the form of the exports and the slice arguments match Rattle's own example of a library for foreign code. `-z nodelete` is there, as it has to be.
- The finished library is written beside cargo's file and renamed, so cargo's copy stays intact. Each side frees the memory that it allocated.
- `trait Wire: Sized` and macros are accepted in the dialect. The contract in the porting guide uses the reference's notation. Rattle prints floats in the form that the JSON stand-in relies on.
- The limits that the README lists are true.

**The path end to end**

- `docs/examples/first-port.md` followed word for word gives the printed output, and then "Gate passed."
- `bridge`, `record`, `build`, `diff`, `gate`, `enable` and `disable` work on small TypeScript and Python units, with rustc and with the stand-in. Strings, lists, JSON, classes and a hand-written batch index cross. The stubs that `bridge` wrote for Go, Ruby, Java and PHP use types that can cross.
- `diff` found two slips in a Python port that I had taken for right: Rust's empty sum is `-0.0`, and Python's `sum` corrects for rounding.
- Plainly wrong ports are still refused. So is a hand-edited `port.rs`. `gate` and `enable` say when rustc built the port.
- `go` reads the port again after the agent's turn. `mutate` and `equiv` compare the right files when given `.rs`.
- A repository's `.cargo/config.toml` can't redirect napi or C builds, which run in a scratch folder.

**The rest**

- The import commit is identical to upstream 6.3.0. `LICENSE-MIT` is unchanged, and the README credits upstream and says that this is a derivative.
- `demo/`, `evals/` and `examples/` differ from upstream in the name only, and `crates/` also in its repository link.
- Links into this repository point at files that exist, with the exceptions above. The check for secrets passes on all files.
- `docs/STATUS.md`, `SECURITY.md` and `CONTRIBUTING.md` are honest about what is new and what isn't tested.

## Not reviewed

- **The real Rattle compiler.** Building it takes hours, and I was told not to. Everything about it here is by reading.
- **The test suites.** I was told not to run them whole, and didn't. The results here come from the tool itself on small examples.
- **macOS, Windows, Android, and a real WebAssembly build.** None was available.
- **The engine that upstream wrote.** I read every real change in `src/`. Of the unchanged code, I sampled `gate.rs`, `built_from.rs`, the harness files, `bench.rs`, `doctor.rs`, `enable.rs`, `setup.rs` and `go.rs`.
- **Upstream's records.** `docs/STATUS.md` below its line, most of `DECISIONS.md`, and the audit, research, design and proposal folders describe rust-anything. I didn't check their claims.
- **The website's code and the translations' text.** I read only the changes and a few samples.
- **Whether package names are free or taken.** That would have meant sending the project's name to outside services.
