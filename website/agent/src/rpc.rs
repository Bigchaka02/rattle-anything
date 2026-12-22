use crate::auth::{Denied, READ, WRITE, random};
use crate::card::MODES;
use crate::http::{self, Request, Response};
use crate::site::{Kind, Param, Run, Skill};
use crate::store::{
    CANCELED, DAY, DONE, FAILED, Filter, LISTS_PER_DAY, LISTS_PER_SIGN_UP, MAX_TASKS, Row,
    SAVES_PER_DAY, SAVES_PER_SIGN_UP, Store, Token, WAITING,
};
use crate::{Agent, Event, Limits, MAX_RESULT, ToolError, Tools, text};
use a2a::{
    A2AError, Artifact, CancelTaskRequest, GetTaskRequest, ListTasksRequest, ListTasksResponse,
    Message, Part, PartContent, Role, SendMessageRequest, SendMessageResponse, Task, TaskState,
    TaskStatus, TypedDetail, methods,
};
use chrono::DateTime;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

const MAX_RESULTS: i32 = 10;

enum Stop {
    Error(A2AError),
    Http(Response),
}

impl From<A2AError> for Stop {
    fn from(e: A2AError) -> Self {
        Stop::Error(e)
    }
}

impl From<crate::store::StoreError> for Stop {
    fn from(_: crate::store::StoreError) -> Self {
        Stop::Error(A2AError::internal(
            "Saved tasks cannot be reached right now. Try again in a minute.",
        ))
    }
}

type Answer<T> = Result<T, Stop>;

enum Ran {
    Done(Value),
    Waiting,
    Failed(&'static str),
}

struct Ask {
    skill: Option<&'static Skill>,
    args: Map<String, Value>,
    text: String,
}

fn invalid(field: &str, why: impl Into<String>) -> Stop {
    let why = why.into();
    let detail = TypedDetail {
        type_url: a2a::BAD_REQUEST_TYPE.into(),
        value: HashMap::from([(
            "fieldViolations".to_string(),
            json!([{ "field": field, "description": why }]),
        )]),
    };
    Stop::Error(A2AError::invalid_params(why).with_details(vec![detail]))
}

fn params<T: DeserializeOwned>(value: Option<&Value>) -> Answer<T> {
    let value = value.cloned().unwrap_or_else(|| json!({}));
    if !value.is_object() {
        return Err(invalid("params", "params must be an object"));
    }
    serde_json::from_value(value)
        .map_err(|_| invalid("params", "params do not match the A2A 1.0 schema"))
}

fn no_tenant(tenant: &Option<String>) -> Answer<()> {
    match tenant {
        Some(t) if !t.is_empty() => Err(invalid(
            "tenant",
            "this agent has no tenants; leave tenant out",
        )),
        _ => Ok(()),
    }
}

fn slow_down(seconds: u64, why: &str) -> Stop {
    let body = json!({ "jsonrpc": "2.0", "error": { "code": -32000, "message": why } });
    Stop::Http(Response::json(429, body).with("retry-after", seconds.to_string()))
}

fn safe_id(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
}

fn accepted(modes: &Option<Vec<String>>) -> Answer<Vec<&'static str>> {
    let Some(modes) = modes.as_ref().filter(|m| !m.is_empty()) else {
        return Ok(MODES.to_vec());
    };
    let kept: Vec<&'static str> = MODES
        .into_iter()
        .filter(|ours| {
            modes.iter().any(|m| {
                let m = m.split(';').next().unwrap_or_default().trim();
                m == "*/*"
                    || m == *ours
                    || m.strip_suffix("/*")
                        .is_some_and(|k| ours.starts_with(&format!("{k}/")))
            })
        })
        .collect();
    if kept.is_empty() {
        Err(A2AError::content_type_not_supported().into())
    } else {
        Ok(kept)
    }
}

fn parts(value: &Value, modes: &[&str]) -> Vec<Part> {
    modes
        .iter()
        .map(|mode| match *mode {
            "text/plain" => Part::text(text::render(value)).with_media_type("text/plain"),
            _ => Part::data(value.clone()).with_media_type("application/json"),
        })
        .collect()
}

fn says(words: String) -> Option<Message> {
    Some(Message {
        message_id: format!("msg_{}", random(16)?),
        context_id: None,
        task_id: None,
        role: Role::Agent,
        parts: vec![Part::text(words).with_media_type("text/plain")],
        metadata: None,
        extensions: None,
        reference_task_ids: None,
    })
}

fn to_json(value: impl Serialize) -> Answer<Value> {
    serde_json::to_value(value)
        .map_err(|_| A2AError::internal("The answer could not be written.").into())
}

impl<S: Store, T: Tools, L: Limits> Agent<'_, S, T, L> {
    pub async fn rpc(&self, req: &Request, event: &mut Event) -> Response {
        event.kind = "agent_task";
        if !req.is_type("application/json") && !req.is_type("application/a2a+json") {
            return Response::json(
                415,
                json!({ "error": "Send JSON with content-type: application/json." }),
            );
        }
        if !self.limits.allow(&self.caller(req)).await {
            return http::too_many(60, "Too many requests in this minute.");
        }
        let reply = |id: Value, key: &str, body: Value| {
            let mut out = Map::from_iter([
                ("jsonrpc".to_string(), json!("2.0")),
                ("id".to_string(), id),
            ]);
            out.insert(key.into(), body);
            Response::json(200, Value::Object(out))
        };
        let failed = |id: Value, e: A2AError| reply(id, "error", json!(e.to_jsonrpc_error()));
        let Ok(call) = serde_json::from_slice::<Value>(&req.body) else {
            return failed(Value::Null, A2AError::parse_error("Invalid JSON payload"));
        };
        let id = match call.get("id") {
            Some(Value::String(s)) if s.len() <= 128 => json!(s),
            Some(Value::Number(n)) if n.is_i64() || n.is_u64() => json!(n),
            _ => Value::Null,
        };
        let method = call.get("method").and_then(Value::as_str);
        let (Some(method), false, Some("2.0")) = (
            method,
            id.is_null(),
            call.get("jsonrpc").and_then(Value::as_str),
        ) else {
            return failed(
                id,
                A2AError::invalid_request("Send one JSON-RPC 2.0 request with an id and a method"),
            );
        };
        event.detail = if methods::is_valid(method) {
            method.to_string()
        } else {
            "unknown".into()
        };
        event.signed_in = req.header("authorization").is_some();
        let version = req.header("a2a-version").unwrap_or_default();
        if version.splitn(3, '.').take(2).collect::<Vec<_>>().join(".") != a2a::VERSION {
            let shown = if version.is_empty() {
                "0.3 (no A2A-Version header)".into()
            } else {
                clip(version)
            };
            event.outcome = "refused";
            return failed(id, A2AError::version_not_supported(&shown));
        }
        let answer = match method {
            methods::SEND_MESSAGE => self.send(req, call.get("params"), event).await,
            methods::GET_TASK => self.get(req, call.get("params")).await,
            methods::LIST_TASKS => self.list(req, call.get("params")).await,
            methods::CANCEL_TASK => self.cancel(req, call.get("params")).await,
            methods::SEND_STREAMING_MESSAGE | methods::SUBSCRIBE_TO_TASK => Err(
                A2AError::unsupported_operation("This agent does not stream. Use SendMessage.")
                    .into(),
            ),
            methods::GET_EXTENDED_AGENT_CARD => {
                Err(A2AError::unsupported_operation("The public Agent Card is complete.").into())
            }
            methods::CREATE_PUSH_CONFIG
            | methods::GET_PUSH_CONFIG
            | methods::LIST_PUSH_CONFIGS
            | methods::DELETE_PUSH_CONFIG => {
                Err(A2AError::push_notification_not_supported().into())
            }
            _ => Err(A2AError::method_not_found(&clip(method)).into()),
        };
        match answer {
            Ok(result) => reply(id, "result", result),
            Err(Stop::Error(e)) => {
                event.outcome = "refused";
                failed(id, e)
            }
            Err(Stop::Http(res)) => {
                event.outcome = "refused";
                let mut body: Value = serde_json::from_str(&res.body).unwrap_or_default();
                body["id"] = id;
                Response {
                    body: body.to_string(),
                    ..res
                }
            }
        }
    }

    async fn owner(&self, req: &Request, scope: &'static str) -> Answer<Token> {
        let site = self.site.origin;
        let challenge =
            format!("Bearer resource_metadata=\"{site}/.well-known/oauth-protected-resource/a2a\"");
        let (status, why, reason, challenge) = match self.who(req, scope).await {
            Ok(token) => return Ok(token),
            Err(Denied::Unavailable) => return Err(crate::store::StoreError.into()),
            Err(Denied::Missing) => (
                401,
                "This method needs an access token.".to_string(),
                "UNAUTHENTICATED",
                format!("{challenge}, scope=\"{scope}\""),
            ),
            Err(Denied::Invalid) => (
                401,
                "The access token is wrong, expired or revoked.".to_string(),
                "UNAUTHENTICATED",
                format!("{challenge}, error=\"invalid_token\""),
            ),
            Err(Denied::Scope(s)) => (
                403,
                format!("This needs the scope {s}."),
                "PERMISSION_DENIED",
                format!("{challenge}, error=\"insufficient_scope\", scope=\"{s}\""),
            ),
        };
        let body = json!({
            "jsonrpc": "2.0",
            "error": {
                "code": -32000,
                "message": format!("{why} Sign-up steps: {site}/auth.md"),
                "data": [{
                    "@type": a2a::ERROR_INFO_TYPE,
                    "reason": reason,
                    "domain": site.trim_start_matches("https://"),
                }],
            },
        });
        Err(Stop::Http(
            Response::json(status, body).with("www-authenticate", challenge),
        ))
    }

    fn read(&self, message: &Message) -> Answer<Ask> {
        if message.role != Role::User {
            return Err(invalid("message.role", "role must be ROLE_USER"));
        }
        if !safe_id(&message.message_id) {
            return Err(invalid(
                "message.messageId",
                "messageId must be 1 to 128 letters, digits or -_.:",
            ));
        }
        if message.context_id.as_deref().is_some_and(|c| !safe_id(c)) {
            return Err(invalid(
                "message.contextId",
                "contextId must be 1 to 128 letters, digits or -_.:",
            ));
        }
        if !(1..=8).contains(&message.parts.len()) {
            return Err(invalid("message.parts", "send 1 to 8 parts"));
        }
        let mut ask = Ask {
            skill: None,
            args: Map::new(),
            text: String::new(),
        };
        let mut data = false;
        for part in &message.parts {
            let kind = part
                .media_type
                .as_deref()
                .map(|m| m.split(';').next().unwrap_or_default().trim());
            match &part.content {
                PartContent::Text(t)
                    if matches!(kind, None | Some("" | "text/plain" | "text/markdown")) =>
                {
                    ask.text.push_str(t);
                    ask.text.push('\n');
                }
                PartContent::Data(Value::Object(fields))
                    if matches!(kind, None | Some("" | "application/json")) && !data =>
                {
                    data = true;
                    for (name, value) in fields {
                        match (name.as_str(), value) {
                            ("skill", Value::String(id)) => {
                                ask.skill = Some(self.site.skill(id).ok_or_else(|| {
                                    let all: Vec<_> =
                                        self.site.skills.iter().map(|s| s.id).collect();
                                    invalid(
                                        "skill",
                                        format!("skill must be one of: {}", all.join(", ")),
                                    )
                                })?);
                            }
                            ("arguments", Value::Object(args)) => ask.args = args.clone(),
                            _ => {
                                return Err(invalid(
                                    "message.parts.data",
                                    "a data part holds only skill (text) and arguments (object)",
                                ));
                            }
                        }
                    }
                }
                PartContent::Data(_) if matches!(kind, None | Some("" | "application/json")) => {
                    return Err(invalid(
                        "message.parts.data",
                        "send one data part, and make it an object",
                    ));
                }
                _ => return Err(A2AError::content_type_not_supported().into()),
            }
        }
        if ask.text.chars().count() > 4000 {
            return Err(invalid(
                "message.parts.text",
                "text can hold up to 4000 characters",
            ));
        }
        if !data && ask.text.trim().is_empty() {
            return Err(invalid("message.parts", "the message is empty"));
        }
        Ok(ask)
    }

    async fn send(&self, req: &Request, raw: Option<&Value>, event: &mut Event) -> Answer<Value> {
        let owner = match req.header("authorization") {
            Some(_) => Some(self.owner(req, WRITE).await?),
            None => None,
        };
        let SendMessageRequest {
            message,
            configuration,
            tenant,
            ..
        } = params(raw)?;
        no_tenant(&tenant)?;
        let config = configuration.as_ref();
        if config.is_some_and(|c| c.task_push_notification_config.is_some()) {
            return Err(A2AError::push_notification_not_supported().into());
        }
        if config.and_then(|c| c.history_length).is_some_and(|n| n < 0) {
            return Err(invalid(
                "configuration.historyLength",
                "historyLength cannot be negative",
            ));
        }
        let modes = accepted(&config.and_then(|c| c.accepted_output_modes.clone()))?;
        let ask = self.read(&message)?;
        if let Some(task) = message.task_id.as_deref().filter(|t| !t.is_empty()) {
            let owner = match owner {
                Some(o) => o,
                None => self.owner(req, WRITE).await?,
            };
            return self
                .resume(
                    &owner,
                    task,
                    message.context_id.as_deref(),
                    ask,
                    &modes,
                    event,
                )
                .await;
        }
        let skill = ask
            .skill
            .unwrap_or_else(|| text::route(self.site, &ask.text));
        event.detail = skill.id.into();
        let mut args = if ask.skill.is_none() || ask.args.is_empty() {
            let all: Vec<&'static Param> = skill.params.iter().collect();
            text::fill(&all, &ask.text)
        } else {
            Map::new()
        };
        args.extend(
            skill
                .check(&ask.args)
                .map_err(|why| invalid("arguments", why))?,
        );
        if let Some(owner) = &owner {
            self.may_save(owner).await?;
        }
        let ran = self.run(skill, &mut args, &ask.text).await?;
        event.outcome = outcome(&ran);
        let Some(owner) = owner else {
            let (parts, waiting) = match ran {
                Ran::Done(value) => (parts(&value, &modes), false),
                Ran::Waiting => (
                    vec![Part::text(text::question(skill, &args)).with_media_type("text/plain")],
                    true,
                ),
                Ran::Failed(why) => return Err(A2AError::internal(why).into()),
            };
            let mut message =
                says(String::new()).ok_or_else(|| A2AError::internal("No random source"))?;
            message.parts = parts;
            message.context_id = context(message_context(raw));
            message.metadata = Some(HashMap::from([
                ("skill".into(), json!(skill.id)),
                ("needsInput".into(), json!(waiting)),
            ]));
            return to_json(SendMessageResponse::Message(message));
        };
        let no_random = || A2AError::internal("No random source");
        let id = random(16)
            .map(|r| format!("task_{r}"))
            .ok_or_else(no_random)?;
        let context = match message.context_id.filter(|c| !c.is_empty()) {
            Some(c) => c,
            None => random(16)
                .map(|r| format!("ctx_{r}"))
                .ok_or_else(no_random)?,
        };
        let mut row = Row {
            id,
            owner: owner.owner.clone(),
            context,
            state: String::new(),
            skill: skill.id.into(),
            args: Value::Object(args).to_string(),
            result: String::new(),
            created: self.now_ms,
            updated: self.now_ms,
        };
        settle(&mut row, ran);
        self.store.add_task(&row, MAX_TASKS).await?;
        to_json(SendMessageResponse::Task(self.task(&row, &modes)?))
    }

    async fn resume(
        &self,
        owner: &Token,
        id: &str,
        context: Option<&str>,
        ask: Ask,
        modes: &[&str],
        event: &mut Event,
    ) -> Answer<Value> {
        let mut row = self.find(owner, id).await?;
        if context.is_some_and(|c| !c.is_empty() && c != row.context) {
            return Err(invalid(
                "message.contextId",
                "contextId does not belong to this task",
            ));
        }
        if row.state != WAITING {
            return Err(A2AError::unsupported_operation(
                "This task has ended. Send a new message without taskId.",
            )
            .into());
        }
        let skill = self
            .site
            .skill(&row.skill)
            .ok_or_else(|| A2AError::task_not_found(id))?;
        event.detail = skill.id.into();
        if ask.skill.is_some_and(|s| s.id != skill.id) {
            return Err(invalid("skill", format!("this task runs {}", skill.id)));
        }
        let mut args: Map<String, Value> = serde_json::from_str(&row.args).unwrap_or_default();
        args.extend(text::fill(&skill.missing(&args), &ask.text));
        let missing = skill.missing(&args);
        if ask.args.is_empty()
            && let [only] = missing.as_slice()
            && matches!(only.kind, Kind::Text(_) | Kind::Note(_) | Kind::Known(_))
            && !ask.text.trim().is_empty()
        {
            let value = only
                .check(&json!(ask.text.trim()))
                .map_err(|why| invalid(only.name, why))?;
            args.insert(only.name.into(), value);
        }
        args.extend(
            skill
                .check(&ask.args)
                .map_err(|why| invalid("arguments", why))?,
        );
        self.may_save(owner).await?;
        let ran = self.run(skill, &mut args, &ask.text).await?;
        event.outcome = outcome(&ran);
        let seen = row.updated;
        row.args = Value::Object(args).to_string();
        row.updated = self.now_ms.max(seen + 1);
        settle(&mut row, ran);
        if !self.store.move_task(&row, WAITING, seen).await? {
            return Err(A2AError::unsupported_operation(
                "This task changed meanwhile. Read it again.",
            )
            .into());
        }
        to_json(SendMessageResponse::Task(self.task(&row, modes)?))
    }

    async fn run(
        &self,
        skill: &'static Skill,
        args: &mut Map<String, Value>,
        text: &str,
    ) -> Answer<Ran> {
        let search = skill.params.iter().find(|p| matches!(p.kind, Kind::Search));
        let mut tries = vec![args.clone()];
        if let Some(param) = search
            && !args.contains_key(param.name)
            && param.required
        {
            let queries = text::queries(text);
            if !queries.is_empty() {
                tries = queries
                    .into_iter()
                    .map(|q| {
                        let mut next = args.clone();
                        next.insert(param.name.into(), json!(q));
                        next
                    })
                    .collect();
            }
        }
        if !skill.missing(&tries[0]).is_empty() {
            return Ok(Ran::Waiting);
        }
        let last = tries.len() - 1;
        for (i, next) in tries.into_iter().enumerate() {
            let value = match self.once(skill, &next).await {
                Ok(v) => v,
                Err(ToolError::Invalid(why)) => return Err(invalid("arguments", why)),
                Err(ToolError::Unavailable) => {
                    return Ok(Ran::Failed(
                        "The published data cannot be read right now. Try again in a minute.",
                    ));
                }
            };
            let empty = value
                .get("results")
                .and_then(Value::as_array)
                .is_some_and(Vec::is_empty);
            if empty && i < last {
                continue;
            }
            *args = next;
            if value.to_string().len() > MAX_RESULT {
                return Ok(Ran::Failed(
                    "The answer is too large. Narrow it with the skill's arguments.",
                ));
            }
            return Ok(Ran::Done(value));
        }
        unreachable!("the last try always returns")
    }

    async fn once(&self, skill: &Skill, args: &Map<String, Value>) -> Result<Value, ToolError> {
        match skill.run {
            Run::Local(make) => Ok(make(args)),
            Run::Tool(tool) => self.tools.call(tool, args).await,
            Run::ToolAndPage { tool, page } => {
                let mut value = self.tools.call(tool, args).await?;
                let body: String = self
                    .tools
                    .page(&format!("{page}.md"))
                    .await?
                    .chars()
                    .take(4500)
                    .collect();
                if let Some(map) = value.as_object_mut() {
                    map.insert(
                        "also".into(),
                        json!({ "url": format!("{}{page}", self.site.origin), "excerpt": body }),
                    );
                }
                Ok(value)
            }
        }
    }

    async fn may_save(&self, owner: &Token) -> Answer<()> {
        self.within(
            "saves",
            owner,
            SAVES_PER_SIGN_UP,
            SAVES_PER_DAY,
            "Too many saved tasks today.",
        )
        .await
    }

    async fn within(&self, what: &str, owner: &Token, own: u32, all: u32, why: &str) -> Answer<()> {
        if self.within_a_day(what, &owner.owner, own, all).await? {
            return Ok(());
        }
        Err(slow_down(DAY - self.now() % DAY, why))
    }

    async fn find(&self, owner: &Token, id: &str) -> Answer<Row> {
        let found = if safe_id(id) {
            self.store.task(&owner.owner, id).await?
        } else {
            None
        };
        found.ok_or_else(|| A2AError::task_not_found(&clip(id)).into())
    }

    async fn get(&self, req: &Request, raw: Option<&Value>) -> Answer<Value> {
        let owner = self.owner(req, READ).await?;
        let GetTaskRequest {
            id,
            history_length,
            tenant,
        } = params(raw)?;
        no_tenant(&tenant)?;
        if history_length.is_some_and(|n| n < 0) {
            return Err(invalid("historyLength", "historyLength cannot be negative"));
        }
        let row = self.find(&owner, &id).await?;
        to_json(self.task(&row, &MODES)?)
    }

    async fn cancel(&self, req: &Request, raw: Option<&Value>) -> Answer<Value> {
        let owner = self.owner(req, WRITE).await?;
        let CancelTaskRequest { id, tenant, .. } = params(raw)?;
        no_tenant(&tenant)?;
        let mut row = self.find(&owner, &id).await?;
        let seen = row.updated;
        let open = row.state == WAITING;
        row.state = CANCELED.into();
        row.updated = self.now_ms.max(seen + 1);
        if !open || !self.store.move_task(&row, WAITING, seen).await? {
            return Err(A2AError::task_not_cancelable(&id).into());
        }
        to_json(self.task(&row, &MODES)?)
    }

    async fn list(&self, req: &Request, raw: Option<&Value>) -> Answer<Value> {
        let owner = self.owner(req, READ).await?;
        self.within(
            "lists",
            &owner,
            LISTS_PER_SIGN_UP,
            LISTS_PER_DAY,
            "Too many lists today.",
        )
        .await?;
        let ask: ListTasksRequest = params(raw)?;
        no_tenant(&ask.tenant)?;
        let size = ask.page_size.unwrap_or(50);
        if !(1..=100).contains(&size) {
            return Err(invalid("pageSize", "pageSize must be from 1 to 100"));
        }
        let results = ask.include_artifacts == Some(true);
        let size = size.min(if results {
            MAX_RESULTS
        } else {
            MAX_TASKS as i32
        });
        if ask.history_length.is_some_and(|n| n < 0) {
            return Err(invalid("historyLength", "historyLength cannot be negative"));
        }
        let before = match ask.page_token.as_deref().filter(|t| !t.is_empty()) {
            None => None,
            Some(t) => Some(
                t.split_once('~')
                    .and_then(|(at, id)| {
                        Some((
                            at.parse::<u64>().ok().filter(|n| *n < 1 << 53)?,
                            id.to_string(),
                        ))
                    })
                    .filter(|(_, id)| safe_id(id))
                    .ok_or_else(|| {
                        invalid("pageToken", "pageToken must come from an earlier answer")
                    })?,
            ),
        };
        let state = match ask.status {
            None | Some(TaskState::Unspecified) => None,
            Some(TaskState::Completed) => Some(DONE),
            Some(TaskState::InputRequired) => Some(WAITING),
            Some(TaskState::Failed) => Some(FAILED),
            Some(TaskState::Canceled) => Some(CANCELED),
            Some(_) => Some("none"),
        };
        let filter = Filter {
            context: ask.context_id.filter(|c| !c.is_empty()),
            state: state.map(str::to_string),
            since: ask
                .status_timestamp_after
                .map(|t| t.timestamp_millis().max(0) as u64),
            before,
            limit: size as u32 + 1,
            results,
        };
        let (mut rows, total) = self.store.tasks(&owner.owner, &filter).await?;
        let more = rows.len() > size as usize;
        rows.truncate(size as usize);
        let next = rows
            .last()
            .filter(|_| more)
            .map(|r| format!("{}~{}", r.updated, r.id))
            .unwrap_or_default();
        let mut tasks = Vec::new();
        for row in &rows {
            tasks.push(self.task(row, &MODES)?);
        }
        to_json(ListTasksResponse {
            tasks,
            next_page_token: next,
            page_size: size,
            total_size: total as i32,
        })
    }

    fn task(&self, row: &Row, modes: &[&str]) -> Answer<Task> {
        let args: Map<String, Value> = serde_json::from_str(&row.args).unwrap_or_default();
        let (state, words) = match row.state.as_str() {
            DONE => (TaskState::Completed, None),
            CANCELED => (TaskState::Canceled, None),
            WAITING => (
                TaskState::InputRequired,
                self.site
                    .skill(&row.skill)
                    .map(|s| text::question(s, &args)),
            ),
            _ => (TaskState::Failed, Some(row.result.clone())),
        };
        let message = words.and_then(says).map(|mut m| {
            m.message_id = format!("{}-status", row.id);
            m.task_id = Some(row.id.clone());
            m.context_id = Some(row.context.clone());
            m
        });
        let artifacts = (state == TaskState::Completed && !row.result.is_empty()).then(|| {
            let value: Value = serde_json::from_str(&row.result).unwrap_or_default();
            vec![Artifact {
                artifact_id: "result".into(),
                name: Some(row.skill.clone()),
                description: None,
                parts: parts(&value, modes),
                metadata: None,
                extensions: None,
            }]
        });
        Ok(Task {
            id: row.id.clone(),
            context_id: row.context.clone(),
            status: TaskStatus {
                state,
                message,
                timestamp: DateTime::from_timestamp_millis(row.updated as i64),
            },
            artifacts,
            history: None,
            metadata: Some(HashMap::from([
                ("skill".into(), json!(row.skill)),
                ("arguments".into(), Value::Object(args)),
            ])),
        })
    }
}

fn message_context(raw: Option<&Value>) -> Option<&str> {
    raw?.get("message")?.get("contextId")?.as_str()
}

fn context(given: Option<&str>) -> Option<String> {
    given.filter(|c| !c.is_empty()).map(str::to_string)
}

fn clip(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(64).collect()
}

fn outcome(ran: &Ran) -> &'static str {
    match ran {
        Ran::Done(_) => "ok",
        Ran::Waiting => "needs_input",
        Ran::Failed(_) => "error",
    }
}

fn settle(row: &mut Row, ran: Ran) {
    let (state, result) = match ran {
        Ran::Done(value) => (DONE, value.to_string()),
        Ran::Waiting => (WAITING, String::new()),
        Ran::Failed(why) => (FAILED, why.to_string()),
    };
    row.state = state.into();
    row.result = result;
}
