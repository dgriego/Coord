//! Fetching an address someone typed. The danger is being talked into reading something private: the
//! server's own ports, the office network, the cloud's metadata service. So Coord looks up the name
//! itself, connects only to the addresses it checked, and checks again on every redirect.
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;
use url::{Host, Url};

const REDIRECTS: usize = 3;
const TIMEOUT: Duration = Duration::from_secs(5);
pub const MAX_BYTES: usize = 3 * 1024 * 1024;

/// What may be reached. Only the tests in this file use anything but `PUBLIC`.
#[derive(Clone, Copy)]
struct Rules { ip: fn(IpAddr) -> bool, any_port: bool }
const PUBLIC: Rules = Rules { ip: is_public, any_port: false };

pub struct Page { pub url: Url, pub html: bool, pub bytes: Vec<u8> }

/// Nothing says why it failed, so the answer can't be used to explore a network.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused;

impl From<reqwest::Error> for Refused {
    fn from(_: reqwest::Error) -> Self {
        Self
    }
}

pub async fn get(url: Url) -> Result<Page, Refused> {
    get_within(url, PUBLIC).await
}

async fn get_within(mut url: Url, rules: Rules) -> Result<Page, Refused> {
    let client = client(rules)?;
    for _ in 0..=REDIRECTS {
        if !allowed(&url, rules) {
            return Err(Refused);
        }
        let res = client.get(url.clone()).send().await?;
        if res.status().is_redirection() {
            let to = res.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()).ok_or(Refused)?;
            url = url.join(to).map_err(|_| Refused)?;
            continue;
        }
        if !res.status().is_success() {
            return Err(Refused);
        }
        let html = res.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|t| t.contains("html"));
        return Ok(Page { url, html, bytes: read(res).await? });
    }
    Err(Refused)
}

/// No cookies, no proxy, no referrer, and no redirect followed without a fresh check.
fn client(rules: Rules) -> Result<reqwest::Client, Refused> {
    Ok(reqwest::Client::builder()
        .dns_resolver(Checked(rules))
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .referer(false)
        .timeout(TIMEOUT)
        .user_agent("Mozilla/5.0 (compatible; Coord)")
        .build()?)
}

/// Stops at the limit, whatever length the server claims.
async fn read(mut res: reqwest::Response) -> Result<Vec<u8>, Refused> {
    let mut bytes = vec![];
    while let Some(chunk) = res.chunk().await? {
        if bytes.len() + chunk.len() > MAX_BYTES {
            return Err(Refused);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// The scheme, the port, and the address when it's written as numbers. Names are checked in `Checked`.
fn allowed(url: &Url, rules: Rules) -> bool {
    let web = matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none();
    let host = match url.host() {
        Some(Host::Ipv4(ip)) => (rules.ip)(ip.into()),
        Some(Host::Ipv6(ip)) => (rules.ip)(ip.into()),
        Some(Host::Domain(name)) => !name.is_empty(),
        None => false,
    };
    web && host && (rules.any_port || url.port().is_none())
}

/// Looks a name up and hands over its addresses only if every one of them is public. The connection
/// is made to exactly these, so a name can't change its answer between the check and the visit.
struct Checked(Rules);
impl Resolve for Checked {
    fn resolve(&self, name: Name) -> Resolving {
        let rules = self.0;
        Box::pin(async move {
            let found: Vec<_> = tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            if found.is_empty() || !found.iter().all(|a| (rules.ip)(a.ip())) {
                return Err("not a public address".into());
            }
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

/// Everything the internet registry sets aside for a special purpose is out.
fn is_public_v4(ip: Ipv4Addr) -> bool {
    let special = match ip.octets() {
        // This network, private networks, loopback, and carriers' shared space.
        [0 | 10 | 127, ..] | [100, 64..=127, ..] | [172, 16..=31, ..] | [192, 168, ..] => true,
        // Link-local, where cloud metadata lives.
        [169, 254, ..] => true,
        // Protocol assignments, documentation, old 6to4 relays and speed tests.
        [192, 0, 0 | 2, _] | [192, 88, 99, _] | [198, 18 | 19, ..] | [198, 51, 100, _] | [203, 0, 113, _] => true,
        // Multicast, reserved and broadcast.
        [224..=255, ..] => true,
        _ => false,
    };
    !special
}

/// Only 2000::/3 is public, so loopback, private, link-local, multicast and every form that wraps an
/// IPv4 address (mapped, NAT64) are out before the exceptions are.
fn is_public_v6(ip: Ipv6Addr) -> bool {
    let special = match ip.segments() {
        // Protocol assignments and Teredo, documentation, and 6to4.
        [0x2001, 0..=0x1ff, ..] | [0x2001, 0xdb8, ..] | [0x2002, ..] | [0x3fff, 0..=0xfff, ..] => true,
        [first, ..] => first & 0xe000 != 0x2000,
    };
    !special
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn private_addresses_are_refused_however_they_are_written() {
        let refused = [
            "http://127.0.0.1/", "http://127.1/", "http://2130706433/", "http://0x7f000001/", "http://0177.0.0.1/", "http://0.0.0.0/", "http://10.1.2.3/", "http://172.16.0.1/", "http://172.31.255.255/",
            "http://192.168.1.1/", "http://169.254.169.254/latest/meta-data/", "http://100.64.0.1/", "http://100.127.255.255/", "http://192.0.0.8/", "http://192.0.2.1/", "http://192.88.99.1/",
            "http://198.18.0.1/", "http://198.19.255.255/", "http://198.51.100.1/", "http://203.0.113.1/", "http://224.0.0.1/", "http://240.0.0.1/", "http://255.255.255.255/",
            "http://[::]/", "http://[::1]/", "http://[::ffff:127.0.0.1]/", "http://[::ffff:8.8.8.8]/", "http://[::ffff:a9fe:a9fe]/", "http://[::127.0.0.1]/", "http://[64:ff9b::a9fe:a9fe]/",
            "http://[fe80::1]/", "http://[fec0::1]/", "http://[fc00::1]/", "http://[fd00:ec2::254]/", "http://[ff02::1]/", "http://[2001::1]/", "http://[2001:db8::1]/", "http://[2002:7f00:1::]/", "http://[3fff::1]/",
            "https://example.com:8443/", "http://example.com:22/", "https://user:pw@example.com/", "https://user@example.com/", "ftp://example.com/", "file:///etc/passwd", "gopher://example.com/", "data:text/html,hi",
        ];
        for bad in refused {
            assert!(!allowed(&Url::parse(bad).unwrap(), PUBLIC), "{bad}");
        }
        for good in ["https://example.com/sofa", "http://example.com:80/", "https://example.com:443/", "http://8.8.8.8/", "http://172.32.0.1/", "http://100.128.0.1/", "http://[2606:4700::1111]/"] {
            assert!(allowed(&Url::parse(good).unwrap(), PUBLIC), "{good}");
        }
    }

    #[tokio::test]
    async fn a_name_that_leads_somewhere_private_is_refused() {
        assert!(Checked(PUBLIC).resolve("localhost".parse().unwrap()).await.is_err());
        assert!(get(Url::parse("http://localhost/").unwrap()).await.is_err());
    }

    /// Answers every request with the same bytes. Returns its address and how often it was asked.
    async fn server(reply: Vec<u8>) -> (Url, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
        let asked = std::sync::Arc::<std::sync::atomic::AtomicUsize>::default();
        let count = asked.clone();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = listener.accept().await {
                count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let _ = s.read(&mut [0; 4096]).await;
                let _ = s.write_all(&reply).await;
            }
        });
        (url, asked)
    }

    /// As if this one loopback address were the public internet.
    const HERE: Rules = Rules { ip: |ip| ip == IpAddr::V4(Ipv4Addr::LOCALHOST), any_port: true };

    fn redirect(to: &str) -> Vec<u8> {
        format!("HTTP/1.1 302 Found\r\nlocation: {to}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").into_bytes()
    }

    #[tokio::test]
    async fn a_redirect_is_checked_again() {
        let (page, _) = server(b"HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: 2\r\nconnection: close\r\n\r\nhi".to_vec()).await;
        let (there, _) = server(redirect(page.as_str())).await;
        assert_eq!(get_within(there, HERE).await.map(|p| (p.url, p.html, p.bytes)), Ok((page.clone(), true, b"hi".to_vec())));

        let inside = page.as_str().replace("127.0.0.1", "127.0.0.2");
        let (away, _) = server(redirect(&inside)).await;
        assert!(get_within(away, HERE).await.is_err());
    }

    #[tokio::test]
    async fn a_redirect_loop_and_an_endless_page_both_stop() {
        let (round, asked) = server(redirect("/")).await;
        assert!(get_within(round, HERE).await.is_err());
        assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), REDIRECTS + 1);

        let mut big = b"HTTP/1.1 200 OK\r\ncontent-type: text/html\r\nconnection: close\r\n\r\n".to_vec();
        big.resize(big.len() + MAX_BYTES + 1, b'a');
        let (endless, _) = server(big).await;
        assert!(get_within(endless, HERE).await.is_err());
    }
}
