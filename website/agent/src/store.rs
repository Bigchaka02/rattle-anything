use serde::{Deserialize, Serialize};

pub const DAY: u64 = 86_400;
pub const REGISTRATION_SECONDS: u64 = 30 * DAY;
pub const TOKEN_SECONDS: u64 = 3600;
pub const MAX_TASKS: u32 = 50;
pub const SAVES_PER_SIGN_UP: u32 = 200;
pub const SAVES_PER_DAY: u32 = 2000;
pub const LISTS_PER_SIGN_UP: u32 = 200;
pub const LISTS_PER_DAY: u32 = 5000;
pub const TOKENS_PER_SIGN_UP: u32 = 100;
pub const TOKENS_PER_DAY: u32 = 2000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError;

pub type Stored<T> = Result<T, StoreError>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    pub owner: String,
    pub scope: String,
}

impl Token {
    pub fn allows(&self, scope: &str) -> bool {
        self.scope.split(' ').any(|s| s == scope)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub id: String,
    pub owner: String,
    pub context: String,
    pub state: String,
    pub skill: String,
    pub args: String,
    pub result: String,
    pub created: u64,
    pub updated: u64,
}

pub const WAITING: &str = "waiting";
pub const DONE: &str = "done";
pub const FAILED: &str = "failed";
pub const CANCELED: &str = "canceled";

#[derive(Debug, Clone, Default)]
pub struct Filter {
    pub context: Option<String>,
    pub state: Option<String>,
    pub since: Option<u64>,
    pub before: Option<(u64, String)>,
    pub limit: u32,
    pub results: bool,
}

#[allow(async_fn_in_trait)]
pub trait Store {
    async fn total(&self, key: &str) -> Stored<u32>;
    async fn count(&self, key: &str, most: u32, expires: u64) -> Stored<bool>;
    async fn register(&self, id: &str, now: u64, expires: u64) -> Stored<()>;
    async fn registered(&self, id: &str, now: u64) -> Stored<bool>;
    async fn forget(&self, id: &str) -> Stored<()>;
    async fn add_token(&self, hash: &str, token: &Token, expires: u64) -> Stored<()>;
    async fn token(&self, hash: &str, now: u64) -> Stored<Option<Token>>;
    async fn drop_token(&self, hash: &str) -> Stored<()>;
    async fn add_task(&self, row: &Row, keep: u32) -> Stored<()>;
    async fn task(&self, owner: &str, id: &str) -> Stored<Option<Row>>;
    async fn move_task(&self, row: &Row, from: &str, seen: u64) -> Stored<bool>;
    async fn tasks(&self, owner: &str, filter: &Filter) -> Stored<(Vec<Row>, u32)>;
    async fn clean(&self, now: u64) -> Stored<()>;
}
