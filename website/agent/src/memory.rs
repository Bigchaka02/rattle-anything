use crate::store::*;
use std::cell::RefCell;

#[derive(Default)]
pub struct Memory {
    counters: RefCell<Vec<(String, u32, u64)>>,
    registrations: RefCell<Vec<(String, u64)>>,
    tokens: RefCell<Vec<(String, Token, u64)>>,
    tasks: RefCell<Vec<Row>>,
}

impl Memory {
    fn active(&self, id: &str, now: u64) -> bool {
        self.registrations
            .borrow()
            .iter()
            .any(|(r, expires)| r == id && *expires > now)
    }

    pub fn dump(&self) -> String {
        format!(
            "{:?} {:?} {:?} {:?}",
            self.counters.borrow(),
            self.registrations.borrow(),
            self.tokens.borrow(),
            self.tasks.borrow()
        )
    }
}

impl Store for &Memory {
    async fn total(&self, key: &str) -> Stored<u32> {
        Ok(self
            .counters
            .borrow()
            .iter()
            .find(|(k, ..)| k == key)
            .map_or(0, |(_, n, _)| *n))
    }

    async fn count(&self, key: &str, most: u32, expires: u64) -> Stored<bool> {
        let mut all = self.counters.borrow_mut();
        if let Some(found) = all.iter_mut().find(|(k, ..)| k == key) {
            let room = found.1 < most;
            found.1 += u32::from(room);
            return Ok(room);
        }
        all.push((key.into(), 1, expires));
        Ok(true)
    }

    async fn register(&self, id: &str, _now: u64, expires: u64) -> Stored<()> {
        self.registrations.borrow_mut().push((id.into(), expires));
        Ok(())
    }

    async fn registered(&self, id: &str, now: u64) -> Stored<bool> {
        Ok(self.active(id, now))
    }

    async fn forget(&self, id: &str) -> Stored<()> {
        self.registrations.borrow_mut().retain(|(r, _)| r != id);
        self.tokens.borrow_mut().retain(|(_, t, _)| t.owner != id);
        self.tasks.borrow_mut().retain(|t| t.owner != id);
        Ok(())
    }

    async fn add_token(&self, hash: &str, token: &Token, expires: u64) -> Stored<()> {
        self.tokens
            .borrow_mut()
            .push((hash.into(), token.clone(), expires));
        Ok(())
    }

    async fn token(&self, hash: &str, now: u64) -> Stored<Option<Token>> {
        let found = self
            .tokens
            .borrow()
            .iter()
            .find(|(h, _, e)| h == hash && *e > now)
            .map(|(_, t, _)| t.clone());
        Ok(found.filter(|t| self.active(&t.owner, now)))
    }

    async fn drop_token(&self, hash: &str) -> Stored<()> {
        self.tokens.borrow_mut().retain(|(h, ..)| h != hash);
        Ok(())
    }

    async fn add_task(&self, row: &Row, keep: u32) -> Stored<()> {
        let mut all = self.tasks.borrow_mut();
        all.push(row.clone());
        all.sort_by(|a, b| (b.updated, &b.id).cmp(&(a.updated, &a.id)));
        let mut kept = 0;
        all.retain(|t| {
            kept += u32::from(t.owner == row.owner);
            t.owner != row.owner || kept <= keep
        });
        Ok(())
    }

    async fn task(&self, owner: &str, id: &str) -> Stored<Option<Row>> {
        Ok(self
            .tasks
            .borrow()
            .iter()
            .find(|t| t.owner == owner && t.id == id)
            .cloned())
    }

    async fn move_task(&self, row: &Row, from: &str, seen: u64) -> Stored<bool> {
        let mut all = self.tasks.borrow_mut();
        let found = all.iter_mut().find(|t| {
            t.owner == row.owner && t.id == row.id && t.state == from && t.updated == seen
        });
        Ok(found.map(|t| *t = row.clone()).is_some())
    }

    async fn tasks(&self, owner: &str, f: &Filter) -> Stored<(Vec<Row>, u32)> {
        let mut all: Vec<Row> = self
            .tasks
            .borrow()
            .iter()
            .filter(|t| {
                t.owner == owner
                    && f.context.as_ref().is_none_or(|c| *c == t.context)
                    && f.state.as_ref().is_none_or(|s| *s == t.state)
                    && f.since.is_none_or(|s| t.updated >= s)
            })
            .cloned()
            .collect();
        all.sort_by(|a, b| (b.updated, &b.id).cmp(&(a.updated, &a.id)));
        let total = all.len() as u32;
        if let Some((updated, id)) = &f.before {
            all.retain(|t| (t.updated, &t.id) < (*updated, id));
        }
        all.truncate(f.limit as usize);
        if !f.results {
            all.iter_mut()
                .filter(|t| t.state != FAILED)
                .for_each(|t| t.result.clear());
        }
        Ok((all, total))
    }

    async fn clean(&self, now: u64) -> Stored<()> {
        self.counters.borrow_mut().retain(|(_, _, e)| *e > now);
        self.registrations.borrow_mut().retain(|(_, e)| *e > now);
        self.tokens
            .borrow_mut()
            .retain(|(_, t, e)| *e > now && self.active(&t.owner, now));
        self.tasks
            .borrow_mut()
            .retain(|t| self.active(&t.owner, now));
        Ok(())
    }
}
