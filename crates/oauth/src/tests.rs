use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::*;

#[test]
fn pkce_rfc7636_vector() {
    // RFC 7636, Appendix B.
    assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
}

#[test]
fn url_coding_roundtrip() {
    let s = "https://mail.google.com/ a+b@c.d/ü%";
    assert_eq!(dec(&enc(s)), s);
    assert_eq!(dec("a+b%2Fc%zz"), "a b/c%zz");
    assert_eq!(query_param("x=1&code=4%2F0Ab&state=s", "code").as_deref(), Some("4/0Ab"));
}

#[test]
fn xoauth2_format() {
    assert_eq!(xoauth2("a@b.c", "tok"), "user=a@b.c\x01auth=Bearer tok\x01\x01");
}

/// A token endpoint that checks PKCE and answers like Google.
async fn fake_token_server() -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/token", l.local_addr().unwrap());
    let h = tokio::spawn(async move {
        let mut bodies = Vec::new();
        for _ in 0..2 {
            let (mut s, _) = l.accept().await.unwrap();
            let mut buf = vec![0u8; 16384];
            let mut n = 0;
            // Read headers + body (small, single segment in practice).
            loop {
                let k = s.read(&mut buf[n..]).await.unwrap();
                n += k;
                let text = String::from_utf8_lossy(&buf[..n]).to_string();
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let len: usize = head
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())
                        })
                        .unwrap_or(0);
                    if body.len() >= len {
                        bodies.push(body.to_string());
                        break;
                    }
                }
                if k == 0 {
                    break;
                }
            }
            let body = bodies.last().unwrap();
            let json = if body.contains("grant_type=authorization_code") {
                r#"{"access_token":"at1","refresh_token":"rt1","expires_in":3599,"token_type":"Bearer"}"#
            } else {
                r#"{"access_token":"at2","expires_in":3599,"token_type":"Bearer"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{json}",
                json.len()
            );
            s.write_all(resp.as_bytes()).await.unwrap();
        }
        bodies
    });
    (url, h)
}

#[tokio::test]
async fn full_flow_against_fake_provider() {
    let (token_url, server) = fake_token_server().await;
    let provider = Provider {
        id: "test",
        name: "Test",
        auth_url: "https://auth.example/authorize".into(),
        token_url,
        scopes: &["mail"],
        extra: &[("access_type", "offline")],
        redirect_host: "127.0.0.1",
        setup: &[],
        console_url: "",
    };
    let client = Client { client_id: "cid".into(), client_secret: Some("csecret".into()) };
    let pending = begin(&provider, &client, Some("me@example.com")).await.unwrap();
    let url = pending.url.clone();
    assert!(url.starts_with("https://auth.example/authorize?response_type=code&client_id=cid"));
    assert!(url.contains("code_challenge_method=S256") && url.contains("login_hint=me%40example.com"));
    let q = url.split_once('?').unwrap().1;
    let state = query_param(q, "state").unwrap();
    let redirect = query_param(q, "redirect_uri").unwrap();
    let challenge_sent = query_param(q, "code_challenge").unwrap();

    // The "browser": a stray request first, then the real redirect.
    let addr = redirect.trim_start_matches("http://").trim_end_matches('/').to_string();
    let browser = tokio::spawn(async move {
        for path in ["/favicon.ico".to_string(), format!("/?state={state}&code=4%2Fcode")] {
            let mut s = TcpStream::connect(&addr).await.unwrap();
            s.write_all(format!("GET {path} HTTP/1.1\r\nhost: x\r\n\r\n").as_bytes()).await.unwrap();
            let mut out = String::new();
            let _ = s.read_to_string(&mut out).await;
            if path.contains("code") {
                assert!(out.contains("Signed in"), "{out}");
            }
        }
    });
    let tokens = pending.finish(Duration::from_secs(10)).await.unwrap();
    browser.await.unwrap();
    assert_eq!(tokens.access_token, "at1");
    assert_eq!(tokens.refresh_token.as_deref(), Some("rt1"));
    assert!(tokens.fresh());

    let again = refresh(&provider, &client, "rt1").await.unwrap();
    assert_eq!(again.access_token, "at2");
    assert_eq!(again.refresh_token.as_deref(), Some("rt1"), "keeps the refresh token when not rotated");

    let bodies = server.await.unwrap();
    let exchange = &bodies[0];
    let verifier = query_param(exchange, "code_verifier").unwrap();
    assert_eq!(challenge(&verifier), challenge_sent, "PKCE verifier matches the challenge");
    assert_eq!(query_param(exchange, "code").as_deref(), Some("4/code"));
    assert_eq!(query_param(exchange, "client_secret").as_deref(), Some("csecret"));
    assert!(bodies[1].contains("grant_type=refresh_token"));
}

#[tokio::test]
async fn refused_consent_is_an_auth_error() {
    let provider = provider("google").unwrap();
    let pending = begin(&provider, &Client { client_id: "cid".into(), client_secret: None }, None).await.unwrap();
    let q = pending.url.split_once('?').unwrap().1.to_string();
    let state = query_param(&q, "state").unwrap();
    let addr = query_param(&q, "redirect_uri").unwrap().trim_start_matches("http://").trim_end_matches('/').to_string();
    tokio::spawn(async move {
        let mut s = TcpStream::connect(&addr).await.unwrap();
        s.write_all(format!("GET /?state={state}&error=access_denied HTTP/1.1\r\n\r\n").as_bytes()).await.unwrap();
    });
    let err = pending.finish(Duration::from_secs(5)).await.unwrap_err();
    assert_eq!(err.kind, zack_core::error::ErrorKind::Auth);
    assert!(err.message.contains("access_denied"));
}
