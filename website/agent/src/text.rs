use crate::site::{Kind, Param, Site, Skill};
use serde_json::{Map, Value};

const MAX_TRIES: usize = 3;

const STOP: &[&str] = &[
    "a", "about", "all", "an", "and", "any", "are", "as", "at", "be", "by", "can", "could", "do",
    "does", "for", "from", "get", "give", "has", "have", "how", "i", "in", "into", "is", "it",
    "its", "me", "my", "of", "on", "or", "please", "show", "tell", "that", "the", "their", "there",
    "these", "this", "to", "use", "want", "was", "we", "what", "when", "where", "which", "who",
    "why", "will", "with", "would", "you", "your",
];

pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || matches!(c, '+' | '#' | '.' | '-')))
        .map(|w| w.trim_matches(|c| matches!(c, '.' | '-')).to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

fn has(text: &[String], phrase: &str) -> bool {
    let phrase = words(phrase);
    !phrase.is_empty() && text.windows(phrase.len()).any(|w| w == phrase)
}

pub fn route(site: &Site, text: &str) -> &'static Skill {
    let said = words(text);
    let mut best: Option<(&'static Skill, usize)> = None;
    for skill in site.skills {
        let score = skill
            .words
            .iter()
            .filter(|w| has(&said, w))
            .map(|w| w.split(' ').count())
            .sum();
        if score > best.map_or(0, |(_, b)| b) {
            best = Some((skill, score));
        }
    }
    best.map(|(s, _)| s)
        .or_else(|| site.skill(site.fallback))
        .expect("the fallback skill exists")
}

pub fn fill(params: &[&'static Param], text: &str) -> Map<String, Value> {
    let said = words(text);
    let mut out = Map::new();
    for param in params {
        let found = match param.kind {
            Kind::Choice(all) | Kind::Known(all) => all
                .iter()
                .filter(|c| has(&said, c))
                .max_by_key(|c| c.len())
                .map(|c| Value::from(*c)),
            Kind::Date => said
                .iter()
                .find(|w| param.check(&Value::from(w.as_str())).is_ok())
                .map(|w| Value::from(w.as_str())),
            _ => None,
        };
        if let Some(value) = found {
            out.insert(param.name.into(), value);
        }
    }
    out
}

pub fn queries(text: &str) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for w in words(text) {
        if !STOP.contains(&w.as_str()) && !kept.contains(&w) && w.chars().count() <= 40 {
            kept.push(w);
        }
    }
    kept.truncate(6);
    let mut longest = kept.clone();
    longest.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    let mut tries: Vec<Vec<String>> = vec![kept.clone(), longest.iter().take(2).cloned().collect()];
    tries.extend(longest.into_iter().map(|w| vec![w]));
    let mut out: Vec<String> = Vec::new();
    for some in tries {
        let next: Vec<&str> = kept
            .iter()
            .filter(|w| some.contains(w))
            .map(String::as_str)
            .collect();
        let next: String = next.join(" ").chars().take(160).collect();
        if !next.is_empty() && !out.contains(&next) && out.len() < MAX_TRIES {
            out.push(next);
        }
    }
    out
}

pub fn question(skill: &Skill, args: &Map<String, Value>) -> String {
    let parts: Vec<String> = skill
        .missing(args)
        .iter()
        .map(|p| format!("{} ({})", p.name, p.about))
        .collect();
    format!(
        "To run {}, send a data part with arguments for: {}.",
        skill.id,
        parts.join("; ")
    )
}

pub fn render(value: &Value) -> String {
    let mut out = String::new();
    write(value, 0, &mut out);
    out.trim().to_string()
}

fn write(value: &Value, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                match v {
                    Value::Object(m) if !m.is_empty() => {
                        out.push_str(&format!("{pad}{k}:\n"));
                        write(v, depth + 1, out);
                    }
                    Value::Array(a) if !a.is_empty() => {
                        out.push_str(&format!("{pad}{k}:\n"));
                        write(v, depth + 1, out);
                    }
                    Value::Array(_) => out.push_str(&format!("{pad}{k}: none\n")),
                    Value::Object(_) | Value::Null => {}
                    _ => out.push_str(&format!("{pad}{k}: {}\n", scalar(v))),
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                match item {
                    Value::Object(_) | Value::Array(_) => {
                        let mut inner = String::new();
                        write(item, depth + 1, &mut inner);
                        out.push_str(&format!("{pad}- {}\n", inner.trim()));
                    }
                    _ => out.push_str(&format!("{pad}- {}\n", scalar(item))),
                }
            }
        }
        _ => out.push_str(&format!("{pad}{}\n", scalar(value))),
    }
}

fn scalar(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}
