//! Who may use the API. The app has no login and can write files and run cargo,
//! so a page on another website mustn't be able to drive it: requests have to
//! name a host this app answers to (which stops DNS rebinding), and a browser's
//! `Origin`, when it sends one, has to be one of those hosts too.

use std::net::IpAddr;

/// Which header a request was refused for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// No `Host` header (or `:authority`) at all.
    NoHost,
    /// An absolute-form request line naming another host than `Host`.
    Authority,
    /// A `Host` that's malformed or not an allowed host.
    Host,
    /// An `Origin` that's `null`, malformed, or not allowed.
    Origin,
}

/// The hosts the API answers to, worked out once at startup.
#[derive(Debug, Clone)]
pub struct HostPolicy {
    /// The address `--host` binds to, as a Host header names it; `None` for a wildcard.
    bound: Option<String>,
    /// Names from `--allowed-host` / `RUSTY_ALLOWED_HOSTS`, normalised.
    allowed: Vec<String>,
}

impl HostPolicy {
    /// Fails with the first name that isn't a valid host.
    pub fn new(bind: IpAddr, allowed: &[String]) -> Result<HostPolicy, String> {
        let bound = (!bind.is_unspecified()).then(|| match bind {
            IpAddr::V4(ip) => ip.to_string(),
            IpAddr::V6(ip) => format!("[{ip}]"),
        });
        let allowed = allowed
            .iter()
            .map(|name| {
                parse_authority(name.trim())
                    .map(|(host, _port)| host)
                    .ok_or_else(|| format!("{name:?} isn't a host name or address"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(HostPolicy { bound, allowed })
    }

    /// False when bound to a wildcard address with no allowed hosts given: then any
    /// `Host` is answered, so "browse to this machine's name" keeps working.
    pub fn enforced(&self) -> bool {
        self.bound.is_some() || !self.allowed.is_empty()
    }

    fn allows(&self, host: &str) -> bool {
        matches!(host, "localhost" | "127.0.0.1" | "[::1]")
            // RFC 6761: every .localhost name resolves to loopback.
            || host.ends_with(".localhost")
            || self.bound.as_deref() == Some(host)
            || self.allowed.iter().any(|a| a == host)
    }

    /// Decide a request from its `Host` (or `:authority`) and `Origin` headers.
    pub fn check(&self, host: Option<&str>, origin: Option<&str>) -> Result<(), Refusal> {
        let host = parse_authority(host.ok_or(Refusal::NoHost)?).ok_or(Refusal::Host)?;
        if self.enforced() && !self.allows(&host.0) {
            return Err(Refusal::Host);
        }
        let Some(origin) = origin else {
            return Ok(()); // same-origin GETs and non-browser clients send none
        };
        let (scheme_port, origin_host, origin_port) =
            parse_origin(origin).ok_or(Refusal::Origin)?;
        let ok = if self.enforced() {
            self.allows(&origin_host)
        } else {
            // A missing port is the Origin scheme's default on both sides.
            origin_host == host.0
                && origin_port.unwrap_or(scheme_port) == host.1.unwrap_or(scheme_port)
        };
        if ok { Ok(()) } else { Err(Refusal::Origin) }
    }
}

/// Whether a request's `Host` and an absolute-form URI's authority name the same
/// place, a missing port being the scheme's default.
pub fn same_authority(host: &str, uri_authority: &str, scheme: &str) -> bool {
    let port = default_port(scheme);
    match (parse_authority(host), parse_authority(uri_authority)) {
        (Some((h, hp)), Some((u, up))) => h == u && hp.unwrap_or(port) == up.unwrap_or(port),
        _ => false,
    }
}

fn default_port(scheme: &str) -> u16 {
    if scheme.eq_ignore_ascii_case("https") {
        443
    } else {
        80
    }
}

/// `host[:port]` → (normalised host, port). The host is lower case with one
/// trailing dot dropped, and an IPv6 address is re-written in brackets in its
/// canonical form. Anything else (userinfo, a path, an empty port, a bare IPv6
/// address) is `None`.
fn parse_authority(s: &str) -> Option<(String, Option<u16>)> {
    if s.is_empty() || s.len() > 300 || !s.is_ascii() {
        return None;
    }
    let (host, rest) = if let Some(inner) = s.strip_prefix('[') {
        let end = inner.find(']')?;
        let ip: std::net::Ipv6Addr = inner[..end].parse().ok()?;
        (format!("[{ip}]"), &inner[end + 1..])
    } else {
        let end = s.find(':').unwrap_or(s.len());
        (name(&s[..end])?, &s[end..])
    };
    let port = if rest.is_empty() {
        None
    } else {
        let p = rest.strip_prefix(':')?;
        if p.is_empty() || p.len() > 5 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Some(p.parse().ok()?)
    };
    Some((host, port))
}

/// A DNS name or IPv4 address, lower case, with one trailing dot dropped.
fn name(s: &str) -> Option<String> {
    let s = s.strip_suffix('.').unwrap_or(s).to_ascii_lowercase();
    let ok = !s.is_empty()
        && s.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        });
    ok.then_some(s)
}

/// An `Origin` header: `http` or `https`, then an authority with nothing after it.
/// `null` and every other scheme are `None`.
/// Returns the scheme's default port, the host and the port.
fn parse_origin(s: &str) -> Option<(u16, String, Option<u16>)> {
    let (scheme, authority) = s.split_once("://")?;
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")) {
        return None;
    }
    let (host, port) = parse_authority(authority)?;
    Some((default_port(scheme), host, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(bind: &str, allowed: &[&str]) -> HostPolicy {
        let allowed: Vec<String> = allowed.iter().map(ToString::to_string).collect();
        HostPolicy::new(bind.parse().unwrap(), &allowed).unwrap()
    }

    fn host(p: &HostPolicy, h: &str) -> Result<(), Refusal> {
        p.check(Some(h), None)
    }

    #[test]
    fn loopback_names_are_answered_with_or_without_a_port() {
        let p = policy("127.0.0.1", &[]);
        for h in [
            "localhost",
            "localhost:7878",
            "127.0.0.1",
            "127.0.0.1:7878",
            "[::1]",
            "[::1]:7878",
            "LOCALHOST:7878",
            "LocalHost",
            "localhost.",
            "localhost.:7878",
            "app.localhost:7878",
            "evil.localhost",
        ] {
            assert_eq!(host(&p, h), Ok(()), "{h}");
        }
    }

    #[test]
    fn other_names_are_refused_under_a_loopback_bind() {
        let p = policy("127.0.0.1", &[]);
        for h in [
            "evil.example",
            "evil.example:7878",
            "localhost.evil.example",
            "127.0.0.1.evil.example",
            "localhostx",
            "xlocalhost",
            "127.0.0.2",
            "192.168.1.5:7878",
            "[::2]",
        ] {
            assert_eq!(host(&p, h), Err(Refusal::Host), "{h}");
        }
    }

    #[test]
    fn malformed_or_missing_hosts_are_refused() {
        let p = policy("0.0.0.0", &[]);
        assert_eq!(p.check(None, None), Err(Refusal::NoHost));
        for h in [
            "",
            "localhost:",
            "localhost:abc",
            "localhost:99999",
            "user@localhost",
            "localhost/x",
            "local host",
            "::1",
            "[::1",
            "[nonsense]",
            "a:1:2",
            "..",
            "localhost..",
        ] {
            assert_eq!(host(&p, h), Err(Refusal::Host), "{h:?}");
        }
    }

    #[test]
    fn the_bound_address_is_answered() {
        let p = policy("192.168.1.5", &[]);
        assert_eq!(host(&p, "192.168.1.5:7878"), Ok(()));
        assert_eq!(host(&p, "localhost:7878"), Ok(()));
        assert_eq!(host(&p, "192.168.1.6:7878"), Err(Refusal::Host));
        let p = policy("fe80::1", &[]);
        assert_eq!(host(&p, "[fe80::1]:7878"), Ok(()));
        assert_eq!(host(&p, "[FE80:0::1]:7878"), Ok(()));
    }

    #[test]
    fn a_wildcard_bind_with_no_allowed_hosts_answers_any_host() {
        for bind in ["0.0.0.0", "::"] {
            let p = policy(bind, &[]);
            assert!(!p.enforced());
            assert_eq!(host(&p, "evil.example:7878"), Ok(()));
            assert_eq!(host(&p, "my-laptop.lan:7878"), Ok(()));
            // Still has to be a well-formed host.
            assert_eq!(host(&p, "user@evil.example"), Err(Refusal::Host));
        }
    }

    #[test]
    fn allowed_hosts_tighten_a_wildcard_bind() {
        let p = policy("0.0.0.0", &["rusty.example.com", "Other.Example:8080"]);
        assert!(p.enforced());
        assert_eq!(host(&p, "rusty.example.com"), Ok(()));
        assert_eq!(host(&p, "RUSTY.example.com:443"), Ok(()));
        assert_eq!(host(&p, "rusty.example.com."), Ok(()));
        assert_eq!(host(&p, "other.example"), Ok(()));
        assert_eq!(host(&p, "localhost:7878"), Ok(()));
        assert_eq!(host(&p, "evil.example"), Err(Refusal::Host));
        assert_eq!(
            host(&p, "rusty.example.com.evil.example"),
            Err(Refusal::Host)
        );
        // The wildcard itself isn't a name anyone browses to.
        assert_eq!(host(&p, "0.0.0.0:7878"), Err(Refusal::Host));
    }

    #[test]
    fn an_allowed_host_that_isnt_a_host_is_a_startup_error() {
        let bind: IpAddr = "0.0.0.0".parse().unwrap();
        for bad in ["", "http://x", "a b", "x@y", "x/y"] {
            assert!(
                HostPolicy::new(bind, &[bad.to_string()]).is_err(),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn origins_on_allowed_hosts_are_accepted_whatever_the_port() {
        let p = policy("127.0.0.1", &[]);
        for o in [
            "http://127.0.0.1:7878",
            "http://localhost:7878",
            // The Vite dev server, on its own port.
            "http://localhost:5173",
            "http://[::1]:7878",
            "https://localhost",
            "HTTP://LOCALHOST:7878",
        ] {
            assert_eq!(p.check(Some("127.0.0.1:7878"), Some(o)), Ok(()), "{o}");
        }
    }

    #[test]
    fn other_origins_are_refused() {
        let p = policy("127.0.0.1", &[]);
        for o in [
            "null",
            "http://evil.example",
            "http://localhost@evil.example",
            "http://evil.example@localhost",
            "http://localhost.evil.example",
            "http://127.0.0.1.evil.example:7878",
            "ftp://localhost:7878",
            "file://",
            "chrome-extension://abcdef",
            "localhost:7878",
            "http://localhost:7878/path",
            "",
        ] {
            assert_eq!(
                p.check(Some("127.0.0.1:7878"), Some(o)),
                Err(Refusal::Origin),
                "{o:?}"
            );
        }
    }

    #[test]
    fn under_a_wildcard_bind_the_origin_must_match_the_host() {
        let p = policy("0.0.0.0", &[]);
        let h = Some("my-laptop.lan:7878");
        assert_eq!(p.check(h, Some("http://my-laptop.lan:7878")), Ok(()));
        assert_eq!(p.check(h, Some("https://MY-LAPTOP.lan:7878")), Ok(()));
        assert_eq!(p.check(h, None), Ok(()));
        assert_eq!(
            p.check(h, Some("http://my-laptop.lan:7879")),
            Err(Refusal::Origin)
        );
        assert_eq!(
            p.check(h, Some("http://my-laptop.lan")),
            Err(Refusal::Origin)
        );
        assert_eq!(
            p.check(h, Some("http://evil.example:7878")),
            Err(Refusal::Origin)
        );
        assert_eq!(p.check(h, Some("null")), Err(Refusal::Origin));
        // A missing port is the scheme's default, on either side.
        let h80 = Some("rusty.lan:80");
        assert_eq!(p.check(h80, Some("http://rusty.lan")), Ok(()));
        assert_eq!(
            p.check(Some("rusty.lan"), Some("http://rusty.lan:80")),
            Ok(())
        );
        assert_eq!(
            p.check(Some("rusty.lan"), Some("https://rusty.lan")),
            Ok(())
        );
        assert_eq!(
            p.check(Some("rusty.lan:443"), Some("https://rusty.lan")),
            Ok(())
        );
        assert_eq!(
            p.check(h80, Some("https://rusty.lan")),
            Err(Refusal::Origin)
        );
        assert_eq!(
            p.check(Some("rusty.lan"), Some("http://rusty.lan:8080")),
            Err(Refusal::Origin)
        );
        assert_eq!(
            p.check(h, Some("http://my-laptop.lan@evil.example:7878")),
            Err(Refusal::Origin)
        );
    }

    #[test]
    fn an_absolute_form_uri_must_name_the_same_host() {
        assert!(same_authority("localhost:7878", "localhost:7878", "http"));
        assert!(same_authority("LOCALHOST:7878", "localhost:7878", "http"));
        assert!(same_authority("localhost", "localhost:80", "http"));
        assert!(!same_authority("localhost", "evil.example", "http"));
        assert!(!same_authority("localhost:7878", "localhost:7879", "http"));
        assert!(!same_authority("localhost", "user@localhost", "http"));
    }

    #[test]
    fn with_allowed_hosts_the_origin_follows_the_allow_list() {
        let p = policy("0.0.0.0", &["rusty.example.com"]);
        let h = Some("rusty.example.com");
        assert_eq!(p.check(h, Some("https://rusty.example.com")), Ok(()));
        assert_eq!(p.check(h, Some("http://localhost:5173")), Ok(()));
        assert_eq!(
            p.check(h, Some("https://evil.example")),
            Err(Refusal::Origin)
        );
    }
}
