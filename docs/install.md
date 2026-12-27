# Install, update and develop

Back to the [README](../README.md).

## Install

You need Cargo with rustfmt and Clippy, and a C linker. This fork has no packages on crates.io, npm, Homebrew or Scoop, so install it from the repository:

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything   # or, in a checkout:
cargo install --path .
rattle-anything doctor
```

`doctor` exits with 1 when an agent on the machine has no MCP or skill configuration. If nothing else is missing, `analyze` and [a small port](examples/first-port.md) work already.

`record`, `diff` and `bench` run the original in its own runtime: Node 22.6+ for TS (it runs `.ts`
sources directly, adding `--experimental-strip-types` on 22.6 to 22.17), Python 3.9+ for Python
and C (ctypes), Go 1.22+, Ruby 3+, JDK 17+ (`javac` and `java`), `kotlinc` for Kotlin, PHP 8+
with the FFI extension, the .NET SDK (`dotnet`) for C#, PowerShell 7.4+ (`pwsh`), and Swift 5.9+ (`swiftc`, from Xcode or a
Swift toolchain). `profile` passes `--cpu-prof` to a `node` command as arguments when that Node refuses it in `NODE_OPTIONS` (22.14 does); through a wrapper such as `npx` or `npm run` it needs a Node that allows it there (24 does). C also needs a C compiler. wasm bridges also need `rustup target add wasm32-unknown-unknown` and
`cargo install wasm-bindgen-cli --version <the crate's wasm-bindgen version> --locked`; `build` names
the exact version.

## Rattle

Optional, and x86-64 Linux with AVX2 only. Without it, rustc compiles the port's Rust copy, and `build` and `gate` say so.

Anthropic publishes the source and no binary, so you build the compiler once. This takes roughly three and a half hours on four cores with 16 GB of memory:

```sh
git clone https://github.com/anthropics/rattle
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
export RATTLE_HOME=$PWD/rattle/rattle
scripts/rattle.sh stage1   # in a checkout of this repository
scripts/rattle.sh stage2   # adds the optimizer
```

[What each stage is, times, and how to use a Mac for the first](rattle-compiler.md). Rattle's own `bootstrap.sh` goes on to rebuild and check the compiler, and asks for 32 GiB and four to six hours on 12 cores.

| Variable | Meaning |
| --- | --- |
| `RATTLE_HOME` | The `rattle/` folder of the checkout, with `library/`. When it is set, `build` compiles a `.rt` port with Rattle, `bridge` picks napi over WebAssembly for TypeScript, and a wrong path is an error, never a silent rustc build. rustc still compiles WebAssembly and Android builds, with a warning, and [everything else that reads the copy](how-it-works.md#what-builds-the-port). |
| `RATTLE` | The compiler. Without it, `$RATTLE_HOME/build/rattle`, or else the first stage at `build/stage1/bootstrap` |
| `RATTLE_OPT` | `O3` (default), `dev`, or `baseline` for no optimizer. The first stage only has `baseline`, and defaults to it |

**A Rattle build isn't known to be memory safe.** It is linked without proofs, and Rattle's README says that even safe code can corrupt memory then. In the process that loads it, Rattle also reserves 256 MiB of address space. Don't strip the library, and don't call a port from a signal handler, or in a child after `fork` if another thread may have been inside one.

The first build also compiles Rattle's standard library into your cache folder, once per compiler and level. `doctor` shows which compiler is in use. The crate's `.rattle-anything/engine.json` says what compiled the last build.

### Windows

Ports build with rustc here, for the `x86_64-pc-windows-msvc` target. This fork has no Windows CI:
upstream had one. Install the stable MSVC toolchain and Visual Studio Build Tools with the **Desktop development with C++** workload; the
C compiler and linker are required for C bridges and native Rust extensions. Install the runtime
for the source language you are migrating. Python may be available as either `python3` or
`python`; rattle-anything detects both. C units
record and diff only on Linux or macOS (WSL on Windows): the C driver runs each case in a forked
process, and Windows has no fork.

Run the native bridge integration suite from a Developer PowerShell prompt:

```powershell
rustup default stable-x86_64-pc-windows-msvc
cargo test --locked --test native -- --nocapture
```

The suite builds and loads real DLL-backed Node and Python extensions and the supported native
bridges for each runtime present on `PATH`. Missing optional runtimes are reported as skipped;
Cargo, the active Rust standard library, and the MSVC linker are required. If Cargo reports that
it cannot find `std`, reinstall the active target with
`rustup target remove x86_64-pc-windows-msvc` followed by
`rustup target add x86_64-pc-windows-msvc`. If linking fails, run from a Visual Studio Developer
PowerShell and verify that `where.exe link` finds the MSVC linker. Tests use temporary folders,
including a path with spaces and Unicode characters, and remove generated artifacts after a
successful run.

## Agents

An agent needs two things: the MCP server (`rattle-anything mcp`, every step as a tool) and the
skill in [`skills/rattle-anything/`](../skills/rattle-anything) (the workflow in `SKILL.md`, with
`whole-app.md` for a whole app, `new-app.md` for a new app (`new`, `spec approve`, `spec check`)
and one file per language in `languages/`). Every route below still needs the `rattle-anything` CLI
installed.

### `rattle-anything setup`

`rattle-anything setup` registers the MCP server with Claude Code, Codex, Cursor, Gemini CLI and
OpenCode, and copies the skill to `~/.claude/skills/`, `~/.codex/skills/`, `~/.cursor/skills/`
and `~/.config/opencode/skills/`. `setup` does not install the skill for Gemini.

### Plugins

The repository is a Claude Code plugin marketplace (`.claude-plugin/marketplace.json`); the plugin
carries the skill and the MCP server:

```sh
claude plugin marketplace add Bigchaka02/rattle-anything
claude plugin install rattle-anything@rattle-anything
```

The same MCP server and skill ship as a Codex plugin from `.agents/plugins/marketplace.json`
(`codex plugin marketplace add Bigchaka02/rattle-anything`, then
`codex plugin add rattle-anything@rattle-anything`).

### The skill alone

The [skills CLI](https://github.com/vercel-labs/skills) finds the skill in this repository's
`skills/` folder and copies the whole folder, `languages/` included:

```sh
npx skills add Bigchaka02/rattle-anything                    # into this project, for the agents it detects
npx skills add Bigchaka02/rattle-anything -g -a claude-code   # into ~/.claude/skills/, for one agent
```

Or copy [`skills/rattle-anything/`](../skills/rattle-anything) yourself, as a whole folder named
`rattle-anything`, into a folder the agent reads. One copy in `~/.agents/skills/` reaches Codex,
Cursor, GitHub Copilot, Gemini CLI and OpenCode.

| Agent | Your home folder | A project |
| --- | --- | --- |
| Claude Code | `~/.claude/skills/` | `.claude/skills/` |
| Codex | `~/.agents/skills/` | `.agents/skills/` |
| Cursor | `~/.cursor/skills/`, `~/.agents/skills/` (also reads `~/.claude/skills/`, `~/.codex/skills/`) | `.cursor/skills/`, `.agents/skills/` |
| GitHub Copilot | `~/.copilot/skills/`, `~/.agents/skills/` | `.github/skills/`, `.claude/skills/`, `.agents/skills/` |
| Gemini CLI | `~/.gemini/skills/`, `~/.agents/skills/` | `.gemini/skills/`, `.agents/skills/` |
| OpenCode | `~/.config/opencode/skills/`, `~/.claude/skills/`, `~/.agents/skills/` | `.opencode/skills/`, `.claude/skills/`, `.agents/skills/` |

The folders come from each agent's skills documentation (checked 2026-11-27); the skills CLI
route from its documentation and source (version 1.3.7), not from a run.

### The MCP server by hand

To add the MCP server to one project (`.mcp.json`):

```json
{ "mcpServers": { "rattle-anything": { "command": "rattle-anything", "args": ["mcp"] } } }
```

OpenCode takes a local server under `mcp.servers` and the whole argv in one `command` array, in
`~/.config/opencode/opencode.json` (an older file that lists servers directly under `mcp` keeps
that shape):

```json
{
  "mcp": {
    "servers": {
      "rattle-anything": { "type": "local", "command": ["rattle-anything", "mcp"] }
    }
  }
}
```

The server refuses `force`, the `accept_*` arguments of `gate` and `dumped` of `app_record`, and tells the agent to ask you.
To let your agent use them, start it with `"args": ["mcp", "--allow-loosening"]`.
`rattle-anything doctor` accepts both forms. Running `rattle-anything setup` again writes the entry
without `--allow-loosening`, so add it again if you still want it.

Every tool, its parameters and what it may touch: [docs/tools.md](tools.md). The server also
offers two prompts, `port_unit` and `port_whole_app`, built from the skill.
Both accept `rust_issue` and, with it, `domain`. For example, pass
`{"path":".","rust_issue":"E0382","domain":"web"}` to `port_unit` to include
checks for a moved value and the caller's HTTP response.

### Skill resources

The server also serves the skill itself through MCP's skills extension
(`io.modelcontextprotocol/skills`): `skills/list` and `skills/get` describe it at
`skill://rattle-anything/SKILL.md`, and `resources/read` returns `SKILL.md`, `whole-app.md`,
`new-app.md` and each `languages/` file. A client that supports the extension (VS Code shows
server skills as slash commands) gets the skill from the MCP server alone, with no plugin and no
copied files.

### Cloud sessions

A cloud agent starts from a fresh container, so put the `cargo install` line above in the environment's setup script.

## In CI

The repository is also a GitHub Action that runs `rattle-anything gate` on each crate and fails the
job when any of them fails. The runner needs Rust, plus the runtime of the original (Node is
already on GitHub's images):

```yaml
- uses: actions/checkout@v4
- uses: Bigchaka02/rattle-anything@main
  with:
    crates: |
      rust/parse-rs
      rust/format-rs
    base: ${{ github.event.pull_request.base.sha }}
    accept-trust-changes: ${{ vars.RATTLE_ANYTHING_ACCEPTED }}
```

The Action writes the answer of each gate to the job summary: what was tested, what is unknown and
what the result rests on. Recorded inputs and results are left out. What a port prints is shown in the log but not
obeyed as a workflow command. This covers output while the gate runs. It is not isolation: a process
the port leaves behind can still print. The port runs with the permissions of the job, so give the
job only the permissions it needs.

A fresh clone has no record of the last passing gate, so without `base` the gate cannot see that a
pull request deleted a test or recorded fewer cases. With `base`, `gate --base` compares the crate
with that commit and fails on each change that makes the gate easier to pass or changes what it
compares with:

- a recorded call that is gone or has another answer, and a new entry in `known-diffs.jsonl` or
  `known-failures.txt`
- in `rattle-anything.json`: an export or batch that is gone or has another signature, a larger
  tolerance, a narrower domain, ignored key order or error messages, another original
- fewer tests or assertions, more ignored or `should_panic` tests, more `recorded-literal`,
  `INFALLIBLE` or `SPAWNS` marks
- a looser `gate-settings.json`, a new waiver, attestation, size allowance or binding
- a changed original, pinned clock, `.cargo/config.toml`, `rust-toolchain.toml` or `clippy.toml`,
  and a new or changed dependency or build setting in `Cargo.toml`
- a crate newly marked lifted in `rust/app/rattle-anything.json`, which skips the replay

Some of these are meant. The check prints the list and its SHA-256. After reading the list, the
owner adds that digest to the repository variable (`RATTLE_ANYTHING_ACCEPTED` above; several are
separated by spaces). Another list has another digest, so an old approval does not cover a new
change. A crate the base does not have is listed in a note and not compared.

This is only as strong as the branch protection around it. A branch that can edit the workflow file
can drop the input, so put `.github/` under a code owner's review. The check does not judge whether
the base was right, does not see one test replaced by a weaker one when the counts stay the same or
a test that returns early, and does not read `Cargo.lock`, build scripts, path dependencies, the
proofs Anneal checks or a spec written inside a `.rs` file. `base` needs a rattle-anything
version that has `gate --base`.

On your machine: `rattle-anything gate rust/parse-rs --base origin/main`.

## Development

```sh
scripts/test-area.sh gate         # one area's tests; with no area, the list
cargo test                        # everything
cargo clippy --all-targets -- -D warnings
cargo fmt
```

Some tests fail for reasons of the machine, such as root or `JAVA_TOOL_OPTIONS`: see [CONTRIBUTING.md](../CONTRIBUTING.md). Design choices: [DECISIONS.md](../DECISIONS.md).

## Update or remove

```sh
cargo install --force --git https://github.com/Bigchaka02/rattle-anything
rattle-anything setup                                              # refresh agent settings
rattle-anything setup --remove && cargo uninstall rattle-anything  # remove
```

`setup --remove` takes out only its own entries. The copies it saved (`<file>.rattle-anything.bak`) stay.
