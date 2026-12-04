//! Which destinations PulseStack may send monitoring traffic to.
//!
//! Monitoring means fetching URLs that users type in, which is exactly what server-side request
//! forgery (SSRF) abuses: a URL pointing at `127.0.0.1`, a cloud metadata service or the office
//! LAN turns the monitor into a proxy into our own network. Every outbound probe goes through
//! three gates, all built on the functions in this module:
//!
//! 1. [`check_url`] when a monitor is saved and again right before each probe,
//! 2. the prober's redirect policy, which runs [`check_url`] on every hop,
//! 3. the prober's DNS resolver, which runs [`is_public`] on every address a hostname resolves to,
//!    and hands the connector only those addresses (so DNS rebinding can't swap them later).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use url::{Host, Url};

pub const MAX_URL_LENGTH: usize = 2048;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Blocked {
    #[error("The URL is not valid.")]
    Malformed,
    #[error("The URL is longer than {MAX_URL_LENGTH} characters.")]
    TooLong,
    #[error("Only http and https URLs can be monitored.")]
    Scheme,
    #[error("URLs with embedded credentials are not allowed; they would be stored and sent in plain text.")]
    Credentials,
    #[error("The URL must name a public host.")]
    PrivateHost,
    #[error("{0} is not a public address, so it can't be monitored.")]
    PrivateAddress(IpAddr),
}

/// Parses a user-supplied URL and accepts it only when it may be monitored.
pub fn check_url(raw: &str) -> Result<Url, Blocked> {
    if raw.len() > MAX_URL_LENGTH {
        return Err(Blocked::TooLong);
    }

    let url = Url::parse(raw.trim()).map_err(|_| Blocked::Malformed)?;

    if !matches!(url.scheme(), "http" | "https") {
        return Err(Blocked::Scheme);
    }

    if !url.username().is_empty() || url.password().is_some() {
        return Err(Blocked::Credentials);
    }

    match url.host() {
        Some(Host::Ipv4(ip)) => check_ip(IpAddr::V4(ip))?,
        Some(Host::Ipv6(ip)) => check_ip(IpAddr::V6(ip))?,
        Some(Host::Domain(domain)) if is_internal_name(domain) => return Err(Blocked::PrivateHost),
        Some(Host::Domain(_)) => {}
        None => return Err(Blocked::Malformed),
    }

    Ok(url)
}

pub fn check_ip(ip: IpAddr) -> Result<(), Blocked> {
    if is_public(ip) {
        Ok(())
    } else {
        Err(Blocked::PrivateAddress(ip))
    }
}

/// Whether an address is reachable on the public internet, rather than loopback, private,
/// link-local (cloud metadata lives at `169.254.169.254`), shared, reserved or documentation space.
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();

    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || (a == 100 && (64..=127).contains(&b)) // shared address space (CGNAT), 100.64.0.0/10
        || (a == 192 && b == 0 && c == 0) // IETF protocol assignments, 192.0.0.0/24
        || (a == 192 && b == 88 && c == 99) // 6to4 relay anycast, 192.88.99.0/24
        || (a == 198 && (b == 18 || b == 19)) // benchmarking, 198.18.0.0/15
        || a >= 240) // reserved, 240.0.0.0/4
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = embedded_v4(ip) {
        return is_public_v4(v4);
    }

    let [first, second, ..] = ip.segments();

    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        || (first & 0xfe00) == 0xfc00 // unique local, fc00::/7
        || (first & 0xffc0) == 0xfe80 // link-local, fe80::/10
        || (first & 0xffc0) == 0xfec0 // site-local, fec0::/10
        || (first == 0x2001 && second == 0x0db8) // documentation, 2001:db8::/32
        || (first == 0x2001 && second < 0x0200) // IETF protocol assignments incl. Teredo, 2001::/23
        || first == 0x0100) // discard-only, 100::/64
}

/// IPv6 forms that carry an IPv4 address the packet really goes to: mapped (`::ffff:a.b.c.d`),
/// NAT64 (`64:ff9b::a.b.c.d`) and 6to4 (`2002:aabb:ccdd::`).
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return Some(v4);
    }

    let segments = ip.segments();
    let octets = ip.octets();

    if segments[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        return Some(Ipv4Addr::new(octets[12], octets[13], octets[14], octets[15]));
    }

    if segments[0] == 0x2002 {
        return Some(Ipv4Addr::new(octets[2], octets[3], octets[4], octets[5]));
    }

    None
}

/// Names that only ever resolve inside a private network. Single-label names (`intranet`)
/// count too, since they rely on the server's own DNS search domains.
fn is_internal_name(domain: &str) -> bool {
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();

    const INTERNAL_SUFFIXES: [&str; 6] = [".localhost", ".local", ".internal", ".home.arpa", ".lan", ".intranet"];

    domain == "localhost" || !domain.contains('.') || INTERNAL_SUFFIXES.iter().any(|suffix| domain.ends_with(suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_addresses_are_allowed() {
        for ip in [
            "1.1.1.1",
            "8.8.8.8",
            "93.184.216.34",
            "2606:4700:4700::1111",
            "2a00:1450:4001:80b::200e",
        ] {
            assert!(is_public(ip.parse().unwrap()), "{ip} should be public");
        }
    }

    #[test]
    fn internal_addresses_are_blocked() {
        for ip in [
            "0.0.0.0",
            "127.0.0.1",
            "127.255.255.254",
            "10.0.0.1",
            "172.16.5.4",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "192.0.0.170",
            "198.18.0.1",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
            "192.0.2.1",
            "::",
            "::1",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "ff02::1",
            "2001:db8::1",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
            "64:ff9b::a00:1",
            "2002:7f00:1::",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip} should be blocked");
        }
    }

    #[test]
    fn urls_must_be_http_with_a_public_host_and_no_credentials() {
        assert!(check_url("https://status.example.com/health?x=1").is_ok());
        assert!(check_url("http://93.184.216.34:8080/").is_ok());

        assert_eq!(check_url("ftp://example.com"), Err(Blocked::Scheme));
        assert_eq!(check_url("file:///etc/passwd"), Err(Blocked::Scheme));
        assert_eq!(check_url("not a url"), Err(Blocked::Malformed));
        assert_eq!(check_url("https://user:secret@example.com"), Err(Blocked::Credentials));
        assert_eq!(check_url("http://localhost:8000"), Err(Blocked::PrivateHost));
        assert_eq!(check_url("http://api.localhost"), Err(Blocked::PrivateHost));
        assert_eq!(check_url("http://metadata.google.internal/"), Err(Blocked::PrivateHost));
        assert_eq!(check_url("http://intranet/"), Err(Blocked::PrivateHost));
        assert_eq!(check_url("http://printer.local./"), Err(Blocked::PrivateHost));
        assert_eq!(
            check_url(&format!("https://example.com/{}", "a".repeat(MAX_URL_LENGTH))),
            Err(Blocked::TooLong)
        );
    }

    #[test]
    fn obfuscated_ip_literals_are_normalised_before_checking() {
        for url in [
            "http://127.0.0.1/",
            "http://2130706433/",
            "http://0x7f.0.0.1/",
            "http://017700000001/",
            "http://[::1]/",
            "http://[::ffff:7f00:1]/",
            "http://169.254.169.254/latest/meta-data/",
        ] {
            assert!(
                matches!(check_url(url), Err(Blocked::PrivateAddress(_))),
                "{url} should be blocked"
            );
        }
    }
}
