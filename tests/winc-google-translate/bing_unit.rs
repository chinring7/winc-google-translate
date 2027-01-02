use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;
use std::time::UNIX_EPOCH;

use super::{Bing, language_code, parse_response};

struct MockRequest {
    line: String,
    body: String,
}

fn mock_server(responses: Vec<String>) -> (String, JoinHandle<Vec<MockRequest>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        responses
            .into_iter()
            .map(|body| {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_request(&mut stream);
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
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
    }
    let mut body = vec![0; content_length];
    reader.read_exact(&mut body).unwrap();
    MockRequest {
        line: line.trim().to_owned(),
        body: String::from_utf8(body).unwrap(),
    }
}

#[test]
fn reuses_homepage_session_for_multiple_translations() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let homepage = format!(
        r#"<script>IG:"test-ig"</script><div data-iid="test-iid"></div><script>params_AbusePreventionHelper = [{now}, "test-token", 3600000];</script>"#
    );
    let first = r#"[{"translations":[{"text":"Bonjour"}]}]"#.to_owned();
    let second = r#"[{"translations":[{"text":"Salut"}]}]"#.to_owned();
    let (url, server) = mock_server(vec![homepage, first, second]);
    let client = reqwest::blocking::Client::builder().build().unwrap();
    let homepage_url = reqwest::Url::parse(&format!("{url}/translator")).unwrap();
    let mut bing = Bing::with_client(client, homepage_url);

    assert_eq!(bing.request("Hello", "auto", "fr").unwrap().text, "Bonjour");
    assert_eq!(bing.request("Hi", "en", "fr").unwrap().text, "Salut");

    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].line, "GET /translator HTTP/1.1");
    assert!(requests[1].line.starts_with("POST /ttranslatev3?"));
    assert!(requests[1].line.contains("IG=test-ig"));
    assert!(requests[1].line.contains("IID=test-iid"));
    assert!(requests[1].body.contains("fromLang=auto-detect"));
    assert!(requests[1].body.contains("to=fr"));
    assert!(requests[1].body.contains("token=test-token"));
    assert!(requests[2].line.starts_with("POST /ttranslatev3?"));
}

#[test]
fn refreshes_expired_homepage_session() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let homepage = format!(
        r#"<script>IG:"test-ig"</script><div data-iid="test-iid"></div><script>params_AbusePreventionHelper = [{now}, "test-token", 3600000];</script>"#
    );
    let responses = vec![
        homepage.clone(),
        r#"[{"translations":[{"text":"one"}]}]"#.to_owned(),
        homepage,
        r#"[{"translations":[{"text":"two"}]}]"#.to_owned(),
    ];
    let (url, server) = mock_server(responses);
    let client = reqwest::blocking::Client::builder().build().unwrap();
    let homepage_url = reqwest::Url::parse(&format!("{url}/translator")).unwrap();
    let mut bing = Bing::with_client(client, homepage_url);

    assert_eq!(bing.request("one", "en", "fr").unwrap().text, "one");
    bing.session.as_mut().unwrap().expires_at = UNIX_EPOCH;
    assert_eq!(bing.request("two", "en", "fr").unwrap().text, "two");

    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 4);
    assert_eq!(requests[0].line, "GET /translator HTTP/1.1");
    assert_eq!(requests[2].line, "GET /translator HTTP/1.1");
}

#[test]
fn maps_language_aliases_and_rejects_unsupported_languages() {
    assert_eq!(language_code("auto").unwrap(), "auto-detect");
    assert_eq!(language_code("zh-CN").unwrap(), "zh-Hans");
    assert_eq!(language_code("tl").unwrap(), "fil");
    assert_eq!(
        language_code("haw").unwrap_err(),
        crate::Error::Key("error.bingLanguage")
    );
}

#[test]
fn preserves_api_status_errors() {
    assert_eq!(
        parse_response(r#"{"StatusCode":429}"#).unwrap_err(),
        crate::Error::BingHttpStatus(429)
    );
}
