# Install, update and develop

Every way to install rust-anything, keep it up to date, remove it, and build it from source. Back to the [README](../README.md).

## Install the CLI

Choose one installation method. With Rust and Cargo installed, run `cargo install rust-anything`.
For a prebuilt binary, use `npm install -g rust-anything` or download one from
[GitHub Releases](https://github.com/erkamyaman/rust-anything/releases/latest).
For a local checkout, see [building from source](#install).

Run `rust-anything doctor` to check your tools. It can exit with code 1 if it detects
an agent without an MCP or skill configuration. If those are the only required items
missing, you can still run `rust-anything analyze .` in a project you trust and
[try a small port](examples/first-port.md).

To [connect your agents](#agents), preview the changes with `rust-anything setup --dry-run`.
Run `rust-anything setup` to apply them, then run `rust-anything doctor` again.

## Release evidence

[v6.1.0](https://github.com/erkamyaman/rust-anything/releases/tag/v6.1.0) was published on 2026-12-14. All 7 downloads below matched both the GitHub asset digests and [SHA256SUMS](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/SHA256SUMS). This checks the files published for that tag. Runtime compatibility requires separate testing.

| Platform | Download | SHA-256 prefix |
| --- | --- | --- |
| macOS (Apple silicon) | [tar.gz](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/rust-anything-v6.1.0-aarch64-apple-darwin.tar.gz) | `093a335896b5` |
| macOS (Intel) | [tar.gz](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/rust-anything-v6.1.0-x86_64-apple-darwin.tar.gz) | `6a8e6661d360` |
| Linux (glibc, arm64) | [tar.gz](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/rust-anything-v6.1.0-aarch64-unknown-linux-gnu.tar.gz) | `8cc614d892c6` |
| Linux (glibc, x64) | [tar.gz](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/rust-anything-v6.1.0-x86_64-unknown-linux-gnu.tar.gz) | `c4977e905bc7` |
| Windows (x64) | [zip](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/rust-anything-v6.1.0-x86_64-pc-windows-msvc.zip) | `853d7f429ada` |
| Debian / Ubuntu (amd64) | [deb](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/rust-anything_6.1.0-1_amd64.deb) | `5a68857faee7` |
| Debian / Ubuntu (arm64) | [deb](https://github.com/erkamyaman/rust-anything/releases/download/v6.1.0/rust-anything_6.1.0-1_arm64.deb) | `0f0a574ab6b0` |

Compare the **full** SHA-256 of your download with the linked checksum file. The prefixes above are for identification only.

Checksum file SHA-256 · `e08cc64660690cd439d104387a15c8bd756dbc797c0cfbe66cb94573f02d5b8d`

From a checkout, run `python3 scripts/release-proof.py` with Python 3.11+ and the authenticated GitHub CLI to check the latest stable release against this table. After reviewing a new release, add `--update` to refresh the table.

## Package managers

```sh
brew install erkamyaman/tap/rust-anything                              # Homebrew (macOS, Linux)
scoop bucket add erkamyaman https://github.com/erkamyaman/scoop-bucket  # Scoop (Windows)
scoop install erkamyaman/rust-anything
nix run github:erkamyaman/rust-anything -- --version                    # Nix, one run
nix profile install github:erkamyaman/rust-anything                     # Nix, on your PATH
```

Homebrew and Scoop install the prebuilt binary from the GitHub release. Nix builds it from source
with the Rust toolchain from nixpkgs-unstable.

For Debian and Ubuntu, download the `.deb` for your architecture from the table above, then run

```sh
sudo apt install ./rust-anything_*_amd64.deb   # or ./rust-anything_*_arm64.deb
```

There is no apt repository yet, so `apt upgrade` does not update it; install the next release's
`.deb` the same way.

## Install

To build the CLI from your local checkout, run this in the repository root.

```sh
cargo install --path .
```

The plugin starts `rust-anything mcp` from `PATH`. If the binary is missing in a cloud
environment, add an installation command to the environment's setup script.
The npm package ships prebuilt binaries for macOS (arm64, x64), Linux with glibc (arm64, x64) and
Windows x64 only; on Linux musl (such as Alpine) or any other platform, use `cargo install rust-anything`.
On Windows the plugin cannot start npm's `.cmd` shim, so use Scoop or Cargo there.

`record`, `diff` and `bench` run the original in its own runtime: Node 22.6+ for TS (it runs `.ts`
sources directly, adding `--experimental-strip-types` on 22.6 to 22.17), Python 3.9+ for Python
and C (ctypes), Go 1.22+, Ruby 3+, JDK 17+ (`javac` and `java`), `kotlinc` for Kotlin, PHP 8+
with the FFI extension, the .NET SDK (`dotnet`) for C#, PowerShell 7.4+ (`pwsh`), and Swift 5.9+ (`swiftc`, from Xcode or a
Swift toolchain). `profile` passes `--cpu-prof` to a `node` command as arguments when that Node refuses it in `NODE_OPTIONS` (22.14 does); through a wrapper such as `npx` or `npm run` it needs a Node that allows it there (24 does). C also needs a C compiler. wasm bridges also need `rustup target add wasm32-unknown-unknown` and
`cargo install wasm-bindgen-cli --version <the crate's wasm-bindgen version> --locked`; `build` names
the exact version.

### Windows

Native Windows CI uses the `x86_64-pc-windows-msvc` Rust target. Install the stable MSVC
toolchain and Visual Studio Build Tools with the **Desktop development with C++** workload; the
C compiler and linker are required for C bridges and native Rust extensions. Install the runtime
for the source language you are migrating. Python may be available as either `python3` or
`python`; rust-anything detects both. The GNU Windows target is not exercised by CI. C units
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

An agent needs two things: the MCP server (`rust-anything mcp`, every step as a tool) and the
skill in [`skills/rust-anything/`](../skills/rust-anything) (the workflow in `SKILL.md`, with
`whole-app.md` for a whole app, `new-app.md` for a new app (`new`, `spec approve`, `spec check`)
and one file per language in `languages/`). Every route below still needs the `rust-anything` CLI
installed.

### `rust-anything setup`

`rust-anything setup` registers the MCP server with Claude Code, Codex, Cursor, Gemini CLI and
OpenCode, and copies the skill to `~/.claude/skills/`, `~/.codex/skills/`, `~/.cursor/skills/`
and `~/.config/opencode/skills/`. `setup` does not install the skill for Gemini. To try it
without installing, `npx rust-anything@latest setup` sets
each agent to start `npx -y rust-anything@<version> mcp`, because npm may clear the copy npx ran.

### Plugins

The repository is a Claude Code plugin marketplace (`.claude-plugin/marketplace.json`); the plugin
carries the skill and the MCP server:

```sh
claude plugin marketplace add erkamyaman/rust-anything
claude plugin install rust-anything@rust-anything
```

The same MCP server and skill ship as a Codex plugin from `.agents/plugins/marketplace.json`
(`codex plugin marketplace add erkamyaman/rust-anything`, then
`codex plugin add rust-anything@rust-anything`).

### The skill alone

The [skills CLI](https://github.com/vercel-labs/skills) finds the skill in this repository's
`skills/` folder and copies the whole folder, `languages/` included:

```sh
npx skills add erkamyaman/rust-anything                    # into this project, for the agents it detects
npx skills add erkamyaman/rust-anything -g -a claude-code   # into ~/.claude/skills/, for one agent
```

Or copy [`skills/rust-anything/`](../skills/rust-anything) yourself, as a whole folder named
`rust-anything`, into a folder the agent reads. One copy in `~/.agents/skills/` reaches Codex,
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
{ "mcpServers": { "rust-anything": { "command": "rust-anything", "args": ["mcp"] } } }
```

OpenCode takes a local server under `mcp.servers` and the whole argv in one `command` array, in
`~/.config/opencode/opencode.json` (an older file that lists servers directly under `mcp` keeps
that shape):

```json
{
  "mcp": {
    "servers": {
      "rust-anything": { "type": "local", "command": ["rust-anything", "mcp"] }
    }
  }
}
```

The server refuses `force`, the `accept_*` arguments of `gate` and `dumped` of `app_record`, and tells the agent to ask you.
To let your agent use them, start it with `"args": ["mcp", "--allow-loosening"]`.
`rust-anything doctor` accepts both forms. Running `rust-anything setup` again writes the entry
without `--allow-loosening`, so add it again if you still want it.

Every tool, its parameters and what it may touch: [docs/tools.md](tools.md). The server also
offers two prompts, `port_unit` and `port_whole_app`, built from the skill.
Both accept `rust_issue` and, with it, `domain`. For example, pass
`{"path":".","rust_issue":"E0382","domain":"web"}` to `port_unit` to include
checks for a moved value and the caller's HTTP response.

### Optional Rust Skills

Run `rust-anything explain rust` to list the supported diagnostics, topics and domains.
Try `rust-anything explain rust E0382 --domain web`. It suggests testing what a second
handle sees after a write. An agent that already has [Actionbook Rust Skills](https://github.com/actionbook/rust-skills)
can also consult `m01-ownership` and `domain-web` for design choices.
The links point to the [revision checked for these names](https://github.com/actionbook/rust-skills/tree/5c40d3ad785193231b7d0dbfb8e1eb447e5edd94/skills).
The command works offline. Neither it nor `setup` fetches the plugin, runs its hooks
or changes the project toolchain. Compare the original and port again after the fix.

### Skill resources

The server also serves the skill itself through MCP's skills extension
(`io.modelcontextprotocol/skills`): `skills/list` and `skills/get` describe it at
`skill://rust-anything/SKILL.md`, and `resources/read` returns `SKILL.md`, `whole-app.md`,
`new-app.md` and each `languages/` file. A client that supports the extension (VS Code shows
server skills as slash commands) gets the skill from the MCP server alone, with no plugin and no
copied files.

### Cloud sessions

A cloud agent session (Claude Code on the web, Codex cloud) starts from a fresh container, and the
MCP server in `.mcp.json` fails with `Executable not found in $PATH` until `rust-anything` is
installed there. Install it in the environment's setup script, which runs before the session
starts:

```sh
npm install -g rust-anything          # prebuilt binary, seconds
cargo install rust-anything --locked  # or build it (a few minutes)
cargo install --path . --locked       # in a clone of rust-anything itself
```

`rust-anything doctor` then lists the runtimes the port needs that the container lacks.

## In CI

The repository is also a GitHub Action that runs `rust-anything gate` on each crate and fails the
job when any of them fails. The runner needs Rust, plus the runtime of the original (Node is
already on GitHub's images):

```yaml
- uses: actions/checkout@v4
- uses: erkamyaman/rust-anything@main
  with:
    crates: |
      rust/parse-rs
      rust/format-rs
    base: ${{ github.event.pull_request.base.sha }}
    accept-trust-changes: ${{ vars.RUST_ANYTHING_ACCEPTED }}
```

`version` picks the npm version to install (default `latest`).

The Action writes the answer of each gate to the job summary: what was tested, what is unknown and
what the result rests on. Recorded inputs and results are left out. A `version` older than
`gate --summary-file` leaves the summary empty. What a port prints is shown in the log but not
obeyed as a workflow command. This covers output while the gate runs. It is not isolation: a process
the port leaves behind can still print. The port runs with the permissions of the job, so give the
job only the permissions it needs.

A fresh clone has no record of the last passing gate, so without `base` the gate cannot see that a
pull request deleted a test or recorded fewer cases. With `base`, `gate --base` compares the crate
with that commit and fails on each change that makes the gate easier to pass or changes what it
compares with:

- a recorded call that is gone or has another answer, and a new entry in `known-diffs.jsonl` or
  `known-failures.txt`
- in `rust-anything.json`: an export or batch that is gone or has another signature, a larger
  tolerance, a narrower domain, ignored key order or error messages, another original
- fewer tests or assertions, more ignored or `should_panic` tests, more `recorded-literal`,
  `INFALLIBLE` or `SPAWNS` marks
- a looser `gate-settings.json`, a new waiver, attestation, size allowance or binding
- a changed original, pinned clock, `.cargo/config.toml`, `rust-toolchain.toml` or `clippy.toml`,
  and a new or changed dependency or build setting in `Cargo.toml`
- a crate newly marked lifted in `rust/app/rust-anything.json`, which skips the replay

Some of these are meant. The check prints the list and its SHA-256. After reading the list, the
owner adds that digest to the repository variable (`RUST_ANYTHING_ACCEPTED` above; several are
separated by spaces). Another list has another digest, so an old approval does not cover a new
change. A crate the base does not have is listed in a note and not compared.

This is only as strong as the branch protection around it. A branch that can edit the workflow file
can drop the input, so put `.github/` under a code owner's review. The check does not judge whether
the base was right, does not see one test replaced by a weaker one when the counts stay the same or
a test that returns early, and does not read `Cargo.lock`, build scripts, path dependencies, the
proofs Anneal checks or a spec written inside a `.rs` file. `base` needs a rust-anything
version that has `gate --base`.

On your machine: `rust-anything gate rust/parse-rs --base origin/main`.

## Development

```sh
cargo test                        # unit tests, fixture repo, record/diff/shadow loop (needs node), app record/replay per language
cargo clippy --all-targets -- -D warnings
cargo fmt
scripts/test-area.sh gate         # one area's suites; with no area, the list
```

A debug build (`cargo build`) is enough to try a change on a real port, and some tests fail for
reasons of the machine (root, `JAVA_TOOL_OPTIONS`, a POSIX locale): see "A fast loop" in
[CONTRIBUTING.md](../CONTRIBUTING.md#a-fast-loop), or `rust-anything explain dev`.

Design choices and their reasons: [DECISIONS.md](../DECISIONS.md).

## Update or remove

```sh
cargo install rust-anything                                    # update (Cargo)
npm install -g rust-anything@latest                            # update (npm)
brew upgrade rust-anything                                     # update (Homebrew)
scoop update rust-anything                                     # update (Scoop)
rust-anything setup                                            # refresh agent settings
rust-anything setup --remove && cargo uninstall rust-anything  # remove (Cargo)
rust-anything setup --remove && npm uninstall -g rust-anything # remove (npm)
rust-anything setup --remove && brew uninstall rust-anything   # remove (Homebrew)
rust-anything setup --remove && scoop uninstall rust-anything  # remove (Scoop)
rust-anything setup --remove && sudo apt remove rust-anything  # remove (.deb)
```

`setup --remove` takes out only rust-anything's entries; the copies it saved
(`<file>.rust-anything.bak`) stay until you delete them.
