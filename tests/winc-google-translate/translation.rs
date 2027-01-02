use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;

use serde_json::{Value, json};

use winc_google_translate::Error;
use winc_google_translate::config::{self, Config, Provider};
use winc_google_translate::google;
use winc_google_translate::lookup::{self, lookup as look_up};
use winc_google_translate::translate::{self, Translation};

fn config() -> Config {
    Config {
        provider: Provider::Google,
        server_domain: "https://translate.google.com".into(),
        source: "auto".into(),
        first: "zh-CN".into(),
        second: "en".into(),
        proxy: String::new(),
    }
}

fn rpc_response(data: Value) -> String {
    let frame = json!([[
        "wrb.fr",
        "MkEWBc",
        data.to_string(),
        null,
        null,
        null,
        "generic"
    ]])
    .to_string();
    format!(")]}}'\n\n{}\n{frame}", frame.len())
}

#[test]
fn parses_web_rpc_translation_segments() {
    let body = rpc_response(json!([
        null,
        [[[
            "message",
            null,
            null,
            null,
            null,
            [["信", null], ["息", null]],
        ]]]
    ]));
    let result = google::parse(&body).unwrap();
    assert_eq!(result.text, "信 息");
}

#[test]
fn parses_unframed_response_chunks_for_the_translation_rpc() {
    let response = rpc_response(json!([null, [[["hello", null, null, null, null, null,]]]]));
    let (prefix, response) = response.split_once("\n\n").unwrap();
    let (_, frame) = response.split_once('\n').unwrap();
    let unrelated = json!([["wrb.fr", "OtherRpc", "[]"]]);

    assert_eq!(
        google::parse(&format!("{prefix}\n{unrelated}\n{frame}"))
            .unwrap()
            .text,
        "hello"
    );
}

#[test]
fn falls_back_to_the_source_text_when_no_segments_are_returned() {
    let body = rpc_response(json!([null, [[["hello", null, null, null, null, null,]]]]));
    assert_eq!(google::parse(&body).unwrap().text, "hello");
}

#[test]
fn rejects_responses_without_segments() {
    assert!(google::parse("not json").is_none());
    assert!(google::parse("{}").is_none());
    assert!(google::parse(")]}'\n\nnot-a-length\n[]").is_none());
}

#[test]
fn accepts_only_supported_https_google_domains() {
    assert_eq!(
        config::normalize_server_domain("https://translate.google.com/").unwrap(),
        "https://translate.google.com"
    );
    for domain in [
        "http://translate.google.com",
        "https://translate.google.attacker.example",
        "https://user@translate.google.com",
        "https://translate.google.com/path",
    ] {
        assert_eq!(
            config::normalize_server_domain(domain).unwrap_err(),
            Error::Key("error.serverDomain")
        );
    }
}

#[test]
fn reads_provider_from_winc_plugin_settings() {
    let settings = json!({
        "provider": "bing",
        "fromLang": "auto",
        "firstLanguage": "zh-CN",
        "secondLanguage": "en",
        "httpProxy": "",
    });
    let config = Config::from_settings(&settings).unwrap();
    assert_eq!(config.provider, Provider::Bing);
    assert_eq!(config.source, "auto");
    assert_eq!(config.first, "zh-CN");
}

struct MockResponse {
    status: &'static str,
    body: String,
}

struct MockRequest {
    line: String,
    headers: String,
    body: String,
}

fn mock_server(responses: Vec<MockResponse>) -> (String, JoinHandle<Vec<MockRequest>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        responses
            .into_iter()
            .map(|response| {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_request(&mut stream);
                write!(
                    stream,
                    "HTTP/1.1 {}\r\nContent-Length: {}\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n{}",
                    response.status,
                    response.body.len(),
                    response.body
                )
                .unwrap();
                request
            })
            .collect()
    });
    (format!("http://{address}"), server)
}

fn read_request(stream: &mut TcpStream) -> MockRequest {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let mut headers = String::new();
    let mut content_length = 0;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        if header == "\r\n" || header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            content_length = value.trim().parse().unwrap();
        }
        headers.push_str(&header);
    }
    let mut body = vec![0; content_length];
    reader.read_exact(&mut body).unwrap();
    MockRequest {
        line: line.trim().to_owned(),
        headers,
        body: String::from_utf8(body).unwrap(),
    }
}

#[test]
fn sends_homepage_get_before_batchexecute_post() {
    let homepage =
        r#"<script>{"FdrFJe":"session-id","cfb2h":"build-label","SNlM0e":"at-token"}</script>"#
            .to_owned();
    let rpc = rpc_response(json!([
        null,
        [[["hello world", null, null, null, null, [["你好", null]],]]]
    ]));
    let (domain, server) = mock_server(vec![
        MockResponse {
            status: "200 OK",
            body: homepage,
        },
        MockResponse {
            status: "200 OK",
            body: rpc,
        },
    ]);
    let google = google::Google::connect(&domain, "").unwrap();
    let result = google.request("hello world", "auto", "zh-CN").unwrap();
    assert_eq!(result.text, "你好");

    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].line, "GET / HTTP/1.1");
    assert!(
        requests[1]
            .line
            .starts_with("POST /_/TranslateWebserverUi/data/batchexecute?")
    );
    for parameter in [
        "rpcids=MkEWBc",
        "source-path=%2F",
        "f.sid=session-id",
        "bl=build-label",
        "hl=en-US",
        "soc-app=1",
        "soc-platform=1",
        "soc-device=1",
        "rt=c",
    ] {
        assert!(requests[1].line.contains(parameter), "{parameter}");
    }
    assert!(
        requests[1]
            .headers
            .to_ascii_lowercase()
            .contains("application/x-www-form-urlencoded;charset=utf-8")
    );
    assert!(requests[1].body.starts_with("f.req=%5B%5B%5B%22MkEWBc%22"));
    assert!(requests[1].body.contains("at=at-token"));
    assert!(requests[1].body.contains("%5C%22auto%5C%22"));
    assert!(requests[1].body.contains("%5C%22zh-CN%5C%22"));
}

#[test]
fn sends_batch_request_when_homepage_omits_optional_at_token() {
    let homepage = r#"<script>{"FdrFJe":"session-id","cfb2h":"build-label"}</script>"#.to_owned();
    let rpc = rpc_response(json!([
        null,
        [[["hello", null, null, null, null, [["你好", null]],]]]
    ]));
    let (domain, server) = mock_server(vec![
        MockResponse {
            status: "200 OK",
            body: homepage,
        },
        MockResponse {
            status: "200 OK",
            body: rpc,
        },
    ]);
    let google = google::Google::connect(&domain, "").unwrap();

    assert_eq!(
        google.request("hello", "auto", "zh-CN").unwrap().text,
        "你好"
    );
    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(!requests[1].body.contains("at="));
}

#[test]
fn returns_the_status_code_for_non_success_responses() {
    for (response_status, status_code) in [
        ("429 Too Many Requests", 429),
        ("503 Service Unavailable", 503),
    ] {
        let (domain, server) = mock_server(vec![MockResponse {
            status: response_status,
            body: String::new(),
        }]);
        let google = google::Google::connect(&domain, "").unwrap();
        let error = google.request("hello", "auto", "zh-CN").unwrap_err();
        assert_eq!(error, Error::HttpStatus(status_code));
        assert_eq!(server.join().unwrap().len(), 1);
    }
}

#[test]
fn propagates_http_status_without_retrying_the_second_language() {
    let mut requests = 0;
    let result = translate::translate("hello", &config(), |_, _| {
        requests += 1;
        Err(Error::HttpStatus(429))
    });
    assert_eq!(result.unwrap_err(), Error::HttpStatus(429));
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
        Ok(Translation { text: "  ".into() })
    });
    assert_eq!(result.unwrap_err(), Error::Key("error.empty"));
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
fn looks_up_each_word() {
    let mut requests = Vec::new();
    let result = look_up("send_message", &config(), |text, target| {
        assert_eq!(target, "zh-CN");
        requests.push(text.to_owned());
        Ok(match text {
            "send" => Translation {
                text: "发送".into(),
            },
            _ => Translation {
                text: "信息".into(),
            },
        })
    })
    .unwrap();
    assert_eq!(result, "send: 发送\nmessage: 信息");
    assert_eq!(requests, ["send", "message"]);
}

#[test]
fn refuses_selections_with_too_many_words() {
    let selection = [
        "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
        "juliet", "kilo", "lima", "mike", "november", "oscar", "papa", "quebec",
    ]
    .join("_");
    let result = look_up(&selection, &config(), |_, _| unreachable!());
    assert_eq!(result.unwrap_err(), Error::Key("error.words"));
}

#[test]
fn lookup_does_not_make_extra_requests_for_capitalized_words() {
    let mut requests = Vec::new();
    let result = look_up("HTTP_server", &config(), |text, _| {
        requests.push(text.to_owned());
        Ok(Translation {
            text: if text == "HTTP" {
                "超文本传输协议"
            } else {
                "服务器"
            }
            .into(),
        })
    })
    .unwrap();
    assert_eq!(result, "HTTP: 超文本传输协议\nserver: 服务器");
    assert_eq!(requests, ["HTTP", "server"]);
}
