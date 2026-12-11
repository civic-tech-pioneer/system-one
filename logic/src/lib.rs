//! C8 awaited judge on Jev, through the host's account `judge`.
wit_bindgen::generate!({ path: "../wit", world: "system-one", generate_all });

mod jev;
mod lifecycle;

use crate::lifecycle::{Attempt, Engine};
use exports::mods::system_one::activity::{
    ActivityError, CallerActivity, Guest as ActivityGuest, Overview,
};
use exports::mods::system_one::judge::{Guest, JudgeError, Request, Verdict};
use serde_json::{Value, json};
use wasi::http::types::{Fields, Method, Request as HttpRequest, Response, Scheme};
use watane::host::{accounts, caller, state};
use wit_bindgen::rt::async_support::spawn_local;

struct Mod;
struct Jev;
const LAST_PROBLEM: &str = "last-problem";
fn problem(cause: &str) {
    let _ = state::put(LAST_PROBLEM, cause.as_bytes());
}
fn account_cause(error: &accounts::Error) -> String {
    match error {
        accounts::Error::NoAccount => "no-account".into(),
        accounts::Error::NoApp => "no-app".into(),
        accounts::Error::Failed(_) => "failed".into(),
        accounts::Error::Destination => "destination".into(),
        accounts::Error::ForbiddenHeader(_) => "forbidden-header".into(),
        accounts::Error::TooLarge => "too-large".into(),
        accounts::Error::ConsentRefused(_) => "consent-refused".into(),
        accounts::Error::Gone => "gone".into(),
        accounts::Error::Http(_) => "http".into(),
        accounts::Error::Refused(_) => "host-refused".into(),
    }
}
fn account_error(cause: &str) -> JudgeError {
    match cause {
        "no-account" => JudgeError::NoAccount,
        "no-app" => JudgeError::NoApp,
        "consent-refused" => JudgeError::ConsentRefused,
        "destination" => JudgeError::Destination,
        _ => JudgeError::JudgeUnavailable,
    }
}
fn http_request(origin: &str, body: String) -> Result<HttpRequest, JudgeError> {
    let headers = Fields::from_list(&[("content-type".into(), b"application/json".to_vec())])
        .map_err(|_| JudgeError::JudgeUnavailable)?;
    let (trailers_writer, trailers) = wit_future::new(|| Ok(None));
    drop(trailers_writer);
    let (mut writer, reader) = wit_stream::new::<u8>();
    drop(spawn_local(async move {
        let _ = writer.write_all(body.into_bytes()).await;
    }));
    let (request, _sent) = HttpRequest::new(headers, Some(reader), trailers, None);
    request
        .set_method(&Method::Post)
        .map_err(|_| JudgeError::JudgeUnavailable)?;
    request
        .set_scheme(Some(&Scheme::Https))
        .map_err(|_| JudgeError::JudgeUnavailable)?;
    request
        .set_authority(Some(origin.trim_start_matches("https://")))
        .map_err(|_| JudgeError::JudgeUnavailable)?;
    request
        .set_path_with_query(Some("/v1/systemone"))
        .map_err(|_| JudgeError::JudgeUnavailable)?;
    Ok(request)
}
async fn read_response(response: Response, count: usize) -> Result<(f64, Vec<f64>), String> {
    let status = response.get_status_code() as u64;
    let (done_writer, done) = wit_future::new(|| Ok(()));
    drop(done_writer);
    let (mut stream, trailers) = Response::consume_body(response, done);
    let mut body = Vec::new();
    while let Some(byte) = stream.next().await {
        body.push(byte);
        if body.len() > jev::MAX_BODY {
            return Err("the judge's answer was unreadable".into());
        }
    }
    if trailers.await.is_err() {
        return Err("the judge's answer was unreadable".into());
    }
    if status != 200 {
        return Err(format!("the judge answered {status}"));
    }
    jev::read(status, &body, count).ok_or_else(|| "the judge's answer was unreadable".into())
}
impl Engine for Jev {
    async fn judge(request: &Request) -> Attempt {
        let fields = lifecycle::fields(request);
        let body = jev::request(&fields);
        for origin in jev::ORIGINS {
            let http = match http_request(origin, body.clone()) {
                Ok(http) => http,
                Err(e) => return Attempt::Unsent(e),
            };
            let sending = match accounts::send("judge", http) {
                Ok(sending) => sending,
                Err(accounts::Error::Destination) => continue,
                Err(error) => {
                    let cause = account_cause(&error);
                    problem(&cause);
                    return Attempt::Unsent(account_error(&cause));
                }
            };
            let response = match sending.response.await {
                Ok(response) => response,
                Err(error) => {
                    let cause = account_cause(&error);
                    problem(&cause);
                    return if matches!(
                        error,
                        accounts::Error::NoAccount
                            | accounts::Error::NoApp
                            | accounts::Error::ConsentRefused(_)
                            | accounts::Error::Destination
                            | accounts::Error::ForbiddenHeader(_)
                            | accounts::Error::TooLarge
                    ) {
                        Attempt::Unsent(account_error(&cause))
                    } else {
                        Attempt::Sent(Err(JudgeError::JudgeUnavailable))
                    };
                }
            };
            return Attempt::Sent(match read_response(response, request.basis.len()).await {
                Ok((holds, items)) => Ok(jev::map(
                    holds,
                    &items,
                    fields["basis"].as_array().expect("basis"),
                )),
                Err(cause) => {
                    problem(&cause);
                    Err(JudgeError::JudgeUnavailable)
                }
            });
        }
        problem("no judge origin of this mod matches the entered one");
        Attempt::Unsent(JudgeError::Destination)
    }
}
impl Guest for Mod {
    async fn judge(request: Request) -> Result<Verdict, JudgeError> {
        lifecycle::judge::<Jev>(request).await
    }
}
fn activity_of(data: &Value, now: u64) -> Vec<CallerActivity> {
    let mut callers = Vec::<CallerActivity>::new();
    for row in data["rows"].as_array().into_iter().flatten() {
        let (Some(who), Some(at)) = (row["caller"].as_str(), row["at"].as_u64()) else {
            continue;
        };
        let index = match callers.iter().position(|c| c.caller == who) {
            Some(i) => i,
            None => {
                callers.push(CallerActivity {
                    caller: who.to_owned(),
                    recent: 0,
                    open: 0,
                    last_at: 0,
                });
                callers.len() - 1
            }
        };
        let c = &mut callers[index];
        if at.saturating_add(lifecycle::DAY_MS) > now {
            c.recent += 1;
        }
        if row.get("outcome").is_none() {
            c.open += 1;
        }
        c.last_at = c.last_at.max(at);
    }
    callers.sort_by(|a, b| b.last_at.cmp(&a.last_at).then(a.caller.cmp(&b.caller)));
    callers
}
fn overview_for(
    identity: &str,
    data: &Value,
    now: u64,
    problem: Option<String>,
) -> Result<Overview, ActivityError> {
    if identity != "page" {
        return Err(ActivityError::NotPage);
    }
    Ok(Overview {
        callers: activity_of(data, now),
        last_problem: problem,
    })
}
impl ActivityGuest for Mod {
    fn read() -> Result<Overview, ActivityError> {
        overview_for(
            &caller::identity().unwrap_or_default(),
            &lifecycle::activity_rows().unwrap_or_else(|_| json!({"rows":[]})),
            lifecycle::now_ms(),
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
        assert!(world.contains("watane:host/accounts@0.2.0"));
        assert!(!world.contains("watane:host/manage"));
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
        let data = json!({"rows":[{"caller":"local/deliberation","id":"secret","at":10,"request":{"claim":"secret"},"outcome":{"ok":{}}}]});
        assert!(overview_for("host", &data, 11, None).is_err());
        let view = overview_for("page", &data, 11, None).unwrap();
        assert_eq!(view.callers[0].recent, 1);
        assert_eq!(view.callers[0].open, 0);
    }
}
