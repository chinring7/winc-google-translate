//! Google Translate requests through the `translate_a/single` endpoint.

use std::io::Read;
use std::time::Duration;

use reqwest::Proxy;
use reqwest::blocking::{Client, Response};
use reqwest::redirect::Policy;
use serde_json::Value;

use crate::Result;
use crate::translate::Translation;

const SERVER: &str = "https://translate.google.com/translate_a/single";
const MAX_RESPONSE: u64 = 8 * 1024 * 1024;

pub struct Google {
    client: Client,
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
            .timeout(Duration::from_secs(15))
            .redirect(Policy::none());
        if let Some(proxy) = https_proxy(proxy)? {
            builder = builder.proxy(proxy);
        }
        let client = builder.build().map_err(|_| "error.network")?;
        Ok(Self { client })
    }

    pub fn request(&self, text: &str, source: &str, target: &str) -> Result<Translation> {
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
