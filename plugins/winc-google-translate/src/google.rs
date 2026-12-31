//! Google Translate requests through its web translation RPC.

use std::io::Read;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use reqwest::blocking::{Client, Response};
use reqwest::header::CONTENT_TYPE;
use reqwest::redirect::{Attempt, Policy};
use reqwest::{Proxy, Url};
use serde_json::{Value, json};

use crate::config::is_supported_server_host;
use crate::translate::Translation;
use crate::{Error, Result};

const MAX_RESPONSE: u64 = 8 * 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

static NEXT_REQUEST_ID: AtomicU32 = AtomicU32::new(0);

pub struct Google {
    client: Client,
    server_domain: Url,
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
        return Err(Error::HttpStatus(response.status().as_u16()));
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
        return Err(Error::Key("error.response"));
    }
    Ok(body)
}

pub fn https_proxy(proxy: &str) -> Result<Option<Proxy>> {
    let proxy = proxy.trim();
    if proxy.is_empty() {
        return Ok(None);
    }
    Proxy::https(proxy)
        .map(Some)
        .map_err(|_| Error::Key("error.proxy"))
}

impl Google {
    pub fn connect(server_domain: &str, proxy: &str) -> Result<Self> {
        let mut builder = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(Policy::custom(|attempt: Attempt<'_>| {
                if attempt.previous().len() >= 10 {
                    return attempt.error("too many redirects");
                }
                if attempt.url().scheme() == "https"
                    && attempt
                        .url()
                        .host_str()
                        .is_some_and(is_supported_server_host)
                {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }));
        if let Some(proxy) = https_proxy(proxy)? {
            builder = builder.proxy(proxy);
        }
        let client = builder.build().map_err(|_| "error.network")?;
        let server_domain =
            Url::parse(server_domain).map_err(|_| Error::Key("error.serverDomain"))?;
        Ok(Self {
            client,
            server_domain,
        })
    }

    pub fn request(&self, text: &str, source: &str, target: &str) -> Result<Translation> {
        let homepage = read_body(self.client.get(self.server_domain.as_str()).send())?;
        let session_id = extract_page_value(&homepage, "FdrFJe").ok_or("error.response")?;
        let build_label = extract_page_value(&homepage, "cfb2h").ok_or("error.response")?;
        let at = extract_page_value(&homepage, "SNlM0e");
        let endpoint = self
            .server_domain
            .join("/_/TranslateWebserverUi/data/batchexecute")
            .map_err(|_| Error::Key("error.serverDomain"))?;
        let request_id = request_id()?;
        let input = json!([[text, source, target, true], [null]]).to_string();
        let request = json!([[["MkEWBc", input, null, "generic"]]]).to_string();
        let mut form = vec![("f.req", request.as_str())];
        if let Some(at) = at.as_deref() {
            form.push(("at", at));
        }
        let response = self
            .client
            .post(endpoint)
            .query(&[
                ("rpcids", "MkEWBc"),
                ("source-path", "/"),
                ("f.sid", session_id.as_str()),
                ("bl", build_label.as_str()),
                ("hl", "en-US"),
                ("soc-app", "1"),
                ("soc-platform", "1"),
                ("soc-device", "1"),
                ("_reqid", request_id.as_str()),
                ("rt", "c"),
            ])
            .form(&form)
            .header(
                CONTENT_TYPE,
                "application/x-www-form-urlencoded;charset=UTF-8",
            )
            .send();
        parse(&read_body(response)?).ok_or(Error::Key("error.response"))
    }
}

fn request_id() -> Result<String> {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| Error::Key("error.network"))?
        .subsec_millis();
    let sequence = NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed);
    Ok((1000 + (timestamp.wrapping_add(sequence) % 9000)).to_string())
}

fn extract_page_value(body: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":\"");
    let value = body.split_once(&marker)?.1;
    Some(value.split_once('"')?.0.to_owned())
}

/// Parses the XSSI-prefixed response frames used by Google's web RPC.
pub fn parse(body: &str) -> Option<Translation> {
    let body = body.strip_prefix(")]}'")?;
    let body = body.trim_start_matches(['\r', '\n']).trim();
    if let Ok(frame) = serde_json::from_str::<Value>(body)
        && let Some(translation) = parse_frame(&frame)
    {
        return Some(translation);
    }

    for line in body.lines().map(str::trim) {
        if !line.starts_with('[') {
            continue;
        }
        if let Ok(frame) = serde_json::from_str::<Value>(line)
            && let Some(translation) = parse_frame(&frame)
        {
            return Some(translation);
        }
    }
    None
}

fn parse_frame(frame: &Value) -> Option<Translation> {
    let payload = frame.as_array()?.iter().find_map(|entry| {
        (entry[0].as_str() == Some("wrb.fr") && entry[1].as_str() == Some("MkEWBc"))
            .then(|| entry[2].as_str())
            .flatten()
    })?;
    let data: Value = serde_json::from_str(payload).ok()?;
    let result = &data[1][0][0];
    let text = match result[5].as_array() {
        Some(segments) => segments
            .iter()
            .filter_map(|segment| segment[0].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        None => result[0].as_str()?.to_owned(),
    };
    let phonetic = result[1].as_str().map(str::to_owned);
    Some(Translation { text, phonetic })
}
