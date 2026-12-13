//! Gateway (scripted): answers `send` from per-host answers that a page or an agent scripts
//! through `script`, with the gateway's own URL, scope and request checks; no vault, no network
//! (TECHNICAL 2, 4).
wit_bindgen::generate!({ path: "../wit", world: "gateway", generate_all });

// The shared copy also holds what only the gateway uses (TECHNICAL 2).
#[allow(dead_code)]
mod rules;

use exports::mods::gateway::{script, send};
use rules::Scope;
use std::collections::BTreeMap;
use watane::host::{caller, state};

struct Mod;

/// One scripted answer as the `script` document keeps it (TECHNICAL 3, "State").
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Stored {
    Respond {
        status: u16,
        headers: Vec<(String, Vec<u8>)>,
        body: Vec<u8>,
    },
    Fail(String),
}

type Script = BTreeMap<String, Stored>;

fn load() -> Script {
    state::get("script")
        .expect("state get")
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save(script: &Script) {
    state::put(
        "script",
        &serde_json::to_vec(script).expect("a script encodes"),
    )
    .expect("state put");
}

const ERRORS: [(send::Error, &str); 5] = [
    (send::Error::NotInScope, "not-in-scope"),
    (send::Error::MissingCredential, "missing-credential"),
    (send::Error::VaultUnavailable, "vault-unavailable"),
    (send::Error::BadRequest, "bad-request"),
    (send::Error::UpstreamFailure, "upstream-failure"),
];

fn error_name(error: send::Error) -> &'static str {
    ERRORS
        .iter()
        .find(|(case, _)| *case == error)
        .map_or("upstream-failure", |(_, name)| name)
}

fn error_case(name: &str) -> send::Error {
    ERRORS
        .iter()
        .find(|(_, n)| *n == name)
        .map_or(send::Error::UpstreamFailure, |(case, _)| *case)
}

fn stored(answer: script::Answer) -> Stored {
    match answer {
        script::Answer::Respond(response) => Stored::Respond {
            status: response.status,
            headers: response
                .headers
                .into_iter()
                .map(|h| (h.name, h.value))
                .collect(),
            body: response.body,
        },
        script::Answer::Fail(error) => Stored::Fail(error_name(error).to_owned()),
    }
}

/// The gateway's steps 1 to 3 (TECHNICAL 4), then the scripted answer of the host (F-FAKE-1).
fn answer(
    script: &Script,
    scope: &Scope,
    request: &send::Request,
) -> Result<send::Response, send::Error> {
    let target = rules::read_url(&request.url).ok_or(send::Error::BadRequest)?;
    if !scope.covers(&target.key) {
        return Err(send::Error::NotInScope);
    }
    let headers: Vec<(String, Vec<u8>)> = request
        .headers
        .iter()
        .map(|h| (h.name.clone(), h.value.clone()))
        .collect();
    rules::check_request(&request.method, &headers, request.body.len(), None)
        .map_err(|()| send::Error::BadRequest)?;
    match script.get(&target.key) {
        Some(Stored::Respond {
            status,
            headers,
            body,
        }) => Ok(send::Response {
            status: *status,
            headers: rules::forwarded_headers(headers.clone())
                .into_iter()
                .map(|(name, value)| send::Header { name, value })
                .collect(),
            body: body.clone(),
        }),
        Some(Stored::Fail(name)) => Err(error_case(name)),
        None => Err(send::Error::UpstreamFailure),
    }
}

/// A page or an agent may script answers; a mod may not (F-FAKE-1).
fn may_script(who: &str) -> bool {
    who == "page" || who.starts_with("agent:")
}

fn scripted() -> Result<(), script::ScriptError> {
    may_script(&caller::who().expect("caller who"))
        .then_some(())
        .ok_or(script::ScriptError::NotAllowed)
}

impl send::Guest for Mod {
    async fn send(request: send::Request) -> Result<send::Response, send::Error> {
        let scope = Scope::parse(
            caller::request_scope()
                .expect("caller request scope")
                .as_deref(),
        );
        answer(&load(), &scope, &request)
    }
}

impl script::Guest for Mod {
    async fn put(host: String, answer: script::Answer) -> Result<String, script::ScriptError> {
        scripted()?;
        let host = rules::host_key(&host).ok_or(script::ScriptError::BadHost)?;
        let mut all = load();
        all.insert(host.clone(), stored(answer));
        save(&all);
        Ok(format!("set {host}"))
    }

    async fn remove(host: String) -> Result<String, script::ScriptError> {
        scripted()?;
        let host = rules::host_key(&host).ok_or(script::ScriptError::BadHost)?;
        let mut all = load();
        Ok(match all.remove(&host) {
            Some(_) => {
                save(&all);
                format!("removed {host}")
            }
            None => format!("not set {host}"),
        })
    }

    async fn hosts() -> Result<Vec<String>, script::ScriptError> {
        scripted()?;
        Ok(load().into_keys().collect())
    }
}

export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;

    fn request(url: &str) -> send::Request {
        send::Request {
            method: "GET".into(),
            url: url.into(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    /// F-FAKE-1: a scripted response comes back without set-cookie; a scripted error as itself;
    /// an unscripted host is upstream-failure.
    #[test]
    fn f_fake_1_scripted_answers() {
        let scope = Scope::parse(Some("a.test b.test c.test"));
        let script = Script::from([
            (
                "a.test".to_string(),
                stored(script::Answer::Respond(send::Response {
                    status: 201,
                    headers: vec![
                        send::Header {
                            name: "Set-Cookie".into(),
                            value: b"s=1".to_vec(),
                        },
                        send::Header {
                            name: "x-a".into(),
                            value: b"1".to_vec(),
                        },
                    ],
                    body: b"ok".to_vec(),
                })),
            ),
            (
                "b.test".to_string(),
                stored(script::Answer::Fail(send::Error::MissingCredential)),
            ),
        ]);
        let response = answer(&script, &scope, &request("https://a.test/")).unwrap();
        assert_eq!(response.status, 201);
        assert_eq!(response.headers.len(), 1);
        assert_eq!(response.headers[0].name, "x-a");
        assert_eq!(response.body, b"ok");
        assert!(matches!(
            answer(&script, &scope, &request("https://b.test/")),
            Err(send::Error::MissingCredential)
        ));
        assert!(matches!(
            answer(&script, &scope, &request("https://c.test/")),
            Err(send::Error::UpstreamFailure)
        ));
        // F-SCOPE-2: scripted but out of scope.
        assert!(matches!(
            answer(
                &script,
                &Scope::parse(Some("c.test")),
                &request("https://a.test/")
            ),
            Err(send::Error::NotInScope)
        ));
    }

    /// Each of the five errors survives the script document.
    #[test]
    fn f_fake_1_every_error_round_trips() {
        for (case, name) in ERRORS {
            assert_eq!(error_case(error_name(case)), case, "{name}");
        }
    }

    /// F-FAKE-1: only a page or an agent scripts the fake.
    #[test]
    fn f_fake_1_script_gate() {
        assert!(may_script("page"));
        assert!(may_script("agent:claude"));
        for other in ["mod:consumer", "host", "", "Page"] {
            assert!(!may_script(other), "{other}");
        }
    }
}
