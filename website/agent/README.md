# The site's agent

This is the A2A agent behind [rustanything.ai/a2a](https://rustanything.ai/.well-known/agent-card.json), in Rust. It answers from the pages and the public MCP tools of the site. It runs no model and no code that a caller sends.

| Folder | What is in it |
| --- | --- |
| `src` | The library `site-agent`: A2A 1.0, agent sign-up, limits, storage. It knows nothing about Rust Anything, so another site can use it |
| `worker` | The service for rustanything.ai: its skills, and the migration plan |
| `migrations` | The database tables |
| `tests` | The library's tests, against a real request and an in-memory store |

`/auth.md` on the site explains sign-up, limits and what is stored.

## Change it

```sh
cargo fmt --all
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

From `website`, `npm run build` and `sh scripts/agents/verify.sh` run the site and the agent together.

## Publish it

Publish the agent before a website change that needs it. The website binds to it by name.

```sh
npm run deploy:agent
```

The first time, the service also needs a secret of at least 32 characters:

```sh
openssl rand -hex 32 | npx wrangler secret put AGENT_SECRET --config agent/worker/wrangler.jsonc
```

A new secret ends every sign-up. To take the agent down, remove its documents and the `AGENT` binding from the website first.
