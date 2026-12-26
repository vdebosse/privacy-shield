#![cfg_attr(not(test), windows_subsystem = "windows")]

mod config;
mod locale;
mod output;

use std::process::ExitCode;

use config::{Command, parse};
use locale::Language;

fn main() -> ExitCode {
    let language = match locale::windows_language() {
        Some(language) => language,
        None => {
            if output::show(Language::English.language_error(), true, false).is_err() {
                return ExitCode::FAILURE;
            }
            Language::English
        }
    };

    match parse(std::env::args_os().skip(1)) {
        Command::Help => match output::show(language.help(), false, true) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Command::Run {
            config: _config,
            has_errors,
        } => {
            if has_errors && output::show(language.invalid_arguments(), true, false).is_err() {
                return ExitCode::FAILURE;
            }
            if output::show(language.panel_unavailable(), true, false).is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::FAILURE
        }
    }
}
