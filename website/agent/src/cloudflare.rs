use crate::http::Request as Ask;
use crate::site::Site;
use crate::store::{Filter, Row, Store, StoreError, Stored, Token};
use crate::{Agent, Limits, MAX_BODY, PATHS, ToolError, Tools};
use futures_util::StreamExt;
use futures_util::future::{Either, select};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::pin::pin;
use std::time::Duration;
use worker::*;

const DATABASE: &str = "DB";
const SECRET: &str = "AGENT_SECRET";
const WEBSITE: &str = "WEBSITE";
const LIMITER: &str = "LIMITER";
const OVER_HTTPS: &str = "WEBSITE_OVER_HTTPS";
const TOOL_SECONDS: u64 = 8;
const MAX_PAGE: usize = 512 * 1024;

struct Database(D1Database);
struct Website {
    fetcher: Option<Fetcher>,
    origin: &'static str,
}
struct Limiter(Option<RateLimiter>);

impl Limits for Limiter {
    async fn allow(&self, key: &str) -> bool {
        match &self.0 {
            Some(limiter) => limiter
                .limit(key.to_string())
                .await
                .is_ok_and(|o| o.success),
            None => false,
        }
    }
}

impl Website {
    async fn ask(
        &self,
        path: &str,
        body: Option<String>,
    ) -> std::result::Result<String, ToolError> {
        let gone = |_| ToolError::Unavailable;
        let mut init = RequestInit::new();
        let headers = Headers::new();
        if let Some(body) = body {
            headers
                .set("content-type", "application/json")
                .map_err(gone)?;
            init.with_method(Method::Post).with_body(Some(body.into()));
        }
        init.with_headers(headers)
            .with_redirect(RequestRedirect::Manual);
        let req = Request::new_with_init(&format!("{}{path}", self.origin), &init).map_err(gone)?;
        let work = async {
            let mut res = match &self.fetcher {
                Some(site) => site.fetch_request(req).await,
                None => Fetch::Request(req).send().await,
            }
            .map_err(gone)?;
            if res.status_code() != 200 {
                return Err(ToolError::Unavailable);
            }
            let mut stream = res.stream().map_err(gone)?;
            let mut bytes = Vec::new();
            while let Some(chunk) = stream.next().await {
                bytes.extend(chunk.map_err(gone)?);
                if bytes.len() > MAX_PAGE {
                    return Err(ToolError::Unavailable);
                }
            }
            String::from_utf8(bytes).map_err(|_| ToolError::Unavailable)
        };
        match select(
            pin!(work),
            pin!(Delay::from(Duration::from_secs(TOOL_SECONDS))),
        )
        .await
        {
            Either::Left((done, _)) => done,
            Either::Right(_) => Err(ToolError::Unavailable),
        }
    }
}

impl Tools for Website {
    async fn call(
        &self,
        name: &str,
        args: &Map<String, Value>,
    ) -> std::result::Result<Value, ToolError> {
        let body = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args },
        });
        let text = self.ask("/mcp", Some(body.to_string())).await?;
        let reply: Value = serde_json::from_str(&text).map_err(|_| ToolError::Unavailable)?;
        if reply["error"]["code"] == -32602 {
            return Err(ToolError::Invalid(format!(
                "{name} refused these arguments"
            )));
        }
        match reply.pointer("/result/structuredContent") {
            Some(value) if value.is_object() && reply["result"]["isError"] != true => {
                Ok(value.clone())
            }
            _ => Err(ToolError::Unavailable),
        }
    }

    async fn page(&self, path: &str) -> std::result::Result<String, ToolError> {
        self.ask(path, None).await
    }
}

fn lost(_: Error) -> StoreError {
    StoreError
}

#[derive(Deserialize)]
struct Total {
    total: u32,
}

impl Database {
    fn sql(&self, sql: &str, args: Vec<Value>) -> Stored<D1PreparedStatement> {
        let args: Vec<_> = args
            .into_iter()
            .map(|v| match v {
                Value::Number(n) => n.as_f64().unwrap_or_default().into(),
                Value::String(s) => s.into(),
                _ => wasm_bindgen::JsValue::NULL,
            })
            .collect();
        self.0.prepare(sql).bind(&args).map_err(lost)
    }

    async fn run(&self, sql: &str, args: Vec<Value>) -> Stored<usize> {
        let done = self.sql(sql, args)?.run().await.map_err(lost)?;
        if !done.success() {
            return Err(StoreError);
        }
        Ok(done
            .meta()
            .map_err(lost)?
            .and_then(|m| m.changes)
            .unwrap_or_default())
    }
}

impl Store for Database {
    async fn total(&self, key: &str) -> Stored<u32> {
        let found: Option<Total> = self
            .sql(
                "SELECT total FROM counters WHERE key = ?1",
                vec![json!(key)],
            )?
            .first(None)
            .await
            .map_err(lost)?;
        Ok(found.map_or(0, |t| t.total))
    }

    async fn count(&self, key: &str, most: u32, expires: u64) -> Stored<bool> {
        let sql = "INSERT INTO counters (key, total, expires) VALUES (?1, 1, ?2)
            ON CONFLICT (key) DO UPDATE SET total = total + 1 WHERE total < ?3 RETURNING total";
        let args = vec![json!(key), json!(expires), json!(most)];
        let found: Option<Total> = self.sql(sql, args)?.first(None).await.map_err(lost)?;
        Ok(found.is_some())
    }

    async fn register(&self, id: &str, now: u64, expires: u64) -> Stored<()> {
        let sql = "INSERT INTO registrations (id, created, expires) VALUES (?1, ?2, ?3)";
        self.run(sql, vec![json!(id), json!(now), json!(expires)])
            .await
            .map(drop)
    }

    async fn registered(&self, id: &str, now: u64) -> Stored<bool> {
        let sql = "SELECT count(*) AS total FROM registrations WHERE id = ?1 AND expires > ?2";
        let found: Option<Total> = self
            .sql(sql, vec![json!(id), json!(now)])?
            .first(None)
            .await
            .map_err(lost)?;
        found.map(|t| t.total == 1).ok_or(StoreError)
    }

    async fn forget(&self, id: &str) -> Stored<()> {
        let all = [
            "registrations WHERE id",
            "tokens WHERE owner",
            "tasks WHERE owner",
        ]
        .iter()
        .map(|t| self.sql(&format!("DELETE FROM {t} = ?1"), vec![json!(id)]))
        .collect::<Stored<Vec<_>>>()?;
        let done = self.0.batch(all).await.map_err(lost)?;
        if done.iter().all(D1Result::success) {
            Ok(())
        } else {
            Err(StoreError)
        }
    }

    async fn add_token(&self, hash: &str, token: &Token, expires: u64) -> Stored<()> {
        let sql = "INSERT INTO tokens (hash, owner, scope, expires)
            SELECT ?1, id, ?3, ?4 FROM registrations WHERE id = ?2";
        match self
            .run(
                sql,
                vec![
                    json!(hash),
                    json!(token.owner),
                    json!(token.scope),
                    json!(expires),
                ],
            )
            .await?
        {
            0 => Err(StoreError),
            _ => Ok(()),
        }
    }

    async fn token(&self, hash: &str, now: u64) -> Stored<Option<Token>> {
        let sql = "SELECT t.owner, t.scope FROM tokens t JOIN registrations r ON r.id = t.owner
            WHERE t.hash = ?1 AND t.expires > ?2 AND r.expires > ?2";
        self.sql(sql, vec![json!(hash), json!(now)])?
            .first(None)
            .await
            .map_err(lost)
    }

    async fn drop_token(&self, hash: &str) -> Stored<()> {
        self.run("DELETE FROM tokens WHERE hash = ?1", vec![json!(hash)])
            .await
            .map(drop)
    }

    async fn add_task(&self, row: &Row, keep: u32) -> Stored<()> {
        let add = self.sql(
            "INSERT INTO tasks (id, owner, context, state, skill, args, result, created, updated)
                SELECT ?1, id, ?3, ?4, ?5, ?6, ?7, ?8, ?9 FROM registrations WHERE id = ?2",
            vec![
                json!(row.id),
                json!(row.owner),
                json!(row.context),
                json!(row.state),
                json!(row.skill),
                json!(row.args),
                json!(row.result),
                json!(row.created),
                json!(row.updated),
            ],
        )?;
        let trim = self.sql(
            "DELETE FROM tasks WHERE id IN
                (SELECT id FROM tasks WHERE owner = ?1 ORDER BY updated DESC, id DESC LIMIT -1 OFFSET ?2)",
            vec![json!(row.owner), json!(keep)],
        )?;
        let done = self.0.batch(vec![add, trim]).await.map_err(lost)?;
        let added = done
            .first()
            .and_then(|r| r.meta().ok().flatten())
            .and_then(|m| m.changes);
        if added != Some(1) {
            return Err(StoreError);
        }
        if done.iter().all(D1Result::success) {
            Ok(())
        } else {
            Err(StoreError)
        }
    }

    async fn task(&self, owner: &str, id: &str) -> Stored<Option<Row>> {
        let sql = "SELECT * FROM tasks WHERE owner = ?1 AND id = ?2";
        self.sql(sql, vec![json!(owner), json!(id)])?
            .first(None)
            .await
            .map_err(lost)
    }

    async fn move_task(&self, row: &Row, from: &str, seen: u64) -> Stored<bool> {
        let sql = "UPDATE tasks SET state = ?3, args = ?4, result = ?5, updated = ?6
            WHERE owner = ?1 AND id = ?2 AND state = ?7 AND updated = ?8";
        let args = vec![
            json!(row.owner),
            json!(row.id),
            json!(row.state),
            json!(row.args),
            json!(row.result),
            json!(row.updated),
            json!(from),
            json!(seen),
        ];
        Ok(self.run(sql, args).await? > 0)
    }

    async fn tasks(&self, owner: &str, f: &Filter) -> Stored<(Vec<Row>, u32)> {
        let same = "FROM tasks WHERE owner = ?1 AND (?2 IS NULL OR context = ?2)
            AND (?3 IS NULL OR state = ?3) AND updated >= ?4";
        let args = vec![
            json!(owner),
            json!(f.context),
            json!(f.state),
            json!(f.since.unwrap_or(0)),
        ];
        let total: Option<Total> = self
            .sql(&format!("SELECT count(*) AS total {same}"), args.clone())?
            .first(None)
            .await
            .map_err(lost)?;
        let (at, id) = f.before.clone().unwrap_or((1 << 53, String::new()));
        let sql = format!(
            "SELECT id, owner, context, state, skill, args, created, updated,
                CASE WHEN ?8 = 1 OR state = 'failed' THEN result ELSE '' END AS result
                {same} AND (updated, id) < (?5, ?6) ORDER BY updated DESC, id DESC LIMIT ?7"
        );
        let args = [
            args,
            vec![
                json!(at),
                json!(id),
                json!(f.limit),
                json!(u8::from(f.results)),
            ],
        ]
        .concat();
        let rows = self
            .sql(&sql, args)?
            .all()
            .await
            .map_err(lost)?
            .results()
            .map_err(lost)?;
        Ok((rows, total.map(|t| t.total).ok_or(StoreError)?))
    }

    async fn clean(&self, now: u64) -> Stored<()> {
        let old = self.sql(
            "DELETE FROM registrations WHERE expires <= ?1",
            vec![json!(now)],
        )?;
        let all = vec![
            old,
            self.sql("DELETE FROM counters WHERE expires <= ?1", vec![json!(now)])?,
            self.sql(
                "DELETE FROM tokens WHERE expires <= ?1 OR owner NOT IN (SELECT id FROM registrations)",
                vec![json!(now)],
            )?,
            self.sql(
                "DELETE FROM tasks WHERE owner NOT IN (SELECT id FROM registrations)",
                vec![],
            )?,
        ];
        let done = self.0.batch(all).await.map_err(lost)?;
        if done.iter().all(D1Result::success) {
            Ok(())
        } else {
            Err(StoreError)
        }
    }
}

async fn read(req: &mut Request) -> Result<Ask> {
    let url = req.url()?;
    let mut headers: Vec<(String, String)> = req.headers().entries().collect();
    if !headers
        .iter()
        .any(|(n, _)| n.eq_ignore_ascii_case("a2a-version"))
        && let Some((_, v)) = url
            .query_pairs()
            .find(|(n, _)| n.eq_ignore_ascii_case("a2a-version"))
    {
        headers.push(("a2a-version".into(), v.into_owned()));
    }
    let ip = req.headers().get("cf-connecting-ip")?.unwrap_or_default();
    let mut body = Vec::new();
    if req.method() == Method::Post
        && let Ok(mut stream) = req.stream()
    {
        while let Some(chunk) = stream.next().await {
            body.extend(chunk?);
            if body.len() > MAX_BODY {
                break;
            }
        }
    }
    Ok(Ask {
        method: req.method().to_string(),
        path: url.path().to_string(),
        headers,
        ip,
        body,
    })
}

pub async fn serve(site: &'static Site, mut req: Request, env: Env) -> Result<Response> {
    if !PATHS.contains(&req.path().as_str()) {
        return Response::error("Not found", 404);
    }
    let start = Date::now().as_millis();
    let secret = env
        .secret(SECRET)
        .map(|s| s.to_string())
        .unwrap_or_default();
    if secret.len() < 32 {
        console_error!("{SECRET} is missing or short");
        return Response::error("Unavailable", 503);
    }
    let ask = read(&mut req).await?;
    let agent = Agent {
        site,
        secret: secret.as_bytes(),
        store: Database(env.d1(DATABASE)?),
        tools: Website {
            fetcher: match env.service(WEBSITE) {
                Err(_) if env.var(OVER_HTTPS).is_ok() => None,
                found => Some(found?),
            },
            origin: site.origin,
        },
        limits: Limiter(env.rate_limiter(LIMITER).ok()),
        now_ms: start,
    };
    let (res, event) = agent.handle(&ask).await;
    console_log!(
        "{}",
        json!({
            "event": event.kind,
            "detail": event.detail,
            "outcome": event.outcome,
            "status": res.status,
            "signedIn": event.signed_in,
            "ms": Date::now().as_millis() - start,
        })
    );
    let headers = Headers::new();
    for (name, value) in &res.headers {
        headers.set(name, value)?;
    }
    let out = if res.body.is_empty() {
        Response::empty()?
    } else {
        Response::ok(res.body)?
    };
    Ok(out.with_status(res.status).with_headers(headers))
}

pub async fn clean(env: Env) {
    let done = match env.d1(DATABASE) {
        Ok(db) => Database(db)
            .clean(Date::now().as_millis() / 1000)
            .await
            .is_ok(),
        Err(_) => false,
    };
    console_log!(
        "{}",
        json!({ "event": "agent_cleanup", "outcome": if done { "ok" } else { "error" } })
    );
}
