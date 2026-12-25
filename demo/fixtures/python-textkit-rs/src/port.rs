#![forbid(unsafe_code)]

use serde_json::{Map, Value};
use unicode_general_category::{GeneralCategory as G, get_general_category};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

fn is_alnum(c: char) -> bool {
    matches!(
        get_general_category(c),
        G::UppercaseLetter
            | G::LowercaseLetter
            | G::TitlecaseLetter
            | G::ModifierLetter
            | G::OtherLetter
            | G::DecimalNumber
            | G::LetterNumber
            | G::OtherNumber
    )
}

fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

pub fn slugify(
    text: String,
    sep: Option<String>,
    max_length: Option<i64>,
) -> Result<String, String> {
    let sep = sep.unwrap_or_else(|| "-".into());
    let ascii_only: String = text
        .nfkd()
        .filter(|c| canonical_combining_class(*c) == 0)
        .collect();
    let lowered = ascii_only.to_lowercase();
    let words: Vec<&str> = lowered
        .split(|c: char| !(is_alnum(c) || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    let mut slug = words.join(&sep);
    if let Some(max) = max_length {
        let chars: Vec<char> = slug.chars().collect();
        let len = chars.len() as i64;
        let end = if max < 0 {
            (len + max).max(0)
        } else {
            max.min(len)
        };
        slug = chars[..end as usize].iter().collect();
        let strip: Vec<char> = sep.chars().collect();
        slug = slug.trim_end_matches(|c| strip.contains(&c)).to_string();
    }
    Ok(slug)
}

pub fn word_counts(text: String, min_length: i64) -> Result<serde_json::Value, String> {
    let mut counts = Map::new();
    for word in text.split(is_space).filter(|w| !w.is_empty()) {
        let word = word
            .trim_matches(|c| ".,;:!?\"'()".contains(c))
            .to_lowercase();
        if word.chars().count() as i64 >= min_length {
            let n = counts.get(&word).and_then(Value::as_i64).unwrap_or(0);
            counts.insert(word, Value::from(n + 1));
        }
    }
    Ok(Value::Object(counts))
}

pub fn chunk(items: Vec<i64>, size: i64) -> Result<Vec<Vec<i64>>, String> {
    if size <= 0 {
        return Err("ValueError: size must be positive".into());
    }
    Ok(items
        .chunks(usize::try_from(size).unwrap_or(usize::MAX))
        .map(<[i64]>::to_vec)
        .collect())
}

pub fn page_count(total: i64, per_page: i64) -> Result<i64, String> {
    if per_page == 0 {
        return Err("ZeroDivisionError: integer division or modulo by zero".into());
    }
    let (a, b) = (-i128::from(total), i128::from(per_page));
    let mut q = a / b;
    if a % b != 0 && ((a < 0) != (b < 0)) {
        q -= 1;
    }
    i64::try_from(-q).map_err(|_| "OverflowError: result does not fit in 64 bits".into())
}

pub fn mean(values: Vec<f64>) -> Result<f64, String> {
    if values.is_empty() {
        return Err("ZeroDivisionError: division by zero".into());
    }
    let (mut total, mut c) = (0.0f64, 0.0f64);
    for x in &values {
        let t = total + x;
        c += if total.abs() >= x.abs() {
            (total - t) + x
        } else {
            (x - t) + total
        };
        total = t;
    }
    if c != 0.0 && c.is_finite() {
        total += c;
    }
    Ok(total / values.len() as f64)
}

pub struct Stack {
    items: Vec<String>,
    capacity: i64,
}

impl Stack {
    pub fn new(capacity: i64) -> Result<Self, String> {
        if capacity < 1 {
            return Err("ValueError: capacity must be at least 1".into());
        }
        Ok(Self {
            items: Vec::new(),
            capacity,
        })
    }

    pub fn push(&mut self, item: String) -> Result<i64, String> {
        if self.items.len() as i64 >= self.capacity {
            return Err("OverflowError: stack is full".into());
        }
        self.items.push(item);
        Ok(self.items.len() as i64)
    }

    pub fn pop(&mut self) -> Result<Option<String>, String> {
        Ok(self.items.pop())
    }

    pub fn peek(&self) -> Result<Option<String>, String> {
        Ok(self.items.last().cloned())
    }

    pub fn size(&self) -> Result<i64, String> {
        Ok(self.items.len() as i64)
    }
}
