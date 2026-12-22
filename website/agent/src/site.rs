use serde_json::{Map, Value};

pub struct Site {
    pub origin: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub version: &'static str,
    pub provider: &'static str,
    pub provider_url: &'static str,
    pub docs: &'static str,
    pub icon: &'static str,
    pub saving: &'static str,
    pub fallback: &'static str,
    pub skills: &'static [Skill],
}

impl Site {
    pub fn skill(&self, id: &str) -> Option<&'static Skill> {
        self.skills.iter().find(|s| s.id == id)
    }

    pub fn endpoint(&self) -> String {
        format!("{}{}", self.origin, crate::A2A_PATH)
    }
}

pub struct Skill {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub tags: &'static [&'static str],
    pub examples: &'static [&'static str],
    pub words: &'static [&'static str],
    pub params: &'static [Param],
    pub run: Run,
}

pub enum Run {
    Tool(&'static str),
    ToolAndPage {
        tool: &'static str,
        page: &'static str,
    },
    Local(fn(&Map<String, Value>) -> Value),
}

pub struct Param {
    pub name: &'static str,
    pub about: &'static str,
    pub required: bool,
    pub kind: Kind,
}

pub enum Kind {
    Text(usize),
    Note(usize),
    Search,
    Choice(&'static [&'static str]),
    Known(&'static [&'static str]),
    Number(u64, u64),
    Flag,
    Date,
}

impl Param {
    pub fn check(&self, value: &Value) -> Result<Value, String> {
        let bad = |want: String| Err(format!("{} must be {want}", self.name));
        match self.kind {
            Kind::Flag => match value {
                Value::Bool(_) => Ok(value.clone()),
                _ => bad("true or false".into()),
            },
            Kind::Number(min, max) => match value.as_f64() {
                Some(n) if n.fract() == 0.0 && n >= min as f64 && n <= max as f64 => {
                    Ok(Value::from(n as u64))
                }
                _ => bad(format!("a whole number from {min} to {max}")),
            },
            Kind::Choice(all) => match value.as_str() {
                Some(v) => match all.iter().find(|c| c.eq_ignore_ascii_case(v.trim())) {
                    Some(found) => Ok(Value::from(*found)),
                    None => bad(format!("one of: {}", all.join(", "))),
                },
                None => bad(format!("one of: {}", all.join(", "))),
            },
            Kind::Date => match value.as_str() {
                Some(v)
                    if v.len() == 10
                        && chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d").is_ok() =>
                {
                    Ok(Value::from(v))
                }
                _ => bad("a date such as 2027-03-21".into()),
            },
            Kind::Text(_) | Kind::Note(_) | Kind::Search | Kind::Known(_) => {
                let max = if let Kind::Text(max) | Kind::Note(max) = self.kind {
                    max
                } else {
                    160
                };
                if matches!(self.kind, Kind::Note(_)) && value.as_str().is_some_and(personal) {
                    return bad("text without email addresses or phone numbers".into());
                }
                match value.as_str().map(str::trim) {
                    Some(v)
                        if !v.is_empty() && v.chars().count() <= max && !v.chars().any(hidden) =>
                    {
                        Ok(Value::from(v))
                    }
                    _ => bad(format!("text of 1 to {max} characters")),
                }
            }
        }
    }
}

fn personal(text: &str) -> bool {
    let is_date = |w: &&str| chrono::NaiveDate::parse_from_str(w, "%Y-%m-%d").is_ok();
    let words: Vec<&str> = text.split_whitespace().filter(|w| !is_date(w)).collect();
    let mail = words.iter().any(|w| {
        w.split_once('@')
            .is_some_and(|(_, host)| host.contains('.'))
    });
    let mut digits = 0;
    let phone = words.join(" ").chars().any(|c| {
        match c {
            '0'..='9' => digits += 1,
            ' ' | '-' | '(' | ')' | '+' | '.' | '/' => {}
            _ => digits = 0,
        }
        digits >= 10
    });
    mail || phone
}

fn hidden(c: char) -> bool {
    (c.is_control() && c != '\n')
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

impl Skill {
    pub fn check(&self, args: &Map<String, Value>) -> Result<Map<String, Value>, String> {
        let mut out = Map::new();
        for (name, value) in args {
            let Some(param) = self.params.iter().find(|p| p.name == name) else {
                let known: Vec<_> = self.params.iter().map(|p| p.name).collect();
                return Err(if known.is_empty() {
                    format!("{} takes no arguments", self.id)
                } else {
                    format!("{} accepts only: {}", self.id, known.join(", "))
                });
            };
            out.insert(name.clone(), param.check(value)?);
        }
        Ok(out)
    }

    pub fn missing(&self, args: &Map<String, Value>) -> Vec<&'static Param> {
        self.params
            .iter()
            .filter(|p| p.required && !args.contains_key(p.name))
            .collect()
    }
}
