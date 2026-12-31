//! Google Translate requests through the `translate_a/single` endpoint.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use reqwest::blocking::{Client, Response};
use reqwest::header::RETRY_AFTER;
use reqwest::redirect::Policy;
use reqwest::{Proxy, StatusCode};
use serde_json::Value;

use crate::Result;
use crate::translate::Translation;

const SERVER: &str = "https://translate.google.com/translate_a/single";
const MAX_RESPONSE: u64 = 8 * 1024 * 1024;
const DEFAULT_COOLDOWN: Duration = Duration::from_secs(60);

pub struct Google {
    client: Client,
}

/// Retry-After is either a delay in seconds or an absolute HTTP date.
pub fn retry_delay(value: &str, now: SystemTime) -> Duration {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<u64>() {
        let delay = Duration::from_secs(seconds);
        if now.checked_add(delay).is_some() {
            return delay;
        }
    }
    httpdate::parse_http_date(value)
        .ok()
        .and_then(|date| date.duration_since(now).ok())
        .unwrap_or(DEFAULT_COOLDOWN)
}

// Commands run in separate processes. Only the empty marker's timestamp is shared.
fn cooldown_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let folder = exe.parent()?;
    folder
        .ends_with(".winc-bin")
        .then(|| folder.join(".retry-after"))
}

fn save_cooldown(until: SystemTime) -> io::Result<()> {
    let Some(path) = cooldown_path() else {
        return Ok(());
    };
    if let Ok(meta) = path.symlink_metadata()
        && !meta.is_file()
    {
        return Ok(());
    }
    let marker = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    marker.lock()?;
    if marker.metadata()?.modified()? < until {
        marker.set_modified(until)?;
    }
    Ok(())
}

fn rate_limited(delay: Duration) -> &'static str {
    let seconds = delay.as_secs() + u64::from(delay.subsec_nanos() > 0);
    eprintln!("Retry-After: {seconds}");
    "error.rateLimited"
}

fn successful(response: reqwest::Result<Response>) -> Result<Response> {
    let response = response.map_err(|err| {
        if err.is_timeout() {
            "error.timeout"
        } else {
            "error.network"
        }
    })?;
    if !response.status().is_success() {
        eprintln!("HTTP {}", response.status());
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            let now = SystemTime::now();
            let delay = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .map_or(DEFAULT_COOLDOWN, |value| retry_delay(value, now));
            // A read-only installation can still report the server's delay.
            let _ = save_cooldown(now + delay);
            return Err(rate_limited(delay));
        }
        return Err("error.http");
    }
    Ok(response)
}

fn read_body(response: reqwest::Result<Response>) -> Result<String> {
    let mut body = String::new();
    successful(response)?
        .take(MAX_RESPONSE + 1)
        .read_to_string(&mut body)
        .map_err(|_| "error.network")?;
    if body.len() as u64 > MAX_RESPONSE {
        return Err("error.response");
    }
    Ok(body)
}

pub fn https_proxy(proxy: &str) -> Result<Option<Proxy>> {
    let proxy = proxy.trim();
    if proxy.is_empty() {
        return Ok(None);
    }
    Proxy::https(proxy).map(Some).map_err(|_| "error.proxy")
}

impl Google {
    pub fn connect(proxy: &str) -> Result<Self> {
        let mut builder = Client::builder()
            .user_agent(concat!("winc-google-translate/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(15))
            .redirect(Policy::none());
        if let Some(proxy) = https_proxy(proxy)? {
            builder = builder.proxy(proxy);
        }
        let client = builder.build().map_err(|_| "error.network")?;
        Ok(Self { client })
    }

    pub fn request(&self, text: &str, source: &str, target: &str) -> Result<Translation> {
        if let Some(path) = cooldown_path()
            && let Ok(meta) = fs::symlink_metadata(path)
            && meta.is_file()
            && let Ok(until) = meta.modified()
            && let Ok(delay) = until.duration_since(SystemTime::now())
        {
            return Err(rate_limited(delay));
        }
        // A long selection overflows the query string, so the text goes in the body.
        let response = self
            .client
            .post(SERVER)
            .query(&[
                ("client", "gtx"),
                ("sl", source),
                ("tl", target),
                ("dt", "t"),
                ("dt", "rm"),
            ])
            .form(&[("q", text)])
            .send();
        parse(&read_body(response)?).ok_or("error.response")
    }
}

/// The endpoint answers with `[segments, dictionary, detected language, …]`. A
/// segment holds translated text in `0`. The romanization segment holds no text
/// and keeps the pronunciation of the source text in `3`.
pub fn parse(body: &str) -> Option<Translation> {
    let data: Value = serde_json::from_str(body).ok()?;
    let mut text = String::new();
    let mut phonetic = None;
    for segment in data[0].as_array()? {
        if let Some(part) = segment[0].as_str() {
            text.push_str(part);
        } else if phonetic.is_none() {
            phonetic = segment[3].as_str().map(str::to_owned);
        }
    }
    Some(Translation { text, phonetic })
}
