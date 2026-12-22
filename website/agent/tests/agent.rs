use pollster::block_on;
use serde_json::{Map, Value, json};
use site_agent::auth::JWT_BEARER;
use site_agent::http::{Request, Response};
use site_agent::memory::Memory;
use site_agent::site::{Kind, Param, Run, Site, Skill};
use site_agent::store::Store;
use site_agent::{Agent, Limits, ToolError, Tools};
use std::cell::{Cell, RefCell};

const SECRET: &[u8] = b"0123456789abcdef0123456789abcdef";
const NOW: u64 = 1_800_000_000_000;
const DAY: u64 = 86_400_000;

static SITE: Site = Site {
    origin: "https://site.test",
    name: "Test site",
    description: "A site used in tests.",
    version: "1.0.0",
    provider: "Test",
    provider_url: "https://site.test",
    docs: "https://site.test/llms.txt",
    icon: "https://site.test/icon.png",
    saving: "Nothing real.",
    fallback: "search",
    skills: &[
        Skill {
            id: "overview",
            name: "Overview",
            description: "An overview.",
            tags: &["overview"],
            examples: &["overview"],
            words: &["overview"],
            params: &[],
            run: Run::Tool("get_overview"),
        },
        Skill {
            id: "search",
            name: "Search",
            description: "Search.",
            tags: &["search"],
            examples: &["search"],
            words: &["search"],
            params: &[Param {
                name: "query",
                about: "keywords",
                required: true,
                kind: Kind::Search,
            }],
            run: Run::Tool("search"),
        },
        Skill {
            id: "draft",
            name: "Draft",
            description: "Draft.",
            tags: &["draft"],
            examples: &["draft"],
            words: &["draft"],
            params: &[
                Param {
                    name: "topic",
                    about: "the topic",
                    required: true,
                    kind: Kind::Text(40),
                },
                Param {
                    name: "size",
                    about: "small or large",
                    required: true,
                    kind: Kind::Choice(&["small", "large"]),
                },
                Param {
                    name: "count",
                    about: "how many",
                    required: false,
                    kind: Kind::Number(1, 9),
                },
                Param {
                    name: "day",
                    about: "a date",
                    required: false,
                    kind: Kind::Date,
                },
            ],
            run: Run::Local(|args| json!({ "draft": args })),
        },
    ],
};

#[derive(Default)]
struct World {
    memory: Memory,
    now: Cell<u64>,
    closed: Cell<bool>,
    broken: Cell<bool>,
    huge: Cell<bool>,
    calls: RefCell<Vec<String>>,
}

impl Tools for &World {
    async fn call(&self, name: &str, args: &Map<String, Value>) -> Result<Value, ToolError> {
        self.calls
            .borrow_mut()
            .push(format!("{name} {}", Value::Object(args.clone())));
        if self.broken.get() {
            return Err(ToolError::Unavailable);
        }
        if self.huge.get() {
            return Ok(json!({ "text": "x".repeat(200_000) }));
        }
        Ok(match args.get("query").and_then(Value::as_str) {
            Some("gate") => {
                json!({ "results": [{ "title": "The gate", "url": "https://site.test/gate" }] })
            }
            Some(_) => json!({ "results": [] }),
            None => json!({ "name": "Test site" }),
        })
    }

    async fn page(&self, _path: &str) -> Result<String, ToolError> {
        Err(ToolError::Unavailable)
    }
}

impl Limits for &World {
    async fn allow(&self, _key: &str) -> bool {
        !self.closed.get()
    }
}

impl World {
    fn new() -> Self {
        let world = World::default();
        world.now.set(NOW);
        world
    }

    fn ask(&self, req: Request) -> Response {
        let agent = Agent {
            site: &SITE,
            secret: SECRET,
            store: &self.memory,
            tools: self,
            limits: self,
            now_ms: self.now.get(),
        };
        block_on(agent.handle(&req)).0
    }

    fn post(&self, path: &str, kind: &str, body: &str, token: Option<&str>) -> Response {
        let mut headers = vec![
            ("content-type".into(), kind.into()),
            ("a2a-version".into(), "1.0".into()),
        ];
        if let Some(token) = token {
            headers.push(("authorization".into(), format!("Bearer {token}")));
        }
        self.ask(Request {
            method: "POST".into(),
            path: path.into(),
            headers,
            ip: "192.0.2.1".into(),
            body: body.into(),
        })
    }

    fn rpc(&self, method: &str, params: Value, token: Option<&str>) -> Value {
        let body = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params });
        let res = self.post("/a2a", "application/json", &body.to_string(), token);
        let mut out = read(&res);
        out["http"] = json!(res.status);
        out
    }

    fn send(&self, parts: Value, token: Option<&str>) -> Value {
        self.rpc("SendMessage", json!({ "message": message(parts) }), token)
    }

    fn sign_up(&self, ip: &str) -> Response {
        self.ask(Request {
            method: "POST".into(),
            path: "/agent/identity".into(),
            headers: vec![("content-type".into(), "application/json".into())],
            ip: ip.into(),
            body: br#"{"type":"anonymous"}"#.to_vec(),
        })
    }

    fn assertion(&self, ip: &str) -> String {
        read(&self.sign_up(ip))["identity_assertion"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn exchange(&self, assertion: &str, more: &str) -> Response {
        let grant = JWT_BEARER.replace(':', "%3A");
        self.post(
            "/oauth2/token",
            FORM,
            &format!("grant_type={grant}&assertion={assertion}{more}"),
            None,
        )
    }

    fn token(&self, ip: &str) -> String {
        read(&self.exchange(&self.assertion(ip), ""))["access_token"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

const FORM: &str = "application/x-www-form-urlencoded";

fn read(res: &Response) -> Value {
    serde_json::from_str(&res.body).unwrap_or(Value::Null)
}

fn message(parts: Value) -> Value {
    json!({ "messageId": "m1", "role": "ROLE_USER", "parts": parts })
}

fn run(skill: &str, args: Value) -> Value {
    json!([{ "data": { "skill": skill, "arguments": args } }])
}

fn task(reply: &Value) -> &Value {
    let task = &reply["result"]["task"];
    assert!(task.is_object(), "no task in {reply}");
    task
}

#[test]
fn the_card_is_complete_and_claims_only_what_works() {
    let world = World::new();
    let get = |etag: &str| {
        world.ask(Request {
            method: "GET".into(),
            path: "/.well-known/agent-card.json".into(),
            headers: vec![("if-none-match".into(), etag.into())],
            ..Request::default()
        })
    };
    let res = get("");
    let card = read(&res);
    assert_eq!(res.status, 200);
    assert_eq!(
        card["supportedInterfaces"][0]["url"],
        "https://site.test/a2a"
    );
    assert_eq!(card["supportedInterfaces"][0]["protocolBinding"], "JSONRPC");
    assert_eq!(card["supportedInterfaces"][0]["protocolVersion"], "1.0");
    assert_eq!(card["capabilities"]["streaming"], false);
    assert_eq!(card["capabilities"]["pushNotifications"], false);
    assert_eq!(card["capabilities"]["extendedAgentCard"], false);
    assert_eq!(card["skills"].as_array().unwrap().len(), 3);
    assert_eq!(
        card["securitySchemes"]["savedTasks"]["httpAuthSecurityScheme"]["scheme"],
        "Bearer"
    );
    assert!(card["securityRequirements"].is_null());
    serde_json::from_value::<a2a::AgentCard>(card).unwrap();
    let again = get(res.header("etag").unwrap());
    assert_eq!((again.status, again.body.as_str()), (304, ""));
}

#[test]
fn the_sign_up_documents_agree_with_each_other() {
    let world = World::new();
    let get = |path: &str| {
        world.ask(Request {
            method: "GET".into(),
            path: path.into(),
            ..Request::default()
        })
    };
    let server = read(&get("/.well-known/oauth-authorization-server"));
    let root = read(&get("/.well-known/oauth-protected-resource"));
    let agent = read(&get("/.well-known/oauth-protected-resource/a2a"));
    let guide = get("/auth.md").body;
    assert_eq!(server["issuer"], "https://site.test");
    assert_eq!(root["authorization_servers"][0], server["issuer"]);
    assert_eq!(agent["authorization_servers"][0], server["issuer"]);
    assert_eq!(root["resource"], "https://site.test");
    assert_eq!(agent["resource"], "https://site.test/a2a");
    assert_eq!(
        server["agent_auth"]["identity_types_supported"],
        json!(["anonymous"])
    );
    for key in ["token_endpoint", "revocation_endpoint"] {
        assert!(guide.contains(server[key].as_str().unwrap()), "{key}");
    }
    assert!(guide.contains(server["agent_auth"]["identity_endpoint"].as_str().unwrap()));
    assert!(guide.starts_with("# auth.md"));
    for left in ["{origin}", "{name}", "{saving}", "{docs}", "{skill}"] {
        assert!(!guide.contains(left), "{left}");
    }
}

#[test]
fn reading_needs_no_sign_up_and_saves_nothing() {
    let world = World::new();
    let before = world.memory.dump();
    let reply = world.send(run("overview", json!({})), None);
    let message = &reply["result"]["message"];
    assert_eq!(message["role"], "ROLE_AGENT");
    assert_eq!(message["parts"][0]["text"], "name: Test site");
    assert_eq!(message["parts"][1]["data"]["name"], "Test site");
    assert_eq!(world.memory.dump(), before);
}

#[test]
fn plain_text_is_routed_and_searched() {
    let world = World::new();
    let reply = world.send(json!([{ "text": "How does the gate behave?" }]), None);
    assert_eq!(reply["result"]["message"]["metadata"]["skill"], "search");
    assert_eq!(
        reply["result"]["message"]["parts"][1]["data"]["results"][0]["title"],
        "The gate"
    );
    assert!(world.calls.borrow().len() <= 3);
    let reply = world.send(json!([{ "text": "Give me an overview" }]), None);
    assert_eq!(reply["result"]["message"]["metadata"]["skill"], "overview");
}

#[test]
fn a_signed_in_agent_saves_lists_and_reads_its_tasks() {
    let world = World::new();
    let token = world.token("192.0.2.1");
    let first = world.send(run("overview", json!({})), Some(&token));
    let first = task(&first).clone();
    assert_eq!(first["status"]["state"], "TASK_STATE_COMPLETED");
    assert_eq!(
        first["artifacts"][0]["parts"][1]["data"]["name"],
        "Test site"
    );
    let found = world.rpc("GetTask", json!({ "id": first["id"] }), Some(&token));
    assert_eq!(found["result"], first);
    for _ in 0..2 {
        world.now.set(world.now.get() + 5);
        world.send(run("overview", json!({})), Some(&token));
    }
    let page = world.rpc("ListTasks", json!({ "pageSize": 2 }), Some(&token));
    assert_eq!(page["result"]["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(page["result"]["totalSize"], 3);
    assert!(page["result"]["tasks"][0]["artifacts"].is_null());
    let next = page["result"]["nextPageToken"].as_str().unwrap();
    let last = world.rpc(
        "ListTasks",
        json!({ "pageSize": 2, "pageToken": next }),
        Some(&token),
    );
    assert_eq!(last["result"]["tasks"][0]["id"], first["id"]);
    assert_eq!(last["result"]["nextPageToken"], "");
}

#[test]
fn a_task_asks_for_what_is_missing_and_then_finishes() {
    let world = World::new();
    let token = world.token("192.0.2.1");
    let reply = world.send(run("draft", json!({ "topic": "Rust" })), Some(&token));
    let open = task(&reply).clone();
    assert_eq!(open["status"]["state"], "TASK_STATE_INPUT_REQUIRED");
    assert!(
        open["status"]["message"]["parts"][0]["text"]
            .as_str()
            .unwrap()
            .contains("size")
    );
    let mut next = message(json!([{ "text": "make it large please" }]));
    next["taskId"] = open["id"].clone();
    let done = world.rpc("SendMessage", json!({ "message": next }), Some(&token));
    assert_eq!(task(&done)["status"]["state"], "TASK_STATE_COMPLETED");
    assert_eq!(
        task(&done)["artifacts"][0]["parts"][1]["data"]["draft"],
        json!({ "topic": "Rust", "size": "large" })
    );
    let late = world.rpc("SendMessage", json!({ "message": next }), Some(&token));
    assert_eq!(late["error"]["code"], -32004);
    let cancel = world.rpc("CancelTask", json!({ "id": open["id"] }), Some(&token));
    assert_eq!(cancel["error"]["code"], -32002);
}

#[test]
fn an_open_task_can_be_canceled_once() {
    let world = World::new();
    let token = world.token("192.0.2.1");
    let open = world.send(run("draft", json!({})), Some(&token));
    let id = task(&open)["id"].clone();
    let canceled = world.rpc("CancelTask", json!({ "id": id }), Some(&token));
    assert_eq!(canceled["result"]["status"]["state"], "TASK_STATE_CANCELED");
    let again = world.rpc("CancelTask", json!({ "id": id }), Some(&token));
    assert_eq!(again["error"]["code"], -32002);
}

#[test]
fn nobody_reaches_another_agents_tasks() {
    let world = World::new();
    let (mine, other) = (world.token("192.0.2.1"), world.token("192.0.2.2"));
    let open = world.send(
        run("draft", json!({ "topic": "private words" })),
        Some(&mine),
    );
    let id = task(&open)["id"].clone();
    for method in ["GetTask", "CancelTask"] {
        let reply = world.rpc(method, json!({ "id": id }), Some(&other));
        assert_eq!(reply["error"]["code"], -32001, "{method}");
        let unknown = world.rpc(method, json!({ "id": "task_none" }), Some(&other));
        assert_eq!(unknown["error"]["code"], -32001);
    }
    let mut next = message(json!([{ "text": "large" }]));
    next["taskId"] = id;
    assert_eq!(
        world.rpc("SendMessage", json!({ "message": next }), Some(&other))["error"]["code"],
        -32001
    );
    let list = world.rpc("ListTasks", json!({}), Some(&other));
    assert_eq!(list["result"]["tasks"], json!([]));
    assert_eq!(list["result"]["totalSize"], 0);
    assert!(!list.to_string().contains("private words"));
}

#[test]
fn saved_tasks_need_a_valid_token() {
    let world = World::new();
    for method in ["GetTask", "ListTasks", "CancelTask"] {
        let body = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": { "id": "x" } })
            .to_string();
        let res = world.post("/a2a", "application/json", &body, None);
        assert_eq!(res.status, 401, "{method}");
        let challenge = res.header("www-authenticate").unwrap();
        assert!(challenge.contains(
            "resource_metadata=\"https://site.test/.well-known/oauth-protected-resource/a2a\""
        ));
        assert_eq!(read(&res)["id"], 7);
    }
    let forged = format!("agt_{}", "0".repeat(64));
    for bad in ["", "agt_", "nonsense", forged.as_str()] {
        let reply = world.send(run("overview", json!({})), Some(bad));
        assert_eq!(reply["http"], 401, "{bad:?}");
    }
    assert!(world.calls.borrow().is_empty());
}

#[test]
fn a_read_token_cannot_write() {
    let world = World::new();
    let res = read(&world.exchange(&world.assertion("192.0.2.1"), "&scope=tasks%3Aread"));
    assert_eq!(res["scope"], "tasks:read");
    let token = res["access_token"].as_str().unwrap();
    assert_eq!(world.rpc("ListTasks", json!({}), Some(token))["http"], 200);
    assert_eq!(
        world.send(run("overview", json!({})), Some(token))["http"],
        403
    );
    assert_eq!(
        world.rpc("CancelTask", json!({ "id": "x" }), Some(token))["http"],
        403
    );
}

#[test]
fn tokens_and_sign_ups_expire() {
    let world = World::new();
    let assertion = world.assertion("192.0.2.1");
    let token = read(&world.exchange(&assertion, ""))["access_token"]
        .as_str()
        .unwrap()
        .to_string();
    world.send(run("overview", json!({})), Some(&token));
    world.now.set(NOW + 3_599_000);
    assert_eq!(world.rpc("ListTasks", json!({}), Some(&token))["http"], 200);
    world.now.set(NOW + 3_600_000);
    assert_eq!(world.rpc("ListTasks", json!({}), Some(&token))["http"], 401);
    assert_eq!(world.exchange(&assertion, "").status, 200);
    world.now.set(NOW + 30 * DAY);
    let late = world.exchange(&assertion, "");
    assert_eq!(
        (late.status, read(&late)["error"].clone()),
        (400, json!("invalid_grant"))
    );
    block_on((&world.memory).clean(world.now.get() / 1000)).unwrap();
    assert_eq!(world.memory.dump(), Memory::default().dump());
}

#[test]
fn revoking_works_and_deletes_the_data() {
    let world = World::new();
    let assertion = world.assertion("192.0.2.1");
    let token = read(&world.exchange(&assertion, ""))["access_token"]
        .as_str()
        .unwrap()
        .to_string();
    let second = read(&world.exchange(&assertion, ""))["access_token"]
        .as_str()
        .unwrap()
        .to_string();
    world.send(
        run("draft", json!({ "topic": "private words" })),
        Some(&token),
    );
    assert_eq!(
        world
            .post("/oauth2/revoke", FORM, &format!("token={token}"), None)
            .status,
        200
    );
    assert_eq!(world.rpc("ListTasks", json!({}), Some(&token))["http"], 401);
    assert_eq!(
        world.rpc("ListTasks", json!({}), Some(&second))["result"]["totalSize"],
        1
    );
    assert_eq!(
        world
            .post("/oauth2/revoke", FORM, &format!("token={assertion}"), None)
            .status,
        200
    );
    assert_eq!(
        world.rpc("ListTasks", json!({}), Some(&second))["http"],
        401
    );
    assert_eq!(
        read(&world.exchange(&assertion, ""))["error"],
        "invalid_grant"
    );
    assert!(!world.memory.dump().contains("private words"));
    for unknown in ["agt_unknown", "a.b.c", "x"] {
        assert_eq!(
            world
                .post("/oauth2/revoke", FORM, &format!("token={unknown}"), None)
                .status,
            200
        );
    }
}

#[test]
fn secrets_are_never_stored() {
    let world = World::new();
    let assertion = world.assertion("203.0.113.77");
    let token = read(&world.exchange(&assertion, ""))["access_token"]
        .as_str()
        .unwrap()
        .to_string();
    world.send(json!([{ "text": "overview my own words" }]), Some(&token));
    let saved = world.memory.dump();
    for secret in [
        assertion.as_str(),
        token.as_str(),
        "203.0.113.77",
        "my own words",
    ] {
        assert!(!saved.contains(secret), "{secret}");
    }
}

#[test]
fn a_changed_or_foreign_assertion_is_refused() {
    use jwt_compact::alg::{Hs256, Hs256Key};
    use jwt_compact::{AlgorithmExt, Claims, Header};
    let world = World::new();
    let good = world.assertion("192.0.2.1");
    let id = read(&world.sign_up("192.0.2.1"))["registration_id"]
        .as_str()
        .unwrap()
        .to_string();
    let make = |secret: &[u8], kind: &str, iss: &str, aud: &str, end: Option<u64>| {
        let mut claims = Claims::new(json!({ "iss": iss, "aud": aud, "sub": id, "jti": "1" }));
        claims.expiration = end.map(|e| chrono::DateTime::from_timestamp(e as i64, 0).unwrap());
        Hs256
            .token(
                &Header::empty().with_token_type(kind),
                &claims,
                &Hs256Key::new(secret),
            )
            .unwrap()
    };
    let (kind, us, end) = (
        "oauth-id-jag+jwt",
        "https://site.test",
        Some(NOW / 1000 + 60),
    );
    assert_eq!(
        world.exchange(&make(SECRET, kind, us, us, end), "").status,
        200
    );
    let body = good.split('.').nth(1).unwrap();
    let none = format!("eyJhbGciOiJub25lIiwidHlwIjoib2F1dGgtaWQtamFnK2p3dCJ9.{body}.");
    let cut = good[..good.len() - 3].to_string();
    let bad = [
        make(b"another-secret-another-secret-00", kind, us, us, end),
        make(SECRET, "JWT", us, us, end),
        make(SECRET, kind, "https://evil.test", us, end),
        make(SECRET, kind, us, "https://evil.test", end),
        make(SECRET, kind, us, us, Some(NOW / 1000)),
        make(SECRET, kind, us, us, None),
        none,
        cut,
        String::new(),
    ];
    for (i, assertion) in bad.iter().enumerate() {
        let res = world.exchange(assertion, "");
        assert_eq!(
            (res.status, read(&res)["error"].clone()),
            (400, json!("invalid_grant")),
            "case {i}"
        );
    }
}

#[test]
fn the_token_endpoint_refuses_bad_requests() {
    let world = World::new();
    let a = world.assertion("192.0.2.1");
    let error = |res: Response| {
        (
            res.status,
            read(&res)["error"].as_str().unwrap_or_default().to_string(),
        )
    };
    let post = |body: &str| error(world.post("/oauth2/token", FORM, body, None));
    assert_eq!(
        post("grant_type=client_credentials"),
        (400, "unsupported_grant_type".into())
    );
    assert_eq!(post("assertion=x"), (400, "invalid_request".into()));
    assert_eq!(
        post("grant_type=a&grant_type=b"),
        (400, "invalid_request".into())
    );
    assert_eq!(post("grant_type=%zz"), (400, "invalid_request".into()));
    assert_eq!(
        error(world.exchange(&a, "&scope=admin")),
        (400, "invalid_scope".into())
    );
    assert_eq!(
        error(world.exchange(&a, "&resource=https%3A%2F%2Fevil.test")),
        (400, "invalid_target".into())
    );
    for ours in ["https%3A%2F%2Fsite.test", "https%3A%2F%2Fsite.test%2Fa2a"] {
        assert_eq!(world.exchange(&a, &format!("&resource={ours}")).status, 200);
    }
    let json = world.post("/oauth2/token", "application/json", "{}", None);
    assert_eq!(json.status, 400);
    let good = world.exchange(&a, "");
    assert_eq!(good.header("cache-control"), Some("no-store"));
    assert_eq!(good.header("access-control-allow-origin"), None);
}

#[test]
fn only_anonymous_sign_up_is_offered() {
    let world = World::new();
    let post = |body: &str| {
        read(&world.post("/agent/identity", "application/json", body, None))["error"].clone()
    };
    assert_eq!(
        post(r#"{"type":"service_auth","login_hint":"a@b.c"}"#),
        "service_auth_not_enabled"
    );
    assert_eq!(
        post(r#"{"type":"identity_assertion"}"#),
        "issuer_not_enabled"
    );
    assert_eq!(post(r#"{"type":"admin"}"#), "invalid_request");
    assert_eq!(post("nope"), "invalid_request");
}

#[test]
fn sign_ups_are_limited_per_network_and_in_total() {
    let world = World::new();
    for _ in 0..5 {
        assert_eq!(world.sign_up("2001:db8:1:2::1").status, 200);
    }
    let res = world.sign_up("2001:db8:1:2:ffff::9");
    assert_eq!(res.status, 429);
    assert!(res.header("retry-after").unwrap().parse::<u64>().unwrap() <= 3600);
    let ok = (0..200)
        .filter(|i| world.sign_up(&format!("198.51.{i}.1")).status == 200)
        .count();
    assert_eq!(ok, 95);
    world.now.set(NOW + 3_600_000);
    assert_eq!(world.sign_up("2001:db8:1:2::1").status, 200);
}

#[test]
fn the_message_limit_stops_everything_behind_it() {
    let world = World::new();
    world.closed.set(true);
    let res = world.post("/a2a", "application/json", "{}", None);
    assert_eq!((res.status, res.header("retry-after")), (429, Some("60")));
    assert_eq!(world.post("/oauth2/token", FORM, "", None).status, 429);
    assert_eq!(
        world.post("/oauth2/revoke", FORM, "token=x", None).status,
        429
    );
    assert_eq!(world.sign_up("192.0.2.1").status, 429);
    assert_eq!(world.memory.dump(), Memory::default().dump());
}

#[test]
fn unfinished_methods_say_so() {
    let world = World::new();
    let code = |method: &str| world.rpc(method, json!({}), None)["error"]["code"].clone();
    assert_eq!(code("SendStreamingMessage"), -32004);
    assert_eq!(code("SubscribeToTask"), -32004);
    assert_eq!(code("GetExtendedAgentCard"), -32004);
    assert_eq!(code("CreateTaskPushNotificationConfig"), -32003);
    assert_eq!(code("message/send"), -32601);
    let params = json!({
        "message": message(run("overview", json!({}))),
        "configuration": { "taskPushNotificationConfig": { "url": "http://169.254.169.254/" } },
    });
    assert_eq!(
        world.rpc("SendMessage", params, None)["error"]["code"],
        -32003
    );
    assert!(world.calls.borrow().is_empty());
}

#[test]
fn bad_requests_fail_safely() {
    let world = World::new();
    let raw = |body: &str| {
        read(&world.post("/a2a", "application/json", body, None))["error"]["code"].clone()
    };
    assert_eq!(raw("{"), -32700);
    assert_eq!(raw("[]"), -32600);
    assert_eq!(raw(r#"{"jsonrpc":"2.0","method":"SendMessage"}"#), -32600);
    assert_eq!(
        raw(r#"{"jsonrpc":"1.0","id":1,"method":"SendMessage"}"#),
        -32600
    );
    assert_eq!(
        raw(r#"{"jsonrpc":"2.0","id":1,"method":"SendMessage","params":[]}"#),
        -32602
    );
    assert_eq!(
        raw(r#"{"jsonrpc":"2.0","id":1,"method":"SendMessage"}"#),
        -32602
    );
    let send = |parts: Value| world.send(parts, None)["error"]["code"].clone();
    assert_eq!(send(json!([])), -32602);
    assert_eq!(send(json!([{ "text": "" }])), -32602);
    assert_eq!(send(json!([{ "text": "x".repeat(4001) }])), -32602);
    assert_eq!(send(json!([{ "url": "http://169.254.169.254/" }])), -32005);
    assert_eq!(send(json!([{ "raw": "aGk=" }])), -32005);
    assert_eq!(
        send(json!([{ "text": "hi", "mediaType": "text/html" }])),
        -32005
    );
    assert_eq!(send(run("rm", json!({}))), -32602);
    assert_eq!(
        send(run("overview", json!({ "path": "/etc/passwd" }))),
        -32602
    );
    assert_eq!(send(json!([{ "data": { "tool": "x" } }])), -32602);
    assert_eq!(send(run("draft", json!({ "topic": 5 }))), -32602);
    assert_eq!(send(run("draft", json!({ "topic": "a\u{202e}b" }))), -32602);
    assert_eq!(
        send(run("draft", json!({ "topic": "x".repeat(41) }))),
        -32602
    );
    assert_eq!(send(run("draft", json!({ "size": "medium" }))), -32602);
    assert_eq!(send(run("draft", json!({ "count": 10 }))), -32602);
    assert_eq!(send(run("draft", json!({ "count": 1.5 }))), -32602);
    assert_eq!(send(run("draft", json!({ "day": "2027-02-30" }))), -32602);
    assert!(world.calls.borrow().is_empty());
}

#[test]
fn the_protocol_version_is_checked() {
    let world = World::new();
    let ask = |version: Option<&str>| {
        let mut headers = vec![("content-type".to_string(), "application/json".to_string())];
        headers.extend(version.map(|v| ("A2A-Version".to_string(), v.to_string())));
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "SendMessage", "params": { "message": message(run("overview", json!({}))) } });
        read(&world.ask(Request {
            method: "POST".into(),
            path: "/a2a".into(),
            headers,
            ip: "192.0.2.1".into(),
            body: body.to_string().into(),
        }))
    };
    assert_eq!(ask(None)["error"]["code"], -32009);
    assert_eq!(ask(Some("0.3"))["error"]["code"], -32009);
    assert!(ask(Some("1.0"))["result"].is_object());
}

#[test]
fn browsers_on_other_sites_and_odd_requests_are_refused() {
    let world = World::new();
    let ask = |method: &str, path: &str, origin: &str, size: usize| {
        world
            .ask(Request {
                method: method.into(),
                path: path.into(),
                headers: vec![
                    ("origin".into(), origin.into()),
                    ("content-type".into(), "application/json".into()),
                ],
                ip: "192.0.2.1".into(),
                body: vec![b' '; size],
            })
            .status
    };
    for path in ["/a2a", "/agent/identity", "/oauth2/token", "/oauth2/revoke"] {
        assert_eq!(ask("POST", path, "https://evil.test", 2), 403, "{path}");
        assert_eq!(ask("POST", path, "null", 2), 403, "{path}");
        assert_eq!(ask("GET", path, "https://site.test", 0), 405, "{path}");
        assert_eq!(
            ask("POST", path, "https://site.test", 32 * 1024 + 1),
            413,
            "{path}"
        );
    }
    assert_eq!(
        ask(
            "POST",
            "/.well-known/agent-card.json",
            "https://site.test",
            0
        ),
        405
    );
    assert_eq!(ask("GET", "/admin", "https://site.test", 0), 404);
}

#[test]
fn failures_are_short_and_saved_as_failed() {
    let world = World::new();
    world.broken.set(true);
    let reply = world.send(run("overview", json!({})), None);
    assert_eq!(reply["error"]["code"], -32603);
    let token = world.token("192.0.2.1");
    let reply = world.send(run("overview", json!({})), Some(&token));
    assert_eq!(task(&reply)["status"]["state"], "TASK_STATE_FAILED");
    world.broken.set(false);
    world.huge.set(true);
    let reply = world.send(run("overview", json!({})), Some(&token));
    assert_eq!(task(&reply)["status"]["state"], "TASK_STATE_FAILED");
    assert!(reply.to_string().len() < 2000);
}

#[test]
fn only_the_newest_fifty_tasks_are_kept() {
    let world = World::new();
    let (mine, other) = (world.token("192.0.2.1"), world.token("192.0.2.2"));
    world.send(run("overview", json!({})), Some(&other));
    for _ in 0..55 {
        world.now.set(world.now.get() + 1);
        world.send(run("overview", json!({})), Some(&mine));
    }
    assert_eq!(
        world.rpc("ListTasks", json!({}), Some(&mine))["result"]["totalSize"],
        50
    );
    assert_eq!(
        world.rpc("ListTasks", json!({}), Some(&other))["result"]["totalSize"],
        1
    );
}

#[test]
fn output_kinds_are_respected() {
    let world = World::new();
    let ask = |modes: Value| {
        let params = json!({
            "message": message(run("overview", json!({}))),
            "configuration": { "acceptedOutputModes": modes },
        });
        world.rpc("SendMessage", params, None)
    };
    let only = ask(json!(["application/json"]));
    assert_eq!(
        only["result"]["message"]["parts"].as_array().unwrap().len(),
        1
    );
    assert!(only["result"]["message"]["parts"][0]["data"].is_object());
    assert_eq!(ask(json!(["image/png"]))["error"]["code"], -32005);
}

#[test]
fn one_network_cannot_use_up_all_sign_ups() {
    let world = World::new();
    let made = |prefix: &str| {
        (0..60)
            .filter(|i| world.sign_up(&format!("{prefix}{i:x}::1")).status == 200)
            .count()
    };
    assert_eq!(made("2001:db8:1:"), 20);
    assert_eq!(made("2001:db8:2:"), 20);
    assert_eq!(world.sign_up("198.51.100.1").status, 200);
}

#[test]
fn saves_tokens_and_lists_are_capped() {
    let world = World::new();
    let assertion = world.assertion("192.0.2.1");
    let token = read(&world.exchange(&assertion, ""))["access_token"]
        .as_str()
        .unwrap()
        .to_string();
    for _ in 0..200 {
        assert_eq!(
            world.send(run("overview", json!({})), Some(&token))["http"],
            200
        );
    }
    let calls = world.calls.borrow().len();
    let full = world.send(run("overview", json!({})), Some(&token));
    assert_eq!(
        (full["http"].clone(), full["id"].clone()),
        (json!(429), json!(7))
    );
    assert_eq!(world.calls.borrow().len(), calls);
    assert_eq!(world.send(run("overview", json!({})), None)["http"], 200);
    for _ in 0..99 {
        assert_eq!(world.exchange(&assertion, "").status, 200);
    }
    assert_eq!(world.exchange(&assertion, "").status, 429);
    for _ in 0..200 {
        assert_eq!(world.rpc("ListTasks", json!({}), Some(&token))["http"], 200);
    }
    assert_eq!(world.rpc("ListTasks", json!({}), Some(&token))["http"], 429);
    world.now.set(NOW + DAY);
    assert_eq!(world.exchange(&assertion, "").status, 200);
}

#[test]
fn a_search_answer_is_saved_as_keywords_only() {
    let world = World::new();
    let token = world.token("192.0.2.1");
    let open = world.send(run("search", json!({})), Some(&token));
    let mut next = message(json!([{ "text": "My own sentence about how the gate works for us" }]));
    next["taskId"] = task(&open)["id"].clone();
    let done = world.rpc("SendMessage", json!({ "message": next }), Some(&token));
    assert_eq!(task(&done)["status"]["state"], "TASK_STATE_COMPLETED");
    assert!(!world.memory.dump().contains("My own sentence"));
}

#[test]
fn patch_versions_are_ignored() {
    let world = World::new();
    let ask = |version: &str| {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "NoSuchMethod", "params": {} });
        read(&world.ask(Request {
            method: "POST".into(),
            path: "/a2a".into(),
            headers: vec![
                ("content-type".into(), "application/json".into()),
                ("a2a-version".into(), version.into()),
            ],
            ip: "192.0.2.1".into(),
            body: body.to_string().into(),
        }))["error"]["code"]
            .clone()
    };
    assert_eq!(ask("1.0.3"), -32601);
    for other in ["1.1", "1", "10.0", "2.0"] {
        assert_eq!(ask(other), -32009, "{other}");
    }
}

#[test]
fn lists_with_results_are_short() {
    let world = World::new();
    let token = world.token("192.0.2.1");
    for _ in 0..12 {
        world.send(run("overview", json!({})), Some(&token));
    }
    let ask = |more| {
        world.rpc(
            "ListTasks",
            json!({ "pageSize": 100, "includeArtifacts": more }),
            Some(&token),
        )["result"]
            .clone()
    };
    let full = ask(true);
    assert_eq!(
        (
            full["tasks"].as_array().unwrap().len(),
            full["pageSize"].clone()
        ),
        (10, json!(10))
    );
    assert!(full["tasks"][0]["artifacts"][0]["parts"].is_array());
    assert_eq!(full["totalSize"], 12);
    assert_eq!(ask(false)["tasks"].as_array().unwrap().len(), 12);
}

#[test]
fn poppy_binds_the_issuer_without_offering_account_access() {
    let world = World::new();
    let doc = |path: &str| {
        read(&world.ask(Request {
            method: "GET".into(),
            path: format!("/.well-known/{path}"),
            ..Request::default()
        }))
    };
    let manifest = doc("poppy.json");
    let server = doc("oauth-authorization-server");
    let resource = doc("oauth-protected-resource");
    assert_eq!(manifest["protocol_version"], "1.0");
    assert_eq!(manifest["organization"]["domain"], "site.test");
    assert_eq!(manifest["auth"]["disabled"], true);
    assert_eq!(manifest["apis"][0]["url"], "https://site.test/mcp");
    assert_eq!(manifest["auth"]["issuer"], server["issuer"]);
    assert_eq!(resource["authorization_servers"][0], server["issuer"]);
    assert_eq!(server["protected_resources"][0], "https://site.test");
    assert!(
        server["grant_types_supported"]
            .as_array()
            .unwrap()
            .contains(&json!("refresh_token"))
    );
    let res = world.post(
        "/oauth2/token",
        FORM,
        "grant_type=refresh_token&refresh_token=unused",
        None,
    );
    assert_eq!(res.status, 400);
    assert_eq!(read(&res)["error"], "invalid_grant");
    assert_eq!(
        world
            .post("/oauth2/revoke", FORM, "token=unused", None)
            .status,
        200
    );
}
