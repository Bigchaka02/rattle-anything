use std::process::ExitCode;

use clap::ArgMatches;

mod js_format;

fn sent_to_original(unit: &str) -> bool {
    std::env::var(format!("RATTLE_ANYTHING_UNIT_{unit}")).is_ok_and(|v| v == "original")
}

pub fn dispatch(command: &str, matches: &ArgMatches) -> Option<ExitCode> {
    match command {
        "prettier" if !sent_to_original("JS_FORMAT") => Some(js_format::run(command, matches)),
        _ => None,
    }
}
