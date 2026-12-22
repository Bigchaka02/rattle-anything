//! From `port.rt` to Rust: blanks what only Rattle has, and moves nothing.
//!
//! In Rattle's Rust dialect that is contracts, ghost code, `prove!` and a few attributes. Their
//! text is AnTT, so a Rust parser can't read past it. Every other character stays on its line and
//! column, so an error in the copy points at the same place in the port.

use super::GENERATED;

/// Clauses that follow a signature. The first two are reserved words in a `.rt` file. The others
/// are names elsewhere, so they count only at the start of a line.
const RESERVED: [&str; 2] = ["requires", "ensures"];
const AT_LINE_START: [&str; 5] = ["total_if", "panics_only_if", "canceled", "always", "spec"];

/// Attributes that rustc doesn't know.
const MARKS: [&str; 6] = [
    "dialect",
    "total",
    "never_panics",
    "unconfined",
    "partial",
    "targets",
];

/// The end of a macro call or of `macro_rules!` whose name starts here. Its input is the macro's to
/// read, so nothing in it is a contract.
fn macro_end(chars: &[char], at: usize) -> Option<usize> {
    let name = name_end(chars, at);
    if chars.get(name) != Some(&'!') || chars[at..name] == ['p', 'r', 'o', 'v', 'e'] {
        return None;
    }
    let mut end = space_end(chars, name + 1);
    end = space_end(chars, name_end(chars, end));
    if !matches!(chars.get(end), Some('(' | '[' | '{')) {
        return None;
    }
    let mut depth = 0;
    while end < chars.len() {
        if let Some(after) = skipped(chars, end) {
            end = after;
            continue;
        }
        match chars[end] {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        end += 1;
        if depth == 0 {
            return Some(end);
        }
    }
    None
}

/// The Rust copy of a `.rt` file, whose first line is [`super::DIALECT`].
pub fn as_rust(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = chars.clone();
    let mut at = 0;
    while at < chars.len() {
        at = match skipped(&chars, at) {
            Some(end) => end,
            None => match ghost(&chars, at) {
                Some(end) => {
                    for c in &mut out[at..end] {
                        if *c != '\n' {
                            *c = ' ';
                        }
                    }
                    end
                }
                None if is_name(chars[at]) => {
                    macro_end(&chars, at).unwrap_or_else(|| name_end(&chars, at))
                }
                None => at + 1,
            },
        };
    }

    let blanked: String = out.into_iter().collect();
    let mut lines: Vec<&str> = source
        .split('\n')
        .zip(blanked.split('\n'))
        .map(|(before, after)| {
            if before == after {
                after
            } else {
                after.trim_end()
            }
        })
        .collect();
    // The dialect's line, which every port starts with.
    lines[0] = GENERATED;
    lines.join("\n")
}

/// A generated helper without what needs the `serde` crate, which Rattle can't build: the JSON
/// transport of the bindings, which stays on rustc's side. The other lines keep their numbers.
pub fn without_serde(source: &str) -> anyhow::Result<String> {
    use syn::spanned::Spanned;
    let file = syn::parse_file(source)?;
    let mut lines: Vec<&str> = source.lines().collect();
    let mut left: Vec<_> = file
        .items
        .iter()
        .map(|item| {
            let span = item.span();
            let at = span.start().line - 1..span.end().line;
            let name = match item {
                syn::Item::Fn(it) => Some(it.sig.ident.to_string()),
                // A type without its methods is of no use. A lost trait impl leaves the type.
                syn::Item::Impl(it) if it.trait_.is_none() => match &*it.self_ty {
                    syn::Type::Path(it) => it.path.segments.last().map(|it| it.ident.to_string()),
                    _ => None,
                },
                _ => None,
            };
            (at.clone(), name, lines[at].join("\n"))
        })
        .collect();
    let mut gone = vec!["serde::".to_string(), "serde_json::from_".to_string()];
    // Each round leaves out the users of what the round before left out.
    while let Some(at) = left
        .iter()
        .position(|(_, _, text)| gone.iter().any(|it| text.contains(it)))
    {
        let (at, name, _) = left.remove(at);
        lines[at].fill("");
        gone.extend(name);
    }
    Ok(lines.join("\n") + "\n")
}

fn is_name(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn name_end(chars: &[char], mut at: usize) -> usize {
    while at < chars.len() && is_name(chars[at]) {
        at += 1;
    }
    at
}

fn space_end(chars: &[char], mut at: usize) -> usize {
    while at < chars.len() && chars[at].is_whitespace() {
        at += 1;
    }
    at
}

/// The end of a comment, a string or a character that starts here.
fn skipped(chars: &[char], at: usize) -> Option<usize> {
    let next = chars.get(at + 1).copied();
    let previous_is_name = at > 0 && is_name(chars[at - 1]);
    match chars[at] {
        '/' if next == Some('/') => Some(
            chars[at..]
                .iter()
                .position(|c| *c == '\n')
                .map_or(chars.len(), |n| at + n),
        ),
        '/' if next == Some('*') => {
            let (mut depth, mut end) = (1, at + 2);
            while end < chars.len() && depth > 0 {
                match (chars[end], chars.get(end + 1)) {
                    ('/', Some('*')) => (depth, end) = (depth + 1, end + 2),
                    ('*', Some('/')) => (depth, end) = (depth - 1, end + 2),
                    _ => end += 1,
                }
            }
            Some(end)
        }
        '"' => Some(quoted(chars, at + 1, '"')),
        // The `r` of `br".."` and `cr".."` is read here too.
        'b' | 'c' if !previous_is_name && next == Some('r') => raw(chars, at + 1),
        'r' if !previous_is_name => raw(chars, at),
        // A lifetime has no closing quote after its first character.
        '\'' if next == Some('\\') || chars.get(at + 2) == Some(&'\'') => {
            Some(quoted(chars, at + 1, '\''))
        }
        _ => None,
    }
}

/// The end of a raw string whose `r` is here.
fn raw(chars: &[char], at: usize) -> Option<usize> {
    let hashes = chars[at + 1..].iter().take_while(|c| **c == '#').count();
    let start = at + 1 + hashes;
    if chars.get(start) != Some(&'"') {
        return None;
    }
    let mut end = start + 1;
    while end < chars.len() {
        let closes = chars[end] == '"'
            && chars[end + 1..]
                .iter()
                .take(hashes)
                .filter(|c| **c == '#')
                .count()
                == hashes;
        end += 1;
        if closes {
            return Some(end + hashes);
        }
    }
    Some(end)
}

fn quoted(chars: &[char], mut at: usize, quote: char) -> usize {
    while at < chars.len() {
        match chars[at] {
            '\\' => at += 2,
            c if c == quote => return at + 1,
            _ => at += 1,
        }
    }
    chars.len()
}

/// The end of the brace that opens at `at`. AnTT has names like `x'`, so of the quotes only
/// `"` counts.
fn braced(chars: &[char], at: usize) -> Option<usize> {
    let (mut depth, mut at) = (0, at);
    while at < chars.len() {
        match chars[at] {
            '"' => {
                at = quoted(chars, at + 1, '"');
                continue;
            }
            '{' => depth += 1,
            '}' if depth == 1 => return Some(at + 1),
            '}' => depth -= 1,
            _ => {}
        }
        at += 1;
    }
    None
}

/// The end of the Rattle-only text that starts here.
fn ghost(chars: &[char], at: usize) -> Option<usize> {
    if chars[at] == '#' {
        return mark(chars, at);
    }
    if !is_name(chars[at]) || at > 0 && (is_name(chars[at - 1]) || chars[at - 1] == '#') {
        return None;
    }
    let end = name_end(chars, at);
    let word: String = chars[at..end].iter().collect();
    match word.as_str() {
        "ghost" => {
            // `ghost { .. };`, `ghost even: { .. },`, `ghost Value = { .. };`
            let open = end + chars[end..].iter().position(|c| *c == '{')?;
            let between: String = chars[end..open].iter().collect();
            if !between
                .chars()
                .all(|c| is_name(c) || c.is_whitespace() || ":=".contains(c))
            {
                return None;
            }
            Some(with_separator(chars, braced(chars, open)?))
        }
        "prove" if chars.get(end) == Some(&'!') => {
            let open = clause_open(chars, end + 1)?;
            Some(with_separator(chars, braced(chars, open)?))
        }
        word if RESERVED.contains(&word)
            || AT_LINE_START.contains(&word) && starts_line(chars, at) =>
        {
            let star = usize::from(chars.get(end) == Some(&'*'));
            braced(chars, clause_open(chars, end + star)?)
        }
        _ => None,
    }
}

/// The brace of a clause, after its optional name.
fn clause_open(chars: &[char], at: usize) -> Option<usize> {
    let name = space_end(chars, at);
    let open = space_end(chars, name_end(chars, name));
    (chars.get(open) == Some(&'{')).then_some(open)
}

fn with_separator(chars: &[char], end: usize) -> usize {
    match chars.get(end) {
        Some(';' | ',') => end + 1,
        _ => end,
    }
}

fn starts_line(chars: &[char], at: usize) -> bool {
    chars[..at]
        .iter()
        .rev()
        .take_while(|c| **c != '\n')
        .all(|c| c.is_whitespace())
}

/// `#[total]`, `#![dialect(Rust)]` and the like.
fn mark(chars: &[char], at: usize) -> Option<usize> {
    let open = at + 1 + usize::from(chars.get(at + 1) == Some(&'!'));
    if chars.get(open) != Some(&'[') {
        return None;
    }
    let end = name_end(chars, open + 1);
    let word: String = chars[open + 1..end].iter().collect();
    if !MARKS.contains(&word.as_str()) || !matches!(chars.get(end), Some(']' | '(')) {
        return None;
    }
    chars[end..]
        .iter()
        .position(|c| *c == ']')
        .map(|n| end + n + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The copy parses as Rust and has as many lines as the port.
    fn copy(port: &str) -> String {
        let rust = as_rust(port);
        syn::parse_file(&rust).unwrap_or_else(|e| panic!("{e}:\n{rust}"));
        assert_eq!(rust.lines().count(), port.lines().count(), "{rust}");
        rust
    }

    #[test]
    fn contracts_go_and_lines_stay() {
        let rust = copy(
            "#![dialect(Rust)]\n\
             ghost { from native.List use get_elem? as item_at };\n\
             #[total]\n\
             pub fn max(x: u8, y: u8) -> u8\n    \
                 requires { x' ≡ { x } }\n    \
                 ensures larger { result ≡ specs.larger x y }\n{\n    \
                 prove! { x ≡ x };\n    \
                 if x < y { y } else { x }\n}\n\
             pub fn never() -> ! { panic!() } // ensures { stays }\n",
        );
        assert!(!rust.contains('≡') && !rust.contains("ghost") && !rust.contains("#[total]"));
        assert!(rust.starts_with(GENERATED));
        assert!(rust.contains("// ensures { stays }"));
        assert_eq!(rust.lines().nth(3), Some("pub fn max(x: u8, y: u8) -> u8"));
    }

    #[test]
    fn ghost_fields_and_models_go() {
        let rust = copy(
            "#![dialect(Rust)]\n\
             pub struct Even {\n    n: u8,\n    ghost even: { n % 2 ≡ 0 },\n}\n\
             pub trait Score {\n    ghost value: { Self → ℕ };\n    fn score(&self) -> u8\n        ensures { result ≡ value self.now };\n}\n",
        );
        assert!(rust.contains("    n: u8,\n\n}"), "{rust}");
        let words: Vec<&str> = rust.split_whitespace().collect();
        assert!(
            words.join(" ").contains("fn score(&self) -> u8 ; }"),
            "{rust}"
        );
    }

    /// Rattle runs this code, so the checks that read the copy have to see it.
    #[test]
    fn what_a_macro_is_given_stays() {
        let port = "#![dialect(Rust)]\n\
             macro_rules! pick { ({ spec { $x:expr } }) => { $x }; }\n\
             pub fn f() -> u8 {\n    pick!({\n        spec { 7 }\n    })\n}\n";
        assert!(copy(port).contains("        spec { 7 }\n"));
        assert!(!copy("#![dialect(Rust)]\nfn f() {\n    prove! { x };\n}\n").contains("prove"));
    }

    #[test]
    fn strings_end_where_rust_ends_them() {
        let rust = copy(
            "#![dialect(Rust)]\n\
             pub fn f(x: u8) -> &'static [u8]\n    requires { x ≡ \"}\" }\n{\n    \
                 let _ = br\"C:\\\";\n    br#\"ghost { \"keep\" }\"#\n}\n\
             pub fn g()\n    requires { x }\n{}\n",
        );
        assert!(!rust.contains("requires"), "{rust}");
        assert!(rust.contains("br#\"ghost { \"keep\" }\"#"), "{rust}");
    }

    #[test]
    fn rust_that_looks_like_a_contract_stays() {
        let port = "#![dialect(Rust)]\n\
             pub fn f(spec: u8) -> u8 {\n    \
                 let text = \"ensures { x }\";\n    \
                 let raw = r#\"ghost { \" }\"#;\n    \
                 let (open, quote) = ('{', '\\'');\n    \
                 match spec { 0 => 1, _ => text.len() as u8 }\n}\n\
             pub fn g<'a>(x: &'a str) -> &'a str { x }\n";
        assert_eq!(
            copy(port).lines().skip(1).collect::<Vec<_>>(),
            port.lines().skip(1).collect::<Vec<_>>()
        );
    }
}
