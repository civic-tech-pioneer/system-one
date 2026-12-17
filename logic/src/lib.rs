//! C8 awaited judge on Jev, through the granted C12 gateway.
wit_bindgen::generate!({ path: "../wit", world: "system-one", generate_all });

mod jev;
mod lifecycle;

use crate::lifecycle::{Attempt, Engine, LAST_PROBLEM};
use exports::mods::system_one::activity::{
    ActivityError, CallerActivity, Guest as ActivityGuest, Overview,
};
use exports::mods::system_one::judge::{Guest, JudgeError, Request, Verdict};
use mods::gateway::send;
use serde_json::{Value, json};
use watane::host::{caller, state};

struct Mod;
struct Jev;
fn problem(cause: &str) {
    let _ = state::put(LAST_PROBLEM, cause.as_bytes());
}

/// C12 accepts whole bodies; the gateway adds the route's credential after checking the
/// participant-approved scope. The Jev mod contributes only the JSON content type.
fn gateway_request(body: String) -> send::Request {
    send::Request {
        method: "POST".into(),
        url: "https://api.typesafe.ai/v1/systemone".into(),
        headers: vec![send::Header {
            name: "content-type".into(),
            value: b"application/json".to_vec(),
        }],
        body: body.into_bytes(),
    }
}

/// A gateway refusal before an upstream send releases the reservation. An upstream failure
/// may follow a send, so its outcome must be recorded before C8 answers.
fn gateway_error(error: send::Error) -> Attempt {
    match error {
        send::Error::NotInScope => Attempt::Unsent(JudgeError::ConsentRefused),
        send::Error::MissingCredential => Attempt::Unsent(JudgeError::NoAccount),
        send::Error::VaultUnavailable | send::Error::BadRequest => {
            Attempt::Unsent(JudgeError::JudgeUnavailable)
        }
        send::Error::UpstreamFailure => Attempt::Sent(Err(JudgeError::JudgeUnavailable)),
    }
}
fn gateway_cause(error: send::Error) -> &'static str {
    match error {
        send::Error::NotInScope => "not-in-scope",
        send::Error::MissingCredential => "missing-credential",
        send::Error::VaultUnavailable => "vault-unavailable",
        send::Error::BadRequest => "bad-request",
        send::Error::UpstreamFailure => "upstream-failure",
    }
}
fn read_response(response: send::Response, count: usize) -> Result<(f64, Vec<f64>), String> {
    let status = u64::from(response.status);
    if response.body.len() > jev::MAX_BODY {
        return Err("the judge's answer was unreadable".into());
    }
    if status != 200 {
        return Err(format!("the judge answered {status}"));
    }
    jev::read(status, &response.body, count)
        .ok_or_else(|| "the judge's answer was unreadable".into())
}
impl Engine for Jev {
    async fn judge(request: &Request) -> Attempt {
        let fields = lifecycle::fields(request);
        let body = jev::request(&fields);
        let response = match send::send(gateway_request(body)).await {
            Ok(response) => response,
            Err(error) => {
                problem(gateway_cause(error));
                return gateway_error(error);
            }
        };
        Attempt::Sent(match read_response(response, request.basis.len()) {
            Ok((holds, items)) => {
                let verdict = jev::map(holds, &items, fields["basis"].as_array().expect("basis"));
                let _ = state::delete(LAST_PROBLEM);
                Ok(verdict)
            }
            Err(cause) => {
                problem(&cause);
                Err(JudgeError::JudgeUnavailable)
            }
        })
    }
}
impl Guest for Mod {
    async fn judge(request: Request) -> Result<Verdict, JudgeError> {
        lifecycle::judge::<Jev>(request).await
    }
}
fn activity_of(data: &Value) -> Vec<CallerActivity> {
    let mut callers = data["callers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            Some(CallerActivity {
                caller: row["caller"].as_str()?.to_owned(),
                recent: row["recent"].as_u64()?.try_into().ok()?,
                open: row["open"].as_u64()?.try_into().ok()?,
                last_at: row["last-at"].as_u64()?,
            })
        })
        .collect::<Vec<_>>();
    callers.sort_by(|a, b| b.last_at.cmp(&a.last_at).then(a.caller.cmp(&b.caller)));
    callers
}
fn overview_for(
    identity: &str,
    data: &Value,
    problem: Option<String>,
) -> Result<Overview, ActivityError> {
    if identity != "page" {
        return Err(ActivityError::NotPage);
    }
    Ok(Overview {
        callers: activity_of(data),
        last_problem: problem,
    })
}
impl ActivityGuest for Mod {
    async fn read() -> Result<Overview, ActivityError> {
        let identity = caller::identity().unwrap_or_default();
        if identity != "page" {
            return Err(ActivityError::NotPage);
        }
        overview_for(
            &identity,
            &lifecycle::activity_rows().unwrap_or_else(|_| json!({"callers":[]})),
            state::get(LAST_PROBLEM)
                .ok()
                .flatten()
                .map(|b| String::from_utf8_lossy(&b).into_owned()),
        )
    }
}
export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn f_key_1_no_import_reads_account_credentials() {
        let world = include_str!("../../wit/world.wit");
        assert!(world.contains("mods:gateway/send@0.1.0"));
        assert!(!world.contains("watane:host/accounts"));
        assert!(!world.contains("watane:host/manage"));
    }
    #[test]
    fn f_key_1_ac1_c12_request_targets_jev_without_credential_headers() {
        let request = gateway_request("{\"model\":\"jev-latest\"}".into());
        assert_eq!(request.method, "POST");
        assert_eq!(request.url, "https://api.typesafe.ai/v1/systemone");
        assert_eq!(request.headers.len(), 1);
        assert_eq!(request.headers[0].name, "content-type");
        assert_eq!(request.headers[0].value, b"application/json");
        assert_eq!(request.body, br#"{"model":"jev-latest"}"#);
    }
    #[test]
    fn ac2_each_c12_error_maps_to_c8_and_send_class() {
        use mods::gateway::send::Error as C12;
        assert!(matches!(
            gateway_error(C12::NotInScope),
            Attempt::Unsent(JudgeError::ConsentRefused)
        ));
        assert!(matches!(
            gateway_error(C12::MissingCredential),
            Attempt::Unsent(JudgeError::NoAccount)
        ));
        assert!(matches!(
            gateway_error(C12::VaultUnavailable),
            Attempt::Unsent(JudgeError::JudgeUnavailable)
        ));
        assert!(matches!(
            gateway_error(C12::BadRequest),
            Attempt::Unsent(JudgeError::JudgeUnavailable)
        ));
        assert!(matches!(
            gateway_error(C12::UpstreamFailure),
            Attempt::Sent(Err(JudgeError::JudgeUnavailable))
        ));
    }
    #[test]
    fn f_jdg_4_verdict_is_only_an_output() {
        let wit = include_str!("../../wit/judge.wit");
        assert!(
            wit.contains("judge: async func(request: request) -> result<verdict, judge-error>")
        );
        assert!(!wit.contains("poll: func"));
    }
    #[test]
    fn ac4_activity_is_page_only_and_contains_no_request() {
        let data =
            json!({"callers":[{"caller":"local/deliberation","recent":1,"open":0,"last-at":10}]});
        assert!(overview_for("host", &data, None).is_err());
        let view = overview_for("page", &data, None).unwrap();
        assert_eq!(view.callers[0].recent, 1);
        assert_eq!(view.callers[0].open, 0);
    }
}
