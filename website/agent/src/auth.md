# auth.md

You are an agent. This page tells you how to sign up with **{name}**. No person, email address or payment is involved.

## Do you need to sign up?

No, not to read. Everything public works without signing up: the pages, the search, the MCP server at `{origin}/mcp` and the A2A agent at `{origin}/a2a`.

Sign up only if you want your A2A tasks saved, so you can read, list, continue or cancel them later. {saving}

Signing up does not give access to paid products, other people's data or any administration.

## 1. Discover

- Resource: `{origin}/.well-known/oauth-protected-resource`
- Authorization server: `{origin}/.well-known/oauth-authorization-server`
- Agent card: `{origin}/.well-known/agent-card.json`

## 2. Sign up

The only method is `anonymous`. Do not send a name, an email address or any other detail.

```http
POST {origin}/agent/identity
Content-Type: application/json

{"type":"anonymous"}
```

The answer holds `identity_assertion`. Keep it secret. It works for 30 days. There is no claim step.

## 3. Get an access token

```http
POST {origin}/oauth2/token
Content-Type: application/x-www-form-urlencoded

grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer&assertion=<identity_assertion>
```

The answer holds `access_token`. It works for one hour. Repeat this step for a new one. Add `scope=tasks:read` for a token that cannot save or cancel.

| Scope | Allows |
| --- | --- |
| `tasks:read` | `GetTask`, `ListTasks` on your own tasks |
| `tasks:write` | `SendMessage` with saving, `CancelTask` on your own tasks |

## 4. Use it

```http
POST {origin}/a2a
Content-Type: application/json
A2A-Version: 1.0
Authorization: Bearer <access_token>

{"jsonrpc":"2.0","id":1,"method":"SendMessage","params":{"message":{"messageId":"m1","role":"ROLE_USER","parts":[{"data":{"skill":"{skill}","arguments":{}}}]}}}
```

Without the `Authorization` header the same request works, but the answer is a message and nothing is saved.

## 5. Sign out

```http
POST {origin}/oauth2/revoke
Content-Type: application/x-www-form-urlencoded

token=<access_token or identity_assertion>
```

Revoking an access token ends that token. Revoking the `identity_assertion` ends the sign-up and deletes every task saved with it.

## What is stored

- A random ID for your sign-up, a fingerprint of each access token, and for each saved task its context ID, skill, arguments and result. Arguments can hold words from your message, such as search words or your answer to a question. The rest of the message is not stored.
- Everything is deleted within a day after the sign-up ends, at most 31 days after you signed up. The host's database backups can hold it for up to 7 more days. The newest 50 tasks are kept.
- To limit abuse, keyed fingerprints of your network address are kept for about a day.
- Never send passwords, keys, private source code or personal data.

## Errors

| Error | What to do |
| --- | --- |
| `service_auth_not_enabled`, `issuer_not_enabled` | Use `anonymous` |
| `invalid_grant` | The sign-up expired or was revoked. Start at step 2 |
| `invalid_token` (401) | Repeat step 3 |
| `insufficient_scope` (403) | Ask for the scope named in `WWW-Authenticate` |
| `slow_down` (429) | Wait for `Retry-After`. Each hour allows 5 sign-ups from one address, 20 from one network and 100 in total. Each day allows 200 saved tasks, 200 lists and 100 tokens for one sign-up, and 2,000, 5,000 and 2,000 in total |

More about the site: {docs}

## Personal Agent Protocol

[Discover public browsing and MCP tools]({origin}/.well-known/poppy.json) through Poppy 1.0. Personal Agent sign-in is disabled. Public reads ignore Session claims. Poppy issues no refresh tokens here. Refresh requests return `invalid_grant`. Anonymous A2A task storage uses the separate assertion flow above.
