use std::env;

use crate::Result;

pub struct Config {
    pub source: String,
    pub first: String,
    pub second: String,
    pub proxy: String,
}

impl Config {
    pub fn read() -> Result<Self> {
        let setting = |name| env::var(name).map_err(|_| "error.config");
        Ok(Self {
            source: setting("TRANSLATE_SOURCE")?,
            first: setting("TRANSLATE_FIRST")?,
            second: setting("TRANSLATE_SECOND")?,
            proxy: env::var("TRANSLATE_PROXY").unwrap_or_default(),
        })
    }
}
