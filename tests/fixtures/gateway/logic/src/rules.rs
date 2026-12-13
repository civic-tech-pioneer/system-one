//! The shared rules of the gateway and its scripted fake (TECHNICAL 3): the URL and host reading,
//! the scope rule, the request checks, the value template and the response header filter.
//! `fake/logic/src/rules.rs` is a byte-identical copy (TECHNICAL 2): edit this one, then copy it.

/// Request and response bodies are bounded to 1 MiB each (watane host 19.4).
pub const MAX_BODY: usize = 1_048_576;
/// The longest value template a route may hold.
pub const MAX_TEMPLATE: usize = 4096;
/// The longest vault key (the vault's key form).
const MAX_KEY: usize = 128;

/// Where a request goes: the host key the scope checks, the authority sent, the path and query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The host, with `:<port>` when a port other than 443 is given (TECHNICAL 3, "Host").
    pub key: String,
    /// The path and query, never empty, no fragment.
    pub path: String,
}

/// Reads an HTTPS URL as TECHNICAL 3 says; `None` is bad-request (F-REQ-1).
pub fn read_url(url: &str) -> Option<Target> {
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let tail = tail.split('#').next().unwrap_or_default();
    if tail.bytes().any(|b| b <= b' ' || b == 0x7f) {
        return None;
    }
    let path = if tail.is_empty() {
        "/".to_owned()
    } else if tail.starts_with('?') {
        format!("/{tail}")
    } else {
        tail.to_owned()
    };
    Some(Target {
        key: host_key(authority)?,
        path,
    })
}

/// Reads an authority (`host` or `host:port`) as a host key: lower case, one trailing dot
/// dropped, port 443 dropped. `None` for no user info, IPv6 literals, bad labels, a numeric last
/// label that is not a dotted quad, or a bad port (TECHNICAL 3).
pub fn host_key(authority: &str) -> Option<String> {
    if authority.contains(['@', '[', ']']) {
        return None;
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, Some(read_port(port)?)),
        None => (authority, None),
    };
    let host = host.to_ascii_lowercase();
    let host = host.strip_suffix('.').unwrap_or(&host);
    if !valid_host(host) {
        return None;
    }
    Some(match port {
        Some(port) if port != 443 => format!("{host}:{port}"),
        _ => host.to_owned(),
    })
}

fn read_port(port: &str) -> Option<u16> {
    if port.is_empty() || port.len() > 5 || !port.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    port.parse::<u16>().ok().filter(|p| *p != 0)
}

fn valid_host(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let labels: Vec<&str> = host.split('.').collect();
    let label_ok = |l: &&str| {
        !l.is_empty()
            && l.len() <= 63
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    if !labels.iter().all(label_ok) {
        return false;
    }
    // A URL parser reads a name whose last label is numeric as an IPv4 address, in forms such
    // as `127.1` or `0x7f.1`; only the plain dotted quad is read, so the key is the address.
    let last = labels.last().copied().unwrap_or_default();
    if last.starts_with(|c: char| c.is_ascii_digit()) {
        return labels.len() == 4 && labels.iter().all(|l| dotted_number(l));
    }
    true
}

fn dotted_number(label: &str) -> bool {
    label.bytes().all(|b| b.is_ascii_digit())
        && (label == "0" || !label.starts_with('0'))
        && label.len() <= 3
        && label.parse::<u16>().is_ok_and(|n| n <= 255)
}

/// A caller's approved scope: the host keys it names (F-SCOPE-1).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Scope(Vec<String>);

impl Scope {
    /// Reads scope text; `None` (no approved scope) covers nothing (F-SCOPE-3).
    pub fn parse(text: Option<&str>) -> Scope {
        Scope(
            text.unwrap_or_default()
                .split([' ', '\t', '\n', '\r', ','])
                .filter(|piece| !piece.is_empty())
                .filter_map(host_key)
                .collect(),
        )
    }

    /// Whether one of the scope's hosts is this host key (F-SCOPE-2).
    pub fn covers(&self, key: &str) -> bool {
        self.0.iter().any(|host| host == key)
    }
}

/// An HTTP token (RFC 9110 `tchar`): a method or a header name.
pub fn is_token(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

/// A header value with no control byte but tab.
pub fn valid_value(value: &[u8]) -> bool {
    value
        .iter()
        .all(|&b| (b >= b' ' || b == b'\t') && b != 0x7f)
}

/// A header a caller may never set: `authorization`, `cookie`, `proxy-*`, or the header that
/// the route of the request's host adds (F-REQ-2).
pub fn is_credential_header(name: &str, route_header: Option<&str>) -> bool {
    let name = name.to_ascii_lowercase();
    name == "authorization"
        || name == "cookie"
        || name.starts_with("proxy-")
        || route_header.is_some_and(|route| route.eq_ignore_ascii_case(&name))
}

/// Why a request is refused before it is sent: bad-request (F-REQ-2, F-REQ-3).
pub fn check_request(
    method: &str,
    headers: &[(String, Vec<u8>)],
    body_len: usize,
    route_header: Option<&str>,
) -> Result<(), ()> {
    let header_ok = |(name, value): &(String, Vec<u8>)| {
        is_token(name) && valid_value(value) && !is_credential_header(name, route_header)
    };
    if is_token(method) && body_len <= MAX_BODY && headers.iter().all(header_ok) {
        Ok(())
    } else {
        Err(())
    }
}

/// A route's header name: a token, not `host`, not `proxy-*` (F-ROUTE-1).
pub fn route_header_ok(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    is_token(name) && lower != "host" && !lower.starts_with("proxy-")
}

/// A vault key: `[a-z0-9]+(\.[a-z0-9]+)*`, at most 128 bytes (the vault's key form).
pub fn valid_key(key: &str) -> bool {
    key.len() <= MAX_KEY
        && key.split('.').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// One part of a value template.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Text(String),
    Key(String),
}

/// A route's value template: literal text and `{<key>}` parts, at least one key (F-ROUTE-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template(Vec<Part>);

impl Template {
    /// Reads a template; `None` is bad-value.
    pub fn parse(text: &str) -> Option<Template> {
        // No control character, a tab included (F-ROUTE-1); a filled value may hold one.
        if text.is_empty()
            || text.len() > MAX_TEMPLATE
            || text.bytes().any(|b| b.is_ascii_control())
        {
            return None;
        }
        let mut parts = Vec::new();
        let mut rest = text;
        while !rest.is_empty() {
            let open = rest.find(['{', '}']).unwrap_or(rest.len());
            if open > 0 {
                parts.push(Part::Text(rest[..open].to_owned()));
            }
            rest = &rest[open..];
            if rest.is_empty() {
                break;
            }
            let close = rest.strip_prefix('{')?.find('}')? + 1;
            let key = &rest[1..close];
            if !valid_key(key) {
                return None;
            }
            parts.push(Part::Key(key.to_owned()));
            rest = &rest[close + 1..];
        }
        parts
            .iter()
            .any(|part| matches!(part, Part::Key(_)))
            .then_some(Template(parts))
    }

    /// The keys the template names, in order.
    pub fn keys(&self) -> Vec<&str> {
        self.0
            .iter()
            .filter_map(|part| match part {
                Part::Key(key) => Some(key.as_str()),
                Part::Text(_) => None,
            })
            .collect()
    }

    /// The template with each key replaced by `value(key)`; `None` when a filled value cannot be
    /// a header value (missing-credential, F-ERR-1).
    pub fn fill(&self, value: impl Fn(&str) -> String) -> Option<Vec<u8>> {
        let filled: String = self
            .0
            .iter()
            .map(|part| match part {
                Part::Text(text) => text.clone(),
                Part::Key(key) => value(key),
            })
            .collect();
        valid_value(filled.as_bytes()).then(|| filled.into_bytes())
    }
}

/// The response headers a caller gets: all but `set-cookie`, in order (F-SEND-4).
pub fn forwarded_headers(headers: Vec<(String, Vec<u8>)>) -> Vec<(String, Vec<u8>)> {
    headers
        .into_iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case("set-cookie"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(key: &str, path: &str) -> Option<Target> {
        Some(Target {
            key: key.into(),
            path: path.into(),
        })
    }

    /// F-REQ-1: an HTTPS URL is read to the host key and the path as sent.
    #[test]
    fn f_req_1_reads_https_urls() {
        assert_eq!(
            read_url("https://API.Example.test./v1?q=1#frag"),
            target("api.example.test", "/v1?q=1")
        );
        assert_eq!(
            read_url("HTTPS://api.example.test"),
            target("api.example.test", "/")
        );
        assert_eq!(
            read_url("https://api.example.test?q"),
            target("api.example.test", "/?q")
        );
        assert_eq!(
            read_url("https://api.example.test:443/"),
            target("api.example.test", "/")
        );
        assert_eq!(
            read_url("https://api.example.test:8443/x"),
            target("api.example.test:8443", "/x")
        );
        assert_eq!(read_url("https://1.2.3.4/"), target("1.2.3.4", "/"));
    }

    /// F-REQ-1: anything but a plain HTTPS URL with a host is bad-request.
    #[test]
    fn f_req_1_refuses_other_urls() {
        for url in [
            "http://api.example.test/",
            "ftp://api.example.test/",
            "api.example.test/",
            "https://",
            "https:///path",
            "https://user@api.example.test/",
            "https://user:pw@api.example.test/",
            "https://[::1]/",
            "https://0x7f.1/",
            "https://127.1/",
            "https://010.0.0.1/",
            "https://256.0.0.1/",
            "https://1.2.3.4.5/",
            "https://example.123/",
            "https://api.example.test:/",
            "https://api.example.test:0/",
            "https://api.example.test:65536/",
            "https://api.example.test:+443/",
            "https://api..example.test/",
            "https://-api.example.test/",
            "https://api_x.example.test/",
            "https://api.example.test../",
            "https://ápi.example.test/",
            "https://api.example.test/a b",
            "https://api.example.test/a\nb",
            "https://api.example.test\\@evil.test/",
        ] {
            assert_eq!(read_url(url), None, "{url}");
        }
    }

    /// F-SCOPE-1, F-SCOPE-3: a scope lists host keys; anything else covers nothing.
    #[test]
    fn f_scope_1_scope_lists_hosts() {
        let scope = Scope::parse(Some(
            "api.example.test, Other.test:8443\n\tthird.test.  *  bad host",
        ));
        assert!(scope.covers("api.example.test"));
        assert!(scope.covers("other.test:8443"));
        assert!(scope.covers("third.test"));
        assert!(!scope.covers("other.test"));
        assert!(!scope.covers("*"));
        assert!(!scope.covers("evil.test"));
        assert!(!Scope::parse(Some("api.example.test:443")).covers("api.example.test:443"));
        assert!(Scope::parse(Some("api.example.test:443")).covers("api.example.test"));
        // F-SCOPE-3: no approved scope covers nothing.
        assert!(!Scope::parse(None).covers("api.example.test"));
        assert_eq!(Scope::parse(Some("")), Scope::default());
    }

    /// F-REQ-2: the caller's own credential headers are refused, in any case.
    #[test]
    fn f_req_2_credential_headers() {
        for name in [
            "Authorization",
            "COOKIE",
            "proxy-authorization",
            "Proxy-Foo",
        ] {
            assert!(is_credential_header(name, None), "{name}");
            assert!(check_request("GET", &[(name.into(), b"x".to_vec())], 0, None).is_err());
        }
        assert!(is_credential_header("x-api-key", Some("X-Api-Key")));
        assert!(!is_credential_header("x-api-key", None));
        assert!(!is_credential_header("Accept", Some("X-Api-Key")));
        assert!(
            check_request(
                "GET",
                &[("X-API-KEY".into(), b"x".to_vec())],
                0,
                Some("x-api-key")
            )
            .is_err()
        );
    }

    /// F-REQ-3: a bad method, header name or value, or an oversized body is bad-request.
    #[test]
    fn f_req_3_request_checks() {
        let ok = vec![("Accept".to_string(), b"text/plain\tx".to_vec())];
        assert!(check_request("GET", &ok, MAX_BODY, None).is_ok());
        assert!(check_request("PROPFIND", &ok, 0, None).is_ok());
        assert!(check_request("GET", &ok, MAX_BODY + 1, None).is_err());
        assert!(check_request("", &ok, 0, None).is_err());
        assert!(check_request("GE T", &ok, 0, None).is_err());
        for header in [
            ("".to_string(), b"x".to_vec()),
            ("Bad Name".to_string(), b"x".to_vec()),
            (":authority".to_string(), b"x".to_vec()),
            ("X-A".to_string(), b"a\r\nInjected: 1".to_vec()),
            ("X-A".to_string(), b"a\0".to_vec()),
            ("X-A".to_string(), vec![0x7f]),
        ] {
            assert!(
                check_request("GET", std::slice::from_ref(&header), 0, None).is_err(),
                "{header:?}"
            );
        }
    }

    /// F-ROUTE-1: a route's header is a token, not Host or Proxy-*.
    #[test]
    fn f_route_1_route_headers() {
        for name in ["Authorization", "X-Api-Key", "Cookie"] {
            assert!(route_header_ok(name), "{name}");
        }
        for name in ["Host", "proxy-authorization", "", "X Api"] {
            assert!(!route_header_ok(name), "{name}");
        }
    }

    /// F-ROUTE-1, F-ERR-1: a template names keys in braces; a filled value is a header value.
    #[test]
    fn f_route_1_templates() {
        let template = Template::parse("Bearer {jev.key}").unwrap();
        assert_eq!(template.keys(), vec!["jev.key"]);
        assert_eq!(
            template.fill(|key| format!("<{key}>")).unwrap(),
            b"Bearer <jev.key>".to_vec()
        );
        let two = Template::parse("{a}:{b.c}").unwrap();
        assert_eq!(two.keys(), vec!["a", "b.c"]);
        assert_eq!(two.fill(|k| k.to_uppercase()).unwrap(), b"A:B.C".to_vec());
        for bad in [
            "",
            "Bearer",
            "Bearer {Jev.Key}",
            "Bearer {jev.key",
            "Bearer jev.key}",
            "{}",
            "{{jev.key}}",
            "{jev..key}",
            "Bearer {jev.key}\n",
            "Bearer\t{jev.key}",
        ] {
            assert_eq!(Template::parse(bad), None, "{bad:?}");
        }
        assert_eq!(
            Template::parse(&format!("{{a}}{}", "x".repeat(MAX_TEMPLATE - 2))),
            None
        );
        assert!(Template::parse(&format!("{{a}}{}", "x".repeat(MAX_TEMPLATE - 3))).is_some());
        // F-ERR-1: a vault value that would break the header is refused.
        assert_eq!(template.fill(|_| "a\r\nX-Evil: 1".into()), None);
    }

    /// The vault's key form.
    #[test]
    fn keys_have_the_vault_form() {
        assert!(valid_key("jev.key"));
        assert!(valid_key(&"a".repeat(MAX_KEY)));
        for bad in ["", "Jev", "a..b", "a.", ".a", "a_b", "a-b", "*"] {
            assert!(!valid_key(bad), "{bad}");
        }
        assert!(!valid_key(&"a".repeat(MAX_KEY + 1)));
    }

    /// F-SEND-4: every set-cookie is dropped, the rest kept in order.
    #[test]
    fn f_send_4_set_cookie_dropped() {
        let headers = vec![
            ("content-type".to_string(), b"text/plain".to_vec()),
            ("Set-Cookie".to_string(), b"a=1".to_vec()),
            ("x-b".to_string(), b"2".to_vec()),
            ("SET-COOKIE".to_string(), b"b=2".to_vec()),
        ];
        assert_eq!(
            forwarded_headers(headers),
            vec![
                ("content-type".to_string(), b"text/plain".to_vec()),
                ("x-b".to_string(), b"2".to_vec()),
            ]
        );
    }
}
