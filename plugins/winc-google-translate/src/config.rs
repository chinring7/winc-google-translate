use std::env;

use reqwest::Url;
use serde_json::Value;

use crate::{Error, Result};

pub const DEFAULT_SERVER_DOMAIN: &str = "https://translate.google.com";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Google,
    Bing,
}

impl Provider {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "google" => Ok(Self::Google),
            "bing" => Ok(Self::Bing),
            _ => Err(Error::Key("error.config")),
        }
    }
}

const GOOGLE_TRANSLATE_HOSTS: &[&str] = &[
    "translate.google.com",
    "translate.google.cn",
    "translate.google.co.jp",
    "translate.google.co.kr",
    "translate.google.co.uk",
    "translate.google.ca",
    "translate.google.de",
    "translate.google.fr",
    "translate.google.it",
    "translate.google.es",
    "translate.google.ru",
    "translate.google.com.au",
    "translate.google.com.hk",
    "translate.google.com.tw",
    "translate.google.com.sg",
    "translate.google.com.br",
    "translate.google.co.in",
];

pub fn is_supported_server_host(host: &str) -> bool {
    GOOGLE_TRANSLATE_HOSTS.contains(&host)
}

pub fn normalize_server_domain(domain: &str) -> Result<String> {
    let url = Url::parse(domain.trim()).map_err(|_| Error::Key("error.serverDomain"))?;
    let Some(host) = url.host_str() else {
        return Err(Error::Key("error.serverDomain"));
    };
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
        || !is_supported_server_host(host)
    {
        return Err(Error::Key("error.serverDomain"));
    }
    Ok(format!("https://{host}"))
}

#[derive(Clone)]
pub struct Config {
    pub provider: Provider,
    pub server_domain: String,
    pub source: String,
    pub first: String,
    pub second: String,
    pub proxy: String,
}

impl Config {
    pub fn read() -> Result<Self> {
        let setting = |name| env::var(name).map_err(|_| "error.config");
        let server_domain = env::var("TRANSLATE_SERVER_DOMAIN")
            .unwrap_or_else(|_| DEFAULT_SERVER_DOMAIN.to_owned());
        Ok(Self {
            provider: Provider::parse(
                &env::var("TRANSLATE_PROVIDER").unwrap_or_else(|_| "google".to_owned()),
            )?,
            server_domain: normalize_server_domain(&server_domain)?,
            source: setting("TRANSLATE_SOURCE")?,
            first: setting("TRANSLATE_FIRST")?,
            second: setting("TRANSLATE_SECOND")?,
            proxy: env::var("TRANSLATE_PROXY").unwrap_or_default(),
        })
    }

    pub fn from_settings(settings: &Value) -> Result<Self> {
        let setting = |name| {
            settings[name]
                .as_str()
                .map(str::to_owned)
                .ok_or(Error::Key("error.config"))
        };
        let server_domain = settings["serverDomain"]
            .as_str()
            .unwrap_or(DEFAULT_SERVER_DOMAIN);
        let provider = settings["provider"].as_str().unwrap_or("google");
        Ok(Self {
            provider: Provider::parse(provider)?,
            server_domain: normalize_server_domain(server_domain)?,
            source: setting("fromLang")?,
            first: setting("firstLanguage")?,
            second: setting("secondLanguage")?,
            proxy: settings["httpProxy"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        })
    }
}
