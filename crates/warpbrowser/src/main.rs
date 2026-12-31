//! NeuGI WarpBrowser (Rust): the lightweight agent browser lane for
//! MotherShip. One public page in, clean JSON out. No JavaScript, no
//! cookies, no login, no forms. Blood lineage: the light browser idea
//! Rangga assigned, kept and perfected, not replaced.
//!
//! Safety is the product: http/https only, credentials in URL refused,
//! loopback/private/link-local/reserved/.local refused before any
//! socket (literal and resolved), redirects re-checked hop by hop,
//! 2 MB and 15 s caps, HTML/plain-text content types only, scripts and
//! styles never reach the agent.

use serde_json::{json, Value};
use std::io::Read;
use std::net::{IpAddr, ToSocketAddrs};
use std::time::{Duration, Instant};

const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;

fn refuse(url: &str, reason: &str) -> ! {
    println!("{}", json!({"ok": false, "url": url, "error": reason}));
    std::process::exit(2);
}

#[derive(Debug, Clone)]
struct Url {
    scheme: String,
    host: String,
    port: u16,
    path: String,
}

fn parse_url(raw: &str) -> Result<Url, String> {
    let (scheme, rest) = raw
        .split_once("://")
        .ok_or("URL must start with http:// or https://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(format!("scheme refused: {scheme}"));
    }
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.contains('@') {
        return Err("credentials in URL refused".into());
    }
    let (host, port) = if let Some(stripped) = authority.strip_prefix('[') {
        let (h, p) = stripped
            .split_once(']')
            .ok_or("bad IPv6 authority")?;
        let port = p
            .strip_prefix(':')
            .map(|s| s.parse::<u16>().map_err(|_| "bad port"))
            .transpose()?;
        (h.to_string(), port)
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        (h.to_string(), Some(p.parse::<u16>().map_err(|_| "bad port")?))
    } else {
        (authority.to_string(), None)
    };
    if host.is_empty() {
        return Err("empty host".into());
    }
    let port = port.unwrap_or(if scheme == "https" { 443 } else { 80 });
    Ok(Url { scheme, host: host.to_ascii_lowercase(), port, path: path.to_string() })
}

fn ip_is_public(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.octets()[0] == 0
                || (v4.octets()[0] == 100 && (64..128).contains(&v4.octets()[1])))
        }
        IpAddr::V6(v6) => {
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_unique_local()
                || v6.is_unicast_link_local()
                || v6.to_ipv4_mapped().map(|v4| !ip_is_public(&IpAddr::V4(v4))).unwrap_or(false))
        }
    }
}

/// SSRF guard, run before every socket including each redirect hop.
fn guard(url: &Url) -> Result<(), String> {
    if url.host == "localhost" || url.host.ends_with(".local") || url.host.ends_with(".internal") {
        return Err(format!("local destination refused: {}", url.host));
    }
    if let Ok(ip) = url.host.parse::<IpAddr>() {
        if !ip_is_public(&ip) {
            return Err(format!("non-public destination refused: {ip}"));
        }
        return Ok(());
    }
    // Behind an egress proxy, resolution happens at the proxy; a failed
    // local lookup is not proof of a private target, so only refuse on
    // a positive private answer.
    if let Ok(addrs) = (url.host.as_str(), url.port).to_socket_addrs() {
        for addr in addrs {
            if !ip_is_public(&addr.ip()) {
                return Err(format!(
                    "destination resolves to non-public address: {}",
                    addr.ip()
                ));
            }
        }
    }
    Ok(())
}

fn strip_tags(html: &str) -> (String, String, Vec<String>) {
    let lower = html.to_ascii_lowercase();
    let title = extract_between(html, &lower, "<title", "</title>");
    let mut links = Vec::new();
    let mut scan = lower.as_str();
    let mut offset = 0usize;
    while let Some(i) = scan.find("href=") {
        let start = offset + i + 5;
        let rest = &html[start..];
        let quote = rest.chars().next().unwrap_or(' ');
        if quote == '"' || quote == '\'' {
            if let Some(end) = rest[1..].find(quote) {
                let href = &rest[1..1 + end];
                if href.starts_with("http://") || href.starts_with("https://") {
                    links.push(href.to_string());
                }
            }
        }
        offset = start;
        scan = &lower[offset..];
        if links.len() >= 200 {
            break;
        }
    }
    // Remove script/style/head blocks, then all tags.
    let mut cleaned = String::with_capacity(html.len());
    let mut rest = html;
    let mut rest_lower = lower.as_str();
    loop {
        let mut cut: Option<(usize, usize)> = None;
        for tag in ["<script", "<style", "<noscript", "<iframe", "<form"] {
            if let Some(i) = rest_lower.find(tag) {
                let close = format!("</{}", &tag[1..]);
                let end = rest_lower[i..]
                    .find(&close)
                    .map(|j| i + j + close.len())
                    .unwrap_or(rest.len());
                if cut.map(|(c, _)| i < c).unwrap_or(true) {
                    cut = Some((i, end));
                }
            }
        }
        match cut {
            Some((i, end)) => {
                cleaned.push_str(&rest[..i]);
                cleaned.push(' ');
                rest = &rest[end.min(rest.len())..];
                rest_lower = &rest_lower[end.min(rest_lower.len())..];
            }
            None => {
                cleaned.push_str(rest);
                break;
            }
        }
    }
    let mut text = String::new();
    let mut in_tag = false;
    for ch in cleaned.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let text = decode_entities(&text);
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (decode_entities(title.trim()), text, links)
}

fn extract_between(html: &str, lower: &str, open: &str, close: &str) -> String {
    if let Some(i) = lower.find(open) {
        if let Some(gt) = lower[i..].find('>') {
            let start = i + gt + 1;
            if let Some(j) = lower[start..].find(close) {
                let inner = &html[start..start + j];
                let mut out = String::new();
                let mut in_tag = false;
                for ch in inner.chars() {
                    match ch {
                        '<' => in_tag = true,
                        '>' => in_tag = false,
                        _ if !in_tag => out.push(ch),
                        _ => {}
                    }
                }
                return out;
            }
        }
    }
    String::new()
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
}

fn resolve_redirect(base: &Url, location: &str) -> Result<String, String> {
    if location.starts_with("http://") || location.starts_with("https://") {
        return Ok(location.to_string());
    }
    if let Some(rest) = location.strip_prefix("//") {
        return Ok(format!("{}://{}", base.scheme, rest));
    }
    if location.starts_with('/') {
        return Ok(format!("{}://{}:{}{}", base.scheme, base.host, base.port, location));
    }
    Err(format!("unsupported redirect location: {location}"))
}

fn fetch(raw_url: &str) -> Value {
    let started = Instant::now();
    let mut current = raw_url.to_string();
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(15))
        .user_agent("NeuGI-WarpBrowser/0.1 (+https://github.com/neugi-lab/warpbrowser)")
        .build();
    for hop in 0..=MAX_REDIRECTS {
        let url = match parse_url(&current) {
            Ok(u) => u,
            Err(e) => refuse(raw_url, &e),
        };
        if let Err(e) = guard(&url) {
            refuse(raw_url, &e);
        }
        let resp = agent.get(&current).call();
        let resp = match resp {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            Err(e) => refuse(raw_url, &format!("fetch failed: {e}")),
        };
        let status = resp.status();
        if [301, 302, 303, 307, 308].contains(&status) {
            if hop == MAX_REDIRECTS {
                refuse(raw_url, "too many redirects");
            }
            match resp.header("location") {
                Some(loc) => match resolve_redirect(&url, loc) {
                    Ok(next) => {
                        current = next;
                        continue;
                    }
                    Err(e) => refuse(raw_url, &e),
                },
                None => refuse(raw_url, "redirect without location"),
            }
        }
        let ctype = resp.header("content-type").unwrap_or("").to_ascii_lowercase();
        if !(ctype.contains("text/html") || ctype.contains("text/plain") || ctype.is_empty()) {
            refuse(raw_url, &format!("content type refused: {ctype}"));
        }
        let mut body = Vec::new();
        let mut reader = resp.into_reader().take((MAX_BYTES + 1) as u64);
        if let Err(e) = reader.read_to_end(&mut body) {
            refuse(raw_url, &format!("read failed: {e}"));
        }
        let truncated = body.len() > MAX_BYTES;
        body.truncate(MAX_BYTES);
        let html = String::from_utf8_lossy(&body).into_owned();
        let (title, text, links) = strip_tags(&html);
        return json!({
            "ok": true,
            "url": raw_url,
            "final_url": current,
            "status": status,
            "title": title,
            "text": text,
            "links": links,
            "bytes_read": body.len(),
            "truncated": truncated,
            "elapsed_ms": started.elapsed().as_millis() as u64,
            "peak_rss_kib": shipcore::peak_rss_kib(),
        });
    }
    refuse(raw_url, "too many redirects");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("fetch") => {
            let url = args.get(1).unwrap_or_else(|| refuse("", "usage: warpbrowser fetch <url> [--text]"));
            let result = fetch(url);
            if args.iter().any(|a| a == "--text") {
                println!("{}", result["text"].as_str().unwrap_or(""));
            } else {
                println!("{}", serde_json::to_string(&result).unwrap());
            }
        }
        Some("--version") | Some("version") => println!("warpbrowser {}", env!("CARGO_PKG_VERSION")),
        _ => {
            eprintln!("NeuGI WarpBrowser: public pages to clean JSON for MotherShip.\nusage: warpbrowser fetch <url> [--text]");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_refuses_private_and_local() {
        for raw in [
            "http://127.0.0.1/admin",
            "http://10.0.0.5/",
            "http://192.168.1.1/",
            "http://169.254.169.254/latest/meta-data/",
            "http://[::1]/",
            "http://printer.local/",
            "http://localhost:8080/",
        ] {
            let url = parse_url(raw).unwrap();
            assert!(guard(&url).is_err(), "{raw} must be refused");
        }
    }

    #[test]
    fn guard_allows_public_literal() {
        let url = parse_url("https://93.184.216.34/").unwrap();
        assert!(guard(&url).is_ok());
    }

    #[test]
    fn credentials_and_schemes_refused() {
        assert!(parse_url("https://user:pass@example.com/").is_err());
        assert!(parse_url("file:///etc/passwd").is_err());
        assert!(parse_url("gopher://example.com/").is_err());
    }

    #[test]
    fn extraction_strips_scripts() {
        let html = "<html><head><title>Hi &amp; bye</title><style>x{}</style></head>\
                    <body><script>alert(1)</script><p>Hello <b>ship</b></p>\
                    <a href=\"https://example.com/a\">a</a></body></html>";
        let (title, text, links) = strip_tags(html);
        assert_eq!(title, "Hi & bye");
        assert!(text.contains("Hello ship"));
        assert!(!text.contains("alert"));
        assert_eq!(links, vec!["https://example.com/a".to_string()]);
    }
}
