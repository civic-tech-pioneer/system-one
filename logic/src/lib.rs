//! System One: the C8 `judge` interface on Jev, through the host account `judge` (TECHNICAL 2).
//! The mod never sees the key: it names the account, and the host's binding decides where it goes.
wit_bindgen::generate!({ path: "../wit", world: "system-one", generate_all });

mod jev;
mod lifecycle;

use crate::lifecycle::Engine;
use exports::mods::system_one::judge::{Guest, JudgeError, PollState, Request};
use exports::watane::host::stream_sink::Guest as SinkGuest;
use exports::watane::host::timer_sink::Guest as TimerGuest;
use serde_json::{Value, json};
use watane::host::claude_types::StartError;
use watane::host::streams::{Item, Outcome, SinkOutcome};
use watane::host::{https_stream, state, streams};

struct Mod;

/// The cause of the last request that failed, for the page (TECHNICAL 2, "The page").
const LAST_PROBLEM: &str = "last-problem";

fn body_key(stream: &str) -> String {
    format!("body/{stream}")
}
fn problem(cause: &str) {
    state::put(LAST_PROBLEM, cause.as_bytes());
}

/// One Jev request per judged request; its answer arrives through `stream-sink`.
struct Jev;
impl Engine for Jev {
    fn begin(request: &Request) -> Result<Value, JudgeError> {
        let fields = lifecycle::fingerprint(request);
        for origin in jev::ORIGINS {
            match https_stream::start(&jev::request(origin, &fields)) {
                Ok(stream) => return Ok(json!({"stream": stream})),
                Err(StartError::Destination) => continue,
                Err(StartError::Full) => return Err(JudgeError::OverBudget),
                Err(_) => {
                    problem("the host refused the judge request");
                    return Err(JudgeError::JudgeUnavailable);
                }
            }
        }
        problem("no judge origin of this mod matches the entered one");
        Err(JudgeError::JudgeUnavailable)
    }
    fn on_pending_poll(_row: &mut Value) -> bool {
        false
    }
    fn end(row: &Value) {
        if let Some(stream) = row["stream"].as_str() {
            streams::cancel(stream);
            state::delete(&body_key(stream));
        }
    }
}

fn pending_row<'a>(data: &'a mut Value, stream: &str) -> Option<&'a mut Value> {
    lifecycle::rows_mut(data)
        .iter_mut()
        .find(|row| row["stream"] == stream && row["status"] == "pending")
}

fn outcome_cause(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::NoAccount => "no-account",
        Outcome::NoApp => "no-app",
        Outcome::IdleTimeout => "idle-timeout",
        Outcome::Gone => "gone",
        Outcome::Cancelled => "cancelled",
        _ => "failed",
    }
}

impl Guest for Mod {
    fn start(request: Request) -> Result<String, JudgeError> {
        lifecycle::start::<Jev>(request)
    }
    fn poll(id: String) -> Result<PollState, JudgeError> {
        lifecycle::poll::<Jev>(id)
    }
    fn cancel(id: String) -> Result<(), JudgeError> {
        lifecycle::cancel::<Jev>(id)
    }
}

impl SinkGuest for Mod {
    fn items(s: String, items: Vec<Item>) -> SinkOutcome {
        let mut data = lifecycle::load();
        let Some(row) = pending_row(&mut data, &s) else {
            return SinkOutcome::Taken;
        };
        let key = body_key(&s);
        let mut body = state::get(&key).unwrap_or_default();
        let mut changed = false;
        for item in items {
            if row.get("http-status").is_none() {
                let head: Value = serde_json::from_slice(&item.body).unwrap_or(Value::Null);
                row["http-status"] = json!(head["status"].as_u64().unwrap_or(0));
                changed = true;
            } else if body.len() <= jev::MAX_BODY {
                body.extend_from_slice(&item.body);
            }
        }
        if changed {
            lifecycle::save(&data);
        }
        body.truncate(jev::MAX_BODY + 1);
        state::put(&key, &body);
        SinkOutcome::Taken
    }
    fn ended(s: String, outcome: Outcome) {
        let mut data = lifecycle::load();
        let key = body_key(&s);
        let Some(row) = pending_row(&mut data, &s) else {
            state::delete(&key);
            return;
        };
        let body = state::get(&key).unwrap_or_default();
        state::delete(&key);
        let status = row["http-status"].as_u64().unwrap_or(0);
        let basis = row["request"]["basis"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let read = match outcome {
            Outcome::Closed => jev::read(status, &body, basis.len()),
            _ => None,
        };
        match read {
            Some((holds, items)) => {
                row["verdict"] = lifecycle::verdict_json(&jev::map(holds, &items, &basis));
                row["status"] = json!("ready");
            }
            None => {
                let cause = match outcome {
                    Outcome::Closed if status != 200 => format!("the judge answered {status}"),
                    Outcome::Closed => "the judge's answer was unreadable".to_string(),
                    other => outcome_cause(&other).to_string(),
                };
                row["status"] = json!("failed");
                row["cause"] = json!(cause);
                problem(&cause);
            }
        }
        lifecycle::save(&data);
    }
}

impl TimerGuest for Mod {
    fn fired(id: String) {
        lifecycle::fired::<Jev>(id)
    }
}
export!(Mod);
