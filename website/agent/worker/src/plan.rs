use serde_json::{Map, Value, json};

const DOCS: &str = "https://rustanything.ai/docs/";

struct Step {
    title: &'static str,
    why: String,
    command: Option<&'static str>,
    docs: &'static str,
}

fn step(
    title: &'static str,
    why: impl Into<String>,
    command: Option<&'static str>,
    docs: &'static str,
) -> Step {
    Step {
        title,
        why: why.into(),
        command,
        docs,
    }
}

pub fn plan(args: &Map<String, Value>) -> Value {
    let text = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default();
    let flag = |k: &str| args.get(k).and_then(Value::as_bool);
    let (language, scope, goal) = (text("language"), text("scope"), text("goal"));
    let units = args.get("units").and_then(Value::as_u64);
    let whole = matches!(scope, "command-line app" | "server");
    let mut steps = vec![step(
        "Work on a copy",
        "Recording runs the real code. Use a copy of the project and test data.",
        None,
        "introduction/quick-start",
    )];
    if matches!(goal, "" | "speed") {
        steps.push(step(
            "Measure before porting",
            "One real run shows whether a port can pay off. Keep the original if it cannot.",
            Some("rust-anything worth-it . -- <command that runs a real workload>"),
            "concepts/worth-it",
        ));
    }
    steps.push(step(
        "Map the project",
        match units {
            Some(n) if n > 1 => format!(
                "It lists what can be ported and in which order. Start with one of your {n} units, not all."
            ),
            _ => "It lists what can be ported, in which order, and which dependencies need attention.".into(),
        },
        Some("rust-anything analyze ."),
        "concepts/analyze",
    ));
    if whole {
        let server = scope == "server";
        steps.push(step(
            "Record the whole app",
            "The recording of the original is what every build is compared with.",
            Some(if server {
                "rust-anything app record . --http -- <command that starts the server>"
            } else {
                "rust-anything app record . -- <command that runs the app>"
            }),
            if server {
                "whole-apps/servers"
            } else {
                "whole-apps/record-replay"
            },
        ));
        steps.push(step(
            "Create the Rust entry point",
            "It sends everything that is not ported yet to the original.",
            Some("rust-anything app front-door ."),
            "whole-apps/front-door",
        ));
    }
    if flag("hasTests") == Some(false) {
        steps.push(step(
            "Collect real inputs first",
            "Without tests, generated inputs are the only coverage. Add inputs just below, at and above each business limit.",
            None,
            "concepts/record",
        ));
    }
    steps.push(step(
        "Scaffold one unit",
        "It creates the Rust crate and the bindings for one file.",
        Some("rust-anything bridge . <file>"),
        "concepts/bridge",
    ));
    steps.push(step(
        "Record the original",
        match flag("hasTests") {
            Some(true) => "It saves inputs, return values and errors. Your tests can supply inputs where the language supports it.",
            _ => "It saves inputs, return values and errors.",
        },
        Some("rust-anything record <crate>"),
        "concepts/record",
    ));
    steps.push(step(
        "Write the port, build it and compare",
        "The comparison shows the first difference for each failing input.",
        Some("rust-anything build <crate> && rust-anything diff <crate>"),
        "concepts/diff",
    ));
    steps.push(step(
        "Run the gate and read what it did not check",
        "Passing means the recorded cases match and the configured checks passed. It is not a proof.",
        Some("rust-anything gate <crate>"),
        "concepts/gate",
    ));
    if whole {
        steps.push(step(
            "Replay the whole app",
            "Run the new build against the recording after each unit you connect.",
            Some("rust-anything app replay ."),
            "whole-apps/record-replay",
        ));
    }
    steps.push(step(
        "Move callers step by step",
        "Compare both versions while callers still get the original answer, where the language supports it. Test the way back before you switch.",
        None,
        "guides/rollout",
    ));
    let mut watch = vec![
        "Inputs nobody recorded are not compared. Add real ones from production samples and bug reports.",
    ];
    if flag("sideEffects") != Some(false) {
        watch.push("Side effects: files, databases and calls to other services need a test database and recorded replies. Some writes cannot be compared, and the gate names them.");
    }
    if matches!(language, "Kotlin" | "PowerShell" | "Swift") {
        watch.push("This language is tested on fixtures only, not on a published real project. Expect gaps and start very small.");
    }
    if goal == "speed" {
        watch.push("Small functions called very often can get slower, because crossing between the two languages costs time. Measure with rust-anything bench.");
    }
    if goal == "one binary" && !whole {
        watch.push("A single binary needs the whole app ported. One function or module stays inside the original program.");
    }
    if language == "C" && goal == "safety" {
        watch.push("Keep unsafe Rust small. The gate asks for a SAFETY comment on each use.");
    }
    let steps: Vec<Value> = steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let mut out = Map::new();
            out.insert("step".into(), json!(i + 1));
            out.insert("title".into(), json!(s.title));
            out.insert("why".into(), json!(s.why));
            if let Some(command) = s.command {
                out.insert("command".into(), json!(command));
            }
            out.insert("docs".into(), json!(format!("{DOCS}{}", s.docs)));
            Value::Object(out)
        })
        .collect();
    json!({
        "source": "https://rustanything.ai",
        "basis": "Fixed rules applied to the facts you sent. No code was read and nothing was measured.",
        "facts": args,
        "steps": steps,
        "watchFor": watch,
        "languagePage": format!("{DOCS}languages/{}", page(language)),
        "limits": format!("{DOCS}concepts/limits"),
    })
}

fn page(language: &str) -> &str {
    match language {
        "TypeScript" | "JavaScript" => "typescript",
        "Python" => "python",
        "Go" => "go",
        "Ruby" => "ruby",
        "Java" => "java",
        "Kotlin" => "kotlin",
        "PHP" => "php",
        "C#" => "csharp",
        "PowerShell" => "powershell",
        "Swift" => "swift",
        "C" => "c",
        _ => "overview",
    }
}
