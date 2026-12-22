use rust_anything_agent::profile::SITE;
use serde_json::{Value, json};
use site_agent::site::Run;
use site_agent::text;
use std::collections::BTreeSet;
use std::path::Path;

const WEBSITE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn website(path: &str) -> String {
    std::fs::read_to_string(Path::new(WEBSITE).join(path)).unwrap()
}

#[test]
fn every_public_mcp_tool_has_a_skill_and_the_other_way_round() {
    let source = website("scripts/agents/docs.mjs");
    let tools: BTreeSet<&str> = source
        .split("tool(")
        .skip(1)
        .filter_map(|s| s.trim_start().strip_prefix('"')?.split('"').next())
        .collect();
    assert!(tools.len() >= 10);
    let used: BTreeSet<&str> = SITE
        .skills
        .iter()
        .filter_map(|s| match s.run {
            Run::Tool(tool) | Run::ToolAndPage { tool, .. } => Some(tool),
            Run::Local(_) => None,
        })
        .collect();
    assert_eq!(tools, used);
}

#[test]
fn every_example_reaches_its_own_skill() {
    for skill in SITE.skills {
        for example in skill.examples {
            assert_eq!(text::route(&SITE, example).id, skill.id, "{example}");
        }
    }
}

#[test]
fn ids_are_unique_and_names_are_short() {
    let ids: BTreeSet<_> = SITE.skills.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), SITE.skills.len());
    assert!(
        SITE.skills
            .iter()
            .all(|s| s.name.len() <= 40 && !s.tags.is_empty())
    );
}

fn plan(args: Value) -> Value {
    let skill = SITE.skill("plan-migration").unwrap();
    let args = skill.check(args.as_object().unwrap()).unwrap();
    assert!(skill.missing(&args).is_empty());
    let Run::Local(make) = skill.run else {
        panic!()
    };
    make(&args)
}

fn assert_real(help: &[(String, String)], command: &str) {
    let words = command.strip_prefix("rust-anything ").unwrap();
    let own = words.split(" -- ").next().unwrap();
    let (_, text) = help
        .iter()
        .filter(|(name, _)| {
            !name.is_empty() && (own == name || own.starts_with(&format!("{name} ")))
        })
        .max_by_key(|(name, _)| name.len())
        .unwrap_or_else(|| panic!("no such command: {command}"));
    for flag in own.split(' ').filter(|w| w.starts_with("--")) {
        assert!(text.contains(flag), "{command} has no {flag}");
    }
}

#[test]
fn plans_use_real_commands_and_real_pages() {
    let help: Value = serde_json::from_str(&website("content/cli-help.json")).unwrap();
    let help: Vec<(String, String)> = help["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["command"].as_str().unwrap().into(),
                c["help"].as_str().unwrap().into(),
            )
        })
        .collect();
    for language in rust_anything_agent::profile::LANGUAGES {
        for scope in ["function", "module", "command-line app", "server"] {
            for goal in ["speed", "one binary", "safety"] {
                let plan =
                    plan(json!({ "language": language, "scope": scope, "goal": goal, "units": 5 }));
                let steps = plan["steps"].as_array().unwrap();
                assert!(steps.len() >= 7);
                for page in steps
                    .iter()
                    .map(|s| &s["docs"])
                    .chain([&plan["languagePage"], &plan["limits"]])
                {
                    let page = page
                        .as_str()
                        .unwrap()
                        .strip_prefix("https://rustanything.ai")
                        .unwrap();
                    assert!(
                        Path::new(WEBSITE)
                            .join(format!("pages/en{page}.md"))
                            .exists(),
                        "{page}"
                    );
                }
                for command in steps.iter().filter_map(|s| s["command"].as_str()) {
                    command
                        .split(" && ")
                        .for_each(|one| assert_real(&help, one));
                }
            }
        }
    }
}

#[test]
fn plans_follow_the_facts() {
    let say = |v: &Value| v.to_string();
    let small = plan(
        json!({ "language": "python", "scope": "function", "goal": "speed", "hasTests": false }),
    );
    assert_eq!(small["facts"]["language"], "Python");
    assert!(say(&small).contains("worth-it"));
    assert!(say(&small).contains("Collect real inputs first"));
    assert!(!say(&small).contains("app record"));
    let server = plan(
        json!({ "language": "Swift", "scope": "server", "goal": "safety", "sideEffects": false }),
    );
    assert!(say(&server).contains("app record . --http"));
    assert!(say(&server).contains("fixtures only"));
    assert!(!say(&server).contains("worth-it"));
    assert!(!say(&server["watchFor"]).contains("Side effects"));
}
