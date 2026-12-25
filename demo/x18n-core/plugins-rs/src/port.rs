#![forbid(unsafe_code)]

pub fn extension_of(path: String) -> String {
    let base = path.rfind('/').map_or(path.as_str(), |i| &path[i + 1..]);
    match base.rfind('.') {
        Some(dot) if dot > 0 => base[dot + 1..].to_lowercase(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::extension_of;

    #[test]
    fn reads_extensions() {
        assert_eq!(extension_of("src/locales/en.JSON".into()), "json");
        assert_eq!(extension_of("a/.env".into()), "");
        assert_eq!(extension_of("a.b/c".into()), "");
        assert_eq!(extension_of("x.tar.gz".into()), "gz");
    }
}
