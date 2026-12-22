---
title: Agentinizi qurun
description: rust-anything setup MCP serveri və iş axını skill-ini Claude Code, Codex, Cursor və Gemini CLI-da qeydiyyatdan keçirir.
---

# Agentinizi qurun

```sh
rust-anything setup
```

`setup` tapdığı hər agentə MCP serveri əlavə edir və iş axını skill-ini agentin skill-ləri oxuduğu yerə quraşdırır. Digər ayarlarınızı saxlayır, yenidən işə salmaq təhlükəsizdir, `--remove` isə etdiklərini geri qaytarır.

## Dəstəklənən agentlər

| Agent | `rust-anything setup` əlavə edir |
| --- | --- |
| Claude Code | `~/.claude.json`-da MCP server, `~/.claude/skills/`-də skill |
| Codex | `~/.codex/config.toml`-da MCP server, `~/.codex/skills/`-də skill |
| Cursor | `~/.cursor/mcp.json`-da MCP server, `~/.cursor/skills/`-də skill |
| Gemini CLI | `~/.gemini/settings.json`-da MCP server |
| İstənilən digər MCP müştərisi | `rust-anything mcp`-ni əllə stdio server kimi əlavə edin (aşağıda) |

Mövcud faylı dəyişməzdən əvvəl `setup` onun yanında bir surətini saxlayır (`<file>.rust-anything.bak`). `setup --remove` yalnız rust-anything-in qeydlərini silir; saxladığı surətlər siz onları silənə qədər qalır.

## MCP server

`rust-anything mcp` hər addımı stdio üzərindən MCP aləti kimi təqdim edir: `profile`, `analyze`, `bridge`, `refresh`, `record`, `build`, `diff`, `bench`, `shadow`, `gate`, bütöv tətbiq üçün isə `app_record`, `app_replay`, `app_front_door`, `app_wire`, `app_lift`. Hər alət, onun parametrləri və nəyə toxuna biləcəyi: [MCP alətləri](/docs/reference/mcp-tools). Server həmçinin skill-dən qurulmuş iki prompt təklif edir: `port_unit` və `port_whole_app`.

Bunun əvəzinə MCP serveri bir layihəyə əllə əlavə etmək üçün:

**.mcp.json**
```json
{ "mcpServers": { "rust-anything": { "command": "rust-anything", "args": ["mcp"] } } }
```

## Skill

İş axını skill-i ([`skills/rust-anything/SKILL.md`](https://github.com/erkamyaman/rust-anything/blob/main/skills/rust-anything/SKILL.md)) agentə dövrü necə işlətməyi deyir: profil çıxarmaq, planlaşdırmaq və təsdiq üçün dayanmaq, bir vahidi port etmək, onu sübut etmək, shadow arxasında buraxmaq və yalnız `gate` keçəndə hazır saymaq. Bütöv tətbiq üçün [`whole-app.md`](https://github.com/erkamyaman/rust-anything/blob/main/skills/rust-anything/whole-app.md)-ə əməl edir; bax [Bütöv tətbiqi port etmək](/docs/whole-apps/overview).

## Claude Code plugin-i

```text
/plugin marketplace add erkamyaman/rust-anything
/plugin install rust-anything@rust-anything
```

Plugin MCP serveri və skill-i gətirir; CLI `PATH`-da olmalıdır.
