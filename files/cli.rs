//! Minimal command-line interface for the Orchestral Tools Berlin Brass helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Orchestral Tools Berlin Brass v1.5.7 - Windows helper\n\
     \n\
     USAGE:\n\
         orchestral-tools-berlin-brass-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Orchestral Tools Berlin Brass\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Orchestral Tools Berlin Brass and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
