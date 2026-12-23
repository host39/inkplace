//! The address of a server, as a person types it.

use std::net::TcpStream;
use std::time::Duration;

use tauri::Url;

/// How long one address of the host may take to answer.
const PATIENCE: Duration = Duration::from_secs(6);

/// The origin of a server: `https`, or `http` on this device only.
pub fn parse(typed: &str) -> Result<Url, String> {
    let typed = typed.trim();
    let whole = if typed.contains("://") {
        typed.to_owned()
    } else {
        format!("https://{typed}")
    };
    let url = Url::parse(&whole)
        .ok()
        .filter(|url| url.host_str().is_some() && matches!(url.scheme(), "http" | "https"))
        .ok_or("Enter an address like https://office.example.com.")?;
    if url.scheme() == "http" && !is_this_device(&url) {
        return Err("Inkspace needs a server with HTTPS.".to_owned());
    }
    Url::parse(&url.origin().ascii_serialization()).map_err(|error| error.to_string())
}

fn is_this_device(url: &Url) -> bool {
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}

/// The host, with the port when it is not the usual one.
pub fn host(url: &Url) -> String {
    let host = url.host_str().unwrap_or_default();
    match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    }
}

/// Fails with a message for people when nothing answers at the address. A web view would show an
/// error page of its own instead.
pub fn reach(url: &Url) -> Result<(), String> {
    let name = host(url);
    let addresses = url.socket_addrs(|| None).map_err(|_| {
        format!("This device cannot find {name}. Check the address and the network.")
    })?;
    if addresses
        .iter()
        .any(|address| TcpStream::connect_timeout(address, PATIENCE).is_ok())
    {
        Ok(())
    } else {
        Err(format!(
            "{name} does not answer. Check that the server is running."
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    fn parsed(typed: &str) -> Option<String> {
        parse(typed).ok().map(|url| url.to_string())
    }

    #[test]
    fn completes_what_people_type() {
        let whole = Some("https://office.homelab.lan/".to_owned());
        assert_eq!(parsed(" office.homelab.lan "), whole);
        assert_eq!(parsed("https://office.homelab.lan/settings?a=1#b"), whole);
        assert_eq!(parsed("https://me:secret@office.homelab.lan"), whole);
        assert_eq!(
            parsed("192.168.1.10:8443"),
            Some("https://192.168.1.10:8443/".to_owned())
        );
    }

    #[test]
    fn refuses_what_is_no_safe_server() {
        for typed in [
            "",
            "https://",
            "ftp://office.homelab.lan",
            "javascript:alert(1)",
            "http://office.homelab.lan",
            "http://localhost.example.com",
        ] {
            assert_eq!(parsed(typed), None, "{typed}");
        }
        assert!(parsed("http://localhost:4000").is_some());
    }

    #[test]
    fn names_the_port_only_when_it_is_unusual() {
        let named = |address: &str| host(&Url::parse(address).expect("an address"));
        assert_eq!(named("https://a.lan"), "a.lan");
        assert_eq!(named("https://a.lan:443/x"), "a.lan");
        assert_eq!(named("https://a.lan:8443/x"), "a.lan:8443");
    }

    #[test]
    fn notices_when_nothing_answers() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let port = listener.local_addr().expect("an address").port();
        let url = Url::parse(&format!("https://127.0.0.1:{port}")).expect("an address");
        assert_eq!(reach(&url), Ok(()));
        drop(listener);
        assert!(reach(&url).is_err());
    }
}
