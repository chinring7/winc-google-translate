mod winc;

use std::io::{self, Read};
use std::process::ExitCode;

use serde_json::Value;

use winc_google_translate::config::Config;
use winc_google_translate::google::Google;
use winc_google_translate::{Result, lookup, translate};

const MAX_SELECTION: usize = 16 * 1024 * 1024;

fn run(mode: &str) -> Result<String> {
    if !matches!(mode, "translate" | "lookup") {
        return Err("error.config");
    }
    let config = Config::read()?;
    let mut selection = String::new();
    io::stdin()
        .take(MAX_SELECTION as u64 + 1)
        .read_to_string(&mut selection)
        .map_err(|_| "error.selection")?;
    if selection.trim().is_empty() || selection.len() > MAX_SELECTION {
        return Err("error.selection");
    }

    let google = Google::connect(&config.proxy)?;
    let request = |text: &str, target: &str| google.request(text, &config.source, target);
    if mode == "lookup" {
        lookup::lookup(&selection, &config, request)
    } else {
        translate::translate(&selection, &config, request).map(|result| result.text)
    }
}

fn message(key: &str, chinese: bool) -> String {
    let locale = if chinese {
        include_str!("../locales/zh-CN.json")
    } else {
        include_str!("../locales/en-US.json")
    };
    let messages: Value = serde_json::from_str(locale).unwrap();
    messages[key].as_str().unwrap_or(key).to_owned()
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(mode) = args.next() else {
        return winc::serve();
    };
    // The popup card is plain text, so the header is a line of the output.
    let header = args.next().as_deref() == Some("header");
    match run(&mode) {
        Ok(text) => {
            if header {
                print!("{}\n\n{text}", message("plugin.name", false));
            } else {
                print!("{text}");
            }
            ExitCode::SUCCESS
        }
        Err(key) => {
            // Background commands do not receive the Winc interface locale.
            eprintln!("{}\n{}", message(key, false), message(key, true));
            ExitCode::FAILURE
        }
    }
}
