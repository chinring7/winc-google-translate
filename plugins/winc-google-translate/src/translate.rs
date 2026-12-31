//! Translation rules from imlinhanchao/vsc-google-translate, src/tranlate.js.

use crate::Result;
use crate::config::Config;

#[derive(Debug, PartialEq)]
pub struct Translation {
    pub text: String,
    /// The pronunciation of the source text, when Google returns one.
    pub phonetic: Option<String>,
}

pub fn same_text(left: &str, right: &str) -> bool {
    left.split_whitespace()
        .flat_map(str::chars)
        .eq(right.split_whitespace().flat_map(str::chars))
}

pub fn translate(
    selection: &str,
    config: &Config,
    mut request: impl FnMut(&str, &str) -> Result<Translation>,
) -> Result<Translation> {
    let mut result = request(selection, &config.first)?;
    let unchanged = same_text(&result.text, selection);
    if (unchanged || result.text.trim().is_empty()) && config.first != config.second {
        let second = request(selection, &config.second)?;
        if !second.text.trim().is_empty() {
            result = second;
        }
    }
    if result.text.trim().is_empty() {
        return Err("error.empty".into());
    }
    Ok(result)
}
