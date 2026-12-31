//! Word-by-word meanings for identifiers and short phrases.

use crate::Result;
use crate::config::Config;
use crate::translate::{self, Translation};

/// Each word costs one request, and the popup keeps only the last 4 KiB.
const MAX_WORDS: usize = 16;

fn boundary(previous: char, current: char, next: Option<char>) -> bool {
    if previous.is_numeric() != current.is_numeric() {
        return true;
    }
    if previous.is_lowercase() && current.is_uppercase() {
        return true;
    }
    previous.is_uppercase() && current.is_uppercase() && next.is_some_and(char::is_lowercase)
}

/// Splits `send_message`, `sendMessage`, `HTTPServer` and `sha256` into words
/// and drops repeats, keeping the first spelling of each.
pub fn words(selection: &str) -> Vec<String> {
    let chars: Vec<char> = selection.chars().collect();
    let mut found: Vec<String> = Vec::new();
    let mut current = String::new();
    for (index, &current_char) in chars.iter().enumerate() {
        if !current_char.is_alphanumeric() {
            push(&mut current, &mut found);
            continue;
        }
        if let Some(previous) = current.chars().last()
            && boundary(previous, current_char, chars.get(index + 1).copied())
        {
            push(&mut current, &mut found);
        }
        current.push(current_char);
    }
    push(&mut current, &mut found);
    found
}

fn push(current: &mut String, found: &mut Vec<String>) {
    if !current.is_empty() {
        let word = std::mem::take(current);
        let seen = found
            .iter()
            .any(|other| other.to_lowercase() == word.to_lowercase());
        if !seen && word.chars().any(char::is_alphabetic) {
            found.push(word);
        }
    }
}

/// Returns one `word: meaning /pronunciation/` line per word.
pub fn lookup(
    selection: &str,
    config: &Config,
    mut request: impl FnMut(&str, &str) -> Result<Translation>,
) -> Result<String> {
    let words = words(selection);
    if words.is_empty() {
        return Err("error.selection");
    }
    if words.len() > MAX_WORDS {
        return Err("error.words");
    }
    let mut lines = Vec::new();
    for word in words {
        let translation = translate::translate(&word, config, &mut request)?;
        let mut line = format!("{word}: {}", translation.text);
        if let Some(phonetic) = pronunciation(&word, translation.phonetic, config, &mut request) {
            line.push_str(&format!(" /{phonetic}/"));
        }
        lines.push(line);
    }
    Ok(lines.join("\n"))
}

/// Google omits the pronunciation of a capitalized word, so ask again in lower
/// case and keep only the pronunciation. The translation stays the first one,
/// because lower case can change it, as `HTTP` and `http` show.
fn pronunciation(
    word: &str,
    phonetic: Option<String>,
    config: &Config,
    request: &mut impl FnMut(&str, &str) -> Result<Translation>,
) -> Option<String> {
    let lowercase = word.to_lowercase();
    let phonetic = match phonetic {
        Some(phonetic) => Some(phonetic),
        None if lowercase != word => request(&lowercase, &config.first)
            .ok()
            .and_then(|result| result.phonetic),
        None => None,
    };
    // Google answers with the word itself when it has no pronunciation.
    phonetic.filter(|value| {
        !translate::same_text(value, word) && !translate::same_text(value, &lowercase)
    })
}
