//! System One: the C8 `judge` interface on Jev, through the host account `judge` (TECHNICAL 2).
//! The mod never sees the key: it names the account, and the host's binding decides where it goes.
wit_bindgen::generate!({ path: "../wit", world: "system-one", generate_all });

mod jev;
mod lifecycle;

use crate::lifecycle::Engine;
use exports::mods::system_one::activity::{
    ActivityError, CallerActivity, Guest as ActivityGuest, Overview,
};
use exports::mods::system_one::judge::{Guest, JudgeError, PollState, Request};
use exports::watane::host::stream_sink::Guest as SinkGuest;
use exports::watane::host::timer_sink::Guest as TimerGuest;
use serde_json::{Value, json};
use watane::host::claude_types::StartError;
use watane::host::streams::{Item, Outcome, SinkOutcome};
use watane::host::{caller, https_stream, state, streams};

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

/// Per caller: requests started in the last 24 hours, open requests and the last start; most
/// recent first. Only identities and counts: no claim, basis, request id or verdict.
fn activity_of(data: &Value, now: u64) -> Vec<CallerActivity> {
    let mut callers: Vec<CallerActivity> = Vec::new();
    fn entry<'a>(callers: &'a mut Vec<CallerActivity>, who: &str) -> &'a mut CallerActivity {
        let at = match callers.iter().position(|c| c.caller == who) {
            Some(at) => at,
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
        &mut callers[at]
    }
    for start in data["starts"].as_array().into_iter().flatten() {
        let (Some(who), Some(at)) = (start["caller"].as_str(), start["at"].as_u64()) else {
            continue;
        };
        if at.saturating_add(lifecycle::RETENTION_MS) > now {
            let c = entry(&mut callers, who);
            c.recent += 1;
            c.last_at = c.last_at.max(at);
        }
    }
    for row in lifecycle::rows(data) {
        if let Some(who) = row["caller"].as_str()
            && row["status"] != "cancelled"
        {
            entry(&mut callers, who).open += 1;
        }
    }
    callers.sort_by(|a, b| b.last_at.cmp(&a.last_at).then(a.caller.cmp(&b.caller)));
    callers
}

/// The page's view for a caller: only `page` may read it.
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
            &caller::identity(),
            &lifecycle::load(),
            lifecycle::now_ms(),
            state::get(LAST_PROBLEM).map(|b| String::from_utf8_lossy(&b).into_owned()),
        )
    }
}

impl TimerGuest for Mod {
    fn fired(id: String) {
        lifecycle::fired::<Jev>(id)
    }
}
export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;

    /// The `import` lines of the mod's world, in order.
    fn world_imports() -> Vec<&'static str> {
        include_str!("../../wit/world.wit")
            .lines()
            .filter_map(|l| l.trim().strip_prefix("import "))
            .map(|l| l.trim_end_matches(';'))
            .collect()
    }

    #[test]
    fn f_key_1_the_mod_imports_nothing_that_reads_the_key() {
        // (`judge = true` in mod.toml, the app's Judge key section: tests/preview_judge.py.)
        // F-KEY-1: the key never reaches the mod: it imports no interface that can read an account;
        // `https-stream.start` only names one, and the host adds the key (TECHNICAL 4, "The key").
        assert_eq!(
            world_imports(),
            [
                "watane:host/state@0.1.0",
                "watane:host/caller@0.1.0",
                "watane:host/timers@0.1.0",
                "watane:host/streams@0.1.0",
                "watane:host/https-stream@0.1.0",
            ]
        );
    }

    #[test]
    fn f_jdg_4_the_judge_interface_offers_no_path_where_a_verdict_approves_anything() {
        let wit = include_str!("../../wit/judge.wit");
        let funcs: Vec<&str> = wit
            .lines()
            .map(str::trim)
            .filter(|l| l.contains(": func("))
            .collect();
        let names: Vec<&str> = funcs.iter().map(|l| l.split(':').next().unwrap()).collect();
        // F-JDG-4: a verdict is only read (`poll`); no function takes one back to act on it.
        assert_eq!(names, ["start", "poll", "cancel"]);
        assert!(
            funcs
                .iter()
                .all(|f| !f.split("->").next().unwrap().contains("verdict")),
            "{funcs:?}"
        );
        // F-JDG-4: the provider imports nothing that grants, installs or consents (no `manage`).
        assert!(world_imports().iter().all(|i| !i.contains("manage")));
        // F-JDG-4: the interface's docs tell makers a verdict is advice.
        assert!(wit.contains("/// A verdict is advice"));
    }

    #[test]
    fn ac1_only_the_page_reads_activity() {
        let data = json!({"rows": [], "starts": []});
        for who in ["local/other", "agent:helper", "host", "pub/system-one"] {
            assert!(matches!(
                overview_for(who, &data, 0, Some("no-account".into())),
                Err(ActivityError::NotPage)
            ));
        }
        let page = overview_for("page", &data, 0, Some("no-account".into())).unwrap();
        assert_eq!(page.last_problem.as_deref(), Some("no-account"));
    }

    #[test]
    fn ac1_activity_counts_by_caller_without_content() {
        let day = lifecycle::RETENTION_MS;
        let now = 10 * day;
        let data = json!({
            "starts": [
                {"caller": "local/deliberation", "at": now - 5},
                {"caller": "local/deliberation", "at": now - 9},
                {"caller": "local/deliberation", "at": now - day},
                {"caller": "page", "at": now - 1}
            ],
            "rows": [
                {"caller": "local/deliberation", "id": "secret-id", "status": "pending", "request": {"claim": "secret"}},
                {"caller": "local/deliberation", "id": "x", "status": "cancelled"},
                {"caller": "local/old", "id": "y", "status": "ready"}
            ]
        });
        let got = activity_of(&data, now);
        let flat: Vec<_> = got
            .iter()
            .map(|c| (c.caller.as_str(), c.recent, c.open, c.last_at))
            .collect();
        assert_eq!(
            flat,
            [
                ("page", 1, 0, now - 1),
                ("local/deliberation", 2, 1, now - 5),
                ("local/old", 0, 1, 0)
            ]
        );
    }
}
