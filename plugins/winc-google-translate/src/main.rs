mod winc;

use std::io::{self, Read};
use std::process::ExitCode;

use serde_json::Value;

use winc_google_translate::bing::Bing;
use winc_google_translate::config::{Config, Provider};
use winc_google_translate::google::Google;
use winc_google_translate::translate::Translation;
use winc_google_translate::{Error, Result, lookup, translate};

const MAX_SELECTION: usize = 16 * 1024 * 1024;

fn run(mode: &str) -> Result<String> {
    let config = Config::read()?;
    let mut selection = String::new();
    io::stdin()
        .take(MAX_SELECTION as u64 + 1)
        .read_to_string(&mut selection)
        .map_err(|_| "error.selection")?;
    if selection.trim().is_empty() || selection.len() > MAX_SELECTION {
        return Err("error.selection".into());
    }

    let mut translator = Translator::connect(&config)?;
    translate_selection(mode, &selection, &config, &mut translator)
}

pub(crate) enum Translator {
    Google(Google),
    Bing(Bing),
}

impl Translator {
    fn connect(config: &Config) -> Result<Self> {
        match config.provider {
            Provider::Google => Ok(Self::Google(Google::connect(
                &config.server_domain,
                &config.proxy,
            )?)),
            Provider::Bing => Ok(Self::Bing(Bing::connect(&config.proxy)?)),
        }
    }

    fn request(&mut self, text: &str, config: &Config, target: &str) -> Result<Translation> {
        match self {
            Self::Google(google) => google.request(text, &config.source, target),
            Self::Bing(bing) => bing.request(text, &config.source, target),
        }
    }
}

pub(crate) fn translate_selection(
    mode: &str,
    selection: &str,
    config: &Config,
    translator: &mut Translator,
) -> Result<String> {
    if !matches!(mode, "translate" | "lookup") {
        return Err("error.config".into());
    }
    let mut request = |text: &str, target: &str| translator.request(text, config, target);
    if mode == "lookup" {
        lookup::lookup(selection, config, &mut request)
    } else {
        translate::translate(selection, config, &mut request).map(|result| result.text)
    }
}

fn localized(key: &str, chinese: bool) -> String {
    let locale = if chinese {
        include_str!("../locales/zh-CN.json")
    } else {
        include_str!("../locales/en-US.json")
    };
    let messages: Value = serde_json::from_str(locale).unwrap();
    messages[key].as_str().unwrap_or(key).to_owned()
}

fn message(error: &Error, chinese: bool) -> String {
    match error {
        Error::Key(key) => localized(key, chinese),
        Error::HttpStatus(status) => {
            localized("error.http", chinese).replace("{status}", &status.to_string())
        }
        Error::BingHttpStatus(status) => {
            localized("error.bingHttp", chinese).replace("{status}", &status.to_string())
        }
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(mode) = args.next() else {
        return winc::serve();
    };
    // The popup card is plain text, so the header is a line of the output.
    let header = args.next().as_deref() == Some("header");
    let text = match run(&mode) {
        Ok(text) => text,
        // Only popup commands can safely display an error as their result.
        Err(error) if header => {
            format!("{}\n{}", message(&error, false), message(&error, true))
        }
        Err(_) => return ExitCode::FAILURE,
    };
    if header {
        print!("{}\n\n", localized("plugin.name", false));
    }
    print!("{text}");
    ExitCode::SUCCESS
}
