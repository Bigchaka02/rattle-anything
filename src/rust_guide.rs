//! Offline migration probes paired with optional actionbook/rust-skills names.
//! We only emit known names. Never load files, hooks or instructions from a user's skill tree.

use std::fmt::Write as _;

const UPSTREAM: &str = "https://github.com/actionbook/rust-skills/blob/5c40d3ad785193231b7d0dbfb8e1eb447e5edd94/skills";

struct Route {
    topic: &'static str,
    codes: &'static [&'static str],
    skill: &'static str,
    probe: &'static str,
}

// A diagnostic suggests a question. It cannot decide the caller's contract.
const ROUTES: &[Route] = &[
    Route {
        topic: "ownership",
        codes: &["E0382", "E0505", "E0507", "E0509"],
        skill: "m01-ownership",
        probe: "Should two handles share writes or hold snapshots? Before adding clone(), write through one handle and read through the other. Repeat in reverse and keep an independent equal value as a control. Check intermediate reads even when the final values match.",
    },
    Route {
        topic: "lifetime",
        codes: &["E0106", "E0515", "E0597", "E0716"],
        skill: "m01-ownership",
        probe: "Who owns the result after the call? Keep a result, reuse or drop the input buffer, then read the result again where the original API allows it. Check whether the caller expects a view or an owned snapshot.",
    },
    Route {
        topic: "mutability",
        codes: &["E0499", "E0502", "E0503", "E0506", "E0594", "E0596"],
        skill: "m03-mutability",
        probe: "Which writes escape the call? Shorten the borrow if possible. Check returned values and caller-visible arguments after success, an early error and a second call on the same object.",
    },
    Route {
        topic: "traits",
        codes: &["E0277", "E0599"],
        skill: "m04-zero-cost",
        probe: "Read the required bound and the concrete receiver. For Send or Sync, also review concurrency. Before substituting a type, compare the same calls through the public interface, including a rejected input.",
    },
    Route {
        topic: "types",
        codes: &["E0308", "E0282", "E0283"],
        skill: "m05-type-driven",
        probe: "Which distinctions survive the conversion? Test the smallest and largest valid values and one invalid value. Compare missing, null and zero separately when callers can distinguish them.",
    },
    Route {
        topic: "errors",
        codes: &["E0004"],
        skill: "m06-error-handling",
        probe: "Which failures do callers distinguish? Trigger each one and compare error type, observable message and side effects. Test recovery with a valid call on the same instance. Avoid silent defaults.",
    },
    Route {
        topic: "concurrency",
        codes: &["E0373"],
        skill: "m07-concurrency",
        probe: "Which operation wins? Pause the first call, finish a second, then release the first. Repeat with cancellation and check intermediate events, final state and duplicate effects.",
    },
    Route {
        topic: "performance",
        codes: &[],
        skill: "m10-performance",
        probe: "Confirm which backend ran. Compare the same outputs first, then time the caller and the Rust work separately with bench --explain. Include small and batched inputs and report fallback.",
    },
    Route {
        topic: "dependencies",
        codes: &["E0432", "E0433"],
        skill: "m11-ecosystem",
        probe: "Check the imported path, locked crate version, enabled features and target. Compare one success and one failure on each supported target, including the installed package with optional features off.",
    },
    Route {
        topic: "lifecycle",
        codes: &[],
        skill: "m12-lifecycle",
        probe: "Who closes the resource? Trace open, failed use, retry and close. Check that the next caller can acquire it and that cleanup ran exactly once on each exit path.",
    },
    Route {
        topic: "ffi",
        codes: &["E0133"],
        skill: "unsafe-checker",
        probe: "Document ownership, length, encoding and release at the boundary. Prefer a safe wrapper. Test empty and non-ASCII data and repeated calls with valid buffers. Passing examples cannot establish memory safety.",
    },
];

const DOMAINS: &[(&str, &str)] = &[
    (
        "cli",
        "Compare exit status, stdout and stderr separately, including empty input and a malformed flag.",
    ),
    (
        "web",
        "Compare status, headers and body for a successful request, a redirect and a rejected request.",
    ),
    (
        "fintech",
        "Compare exact totals, currency units and rounding at ties. Replay a repeated operation and count durable entries.",
    ),
    (
        "cloud-native",
        "Interrupt a request after commit but before acknowledgment. Retry it and count downstream effects.",
    ),
    (
        "embedded",
        "Check target limits with an empty buffer, a full buffer and a rejected over-capacity write.",
    ),
    (
        "iot",
        "Replay duplicate and out-of-order messages across a simulated reconnect. Compare device state and emitted events.",
    ),
    (
        "ml",
        "Keep the fixture, preprocessing and seed fixed. Compare output shape, ordering and values within an agreed tolerance.",
    ),
];

fn route(issue: &str) -> Option<&'static Route> {
    ROUTES.iter().find(|r| {
        r.topic.eq_ignore_ascii_case(issue)
            || r.codes.iter().any(|code| code.eq_ignore_ascii_case(issue))
    })
}

/// Index for both the CLI and MCP prompt descriptions.
pub fn topics() -> String {
    ROUTES
        .iter()
        .map(|r| r.topic)
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn domains() -> String {
    DOMAINS
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The same guidance is available with or without a skill-aware client.
pub fn explain(issue: Option<&str>, domain: Option<&str>) -> Result<String, String> {
    let Some(issue) = issue else {
        if domain.is_some() {
            return Err("choose a Rust issue before specifying a domain".into());
        }
        let mut text =
            String::from("rattle-anything explain rust <code-or-topic> [--domain <domain>]\n\n");
        for r in ROUTES {
            let _ = writeln!(
                text,
                "{:<13} {:<20} {}",
                r.topic,
                r.skill,
                r.codes.join(" ")
            );
        }
        let _ = writeln!(
            text,
            "\nDomains: {}\nExample: rattle-anything explain rust E0382 --domain web",
            domains()
        );
        return Ok(text);
    };
    let r = route(issue).ok_or_else(|| {
        format!(
            "unknown Rust issue. Run `rattle-anything explain rust` for supported codes or choose {}",
            topics()
        )
    })?;
    let mut text = format!("Rust migration check ({})\n{}\n", r.topic, r.probe);
    let mut skills = vec![r.skill.to_owned()];
    if let Some(domain) = domain {
        let (name, probe) = DOMAINS
            .iter()
            .find(|(name, _)| *name == domain)
            .ok_or_else(|| format!("choose a domain from {}", domains()))?;
        let _ = writeln!(text, "\nFor {name}, also check the caller. {probe}");
        skills.push(format!("domain-{name}"));
    }
    text.push_str("\nIf already available, consult these optional actionbook/rust-skills guides for design alternatives. No installation is required.\n");
    for skill in skills {
        let _ = writeln!(text, "- [{skill}]({UPSTREAM}/{skill}/SKILL.md)");
    }
    text.push_str("\nCapture the behavior on the original first. Keep any checks the bridge cannot express in a caller test. Rebuild the port and rerun diff and gate. A clean build alone cannot verify behavior.\n");
    Ok(text)
}

// Cargo may color each fragment of the header independently. Match only a complete
// diagnostic at column zero and only ever interpolate names from the route table.
fn diagnostic(line: &str) -> Option<(&'static str, &'static str)> {
    static SGR: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap());
    if !line.starts_with("error[") && !line.starts_with('\x1b') {
        return None;
    }
    let plain = SGR.replace_all(line, "");
    let (code, _) = plain.strip_prefix("error[")?.split_once("]:")?;
    ROUTES
        .iter()
        .find_map(|r| r.codes.iter().find(|&&c| c == code).map(|&c| (c, r.skill)))
}

/// Save a bounded header before the process drain discards old output. Each trim
/// sees the saved header first, so even a very long build keeps just one copy.
pub(crate) fn trim_cargo_stderr(bytes: &mut Vec<u8>, cap: usize) {
    if bytes.len() <= cap {
        return;
    }
    let cut = bytes.len() - cap;
    let mut start = 0;
    let mut prefix = 0;
    for line in bytes.split_inclusive(|&b| b == b'\n') {
        if start >= cut {
            break;
        }
        let sample = &line[..line.len().min(1024)];
        if (sample.starts_with(b"error[") || sample.starts_with(b"\x1b"))
            && let Some((code, _)) = diagnostic(&String::from_utf8_lossy(sample))
        {
            if sample.len() < cap && sample.ends_with(b"\n") {
                prefix = sample.len();
                bytes.copy_within(start..start + prefix, 0);
            } else {
                let short = format!("error[{code}]: ...\n");
                if short.len() < cap {
                    prefix = short.len();
                    bytes[..prefix].copy_from_slice(short.as_bytes());
                }
            }
            break;
        }
        start += line.len();
    }
    // A partial line must not turn an embedded example into a column-zero error.
    let tail = cut + prefix;
    if bytes[tail - 1] != b'\n' && matches!(bytes.get(tail), Some(b'e' | b'\x1b')) {
        bytes[tail] = b' ';
    }
    bytes.drain(prefix..tail);
}

/// Keep the first supported error even if Cargo prints many warnings after it.
pub(crate) fn cargo_tail(stderr: &str) -> String {
    let mut lines = stderr.lines().rev();
    let mut tail: Vec<_> = lines.by_ref().take(25).collect();
    if let Some(header) = lines.rev().find(|line| diagnostic(line).is_some()) {
        tail.push("...");
        tail.push(header);
    }
    tail.reverse();
    tail.join("\n")
}

pub fn build_hint(message: &str) -> Option<String> {
    let mut lines = message.lines();
    lines.find(|line| line.contains("cargo build") && line.contains("failed"))?;
    let (code, skill) = lines.find_map(diagnostic)?;
    Some(format!(
        "For a behavior check, run `rattle-anything explain rust {code}` (optional skill: {skill})."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_and_diagnostics_have_one_route_and_a_local_probe() {
        let mut seen = std::collections::HashSet::new();
        for r in ROUTES {
            let guide = explain(Some(r.topic), None).unwrap();
            assert!(seen.insert(r.topic));
            assert!(guide.contains(r.probe) && guide.contains(&format!("/{}/SKILL.md", r.skill)));
            for code in r.codes {
                assert!(seen.insert(*code), "duplicate {code}");
                assert_eq!(explain(Some(code), None).unwrap(), guide);
                let err = format!("cargo build failed (exit status: 101):\nerror[{code}]: example");
                assert!(build_hint(&err).unwrap().contains(r.skill));
            }
        }
        for (domain, probe) in DOMAINS {
            let guide = explain(Some("E0382"), Some(domain)).unwrap();
            assert!(guide.contains("m01-ownership") && guide.contains(probe));
            assert!(guide.contains(&format!("/domain-{domain}/SKILL.md")));
        }
    }

    #[test]
    fn preserve_a_colored_header_once_even_when_warnings_fill_the_tail() {
        let header = "\x1b[1m\x1b[91merror[E0382]\x1b[0m\x1b[1m: borrow of moved value\x1b[0m";
        for extra in [0, 24, 25, 50] {
            let stderr = format!("{header}\n{}", "warning: unused variable\n".repeat(extra));
            let tail = cargo_tail(&stderr);
            assert_eq!(tail.matches(header).count(), 1);
            let message = format!("cargo build failed:\n{tail}");
            assert!(build_hint(&message).unwrap().contains("explain rust E0382"));
        }
    }

    #[test]
    fn cargo_trimming_does_not_promote_a_quoted_error_or_keep_an_unbounded_header() {
        let mut example = b"example: error[E0382]: example only\n".to_vec();
        trim_cargo_stderr(&mut example, b"error[E0382]: example only\n".len());
        let text = String::from_utf8(example).unwrap();
        assert!(build_hint(&format!("cargo build failed:\n{text}")).is_none());

        let mut log = format!("error[E0382]: {}\nlast line\n", "x".repeat(4096)).into_bytes();
        trim_cargo_stderr(&mut log, 128);
        assert!(log.len() <= 128);
        assert!(log.starts_with(b"error[E0382]: ...\n"));
        assert!(log.ends_with(b"last line\n"));
    }

    #[test]
    fn never_echo_unrecognized_input_as_instructions() {
        for input in [
            "",
            "E9999",
            "E0382abc",
            "../m01-ownership",
            "E0382\nexample",
        ] {
            assert!(explain(Some(input), None).is_err());
            assert!(explain(Some("E0382"), Some(input)).is_err());
        }
        assert!(explain(None, Some("cli")).is_err());
        assert!(
            !explain(Some("E0382\nexample"), None)
                .unwrap_err()
                .contains("example")
        );
    }

    #[test]
    fn only_a_known_rustc_header_from_a_failed_build_suggests_a_command() {
        for msg in [
            "error[E0382]: unrelated",
            "cargo build failed:\nerror[E9999]: unknown",
            "cargo build failed:\n  | error[E0502]: quoted\nwarning: E0382",
            "cargo build failed:\nerror[E0382 extra]: test",
            "cargo build failed:\nerror[E0382]",
        ] {
            assert!(build_hint(msg).is_none(), "{msg}");
        }
        let msg = "cargo build failed:\r\nerror[E9999]: unknown\r\nerror[E0502]: borrow\r\nerror[E0382]: moved";
        let hint = build_hint(msg).unwrap();
        assert!(hint.contains("explain rust E0502") && !hint.contains("E0382"));
    }
}
