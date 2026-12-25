use std::collections::BTreeSet;

use serde::Serialize;

use super::entry::{Entry, Identity};
use crate::obligations::Ledger;
use crate::obligations::evidence::{CliProbe, HttpProbe, Lens};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "class", rename_all = "kebab-case")]
pub(crate) enum Class {
    Refused,
    Recorded,
    Explained { by: String, gains: Vec<String> },
    Outside { why: String },
}

#[derive(Clone, Debug)]
pub(crate) struct Judged {
    pub id: String,
    pub entry: Entry,
    pub class: Class,
}

impl Judged {
    pub fn blocks(&self) -> bool {
        matches!(self.class, Class::Outside { .. })
    }

    pub fn case_name(&self) -> String {
        format!("fallback-{}", self.entry.digest())
    }
}

pub(crate) fn judge(
    lens: &Lens,
    ledger: &Ledger,
    uncovered: &BTreeSet<String>,
    entries: Vec<Entry>,
    journal: bool,
) -> Vec<Judged> {
    let mut out: Vec<Judged> = entries
        .into_iter()
        .map(|entry| Judged {
            id: entry.id(),
            class: class_of(lens, &entry, journal),
            entry,
        })
        .collect();
    let mut clis = Vec::new();
    let mut https = Vec::new();
    for j in &out {
        if !matches!(j.class, Class::Explained { .. }) {
            continue;
        }
        let name = j.case_name();
        match &j.entry.identity {
            Identity::Cli { args, .. } => clis.push(CliProbe {
                name,
                args: args.clone(),
            }),
            Identity::Http { method, path, .. } => https.push(HttpProbe {
                name,
                method: method.clone(),
                target: path.clone(),
            }),
            Identity::Skipped { .. } | Identity::Truncated { .. } => {}
        }
    }
    if uncovered.is_empty() || (clis.is_empty() && https.is_empty()) {
        return out;
    }
    let gained = lens.gains(ledger, uncovered, &clis, &https);
    for j in &mut out {
        let name = j.case_name();
        if let Class::Explained { gains, .. } = &mut j.class
            && let Some(found) = gained.get(&name)
        {
            let mut found = found.clone();
            found.sort();
            found.dedup();
            *gains = found;
        }
    }
    out
}

fn class_of(lens: &Lens, entry: &Entry, journal: bool) -> Class {
    match &entry.identity {
        Identity::Skipped { bytes, .. } => {
            return Class::Outside {
                why: format!(
                    "a fallback of {bytes} bytes was too long to be journaled: nothing is known of it but its size; run again with a fresh journal, or waive it"
                ),
            };
        }
        Identity::Truncated { bytes, .. } => {
            return Class::Outside {
                why: format!(
                    "the journal reached its bound after {bytes} bytes: later fallbacks were not written; run again with a fresh journal, or waive it"
                ),
            };
        }
        _ => {}
    }
    if journal && !entry.served() {
        return Class::Refused;
    }
    match &entry.identity {
        Identity::Cli { lossy: true, .. } => Class::Outside {
            why: "an argument is not UTF-8: the line shown is not the line that ran, so no case can be matched to it or recorded from it".to_string(),
        },
        Identity::Cli { args, stdin, .. } => {
            if lens.cli_recorded(args, stdin.as_ref()) {
                return Class::Recorded;
            }
            match lens.cli_explained(args) {
                Ok(()) => Class::Explained {
                    by: "a command line the registry reads".to_string(),
                    gains: Vec::new(),
                },
                Err(why) => Class::Outside { why },
            }
        }
        Identity::Http { method, path, body } => {
            if lens.http_recorded(method, path, body.as_ref()) {
                return Class::Recorded;
            }
            match lens.http_explained(method, path) {
                Ok(route) => Class::Explained {
                    by: format!("route {route}"),
                    gains: Vec::new(),
                },
                Err(why) => Class::Outside { why },
            }
        }
        Identity::Skipped { .. } | Identity::Truncated { .. } => Class::Outside {
            why: "nothing is known of it".to_string(),
        },
    }
}
