#![forbid(unsafe_code)]

use serde_json::{Value, json};

use crate::js;
use crate::utf16;

pub fn join_key(namespace: Option<String>, path: Vec<String>) -> String {
    let dotted = path.join(".");
    match namespace {
        None => dotted,
        Some(ns) => format!("{ns}:{dotted}"),
    }
}

pub fn split_key(key: String, namespaced: Option<bool>) -> Value {
    let index = if namespaced.unwrap_or(true) {
        key.find(':')
    } else {
        None
    };
    let (namespace, rest) = match index {
        Some(i) => (Value::String(key[..i].to_string()), &key[i + 1..]),
        None => (js::undefined(), key.as_str()),
    };
    let path: Vec<&str> = if rest.is_empty() {
        Vec::new()
    } else {
        rest.split('.').collect()
    };
    json!({ "namespace": namespace, "path": path })
}

pub fn is_key_under(key: String, prefix: String) -> bool {
    if key == prefix {
        return true;
    }
    let sep = if prefix.ends_with(':') { "" } else { "." };
    key.starts_with(&format!("{prefix}{sep}"))
}

pub fn replace_key_prefix(key: String, from: String, to: String) -> Vec<u16> {
    if key == from {
        return utf16::units(&to);
    }
    let units = utf16::units(&key);
    let skip = from.encode_utf16().count().min(units.len());
    let mut out = utf16::units(&to);
    out.extend_from_slice(&units[skip..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip() {
        assert_eq!(
            join_key(Some("ns".into()), vec!["a".into(), "b".into()]),
            "ns:a.b"
        );
        assert_eq!(
            split_key("ns:a.b".into(), None),
            json!({ "namespace": "ns", "path": ["a", "b"] })
        );
        assert_eq!(split_key("a:b".into(), Some(false))["path"], json!(["a:b"]));
        assert!(js::is_undefined(
            &split_key("a.b".into(), None)["namespace"]
        ));
        assert!(is_key_under("a.b".into(), "a".into()));
        assert!(!is_key_under("ab".into(), "a".into()));
        assert!(is_key_under("ns:a".into(), "ns:".into()));
        assert_eq!(
            String::from_utf16(&replace_key_prefix("😀.x".into(), "😀".into(), "y".into())).ok(),
            Some("y.x".to_string())
        );
        assert_eq!(
            replace_key_prefix("😀x".into(), "a".into(), "".into()),
            [0xDE00, u16::from(b'x')]
        );
    }
}
