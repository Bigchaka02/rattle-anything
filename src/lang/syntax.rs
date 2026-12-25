use tree_sitter::{Language, Node, Parser, Tree};

pub fn parse(language: &Language, text: &str) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(language).ok()?;
    parser.parse(text, None)
}

pub fn text<'t>(node: Node, source: &'t str) -> &'t str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

pub fn line(node: Node) -> u32 {
    u32::try_from(node.start_position().row + 1).unwrap_or(u32::MAX)
}

pub fn walk<'t>(root: Node<'t>, mut visit: impl FnMut(Node<'t>)) {
    let mut cursor = root.walk();
    loop {
        visit(cursor.node());
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

pub fn named_children<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

pub fn text_without_comments(node: Node, source: &str) -> String {
    let full = text(node, source);
    let start = node.start_byte();
    let mut found = Vec::new();
    walk(node, |c| {
        if c.kind() == "comment" {
            found.push(c);
        }
    });
    let mut out = String::new();
    let mut at = 0;
    for c in found {
        out.push_str(&full[at..c.start_byte() - start]);
        out.push(' ');
        at = c.end_byte() - start;
    }
    out.push_str(&full[at..]);
    out
}

pub fn loc(text: &str, lang: crate::lang::Lang) -> usize {
    code_lines(text, lang.comment_prefixes())
}

pub fn code_lines(text: &str, comment: &[&str]) -> usize {
    if comment.contains(&"/*") {
        return c_style_code_lines(text, comment);
    }
    if comment.contains(&"=begin") {
        return ruby_code_lines(text, comment);
    }
    if !comment.contains(&"<#") {
        return text
            .lines()
            .map(str::trim)
            .filter(|l| {
                !l.is_empty()
                    && !comment
                        .iter()
                        .any(|c| l.starts_with(c) || *l == c.trim_end())
            })
            .count();
    }
    let mut in_block = false;
    let mut quote = None;
    let mut count = 0;
    for raw in text.lines() {
        let outside = powershell_outside(raw, &mut in_block, &mut quote);
        let l = outside.trim();
        if !l.is_empty()
            && !comment
                .iter()
                .any(|c| l.starts_with(c) || l == c.trim_end())
        {
            count += 1;
        }
    }
    count
}

pub(crate) fn ruby_block_marker(raw: &str, marker: &str) -> bool {
    raw.strip_prefix(marker)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
}

fn ruby_code_lines(text: &str, comment: &[&str]) -> usize {
    let mut in_block = false;
    let mut count = 0;
    for raw in text.lines() {
        if in_block {
            if ruby_block_marker(raw, "=end") {
                in_block = false;
            }
            continue;
        }
        if ruby_block_marker(raw, "=begin") {
            in_block = true;
            continue;
        }
        let l = raw.trim();
        if !l.is_empty()
            && !comment
                .iter()
                .filter(|&&c| c != "=begin")
                .any(|c| l.starts_with(c) || l == c.trim_end())
        {
            count += 1;
        }
    }
    count
}

fn c_style_code_lines(text: &str, comment: &[&str]) -> usize {
    let mut in_block = false;
    let mut count = 0;
    for raw in text.lines() {
        let mut line = raw.trim();
        loop {
            if in_block {
                let Some(end) = line.find("*/") else {
                    line = "";
                    break;
                };
                in_block = false;
                line = line[end + 2..].trim();
            } else if let Some(rest) = line.strip_prefix("/*") {
                in_block = true;
                line = rest;
            } else {
                break;
            }
        }
        if !line.is_empty()
            && !comment
                .iter()
                .any(|c| line.starts_with(c) || line == c.trim_end())
        {
            count += 1;
        }
    }
    count
}

fn powershell_outside(line: &str, in_block: &mut bool, quote: &mut Option<char>) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    let mut boundary = true;
    while let Some(c) = chars.next() {
        if *in_block {
            if c == '#' && chars.peek() == Some(&'>') {
                chars.next();
                *in_block = false;
                out.push(' ');
                boundary = true;
            }
            continue;
        }
        if let Some(q) = *quote {
            out.push(c);
            if q == '\'' && c == '\'' {
                if chars.peek() == Some(&'\'') {
                    out.push(chars.next().unwrap_or_default());
                } else {
                    *quote = None;
                    boundary = true;
                }
            } else if q == '"' && c == '`' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if q == '"' && c == '"' {
                *quote = None;
                boundary = true;
            }
            continue;
        }
        if c == '`' {
            out.push(c);
            if let Some(next) = chars.next() {
                out.push(next);
            }
            boundary = false;
            continue;
        }
        if c == '-' && boundary {
            let mut look = chars.clone();
            if look.next() == Some('-') && look.next() == Some('%') {
                out.push(c);
                out.extend(chars.by_ref());
                break;
            }
        }
        if c == '#' && boundary {
            break;
        }
        if c == '<' && boundary && chars.peek() == Some(&'#') {
            chars.next();
            *in_block = true;
            out.push(' ');
            boundary = true;
            continue;
        }
        if c == '\'' || c == '"' {
            *quote = Some(c);
            boundary = false;
            out.push(c);
            continue;
        }
        out.push(c);
        boundary = c.is_whitespace()
            || matches!(c, ';' | '|' | '(' | ')' | '{' | '}' | '=' | ',' | '&' | ':');
    }
    out
}

pub fn without_xml_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + 3..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn without_slash_comments(text: &str) -> String {
    let mut unblocked = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut quote = None;
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                unblocked.push(c);
                if c == '\\' {
                    if let Some(escaped) = chars.next() {
                        unblocked.push(escaped);
                    }
                } else if c == q || matches!(c, '\n' | '\r') {
                    quote = None;
                }
            }
            None if matches!(c, '"' | '\'') && chars.clone().take(2).eq([c, c]) => {
                chars.next();
                chars.next();
                unblocked.extend([c; 3]);
                let mut run = 0;
                for ch in chars.by_ref() {
                    unblocked.push(ch);
                    run = if ch == c { run + 1 } else { 0 };
                    if run == 3 {
                        break;
                    }
                }
            }
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                unblocked.push(c);
            }
            None if c == '/' && chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            None if c == '/' && chars.peek() == Some(&'/') => {
                chars.next();
                for c in chars.by_ref() {
                    if matches!(c, '\n' | '\r') {
                        unblocked.push(c);
                        break;
                    }
                }
            }
            None => unblocked.push(c),
        }
    }
    unblocked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk_is_depth_first_and_stays_inside_the_node_it_starts_at() {
        let source = "def f(a):\n    return a\n\nx = 1\n";
        let tree = parse(&tree_sitter_python::LANGUAGE.into(), source).expect("grammar");
        let kinds = |root: Node| {
            let mut out = Vec::new();
            walk(root, |n| out.push(n.kind().to_string()));
            out
        };
        let all = kinds(tree.root_node());
        assert_eq!(
            all[..4],
            ["module", "function_definition", "def", "identifier"]
        );
        assert_eq!(all.iter().filter(|k| *k == "identifier").count(), 4);
        let function = tree.root_node().named_child(0).expect("def");
        let inside = kinds(function);
        assert_eq!(inside[0], "function_definition");
        assert_eq!(inside.last().map(String::as_str), Some("identifier"));
        assert_eq!(inside.iter().filter(|k| *k == "identifier").count(), 3);
    }

    #[test]
    fn a_line_starting_with_a_dereference_is_code() {
        let c = "/*\n * Doubles it.\n *\n */\nvoid twice(int *p) {\n  *p *= 2;\n}\n";
        assert_eq!(loc(c, crate::lang::Lang::C), 3);
    }

    #[test]
    fn powershell_block_comment_help_is_not_code() {
        let ps = "function Add-One {\n    <#\n    .SYNOPSIS\n    Adds one.\n    .DESCRIPTION\n    Adds one to the number it is given.\n    #>\n    param([int]$n)\n    $n + 1\n}\nExport-ModuleMember -Function Add-One\n";
        assert_eq!(loc(ps, crate::lang::Lang::Powershell), 5);
        assert_eq!(
            loc("<# Adds one. #>\n$n + 1\n", crate::lang::Lang::Powershell),
            1
        );
    }

    #[test]
    fn powershell_delimiters_after_a_comment_or_in_a_string_open_no_block() {
        assert_eq!(loc("# note <#\n$n + 1\n", crate::lang::Lang::Powershell), 1);
        assert_eq!(
            loc(
                "$n + 1 # trailing <#\n$m + 1\n",
                crate::lang::Lang::Powershell
            ),
            2
        );
        assert_eq!(
            loc(
                "$n + 1 <# note #> # trailing\n$m + 1\n",
                crate::lang::Lang::Powershell
            ),
            2
        );
        assert_eq!(
            loc("$s = \"<#\"\n$n + 1\n", crate::lang::Lang::Powershell),
            2
        );
        assert_eq!(
            loc("$s = '<# #>'\n$n + 1\n", crate::lang::Lang::Powershell),
            2
        );
        assert_eq!(
            loc("$s = \"a `<# b\"\n$n + 1\n", crate::lang::Lang::Powershell),
            2
        );
        assert_eq!(loc("foo<#bar\n$n + 1\n", crate::lang::Lang::Powershell), 2);
        assert_eq!(
            loc("$s = foo#bar\n$n + 1\n", crate::lang::Lang::Powershell),
            2
        );
        assert_eq!(
            loc("$n + 1;# note <#\n$m + 1\n", crate::lang::Lang::Powershell),
            2
        );
        assert_eq!(
            loc("($n);<# note #>\n$m + 1\n", crate::lang::Lang::Powershell),
            2
        );
        assert_eq!(
            loc(
                "$s = `\"hi`\"\n<#\nhelp\n#>\n$n + 1\n",
                crate::lang::Lang::Powershell
            ),
            2
        );
    }

    #[test]
    fn powershell_stop_parsing_tail_is_literal_and_leaves_no_state() {
        for tail in [
            "\"unclosed",
            "<# not a block",
            "# a comment <#",
            "\" <# #> `",
        ] {
            let line = format!("git --% {tail}");
            let mut in_block = false;
            let mut quote: Option<char> = None;
            let out = powershell_outside(&line, &mut in_block, &mut quote);
            assert_eq!(out, line, "the literal tail is kept: {out:?}");
            assert!(!in_block, "`{tail}` opened a block");
            assert!(quote.is_none(), "`{tail}` opened a string");
        }
        let mut in_block = false;
        let mut quote: Option<char> = None;
        let out = powershell_outside(
            "$s = \"ok\" ; git --% \"unclosed",
            &mut in_block,
            &mut quote,
        );
        assert!(out.contains("git --% \"unclosed"), "{out}");
        assert!(quote.is_none(), "the tail opened a string");
        assert!(!in_block, "the tail opened a block");
        let mut in_block = false;
        let mut quote: Option<char> = None;
        powershell_outside("foo--% \"unclosed", &mut in_block, &mut quote);
        assert_eq!(quote, Some('"'));
        assert_eq!(
            loc(
                "git --% <# not a block\n$n + 1\n",
                crate::lang::Lang::Powershell
            ),
            2
        );
    }

    #[test]
    fn a_block_comment_marker_inside_a_line_comment_does_not_swallow_the_next_lines() {
        let gradle = "// generated into build/*.jar\n\
                      implementation(\"a:b:1\")\n\
                      implementation(\"c:d:2\")\n";
        let out = without_slash_comments(gradle);
        assert!(out.contains("implementation(\"a:b:1\")"), "{out}");
        assert!(out.contains("implementation(\"c:d:2\")"), "{out}");
    }

    #[test]
    fn slash_comments_are_removed_and_block_comments_still_are() {
        let text = "// implementation(\"old:one:1\")\n\
                    implementation(\"a:b:1\") // trailing note\n\
                    /* implementation(\"gone:two:2\") */\n\
                    implementation(\"c:d:2\")";
        let out = without_slash_comments(text);
        assert!(!out.contains("old:one"), "{out}");
        assert!(!out.contains("trailing note"), "{out}");
        assert!(!out.contains("gone:two"), "{out}");
        assert!(out.contains("a:b:1") && out.contains("c:d:2"), "{out}");
    }

    #[test]
    fn multiline_gradle_strings_keep_double_slashes() {
        for end in ["\r", "\n", "\r\n"] {
            let raw = format!("val x = \"\"\"one{end}//two\"\"\"{end}");
            assert_eq!(without_slash_comments(&format!("{raw}// comment")), raw);
        }
    }

    #[test]
    fn slash_comments_end_at_bare_carriage_returns() {
        let gradle = "// old dependency\rimplementation(\"a:b:1\")\r";
        let out = without_slash_comments(gradle);
        assert_eq!(out, "\rimplementation(\"a:b:1\")\r");
    }

    #[test]
    fn an_unclosed_quote_ends_at_a_bare_carriage_return() {
        assert_eq!(without_slash_comments("'a\n// b\nc"), "'a\n\nc");
        assert_eq!(without_slash_comments("'a\r// b\rc"), "'a\r\rc");
    }

    #[test]
    fn a_block_comment_without_leading_stars_is_not_code() {
        let go = "/*\nPackage calc adds numbers.\nIt has one function.\n*/\npackage calc\n\nfunc Add(a, b int) int {\n\treturn a + b\n}\n";
        assert_eq!(code_lines(go, crate::lang::Lang::Go.comment_prefixes()), 4);
        assert_eq!(loc(go, crate::lang::Lang::Go), 4);
    }

    #[test]
    fn code_after_the_end_of_a_block_comment_still_counts() {
        let prefixes = crate::lang::Lang::Java.comment_prefixes();
        assert_eq!(code_lines("/*\nnotes\n*/ int a = 1;\n", prefixes), 1);
        assert_eq!(code_lines("/* note */ int a = 1;\n", prefixes), 1);
        assert_eq!(code_lines("/* a */ /* b */ int a = 1;\n", prefixes), 1);
        assert_eq!(
            code_lines("/* a */ /* b\nmore\n*/ int a = 1;\n", prefixes),
            1
        );
        assert_eq!(code_lines("/* a */\n/*\nb\n*/\n// c\n", prefixes), 0);
    }

    #[test]
    fn a_block_comment_opens_only_at_the_start_of_a_line() {
        let prefixes = crate::lang::Lang::Go.comment_prefixes();
        assert_eq!(code_lines("s := \"/*\"\nx := 1\ny := 2\n", prefixes), 3);
        assert_eq!(code_lines("x := 1 /* note\ny := 2\n", prefixes), 2);
    }

    #[test]
    fn the_star_style_block_comment_is_still_not_code() {
        let prefixes = crate::lang::Lang::Java.comment_prefixes();
        let text = "/**\n * Adds.\n *\n */\nint add() {}\n";
        assert_eq!(code_lines(text, prefixes), 1);
    }

    #[test]
    fn a_slash_pair_inside_a_string_stays() {
        let text = "implementation(\"a:b:1\")\nval url = \"https://example.test/x\"\n";
        let out = without_slash_comments(text);
        assert!(out.contains("https://example.test/x"), "{out}");
        assert!(out.contains("a:b:1"), "{out}");
    }

    #[test]
    fn ruby_begin_end_block_comment_is_not_code() {
        let rb = "=begin\nCalc helpers.\nAdds two numbers.\n=end\ndef add(a, b)\n  a + b\nend\n";
        assert_eq!(loc(rb, crate::lang::Lang::Ruby), 3);

        let with_notes = "=begin module docs\n# nested\n=end end of docs\n# outer\nx = 1\n";
        assert_eq!(loc(with_notes, crate::lang::Lang::Ruby), 1);

        let non_block =
            "s = <<~TXT\n  =begin\n  keep\n  =end\nTXT\n=begin_not_comment = 1\nx = 2\n";
        assert_eq!(loc(non_block, crate::lang::Lang::Ruby), 7);
    }
}
