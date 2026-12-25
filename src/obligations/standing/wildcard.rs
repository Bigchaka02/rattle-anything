use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use toml_edit::DocumentMut;

use crate::app::{self, CASES_DIR};
use crate::http::{self, HTTP_DIR};

use super::super::evidence::{Opened, OpenedBytes, Sources, list, open, open_bytes};
use super::super::stays_inside;
use super::fnv16;

const MAX_DEPTH: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Found {
    pub id: String,
    pub case: String,
    pub field: String,
    pub unread: Option<String>,
}

impl Found {
    fn wildcard(case: &str, field: &str, bytes: &[u8]) -> Self {
        Self {
            id: format!("wildcard:{case}#{field}@{}", fnv16(bytes)),
            case: case.to_string(),
            field: field.to_string(),
            unread: None,
        }
    }

    fn unread(case: &str, field: &str, path: &str, why: String) -> Self {
        Self {
            id: format!("wildcard:unread:{path}"),
            case: case.to_string(),
            field: field.to_string(),
            unread: Some(why),
        }
    }
}

struct Rules {
    norm: Option<app::Normalizers>,
    recorded: BTreeMap<String, app::CaseEntry>,
}

impl Rules {
    fn new(root: &Path, sources: &Sources) -> Self {
        Self {
            norm: sources
                .config
                .as_ref()
                .and_then(|c| app::Normalizers::new(c).ok()),
            recorded: recorded(root),
        }
    }

    fn wild_in(&self, name: &str, field: &str) -> bool {
        app::wild_in(self.recorded.get(name), field)
    }

    fn unordered(&self, name: &str, field: &str) -> bool {
        self.norm.as_ref().is_some_and(|n| n.unordered(name, field))
    }

    fn not_text(&self, rel: &str) -> bool {
        self.norm
            .as_ref()
            .is_some_and(|n| n.float_file(Path::new(rel)).is_some() || n.dumped(Path::new(rel)))
    }
}

pub(super) fn scan(root: &Path, sources: &Sources) -> Vec<Found> {
    let rules = Rules::new(root, sources);
    let mut found: Vec<Found> = Vec::new();
    for case in &sources.cli {
        scan_cli(root, &rules, &case.name, &mut found);
    }
    for request in &sources.http {
        scan_http(root, &rules, &request.name, &mut found);
    }
    for refused in &sources.refused {
        let (path, why) = refused.split_once(": ").unwrap_or((refused, "not opened"));
        if path == CASES_DIR || path.starts_with(&format!("{CASES_DIR}/")) {
            found.push(Found::unread(path, "case", path, why.to_string()));
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found.dedup();
    found
}

fn scan_cli(root: &Path, rules: &Rules, name: &str, found: &mut Vec<Found>) {
    let case = format!("cli:{name}");
    let base = format!("{CASES_DIR}/{name}");
    let toml = format!("{base}.toml");
    let text = match open(root, &toml) {
        Opened::Text(text) => text,
        Opened::Refused(why) => {
            found.push(Found::unread(&case, "case", &toml, why));
            return;
        }
        Opened::Absent => return,
    };
    let doc: DocumentMut = match text.parse() {
        Ok(doc) => doc,
        Err(e) => {
            found.push(Found::unread(
                &case,
                "case",
                &toml,
                format!("does not parse: {e}"),
            ));
            return;
        }
    };
    let binary = app::case_is_binary(&doc);
    for field in app::CLI_TEXT_FIELDS {
        if !applies(rules, binary, name, field) || !rules.wild_in(name, field) {
            continue;
        }
        match app::expected_source(&doc, name, field) {
            app::ExpectedSource::Inline(text) => examine(&case, field, text.as_bytes(), found),
            app::ExpectedSource::File(file) => {
                examine_file(root, &case, field, &format!("{CASES_DIR}/{file}"), found);
            }
        }
    }
    scan_out(root, rules, name, &case, found);
}

fn scan_http(root: &Path, rules: &Rules, name: &str, found: &mut Vec<Found>) {
    let case = format!("http:{name}");
    let dir = format!("{CASES_DIR}/{HTTP_DIR}");
    let toml = format!("{dir}/{name}.toml");
    let text = match open(root, &toml) {
        Opened::Text(text) => text,
        Opened::Refused(why) => {
            found.push(Found::unread(&case, "case", &toml, why));
            return;
        }
        Opened::Absent => return,
    };
    let doc: DocumentMut = match text.parse() {
        Ok(doc) => doc,
        Err(e) => {
            found.push(Found::unread(
                &case,
                "case",
                &toml,
                format!("does not parse: {e}"),
            ));
            return;
        }
    };
    let literals = match http::literal_fields(&doc) {
        Ok(fields) => fields,
        Err(e) => {
            found.push(Found::unread(&case, "case", &toml, e.to_string()));
            return;
        }
    };
    for (field, binary_applies) in http::HTTP_TEXT_FIELDS {
        if literals.contains(field) {
            continue;
        }
        let binary = binary_applies && http::response_is_binary(&doc);
        if applies(rules, binary, name, field) {
            let file = format!("{dir}/{}", http::expected_file(name, field));
            examine_file(root, &case, field, &file, found);
        }
    }
}

fn recorded(root: &Path) -> BTreeMap<String, app::CaseEntry> {
    match open(root, &format!("{CASES_DIR}/{}", app::META_FILE)) {
        Opened::Text(text) => app::CaseMeta::parse(&text)
            .map(|meta| meta.cases)
            .unwrap_or_default(),
        Opened::Refused(_) | Opened::Absent => BTreeMap::new(),
    }
}

fn applies(rules: &Rules, binary: bool, name: &str, field: &str) -> bool {
    app::reads_line_wildcards(binary, rules.unordered(name, field))
}

fn scan_out(root: &Path, rules: &Rules, name: &str, case: &str, found: &mut Vec<Found>) {
    let dir = format!("{CASES_DIR}/{}", app::out_dir_name(name));
    match std::fs::symlink_metadata(root.join(&dir)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
        Err(e) => {
            found.push(Found::unread(
                case,
                "out",
                &dir,
                format!("could not be examined: {e}"),
            ));
            return;
        }
        Ok(_) if !stays_inside(root, &dir) => {
            found.push(Found::unread(
                case,
                "out",
                &dir,
                "a link that leaves the repository".to_string(),
            ));
            return;
        }
        Ok(_) if !root.join(&dir).is_dir() => return,
        Ok(_) => {}
    }
    let mut files = Vec::new();
    walk(root, &dir, 0, &mut files, &mut |path, why| {
        found.push(Found::unread(case, "out", path, why));
    });
    for rel in files {
        let inside = rel.strip_prefix(&format!("{dir}/")).unwrap_or(&rel);
        let field = app::file_field(&inside.split('/').collect::<PathBuf>());
        if rules.not_text(inside)
            || !applies(rules, false, name, &field)
            || !rules.wild_in(name, &field)
        {
            continue;
        }
        examine_file(root, case, &format!("out/{inside}"), &rel, found);
    }
}

fn walk(
    root: &Path,
    dir: &str,
    depth: usize,
    files: &mut Vec<String>,
    refuse: &mut impl FnMut(&str, String),
) {
    if depth > MAX_DEPTH {
        refuse(dir, "too deep to be a folder of written files".to_string());
        return;
    }
    let names = match list(root, dir) {
        Ok(names) => names,
        Err(why) => return refuse(dir, why),
    };
    for entry in names {
        let rel = format!("{dir}/{entry}");
        match std::fs::symlink_metadata(root.join(&rel)).map(|m| m.file_type()) {
            Ok(kind) if kind.is_dir() => walk(root, &rel, depth + 1, files, refuse),
            Ok(kind) if kind.is_file() => files.push(rel),
            _ => {}
        }
    }
}

fn examine_file(root: &Path, case: &str, field: &str, rel: &str, found: &mut Vec<Found>) {
    match open_bytes(root, rel) {
        OpenedBytes::Absent => {}
        OpenedBytes::Refused(why) => found.push(Found::unread(case, field, rel, why)),
        OpenedBytes::Bytes(bytes) => examine(case, field, &bytes, found),
    }
}

fn examine(case: &str, field: &str, bytes: &[u8], found: &mut Vec<Found>) {
    if let Ok(text) = std::str::from_utf8(bytes)
        && app::has_line_wildcard(text)
    {
        found.push(Found::wildcard(case, field, bytes));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rattle-anything-wildcard-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.canonicalize().unwrap()
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    const CASE: &str = "args = [\"run\"]\n";

    #[test]
    fn a_wildcard_in_each_compared_file_is_found_and_nowhere_else() {
        let root = scratch("fields");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/a.stdout", "x\n...\ny\n");
        write(&root, "rust/app-cases/a.stderr", "plain\n");
        write(&root, "rust/app-cases/a.effects", "...\n");
        write(&root, "rust/app-cases/a.out/sub/f.txt", "a\n...\n");
        write(
            &root,
            "rust/app-cases/a.out/ok.txt",
            "no wildcard here ...\n",
        );
        write(&root, "rust/app-cases/a.in/in.txt", "...\n");
        write(&root, "rust/app-cases/a.stdin", "...\n");
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        let fields: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
        assert_eq!(fields, ["effects", "out/sub/f.txt", "stdout"], "{found:?}");
        assert!(
            found
                .iter()
                .all(|f| f.case == "cli:a" && f.unread.is_none())
        );
        assert!(found[2].id.starts_with("wildcard:cli:a#stdout@"));
        assert_eq!(found[2].id.len(), "wildcard:cli:a#stdout@".len() + 16);
    }

    #[test]
    fn an_inline_expected_output_counts_and_the_key_wins_over_the_file() {
        let root = scratch("inline");
        write(
            &root,
            "rust/app-cases/a.toml",
            "args = [\"run\"]\nstdout = \"a\\n...\\n\"\n",
        );
        write(&root, "rust/app-cases/a.stdout", "nothing special\n");
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].field, "stdout");
        assert_eq!(
            found[0].id,
            Found::wildcard("cli:a", "stdout", b"a\n...\n").id
        );
    }

    #[test]
    fn a_recorded_case_reads_the_wildcard_only_where_the_recording_made_it() {
        let root = scratch("recorded");
        for name in ["hand", "rec"] {
            write(&root, &format!("rust/app-cases/{name}.toml"), CASE);
            write(&root, &format!("rust/app-cases/{name}.stdout"), "x\n...\n");
            write(&root, &format!("rust/app-cases/{name}.stderr"), "...\n");
            write(&root, &format!("rust/app-cases/{name}.out/a.txt"), "...\n");
            write(
                &root,
                &format!("rust/app-cases/{name}.out/sub/b.txt"),
                "...\n",
            );
        }
        let nested = app::file_field(&["sub", "b.txt"].iter().collect::<PathBuf>());
        let meta = serde_json::json!({
            "schema": "rattle-anything-cases/1",
            "cases": {"rec": {"digest": "0", "wild": ["stderr", nested]}},
        });
        let meta_file = format!("rust/app-cases/{}", app::META_FILE);
        write(&root, &meta_file, &meta.to_string());
        let fields = |root: &Path| -> Vec<String> {
            let sources = Sources::read(root).unwrap();
            let mut fields: Vec<String> = scan(root, &sources)
                .iter()
                .map(|f| format!("{}#{}", f.case, f.field))
                .collect();
            fields.sort();
            fields
        };
        let everywhere = |name: &str| {
            ["out/a.txt", "out/sub/b.txt", "stderr", "stdout"].map(|f| format!("cli:{name}#{f}"))
        };
        let mut expected = everywhere("hand").to_vec();
        expected.extend(["cli:rec#out/sub/b.txt", "cli:rec#stderr"].map(String::from));
        assert_eq!(fields(&root), expected);

        write(
            &root,
            &meta_file,
            r#"{"cases":{"rec":{"digest":"0"},"hand":{"digest":"0","wild":[]}}}"#,
        );
        assert_eq!(fields(&root), Vec::<String>::new());

        write(&root, &meta_file, "{ not json");
        let mut all = everywhere("hand").to_vec();
        all.extend(everywhere("rec"));
        assert_eq!(fields(&root), all);
    }

    #[cfg(unix)]
    #[test]
    fn entries_behind_a_link_that_leaves_the_repository_exempt_nothing() {
        let root = scratch("recorded-link");
        let outside = scratch("recorded-link-outside");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/a.stdout", "...\n");
        write(
            &outside,
            "cases.json",
            r#"{"cases":{"a":{"digest":"0","wild":[]}}}"#,
        );
        std::os::unix::fs::symlink(
            outside.join("cases.json"),
            root.join("rust/app-cases").join(app::META_FILE),
        )
        .unwrap();
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert!(
            found
                .iter()
                .any(|f| f.case == "cli:a" && f.field == "stdout" && f.unread.is_none()),
            "{found:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_written_file_whose_name_is_not_utf8_blocks_instead_of_being_skipped() {
        use std::os::unix::ffi::OsStrExt;
        let root = scratch("not-utf8");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/a.out/ok.txt", "plain\n");
        let odd = std::ffi::OsStr::from_bytes(b"\xff.txt");
        if std::fs::write(root.join("rust/app-cases/a.out").join(odd), "...\n").is_err() {
            return;
        }
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].id, "wildcard:unread:rust/app-cases/a.out");
        assert!(found[0].unread.is_some());
    }

    #[test]
    fn binary_unordered_and_float_files_are_not_read_as_wildcards() {
        let root = scratch("exempt");
        write(
            &root,
            "rust/app-cases/rattle-anything.json",
            r#"{"schema":"rattle-anything/app@1","name":"app","run":["app"],"unordered":{"u":["stdout","file o.txt"]},"float_files":{"f.bin":"f64le"}}"#,
        );
        write(
            &root,
            "rust/app-cases/b.toml",
            "args = [\"x\"]\nbinary = true\n",
        );
        write(&root, "rust/app-cases/b.stdout", "...\n");
        write(&root, "rust/app-cases/b.stderr", "...\n");
        write(&root, "rust/app-cases/u.toml", CASE);
        write(&root, "rust/app-cases/u.stdout", "...\n");
        write(&root, "rust/app-cases/u.stderr", "...\n");
        write(&root, "rust/app-cases/u.out/o.txt", "...\n");
        write(&root, "rust/app-cases/u.out/f.bin", "...\n");
        let sources = Sources::read(&root).unwrap();
        assert!(sources.config.is_some(), "the configuration must read");
        let found = scan(&root, &sources);
        let got: Vec<(String, String)> = found
            .iter()
            .map(|f| (f.case.clone(), f.field.clone()))
            .collect();
        assert_eq!(
            got,
            [("cli:u".to_string(), "stderr".to_string())],
            "{found:?}"
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_is_compared_as_bytes() {
        let root = scratch("bytes");
        write(&root, "rust/app-cases/a.toml", CASE);
        std::fs::write(root.join("rust/app-cases/a.stdout"), b"\xff\xfe\n...\n").unwrap();
        let sources = Sources::read(&root).unwrap();
        assert!(scan(&root, &sources).is_empty());
    }

    #[test]
    fn http_bodies_and_effects_are_read_and_a_binary_body_is_not() {
        let root = scratch("http");
        let req = "[request]\nmethod = \"GET\"\npath = \"/a\"\n[response]\nstatus = 200\n";
        write(&root, "rust/app-cases/http/a.toml", req);
        write(&root, "rust/app-cases/http/a.body", "x\n...\n");
        write(&root, "rust/app-cases/http/a.effects", "...\n");
        write(
            &root,
            "rust/app-cases/http/b.toml",
            &format!("{req}binary = true\n"),
        );
        write(&root, "rust/app-cases/http/b.body", "...\n");
        write(&root, "rust/app-cases/http/b.effects", "plain\n");
        write(
            &root,
            "rust/app-cases/http/c.toml",
            &format!("{req}literal = ['body', 'effects']\n"),
        );
        write(&root, "rust/app-cases/http/c.body", "...\n");
        write(&root, "rust/app-cases/http/c.effects", "...\n");
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        let got: Vec<(&str, &str)> = found
            .iter()
            .map(|f| (f.case.as_str(), f.field.as_str()))
            .collect();
        assert_eq!(
            got,
            [("http:a", "body"), ("http:a", "effects")],
            "{found:?}"
        );
    }

    #[test]
    fn effects_written_in_the_case_toml_are_swept_and_the_key_wins_over_the_file() {
        let root = scratch("effects-key");
        write(
            &root,
            "rust/app-cases/c1.toml",
            "args = [\"build\"]\neffects = \"a\\n...\\nb\\n\"\n",
        );
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].field, "effects");
        assert_eq!(
            found[0].id,
            Found::wildcard("cli:c1", "effects", b"a\n...\nb\n").id
        );
        write(&root, "rust/app-cases/c1.effects", "plain\n");
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].field, "effects");
        write(
            &root,
            "rust/app-cases/c1.toml",
            "args = [\"build\"]\neffects = \"plain\\n\"\n",
        );
        write(&root, "rust/app-cases/c1.effects", "a\n...\nb\n");
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn every_field_replay_compares_with_the_wildcard_is_swept() {
        for field in app::CLI_TEXT_FIELDS {
            let inline = scratch(&format!("every-cli-key-{field}"));
            write(
                &inline,
                "rust/app-cases/a.toml",
                &format!("args = [\"x\"]\n{field} = \"l\\n...\\n\"\n"),
            );
            let found = scan(&inline, &Sources::read(&inline).unwrap());
            let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
            assert_eq!(got, [field], "the key `{field}` of a CLI case: {found:?}");

            let file = scratch(&format!("every-cli-file-{field}"));
            write(&file, "rust/app-cases/a.toml", CASE);
            write(&file, &format!("rust/app-cases/a.{field}"), "l\n...\n");
            let found = scan(&file, &Sources::read(&file).unwrap());
            let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
            assert_eq!(got, [field], "the file `{field}` of a CLI case: {found:?}");
        }
        let req = "[request]\nmethod = \"GET\"\npath = \"/a\"\n[response]\nstatus = 200\n";
        for (field, _) in http::HTTP_TEXT_FIELDS {
            let root = scratch(&format!("every-http-{field}"));
            write(&root, "rust/app-cases/http/a.toml", req);
            write(
                &root,
                &format!("rust/app-cases/http/{}", http::expected_file("a", field)),
                "l\n...\n",
            );
            let found = scan(&root, &Sources::read(&root).unwrap());
            let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
            assert_eq!(
                got,
                [field],
                "the file of `{field}` of an HTTP case: {found:?}"
            );
        }
    }

    #[test]
    fn an_out_that_replay_does_not_read_does_not_block_and_a_link_out_still_does() {
        let root = scratch("out-kinds");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/a.out", "...\n");
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "{found:?}");
    }

    #[cfg(unix)]
    #[test]
    fn an_out_link_to_a_file_inside_is_ignored_to_a_folder_inside_is_read_and_outside_is_refused() {
        let root = scratch("out-links");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/target.txt", "...\n");
        std::os::unix::fs::symlink(
            root.join("rust/app-cases/target.txt"),
            root.join("rust/app-cases/a.out"),
        )
        .unwrap();
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "a link to a file: {found:?}");

        std::fs::remove_file(root.join("rust/app-cases/a.out")).unwrap();
        std::os::unix::fs::symlink(root.join("nowhere"), root.join("rust/app-cases/a.out"))
            .unwrap();
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "a broken link: {found:?}");

        std::fs::remove_file(root.join("rust/app-cases/a.out")).unwrap();
        write(&root, "rust/elsewhere/f.txt", "x\n...\n");
        std::os::unix::fs::symlink(
            root.join("rust/elsewhere"),
            root.join("rust/app-cases/a.out"),
        )
        .unwrap();
        let found = scan(&root, &Sources::read(&root).unwrap());
        let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
        assert_eq!(got, ["out/f.txt"], "{found:?}");

        let outside = scratch("out-links-outside");
        write(&outside, "f.txt", "...\n");
        for target in [outside.clone(), outside.join("f.txt")] {
            std::fs::remove_file(root.join("rust/app-cases/a.out")).unwrap();
            std::os::unix::fs::symlink(&target, root.join("rust/app-cases/a.out")).unwrap();
            let found = scan(&root, &Sources::read(&root).unwrap());
            assert_eq!(found.len(), 1, "{target:?}: {found:?}");
            assert_eq!(found[0].id, "wildcard:unread:rust/app-cases/a.out");
            assert_eq!(
                found[0].unread.as_deref(),
                Some("a link that leaves the repository")
            );
        }
    }

    #[test]
    fn the_identifier_follows_the_content() {
        let a = Found::wildcard("cli:a", "stdout", b"x\n...\n");
        let b = Found::wildcard("cli:a", "stdout", b"x\n...\nmore\n");
        assert_ne!(a.id, b.id);
        assert_eq!(a.id, Found::wildcard("cli:a", "stdout", b"x\n...\n").id);
    }

    #[cfg(unix)]
    #[test]
    fn an_expected_file_that_is_a_link_out_of_the_repository_is_an_unread_item() {
        let root = scratch("link");
        let outside = scratch("link-outside");
        write(&outside, "secret.txt", "...\n");
        write(&root, "rust/app-cases/a.toml", CASE);
        std::os::unix::fs::symlink(
            outside.join("secret.txt"),
            root.join("rust/app-cases/a.stdout"),
        )
        .unwrap();
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].id, "wildcard:unread:rust/app-cases/a.stdout");
        assert_eq!(
            found[0].unread.as_deref(),
            Some("a link that leaves the repository")
        );
    }
}
