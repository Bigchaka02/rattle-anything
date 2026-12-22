//! The terminal and both MCP prompts offer the same offline behavior check.
mod common;

use rattle_anything::mcp_prompts;
use serde_json::json;

#[test]
fn a_compiler_code_and_a_caller_domain_work_across_clients() {
    let output = common::cli()
        .args(["explain", "rust", "E0382", "--domain", "web"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("m01-ownership") && text.contains("domain-web"));
    assert!(text.contains("intermediate reads") && text.contains("diff and gate"));

    let dir = common::Scratch::new(
        std::env::temp_dir().join(format!("ra-rust-guide-{}", std::process::id())),
    );
    rattle_anything::rules::add(dir.as_ref(), &["Preserve the status code.".into()]).unwrap();
    for prompt in mcp_prompts::list()["prompts"].as_array().unwrap() {
        let name = prompt["name"].as_str().unwrap();
        for key in ["rust_issue", "domain"] {
            assert!(
                prompt["arguments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|arg| arg["name"] == key && arg["required"] == false)
            );
        }
        let get = |args| mcp_prompts::get(name, &args);
        let result =
            get(json!({"path":dir.as_ref(), "rust_issue":"E0382", "domain":"web"})).unwrap();
        let prompt = result["messages"][0]["content"]["text"].as_str().unwrap();
        assert!(prompt.contains(text.trim()));
        assert!(prompt.ends_with("- Preserve the status code."));
        for args in [
            json!({"path":dir.as_ref(), "domain":"web"}),
            json!({"path":dir.as_ref(), "rust_issue": 123}),
            json!({"path":dir.as_ref(), "rust_issue":"  "}),
            json!({"path":dir.as_ref(), "rust_issue":"E0382", "domain":false}),
            json!({"path":dir.as_ref(), "rust_issue":"../untrusted"}),
        ] {
            assert!(get(args).is_err());
        }
    }
}

#[test]
fn language_topics_still_reject_unknown_languages_and_rust_only_arguments() {
    for args in [
        &["types", "E0382"][..],
        &["status", "swift", "--domain", "cli"],
        &["inputs", "ts"],
        &["rust", "--domain", "cli"],
        &["rust", "E0000"],
        &["rust", "E0382", "--domain", "other"],
    ] {
        let output = common::cli().arg("explain").args(args).output().unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn mcp_build_preserves_the_real_error_and_hint_from_a_relative_crate() {
    assert_move_error("ts", "napi", "");
}

#[test]
fn c_abi_build_keeps_the_move_error_before_a_long_warning_tail() {
    let warnings = "let unused = 0;\n".repeat(32);
    assert_move_error("c", "c-abi", &format!("pub fn noisy() {{\n{warnings}}}"));
}

fn assert_move_error(language: &str, kind: &str, extra_source: &str) {
    use std::io::Write as _;
    use std::process::Stdio;

    // No network or language runtime needed. A compiler error occurs before linking.
    let dir = common::Scratch::new(
        std::env::temp_dir().join(format!("ra-build-hint-{kind}-{}", std::process::id())),
    );
    let unit = dir.join("relative unit");
    std::fs::create_dir_all(unit.join("src")).unwrap();
    std::fs::write(
        unit.join("rattle-anything.json"),
        json!({
            "schema":"rattle-anything/bridge@1", "root":"..", "unit":format!("example.{language}"),
            "language":language, "kind":kind, "crate_name":"ra-move-test",
            "exports":[], "classes":[], "js_only":[]
        })
        .to_string(),
    )
    .unwrap();
    std::fs::write(
        unit.join("Cargo.toml"),
        "[package]\nname='ra-move-test'\nversion='0.1.0'\nedition='2021'\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        unit.join("src/lib.rs"),
        format!("pub fn take(x: String) -> String {{ let y = x; drop(y); x }}\n{extra_source}"),
    )
    .unwrap();
    let mut child = common::cli()
        .arg("mcp")
        .current_dir(&dir)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TERM_COLOR", "always")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let request = json!({"jsonrpc":"2.0", "method":"tools/call","id":1,
        "params":{"name":"build","arguments":{"crate":"relative unit"}}});
    writeln!(child.stdin.take().unwrap(), "{request}").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let response: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let failure = &response["result"]["structuredContent"];
    assert_eq!(failure["code"], "build_failed", "{response}");
    assert!(
        failure["message"].as_str().unwrap().contains("E0382"),
        "{response}"
    );
    assert!(
        failure["next"]
            .as_str()
            .unwrap()
            .contains("explain rust E0382"),
        "{response}"
    );
}
