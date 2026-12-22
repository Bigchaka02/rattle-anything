use crate::http::{self, Request, Response, digest};
use crate::site::Site;
use crate::store::{
    DAY, REGISTRATION_SECONDS, Store, Stored, TOKEN_SECONDS, TOKENS_PER_DAY, TOKENS_PER_SIGN_UP,
    Token,
};
use crate::{Agent, Event, Limits, Tools};
use chrono::{DateTime, SecondsFormat, Utc};
use hmac::{Hmac, KeyInit, Mac};
use jwt_compact::alg::{Hs256, Hs256Key};
use jwt_compact::{AlgorithmExt, Claims, Header, UntrustedToken};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Sha256;
use std::net::IpAddr;

pub const READ: &str = "tasks:read";
pub const WRITE: &str = "tasks:write";
pub const JWT_BEARER: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";
const ASSERTION_TYPE: &str = "oauth-id-jag+jwt";
const TOKEN_PREFIX: &str = "agt_";
pub const PER_ADDRESS: u32 = 5;
pub const PER_BLOCK: u32 = 20;
pub const PER_HOUR: u32 = 100;

#[derive(Serialize, Deserialize)]
struct Assertion {
    iss: String,
    aud: String,
    sub: String,
    jti: String,
}

pub enum Denied {
    Missing,
    Invalid,
    Scope(&'static str),
    Unavailable,
}

pub fn random(bytes: usize) -> Option<String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).ok()?;
    Some(hex::encode(buf))
}

fn time(seconds: u64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(i64::try_from(seconds).ok()?, 0)
}

pub fn iso(seconds: u64) -> String {
    time(seconds)
        .map(|t| t.to_rfc3339_opts(SecondsFormat::Millis, true))
        .unwrap_or_default()
}

/// Poppy 1.0 sections 3.1–3.2. Public MCP reads use no Session claims.
/// The issuer also serves anonymous A2A registrations, a separate flow.
pub fn poppy(site: &Site) -> Value {
    let origin = site.origin;
    json!({
        "protocol_version": "1.0",
        "organization": {"name":site.provider,"domain":origin.trim_start_matches("https://")},
        "auth":{"issuer":origin,"disabled":true},
        "web":{},
        "apis":[{"type":"mcp","url":format!("{origin}/mcp"),
            "description":format!("Search public pages and read published information from {}.",site.name)}]
    })
}

pub fn server_metadata(site: &Site) -> Value {
    let o = site.origin;
    json!({
        "issuer": o,
        "token_endpoint": format!("{o}/oauth2/token"),
        "token_endpoint_auth_methods_supported": ["none"],
        "revocation_endpoint": format!("{o}/oauth2/revoke"),
        "revocation_endpoint_auth_methods_supported": ["none"],
        "response_types_supported": [],
        "grant_types_supported": [JWT_BEARER,"refresh_token"],
        "protected_resources": [o, site.endpoint()],
        "scopes_supported": [READ, WRITE],
        "service_documentation": format!("{o}/auth.md"),
        "agent_auth": {
            "skill": format!("{o}/auth.md"),
            "identity_endpoint": format!("{o}/agent/identity"),
            "identity_types_supported": ["anonymous"],
        },
    })
}

pub fn resource_metadata(site: &Site, path: &str) -> Value {
    let o = site.origin;
    json!({
        "resource": format!("{o}{path}"),
        "resource_name": site.name,
        "resource_logo_uri": site.icon,
        "resource_documentation": format!("{o}/auth.md"),
        "authorization_servers": [o],
        "scopes_supported": [READ, WRITE],
        "bearer_methods_supported": ["header"],
    })
}

pub fn guide(site: &Site) -> String {
    include_str!("auth.md")
        .replace("{origin}", site.origin)
        .replace("{name}", site.name)
        .replace("{saving}", site.saving)
        .replace("{docs}", site.docs)
        .replace(
            "{skill}",
            site.skills.last().map(|s| s.id).unwrap_or_default(),
        )
}

fn oauth_error(status: u16, error: &str, why: &str) -> Response {
    Response::json(status, json!({ "error": error, "error_description": why }))
}

pub fn unavailable() -> Response {
    oauth_error(
        503,
        "temporarily_unavailable",
        "Saved data cannot be reached right now. Try again in a minute.",
    )
    .with("retry-after", "60")
}

fn networks(ip: &str) -> (String, String) {
    match ip.parse::<IpAddr>().map(|ip| ip.to_canonical()) {
        Ok(IpAddr::V6(v6)) => {
            let s = v6.segments();
            let wide = format!("{:x}:{:x}:{:x}", s[0], s[1], s[2]);
            (format!("{wide}:{:x}", s[3]), wide)
        }
        Ok(IpAddr::V4(v4)) => {
            let [a, b, c, _] = v4.octets();
            (v4.to_string(), format!("{a}.{b}.{c}"))
        }
        Err(_) => ("unknown".into(), "unknown".into()),
    }
}

impl<S: Store, T: Tools, L: Limits> Agent<'_, S, T, L> {
    fn keyed(&self, kind: &str, name: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret).expect("any key length works");
        mac.update(format!("{kind}/{}/{name}", self.now() / 3600).as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    pub fn caller(&self, req: &Request) -> String {
        self.keyed("address", &networks(&req.ip).0)
    }

    pub async fn within_a_day(&self, what: &str, owner: &str, own: u32, all: u32) -> Stored<bool> {
        let day = self.now() / DAY;
        let ends = (day + 1) * DAY;
        let everyone = format!("{what}/{day}");
        Ok(self.store.total(&everyone).await? < all
            && self
                .store
                .count(&format!("{what}/{day}/{owner}"), own, ends)
                .await?
            && self.store.count(&everyone, all, ends).await?)
    }

    fn sign(&self, id: &str, expires: u64) -> Option<String> {
        let header = Header::empty().with_token_type(ASSERTION_TYPE);
        let mut claims = Claims::new(Assertion {
            iss: self.site.origin.into(),
            aud: self.site.origin.into(),
            sub: id.into(),
            jti: random(16)?,
        });
        claims.issued_at = time(self.now());
        claims.expiration = time(expires);
        Hs256
            .token(&header, &claims, &Hs256Key::new(self.secret))
            .ok()
    }

    fn verify(&self, assertion: &str) -> Option<String> {
        let untrusted = UntrustedToken::new(assertion).ok()?;
        let token = Hs256
            .validator::<Assertion>(&Hs256Key::new(self.secret))
            .validate(&untrusted)
            .ok()?;
        if token.header().token_type.as_deref() != Some(ASSERTION_TYPE) {
            return None;
        }
        let claims = token.claims();
        let now = i64::try_from(self.now()).ok()?;
        let fresh = claims.expiration.is_some_and(|t| t.timestamp() > now);
        let ours = claims.custom.iss == self.site.origin && claims.custom.aud == self.site.origin;
        (fresh && ours).then(|| claims.custom.sub.clone())
    }

    pub async fn register(&self, req: &Request, event: &mut Event) -> Response {
        event.kind = "agent_sign_up";
        if !self.limits.allow(&self.caller(req)).await {
            return http::too_many(60, "Too many requests in this minute.");
        }
        if !req.is_type("application/json") {
            return oauth_error(
                415,
                "invalid_request",
                "Send JSON with content-type: application/json.",
            );
        }
        let body: Value = match serde_json::from_slice(&req.body) {
            Ok(v) => v,
            Err(_) => return oauth_error(400, "invalid_request", "The body is not valid JSON."),
        };
        match body.get("type").and_then(Value::as_str) {
            Some("anonymous") => {}
            Some("service_auth") => {
                return oauth_error(
                    400,
                    "service_auth_not_enabled",
                    "Use {\"type\":\"anonymous\"}.",
                );
            }
            Some("identity_assertion") => {
                return oauth_error(
                    400,
                    "issuer_not_enabled",
                    "No outside identity provider is trusted here. Use {\"type\":\"anonymous\"}.",
                );
            }
            _ => return oauth_error(400, "invalid_request", "type must be \"anonymous\"."),
        }
        let now = self.now();
        let hour = now / 3600;
        let (ends, wait) = ((hour + 1) * 3600, 3600 - now % 3600);
        let everyone = format!("sign-ups/{hour}");
        let block = self.keyed("block", &networks(&req.ip).1);
        match self.store.total(&everyone).await {
            Ok(n) if n < PER_HOUR => {}
            Ok(_) => return http::too_many(wait, "Too many sign-ups in this hour."),
            Err(_) => return unavailable(),
        }
        for (key, most) in [
            (self.caller(req), PER_ADDRESS),
            (block, PER_BLOCK),
            (everyone, PER_HOUR),
        ] {
            match self.store.count(&key, most, ends).await {
                Ok(true) => {}
                Ok(false) => return http::too_many(wait, "Too many sign-ups in this hour."),
                Err(_) => return unavailable(),
            }
        }
        let expires = now + REGISTRATION_SECONDS;
        let Some(id) = random(16).map(|r| format!("reg_{r}")) else {
            return unavailable();
        };
        let Some(assertion) = self.sign(&id, expires) else {
            return unavailable();
        };
        if self.store.register(&id, now, expires).await.is_err() {
            return unavailable();
        }
        Response::json(
            200,
            json!({
                "registration_id": id,
                "registration_type": "anonymous",
                "identity_assertion": assertion,
                "assertion_expires": iso(expires),
                "pre_claim_scopes": [READ, WRITE],
            }),
        )
    }

    pub async fn token(&self, req: &Request, event: &mut Event) -> Response {
        event.kind = "agent_token";
        if !self.limits.allow(&self.caller(req)).await {
            return http::too_many(60, "Too many requests in this minute.");
        }
        let fields = match req
            .is_type("application/x-www-form-urlencoded")
            .then(|| http::form(&req.body))
            .flatten()
        {
            Some(f) => f,
            None => {
                return oauth_error(
                    400,
                    "invalid_request",
                    "Send each form field once, URL encoded.",
                );
            }
        };
        let field = |name: &str| {
            fields
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.as_str())
        };
        match field("grant_type") {
            // Section 3.2 requires invalid_grant for every refresh when
            // sign-in is disabled and no Poppy refresh tokens were ever issued.
            Some("refresh_token") => {
                return oauth_error(400, "invalid_grant", "Personal Agent sign-in is disabled.");
            }
            Some(JWT_BEARER) => {}
            Some(_) => {
                return oauth_error(400, "unsupported_grant_type", "Use the JWT bearer grant.");
            }
            None => return oauth_error(400, "invalid_request", "grant_type is missing."),
        }
        let Some(assertion) = field("assertion") else {
            return oauth_error(400, "invalid_request", "assertion is missing.");
        };
        if let Some(resource) = field("resource") {
            let known = [
                self.site.origin.to_string(),
                format!("{}/", self.site.origin),
                self.site.endpoint(),
            ];
            if !known.iter().any(|k| k == resource) {
                return oauth_error(
                    400,
                    "invalid_target",
                    "This server issues tokens for its own agent only.",
                );
            }
        }
        let scope = match field("scope") {
            None | Some("") => format!("{READ} {WRITE}"),
            Some(asked) => {
                let mut asked: Vec<&str> = asked.split(' ').filter(|s| !s.is_empty()).collect();
                asked.sort_unstable();
                asked.dedup();
                if asked.is_empty() || asked.iter().any(|s| *s != READ && *s != WRITE) {
                    return oauth_error(
                        400,
                        "invalid_scope",
                        "Scopes here are tasks:read and tasks:write.",
                    );
                }
                asked.join(" ")
            }
        };
        let invalid = || {
            oauth_error(
                400,
                "invalid_grant",
                "The assertion is wrong, expired or revoked. Sign up again.",
            )
        };
        let Some(id) = self.verify(assertion) else {
            return invalid();
        };
        match self.store.registered(&id, self.now()).await {
            Ok(true) => {}
            Ok(false) => return invalid(),
            Err(_) => return unavailable(),
        }
        match self
            .within_a_day("tokens", &id, TOKENS_PER_SIGN_UP, TOKENS_PER_DAY)
            .await
        {
            Ok(true) => {}
            Ok(false) => return http::too_many(DAY - self.now() % DAY, "Too many tokens today."),
            Err(_) => return unavailable(),
        }
        let Some(token) = random(32).map(|r| format!("{TOKEN_PREFIX}{r}")) else {
            return unavailable();
        };
        let row = Token {
            owner: id,
            scope: scope.clone(),
        };
        if self
            .store
            .add_token(&digest(&token), &row, self.now() + TOKEN_SECONDS)
            .await
            .is_err()
        {
            return unavailable();
        }
        Response::json(
            200,
            json!({ "access_token": token, "token_type": "Bearer", "expires_in": TOKEN_SECONDS, "scope": scope }),
        )
    }

    pub async fn revoke(&self, req: &Request, event: &mut Event) -> Response {
        event.kind = "agent_revoke";
        if !self.limits.allow(&self.caller(req)).await {
            return http::too_many(60, "Too many requests in this minute.");
        }
        let fields = req
            .is_type("application/x-www-form-urlencoded")
            .then(|| http::form(&req.body))
            .flatten();
        let Some(token) = fields
            .and_then(|f| f.into_iter().find(|(k, _)| k == "token"))
            .map(|(_, v)| v)
        else {
            return oauth_error(400, "invalid_request", "Send token as a form field.");
        };
        let done = if token.starts_with(TOKEN_PREFIX) {
            self.store.drop_token(&digest(&token)).await
        } else if let Some(id) = self.verify(&token) {
            event.detail = "registration".into();
            self.store.forget(&id).await
        } else {
            Ok(())
        };
        if done.is_err() {
            unavailable()
        } else {
            Response::json(200, json!({}))
        }
    }

    pub async fn who(&self, req: &Request, scope: &'static str) -> Result<Token, Denied> {
        let header = req.header("authorization").ok_or(Denied::Missing)?;
        let token = header
            .split_once(' ')
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .map(|(_, t)| t.trim())
            .filter(|t| t.starts_with(TOKEN_PREFIX) && t.len() == TOKEN_PREFIX.len() + 64)
            .ok_or(Denied::Invalid)?;
        match self.store.token(&digest(token), self.now()).await {
            Ok(Some(found)) if found.allows(scope) => Ok(found),
            Ok(Some(_)) => Err(Denied::Scope(scope)),
            Ok(None) => Err(Denied::Invalid),
            Err(_) => Err(Denied::Unavailable),
        }
    }
}
