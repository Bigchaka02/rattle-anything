---
title: Set up your agent
description: rattle-anything setup registers the MCP server and the workflow skill with Claude Code, Codex, Cursor, Gemini CLI and OpenCode.
---

# Set up your agent

```sh
rattle-anything setup
```

`setup` adds the MCP server to each agent it finds and installs the workflow skill where the agent reads skills. It keeps your other settings, is safe to run again, and `--remove` undoes it.

## Works with

| Agent | `rattle-anything setup` adds |
| --- | --- |
| Claude Code | MCP server in `~/.claude.json`, skill in `~/.claude/skills/` |
| Codex | MCP server in `~/.codex/config.toml`, skill in `~/.codex/skills/` |
| Cursor | MCP server in `~/.cursor/mcp.json`, skill in `~/.cursor/skills/` |
| Gemini CLI | MCP server in `~/.gemini/settings.json` |
| OpenCode | MCP server in `~/.config/opencode/opencode.json`, skill in `~/.config/opencode/skills/` |
| Any other MCP client | add `rattle-anything mcp` as a stdio server by hand (below) |

**Community integrations** (for rust-anything, not maintained by either project): [dsh-rust-anything](https://github.com/lonyness/dsh-rust-anything) by [@lonyness](https://github.com/lonyness) runs rust-anything, not this tool, inside DeepSeek Harness. It ships its own pinned copy of the engine (currently 3.3.0).

Before changing a file that exists, `setup` saves a copy beside it (`<file>.rattle-anything.bak`). `setup --remove` takes out only rattle-anything's entries; the copies it saved stay until you delete them.

## The MCP server

`rattle-anything mcp` serves every step as an MCP tool over stdio: `projects`, `worth_it`, `go`, `profile`, `analyze`, `bridge`, `refresh`, `record`, `explore`, `build`, `diff`, `coverage`, `mutate`, `confidence`, `next`, `bench`, `shadow`, `gate`, `enable`, `disable`, `report`, `rules`, `fuzz`, `drift`, `map`, `log`, `cases`, `package` and `selftest`; for a whole app `app_record`, `app_replay`, `app_front_door`, `app_wire`, `app_lift` and `app_drift`; for the obligation registry `obligations`, `obligations_check` and `obligations_fallbacks`; and for a new app `new` and `spec_check`. An answer over the delivery budget (32,768 bytes) comes as a summary with `delivery` facts, and `result` reads the rest of it by JSON pointer, `match` and pages. Every tool, its parameters and what it may touch: [MCP tools](/docs/reference/mcp-tools). The server also offers two prompts, `port_unit` and `port_whole_app`, built from the skill.

To add the MCP server to one project by hand instead:

**.mcp.json**
```json
{ "mcpServers": { "rattle-anything": { "command": "rattle-anything", "args": ["mcp"] } } }
```

The server refuses `force` and the `accept_*` arguments of `gate`, and tells the agent to ask you. To let your agent use them, start it with `"args": ["mcp", "--allow-loosening"]`. Running `rattle-anything setup` again writes the entry without it.

## The skill

The workflow skill ([`skills/rattle-anything/SKILL.md`](https://github.com/Bigchaka02/rattle-anything/blob/main/skills/rattle-anything/SKILL.md)) tells the agent how to run the loop: profile, plan and stop for approval, port one unit, prove it, ship it behind a shadow, and call it done only when `gate` passes. For a whole app it follows [`whole-app.md`](https://github.com/Bigchaka02/rattle-anything/blob/main/skills/rattle-anything/whole-app.md); see [Port a whole app](/docs/whole-apps/overview). For a new app, with nothing to port, it follows [`new-app.md`](https://github.com/Bigchaka02/rattle-anything/blob/main/skills/rattle-anything/new-app.md): `rattle-anything new` starts the app with a spec, the user approves its cases with `spec approve`, and `spec check` decides when it is done.

## Check a Rust fix

When the compiler reports a moved value, adding `clone()` can change who sees the next write.
Try the offline guide with an issue code or a topic.

```sh
rattle-anything explain rust
rattle-anything explain rust E0382 --domain web
rattle-anything explain rust concurrency
```

The second command suggests a test for shared updates and an HTTP response check. If you already use
[Actionbook Rust Skills](https://github.com/actionbook/rust-skills), your agent can consult
`m01-ownership` and `domain-web`. The guide works without that plugin. Nothing is installed by this lookup.

Both MCP prompts accept the same request. For example, send
`{"path":".","rust_issue":"E0382","domain":"web"}` as the arguments for `port_unit`.
Compare the original with the fix, including a caller test when the bridge cannot express shared state.

## Claude Code plugin

```text
/plugin marketplace add Bigchaka02/rattle-anything
/plugin install rattle-anything@rattle-anything
```

The plugin brings the MCP server and the skill; the CLI must be on your `PATH`.
