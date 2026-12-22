pub mod auth;
pub mod card;
#[cfg(feature = "cloudflare")]
pub mod cloudflare;
pub mod http;
pub mod memory;
pub mod rpc;
pub mod site;
pub mod store;
pub mod text;

use http::{Request, Response};
use serde_json::{Map, Value, json};
use site::Site;
use store::Store;

pub const A2A_PATH: &str = "/a2a";
pub const MAX_BODY: usize = 32 * 1024;
pub const MAX_RESULT: usize = 64 * 1024;

pub const PATHS: &[&str] = &[
    "/.well-known/poppy.json",
    "/.well-known/agent-card.json",
    "/.well-known/oauth-authorization-server",
    "/.well-known/oauth-protected-resource",
    "/.well-known/oauth-protected-resource/a2a",
    "/auth.md",
    A2A_PATH,
    "/agent/identity",
    "/oauth2/token",
    "/oauth2/revoke",
];

#[derive(Debug)]
pub enum ToolError {
    Invalid(String),
    Unavailable,
}

#[allow(async_fn_in_trait)]
pub trait Tools {
    async fn call(&self, name: &str, args: &Map<String, Value>) -> Result<Value, ToolError>;
    async fn page(&self, path: &str) -> Result<String, ToolError>;
}

#[allow(async_fn_in_trait)]
pub trait Limits {
    async fn allow(&self, key: &str) -> bool;
}

pub struct Agent<'a, S, T, L> {
    pub site: &'a Site,
    pub secret: &'a [u8],
    pub store: S,
    pub tools: T,
    pub limits: L,
    pub now_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Event {
    pub kind: &'static str,
    pub detail: String,
    pub outcome: &'static str,
    pub signed_in: bool,
}

impl<S: Store, T: Tools, L: Limits> Agent<'_, S, T, L> {
    pub fn now(&self) -> u64 {
        self.now_ms / 1000
    }

    pub async fn handle(&self, req: &Request) -> (Response, Event) {
        let mut event = Event {
            kind: "agent_discovery",
            ..Event::default()
        };
        let res = self.route(req, &mut event).await;
        if event.outcome.is_empty() {
            event.outcome = if res.status < 400 { "ok" } else { "refused" };
        }
        (res, event)
    }

    async fn route(&self, req: &Request, event: &mut Event) -> Response {
        let path = req.path.as_str();
        let document = match path {
            "/.well-known/poppy.json" => {
                Some((auth::poppy(self.site).to_string(), "application/json"))
            }
            "/.well-known/agent-card.json" => Some((card::json(self.site), "application/json")),
            "/.well-known/oauth-authorization-server" => Some((
                auth::server_metadata(self.site).to_string(),
                "application/json",
            )),
            "/.well-known/oauth-protected-resource" => Some((
                auth::resource_metadata(self.site, "").to_string(),
                "application/json",
            )),
            "/.well-known/oauth-protected-resource/a2a" => Some((
                auth::resource_metadata(self.site, A2A_PATH).to_string(),
                "application/json",
            )),
            "/auth.md" => Some((auth::guide(self.site), "text/markdown; charset=utf-8")),
            _ => None,
        };
        if let Some((body, kind)) = document {
            event.detail = path.to_string();
            return if matches!(req.method.as_str(), "GET" | "HEAD") {
                http::document(req, body, kind)
            } else {
                http::not_allowed("GET, HEAD")
            };
        }
        if !PATHS.contains(&path) {
            return Response::json(404, json!({ "error": "not_found" }));
        }
        if req.method != "POST" {
            return http::not_allowed("POST");
        }
        if req.header("origin").is_some_and(|o| o != self.site.origin) {
            return Response::json(403, json!({ "error": "origin_refused" }));
        }
        if req.body.len() > MAX_BODY {
            return Response::json(
                413,
                json!({ "error": "invalid_request", "error_description": "The body is larger than 32 KB." }),
            );
        }
        match path {
            A2A_PATH => self.rpc(req, event).await,
            "/agent/identity" => self.register(req, event).await,
            "/oauth2/token" => self.token(req, event).await,
            _ => self.revoke(req, event).await,
        }
    }
}
