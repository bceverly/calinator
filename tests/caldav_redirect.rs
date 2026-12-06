//! A CalDAV server that redirects to another server must not get the
//! password sent there (reported by Bryan Everly).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;

use calinator::sync::Provider;
use calinator::sync::caldav::CalDav;

/// Answers every request on `l` with `reply`, and reports each request's text.
fn serve(l: TcpListener, reply: String, seen: mpsc::Sender<String>) {
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { break };
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let _ = seen.send(String::from_utf8_lossy(&buf[..n]).into_owned());
            let _ = s.write_all(reply.as_bytes());
        }
    });
}

#[test]
fn a_redirect_to_another_server_gets_no_password() {
    // The "other" server records anything that reaches it.
    let other = TcpListener::bind("127.0.0.1:0").unwrap();
    let other_url = format!("http://127.0.0.1:{}/steal/", other.local_addr().unwrap().port());
    let (other_tx, other_rx) = mpsc::channel();
    serve(other, "HTTP/1.1 207 Multi-Status\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(), other_tx);

    // The user's server answers with a redirect to it.
    let mine = TcpListener::bind("127.0.0.1:0").unwrap();
    let my_url = format!("http://127.0.0.1:{}/dav/", mine.local_addr().unwrap().port());
    let (mine_tx, mine_rx) = mpsc::channel();
    serve(mine, format!("HTTP/1.1 301 Moved\r\nLocation: {other_url}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"), mine_tx);

    let mut dav = CalDav::new(&my_url, "steve", "app-password").unwrap();
    let err = dav.calendars().unwrap_err().to_string();
    assert!(err.contains("doesn't send your password"), "{err}");
    // The user's own server got the login…
    assert!(mine_rx.recv_timeout(Duration::from_secs(2)).unwrap().to_lowercase().contains("authorization: basic"));
    // …and the other server got nothing at all.
    assert!(other_rx.recv_timeout(Duration::from_millis(500)).is_err(), "a request reached the other server");
}

#[test]
fn an_address_in_a_reply_pointing_elsewhere_gets_no_password() {
    let other = TcpListener::bind("127.0.0.1:0").unwrap();
    let other_url = format!("http://127.0.0.1:{}/principal/", other.local_addr().unwrap().port());
    let (other_tx, other_rx) = mpsc::channel();
    serve(other, "HTTP/1.1 207 Multi-Status\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(), other_tx);

    // The user's server names the other server as the user's principal.
    let body = format!(
        r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:"><d:response><d:href>/dav/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>{other_url}</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#
    );
    let mine = TcpListener::bind("127.0.0.1:0").unwrap();
    let my_url = format!("http://127.0.0.1:{}/dav/", mine.local_addr().unwrap().port());
    let (mine_tx, _mine_rx) = mpsc::channel();
    serve(
        mine,
        format!(
            "HTTP/1.1 207 Multi-Status\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
        mine_tx,
    );

    let mut dav = CalDav::new(&my_url, "steve", "app-password").unwrap();
    let err = dav.calendars().unwrap_err().to_string();
    assert!(err.contains("doesn't send your password"), "{err}");
    assert!(other_rx.recv_timeout(Duration::from_millis(500)).is_err(), "a request reached the other server");
}

#[test]
fn a_redirect_on_the_same_server_keeps_the_login() {
    // /dav/ moved to /moved/ on the same server: the login must follow it.
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}/dav/", l.local_addr().unwrap().port());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { break };
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let reply = if req.contains(" /dav/ ") {
                "HTTP/1.1 301 Moved\r\nLocation: /moved/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            } else {
                "HTTP/1.1 207 Multi-Status\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            };
            let _ = tx.send(req);
            let _ = s.write_all(reply.as_bytes());
        }
    });

    let mut dav = CalDav::new(&url, "steve", "app-password").unwrap();
    let _ = dav.calendars();
    let moved = std::iter::from_fn(|| rx.recv_timeout(Duration::from_secs(2)).ok())
        .find(|r| r.contains(" /moved/ "))
        .expect("the redirect was followed");
    assert!(moved.to_lowercase().contains("authorization: basic"), "the login did not follow the redirect");
}
