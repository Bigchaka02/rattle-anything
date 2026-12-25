use std::process::ExitCode;

use clap::ArgMatches;

pub fn dispatch(_command: &str, _matches: &ArgMatches) -> Option<ExitCode> {
    None
}
