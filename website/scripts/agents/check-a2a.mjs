import assert from "node:assert/strict";

const base = process.argv[2];
const local = new URL(base).hostname === "127.0.0.1";
const form = "application/x-www-form-urlencoded";
const json = async (path) => {
  const res = await fetch(base + path);
  assert.equal(res.status, 200, path);
  return res.json();
};
const post = (path, body, headers = {}) =>
  fetch(base + path, {
    method: "POST",
    headers: { "content-type": "application/json", ...headers },
    body,
  });
let token;
const rpc = async (method, params, headers = {}) => {
  const res = await post(
    "/a2a",
    JSON.stringify({ jsonrpc: "2.0", id: 1, method, params }),
    {
      "A2A-Version": "1.0",
      ...(token && { authorization: "Bearer " + token }),
      ...headers,
    },
  );
  return { status: res.status, headers: res.headers, ...(await res.json()) };
};
const send = (parts, more = {}) =>
  rpc("SendMessage", {
    message: { messageId: "check", role: "ROLE_USER", parts, ...more },
  });
const run = (skill, args = {}) => [{ data: { skill, arguments: args } }];

const card = await json("/.well-known/agent-card.json");
const origin = new URL(card.supportedInterfaces[0].url).origin;
assert.equal(card.supportedInterfaces[0].url, origin + "/a2a");
assert.equal(card.supportedInterfaces[0].protocolVersion, "1.0");
if (!local) assert.equal(origin, new URL(base).origin);
const catalog = await json("/.well-known/ai-catalog.json");
assert.ok(
  catalog.entries.some((e) => e.url === origin + "/.well-known/agent-card.json"),
);
const server = await json("/.well-known/oauth-authorization-server");
const resource = await json("/.well-known/oauth-protected-resource");
assert.equal(resource.authorization_servers[0], server.issuer);
assert.equal(server.issuer, origin);
const guide = await (await fetch(base + "/auth.md")).text();
for (const url of [
  server.token_endpoint,
  server.revocation_endpoint,
  server.agent_auth.identity_endpoint,
])
  assert.ok(guide.includes(url), url);

const search = card.skills.find((s) => s.id.startsWith("search"));
const answer = await send(run(search.id, { query: "Rust" }));
assert.equal(answer.result.message.role, "ROLE_AGENT");
assert.ok(answer.result.message.parts.some((p) => p.data?.results?.length));
if (local)
  for (const { id } of card.skills) {
    const { result } = await send(run(id));
    assert.ok(result.message.parts.length, id);
  }
assert.equal((await send([{ url: "http://127.0.0.1/" }])).error.code, -32005);
assert.equal((await send(run("no-such-skill"))).error.code, -32602);
const refused = await rpc("ListTasks", {});
assert.equal(refused.status, 401);
assert.match(refused.headers.get("www-authenticate"), /resource_metadata=/);

const signUp = await post("/agent/identity", '{"type":"anonymous"}');
assert.equal(signUp.status, 200);
const { identity_assertion } = await signUp.json();
const trade = () =>
  post(
    "/oauth2/token",
    new URLSearchParams({
      grant_type: "urn:ietf:params:oauth:grant-type:jwt-bearer",
      assertion: identity_assertion,
    }).toString(),
    { "content-type": form },
  );
const revoke = (value) =>
  post("/oauth2/revoke", new URLSearchParams({ token: value }).toString(), {
    "content-type": form,
  });
try {
  token = (await (await trade()).json()).access_token;
  assert.ok(token);
  const needy = card.skills.find((s) => s.description.includes("(required"));
  const open = (await send(run(needy.id))).result.task;
  assert.equal(open.status.state, "TASK_STATE_INPUT_REQUIRED");
  const saved = (await send(run(search.id, { query: "Rust" }))).result.task;
  assert.equal(saved.status.state, "TASK_STATE_COMPLETED");
  assert.deepEqual((await rpc("GetTask", { id: saved.id })).result, saved);
  const list = (await rpc("ListTasks", { pageSize: 1 })).result;
  assert.equal(list.totalSize, 2);
  assert.ok(list.nextPageToken);
  const next = (
    await rpc("ListTasks", { pageSize: 1, pageToken: list.nextPageToken })
  ).result;
  assert.notEqual(next.tasks[0].id, list.tasks[0].id);
  assert.equal(
    (await rpc("CancelTask", { id: open.id })).result.status.state,
    "TASK_STATE_CANCELED",
  );
  assert.equal((await rpc("GetTask", { id: "task_none" })).error.code, -32001);
} finally {
  assert.equal((await revoke(identity_assertion)).status, 200);
}
assert.equal((await rpc("ListTasks", {})).status, 401);
assert.equal((await (await trade()).json()).error, "invalid_grant");
console.log(base, card.skills.length, "agent skills, sign-up and tasks passed");
