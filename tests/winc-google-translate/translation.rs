use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};

use winc_google_translate::config::Config;
use winc_google_translate::google;
use winc_google_translate::lookup::{self, lookup as look_up};
use winc_google_translate::translate::{self, Translation};

fn config() -> Config {
    Config {
        source: "auto".into(),
        first: "zh-CN".into(),
        second: "en".into(),
        proxy: String::new(),
    }
}

fn response(segments: Value) -> String {
    json!([segments, null, "en"]).to_string()
}

#[test]
fn joins_segments_and_reads_the_source_pronunciation() {
    let body = response(json!([
        ["信息", "message", null, null, 10],
        [null, null, "Xìnxī", "ˈmesij"]
    ]));
    let result = google::parse(&body).unwrap();
    assert_eq!(result.text, "信息");
    assert_eq!(result.phonetic.as_deref(), Some("ˈmesij"));
}

#[test]
fn concatenates_segments_without_inserting_spaces() {
    let body = response(json!([
        ["你好世界。", "Hello world. ", null, null, 10],
        ["你好吗？", "How are you?", null, null, 10]
    ]));
    assert_eq!(google::parse(&body).unwrap().text, "你好世界。你好吗？");
}

#[test]
fn rejects_responses_without_segments() {
    assert!(google::parse("not json").is_none());
    assert!(google::parse("{}").is_none());
    assert!(google::parse("[null]").is_none());
}

#[test]
fn respects_retry_after_seconds_and_http_dates() {
    let now = UNIX_EPOCH + Duration::from_secs(784111747);
    let delay = Duration::from_secs(30);
    assert_eq!(google::retry_delay("30", now), delay);
    assert_eq!(
        google::retry_delay("Sun, 06 Nov 1994 08:49:37 GMT", now),
        delay
    );
    for invalid in ["", "invalid", "18446744073709551615"] {
        assert_eq!(google::retry_delay(invalid, now), Duration::from_secs(60));
    }
}

#[test]
fn rate_limited_translation_stops_before_the_second_language() {
    let mut requests = 0;
    let result = translate::translate("hello", &config(), |_, _| {
        requests += 1;
        Err("error.rateLimited")
    });
    assert_eq!(result.unwrap_err(), "error.rateLimited");
    assert_eq!(requests, 1);
}

#[test]
fn retries_empty_or_unchanged_text_in_the_second_language() {
    for first in ["", "你 好"] {
        let mut calls = Vec::new();
        let result = translate::translate("你好", &config(), |text, target| {
            assert_eq!(text, "你好");
            calls.push(target.to_owned());
            Ok(Translation {
                text: if target == "zh-CN" { first } else { "hello" }.into(),
                phonetic: None,
            })
        })
        .unwrap();
        assert_eq!(calls, ["zh-CN", "en"]);
        assert_eq!(result.text, "hello");
    }
}

#[test]
fn empty_results_cannot_erase_a_selection() {
    let result = translate::translate("hello", &config(), |_, _| {
        Ok(Translation {
            text: "  ".into(),
            phonetic: None,
        })
    });
    assert_eq!(result.unwrap_err(), "error.empty");
}

#[test]
fn splits_identifiers_into_words() {
    assert_eq!(lookup::words("send_message"), ["send", "message"]);
    assert_eq!(lookup::words("sendMessage"), ["send", "Message"]);
    assert_eq!(lookup::words("HTTPServer"), ["HTTP", "Server"]);
    assert_eq!(lookup::words("user.name=sha256"), ["user", "name", "sha"]);
    assert_eq!(lookup::words("send send"), ["send"]);
    assert!(lookup::words("__ .. 42").is_empty());
}

#[test]
fn looks_up_each_word_with_its_pronunciation() {
    let result = look_up("send_message", &config(), |text, target| {
        assert_eq!(target, "zh-CN");
        Ok(match text {
            "send" => Translation {
                text: "发送".into(),
                phonetic: Some("send".into()),
            },
            _ => Translation {
                text: "信息".into(),
                phonetic: Some("ˈmesij".into()),
            },
        })
    })
    .unwrap();
    // Google answers with the word itself when it has no pronunciation.
    assert_eq!(result, "send: 发送\nmessage: 信息 /ˈmesij/");
}

#[test]
fn refuses_selections_with_too_many_words() {
    let selection = [
        "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
        "juliet", "kilo", "lima", "mike", "november", "oscar", "papa", "quebec",
    ]
    .join("_");
    let result = look_up(&selection, &config(), |_, _| unreachable!());
    assert_eq!(result.unwrap_err(), "error.words");
}
