use std::io::Read;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Url;
use reqwest::blocking::{Client, Response};
use reqwest::header::{REFERER, USER_AGENT};
use reqwest::redirect::{Attempt, Policy};
use serde_json::Value;

use crate::google::https_proxy;
use crate::translate::Translation;
use crate::{Error, Result};

const HOME_URL: &str = "https://www.bing.com/translator";
const USER_AGENT_VALUE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_RESPONSE: u64 = 8 * 1024 * 1024;
const MAX_TEXT_LENGTH: usize = 1000;
const MAX_TEXT_LENGTH_CN: usize = 5000;

struct Session {
    homepage: Url,
    ig: String,
    iid: String,
    key: u64,
    token: String,
    expires_at: SystemTime,
}

impl Session {
    fn is_expired(&self) -> bool {
        SystemTime::now() >= self.expires_at
    }
}

pub struct Bing {
    client: Client,
    homepage_url: Url,
    session: Option<Session>,
}

impl Bing {
    pub fn connect(proxy: &str) -> Result<Self> {
        let mut builder = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(Policy::custom(|attempt: Attempt<'_>| {
                let host = attempt.url().host_str().unwrap_or_default();
                if attempt.previous().len() >= 10 {
                    attempt.error("too many redirects")
                } else if attempt.url().scheme() == "https"
                    && (host == "bing.com" || host.ends_with(".bing.com"))
                {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }));
        if let Some(proxy) = https_proxy(proxy)? {
            builder = builder.proxy(proxy);
        }
        let client = builder
            .build()
            .map_err(|_| Error::Key("error.bingNetwork"))?;
        let homepage_url = Url::parse(HOME_URL).map_err(|_| Error::Key("error.bingNetwork"))?;
        Ok(Self::with_client(client, homepage_url))
    }

    fn with_client(client: Client, homepage_url: Url) -> Self {
        Self {
            client,
            homepage_url,
            session: None,
        }
    }

    pub fn request(&mut self, text: &str, source: &str, target: &str) -> Result<Translation> {
        let source = language_code(source)?;
        let target = language_code(target)?;
        self.ensure_session()?;
        let session = self
            .session
            .as_ref()
            .ok_or(Error::Key("error.bingSession"))?;
        let max_length = if session.homepage.host_str() == Some("cn.bing.com") {
            MAX_TEXT_LENGTH_CN
        } else {
            MAX_TEXT_LENGTH
        };
        if text.encode_utf16().count() > max_length {
            return Err(Error::Key("error.bingLength"));
        }

        let endpoint = session
            .homepage
            .join("/ttranslatev3")
            .map_err(|_| Error::Key("error.bingSession"))?;
        let key = session.key.to_string();
        let form = [
            ("fromLang", source),
            ("text", text),
            ("to", target),
            ("token", session.token.as_str()),
            ("key", key.as_str()),
        ];
        let response = self
            .client
            .post(endpoint)
            .query(&[
                ("isVertical", "1"),
                ("IG", session.ig.as_str()),
                ("IID", session.iid.as_str()),
            ])
            .header(USER_AGENT, USER_AGENT_VALUE)
            .header(REFERER, session.homepage.as_str())
            .form(&form)
            .send();
        let body = read_body(response)?;
        parse_response(&body)
    }

    fn ensure_session(&mut self) -> Result<()> {
        if self.session.as_ref().is_none_or(Session::is_expired) {
            self.session = Some(self.fetch_session()?);
        }
        Ok(())
    }

    fn fetch_session(&self) -> Result<Session> {
        let response = self
            .client
            .get(self.homepage_url.as_str())
            .header(USER_AGENT, USER_AGENT_VALUE)
            .send();
        let response = successful(response)?;
        let final_url = response.url().clone();
        let body = read_successful_body(response)?;
        parse_session(&body, final_url)
    }
}

fn successful(response: reqwest::Result<Response>) -> Result<Response> {
    let response = response.map_err(|error| {
        if error.is_timeout() {
            Error::Key("error.bingTimeout")
        } else {
            Error::Key("error.bingNetwork")
        }
    })?;
    if !response.status().is_success() {
        return Err(Error::BingHttpStatus(response.status().as_u16()));
    }
    Ok(response)
}

fn read_body(response: reqwest::Result<Response>) -> Result<String> {
    read_successful_body(successful(response)?)
}

fn read_successful_body(response: Response) -> Result<String> {
    let mut body = Vec::new();
    response
        .take(MAX_RESPONSE + 1)
        .read_to_end(&mut body)
        .map_err(|_| Error::Key("error.bingNetwork"))?;
    if body.len() as u64 > MAX_RESPONSE {
        return Err(Error::Key("error.bingResponse"));
    }
    String::from_utf8(body).map_err(|_| Error::Key("error.bingResponse"))
}

fn parse_session(body: &str, homepage: Url) -> Result<Session> {
    let ig = extract_between(body, "IG:\"", '"').ok_or(Error::Key("error.bingSession"))?;
    let iid = extract_between(body, "data-iid=\"", '"').ok_or(Error::Key("error.bingSession"))?;
    let parameters = abuse_prevention_parameters(body).ok_or(Error::Key("error.bingSession"))?;
    let key = parameters[0]
        .as_u64()
        .ok_or(Error::Key("error.bingSession"))?;
    let token = parameters[1]
        .as_str()
        .filter(|token| !token.is_empty())
        .ok_or(Error::Key("error.bingSession"))?
        .to_owned();
    let expiry = parameters[2]
        .as_u64()
        .filter(|expiry| *expiry > 0)
        .ok_or(Error::Key("error.bingSession"))?;
    let expires_at = UNIX_EPOCH
        .checked_add(Duration::from_millis(key.saturating_add(expiry)))
        .ok_or(Error::Key("error.bingSession"))?;
    Ok(Session {
        homepage,
        ig: ig.to_owned(),
        iid: iid.to_owned(),
        key,
        token,
        expires_at,
    })
}

fn extract_between<'a>(body: &'a str, marker: &str, end: char) -> Option<&'a str> {
    let value = body.split_once(marker)?.1;
    let end = value.find(end)?;
    Some(&value[..end])
}

fn abuse_prevention_parameters(body: &str) -> Option<Value> {
    let marker = body.find("params_AbusePreventionHelper")?;
    let assignment = &body[marker..];
    let array_start = assignment.find('[')?;
    let start = marker + array_start;
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, character) in body[start..].char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return serde_json::from_str(&body[start..=start + offset]).ok();
                }
            }
            _ => {}
        }
    }
    None
}

fn language_code(language: &str) -> Result<&str> {
    let code = match language {
        "auto" => "auto-detect",
        "eo" => "epo",
        "hmn" => "mww",
        "iw" => "he",
        "jw" => "jav",
        "mn" => "mn-Cyrl",
        "no" => "nb",
        "ny" => "nya",
        "sr" => "sr-Cyrl",
        "tg" => "tgk",
        "tl" => "fil",
        "yi" => "ydd",
        "zh-CN" => "zh-Hans",
        "zh-TW" => "zh-Hant",
        code if BING_LANGUAGES.contains(&code) => code,
        _ => return Err(Error::Key("error.bingLanguage")),
    };
    Ok(code)
}

const BING_LANGUAGES: &[&str] = &[
    "af", "sq", "am", "ar", "hy", "az", "eu", "be", "bn", "bs", "bg", "ca", "ceb", "co", "hr",
    "cs", "da", "nl", "en", "et", "fi", "fr", "fy", "gl", "ka", "de", "el", "gu", "ht", "ha", "he",
    "hi", "hu", "is", "ig", "id", "ga", "it", "ja", "kn", "kk", "km", "ko", "ku", "ky", "lo", "la",
    "lv", "lt", "lb", "mk", "mg", "ms", "ml", "mt", "mi", "mr", "my", "ne", "ps", "fa", "pl", "pt",
    "pa", "ro", "ru", "sm", "st", "sn", "sd", "si", "sk", "sl", "so", "es", "su", "sw", "sv", "ta",
    "te", "th", "tr", "uk", "ur", "uz", "vi", "cy", "xh", "yo", "zu", "or", "rw", "tk", "tt", "ug",
    "epo", "mww", "jav", "mn-Cyrl", "nb", "nya", "tgk", "fil", "ydd", "zh-Hans", "zh-Hant",
    "sr-Cyrl",
];

fn parse_response(body: &str) -> Result<Translation> {
    let response: Value =
        serde_json::from_str(body).map_err(|_| Error::Key("error.bingResponse"))?;
    if response["ShowCaptcha"].as_bool() == Some(true) {
        return Err(Error::Key("error.bingCaptcha"));
    }
    if let Some(status) = response["StatusCode"].as_u64() {
        let status = u16::try_from(status).map_err(|_| Error::Key("error.bingResponse"))?;
        return Err(Error::BingHttpStatus(status));
    }
    let text = response[0]["translations"][0]["text"]
        .as_str()
        .ok_or(Error::Key("error.bingResponse"))?;
    Ok(Translation {
        text: text.to_owned(),
    })
}

#[cfg(test)]
#[path = "../../../tests/winc-google-translate/bing_unit.rs"]
mod tests;
