//! The C8 request lifecycle (TECHNICAL 1): validation, idempotency, budgets, retention, cancel and
//! expiry. Shared by the real mod (`logic/`) and the scripted fake (`fake/logic/`) as one file,
//! copied byte for byte (TECHNICAL 2; the gate compares the copies). Each crate adds an `Engine`.

use crate::exports::mods::system_one::judge::{
    Bearing, JudgeError, PollState, Reason, Request, Stance, Verdict,
};
use crate::watane::host::{caller, state, timers};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

const KEY: &str = "judge-requests-v1";
pub const RETENTION_MS: u64 = 86_400_000;
const MAX_OPEN: usize = 32;
/// Judged requests per caller identity in 24 hours: each one spends the participant's key (TECHNICAL 4).
pub const MAX_PER_DAY: usize = 256;

/// What judges a request. The lifecycle around it is this file's.
pub trait Engine {
    /// Begins judging a valid, new request; the fields returned join its row.
    fn begin(request: &Request) -> Result<Value, JudgeError>;
    /// A poll of a pending row; true when it changed the row.
    fn on_pending_poll(row: &mut Value) -> bool;
    /// A pending row ends unjudged: cancelled or expired.
    fn end(row: &Value);
}

pub fn load() -> Value {
    state::get(KEY)
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(|| json!({"next": 0, "rows": [], "released": [], "starts": []}))
}
pub fn save(data: &Value) {
    state::put(KEY, &serde_json::to_vec(data).expect("state JSON"));
}
pub fn rows(data: &Value) -> &Vec<Value> {
    data["rows"].as_array().expect("rows array")
}
pub fn rows_mut(data: &mut Value) -> &mut Vec<Value> {
    data["rows"].as_array_mut().expect("rows array")
}
fn list_mut<'a>(data: &'a mut Value, name: &str) -> &'a mut Vec<Value> {
    if !data[name].is_array() {
        data[name] = json!([]);
    }
    data[name].as_array_mut().expect("array")
}
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn prune(data: &mut Value, now: u64) {
    list_mut(data, "released")
        .retain(|row| row["expires-at"].as_u64().is_some_and(|end| end > now));
    list_mut(data, "starts").retain(|start| {
        start["at"]
            .as_u64()
            .is_some_and(|at| at.saturating_add(RETENTION_MS) > now)
    });
}
fn expire(data: &mut Value, timer_id: &str) -> Vec<Value> {
    let (gone, kept) = rows(data)
        .iter()
        .cloned()
        .partition(|row| row["timer"] == timer_id);
    data["rows"] = Value::Array(kept);
    gone
}
fn bearing(b: &Bearing) -> &'static str {
    match b {
        Bearing::For => "for",
        Bearing::Against => "against",
        Bearing::Context => "context",
    }
}
/// The request's fields as kept on its row: what a repeated `start` is compared with.
pub fn fingerprint(r: &Request) -> Value {
    json!({"claim": r.claim, "basis": r.basis.iter().map(|b| json!({"id":b.id,"text":b.text,"bearing":bearing(&b.bearing),"answered":b.answered_by_asker})).collect::<Vec<_>>(), "context":r.context})
}
pub fn valid(r: &Request) -> bool {
    let mut ids = HashSet::new();
    !r.id.trim().is_empty()
        && r.id.len() <= 128
        && !r.claim.trim().is_empty()
        && r.claim.len() <= 1000
        && r.basis.len() <= 32
        && r.context.as_ref().is_none_or(|c| c.len() <= 2000)
        && r.basis.iter().all(|b| {
            !b.id.trim().is_empty()
                && b.id.len() <= 128
                && !b.text.trim().is_empty()
                && b.text.len() <= 2000
                && ids.insert(b.id.as_str())
        })
}
fn stance_text(s: &Stance) -> &'static str {
    match s {
        Stance::Supports => "supports",
        Stance::Opposes => "opposes",
        Stance::Unsettled => "unsettled",
    }
}
pub fn verdict_json(v: &Verdict) -> Value {
    json!({"stance": stance_text(&v.stance), "score": v.score, "reasons": v.reasons.iter().map(|r| json!({"text": r.text, "basis-ids": r.basis_ids})).collect::<Vec<_>>()})
}
pub fn verdict_from_json(v: &Value) -> Verdict {
    Verdict {
        stance: match v["stance"].as_str() {
            Some("supports") => Stance::Supports,
            Some("opposes") => Stance::Opposes,
            _ => Stance::Unsettled,
        },
        score: v["score"].as_f64().map(|s| s as f32),
        reasons: v["reasons"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| Reason {
                text: r["text"].as_str().unwrap_or_default().to_owned(),
                basis_ids: r["basis-ids"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|id| id.as_str().map(str::to_owned))
                    .collect(),
            })
            .collect(),
    }
}
fn mine<'a>(list: &'a Value, identity: &str, id: &str) -> Option<&'a Value> {
    list.as_array()?
        .iter()
        .find(|row| row["caller"] == identity && row["id"] == id)
}
/// Over a budget of the caller (TECHNICAL 1, 4): its open requests or its judged requests today.
fn over_budget(data: &Value, identity: &str) -> bool {
    let open = rows(data)
        .iter()
        .filter(|row| row["caller"] == identity && row["status"] != "cancelled")
        .count();
    let today = data["starts"]
        .as_array()
        .map_or(0, |s| s.iter().filter(|s| s["caller"] == identity).count());
    open >= MAX_OPEN || today >= MAX_PER_DAY
}

pub fn start<E: Engine>(request: Request) -> Result<String, JudgeError> {
    if !valid(&request) {
        return Err(JudgeError::BasisRefused);
    }
    let identity = caller::identity();
    let mut data = load();
    let now = now_ms();
    prune(&mut data, now);
    let fp = fingerprint(&request);
    if let Some(old) = mine(&data["rows"], &identity, &request.id)
        .or_else(|| mine(&data["released"], &identity, &request.id))
    {
        return if old["request"] == fp {
            Ok(request.id)
        } else {
            Err(JudgeError::BasisRefused)
        };
    }
    if over_budget(&data, &identity) {
        return Err(JudgeError::OverBudget);
    }
    let fields = E::begin(&request)?;
    let next = data["next"].as_u64().unwrap_or(0);
    let timer = format!("judge-expire-{next}");
    let mut row = json!({"caller":identity,"id":request.id,"request":fp,"status":"pending","timer":timer,"expires-at":now.saturating_add(RETENTION_MS)});
    if let (Some(row), Some(fields)) = (row.as_object_mut(), fields.as_object()) {
        row.extend(fields.clone());
    }
    if timers::after(&timer, RETENTION_MS).is_err() {
        E::end(&row);
        return Err(JudgeError::OverBudget);
    }
    data["next"] = json!(next + 1);
    rows_mut(&mut data).push(row);
    list_mut(&mut data, "starts").push(json!({"caller": identity, "at": now}));
    save(&data);
    Ok(request.id)
}

pub fn poll<E: Engine>(id: String) -> Result<PollState, JudgeError> {
    let identity = caller::identity();
    let mut data = load();
    let row = rows_mut(&mut data)
        .iter_mut()
        .find(|row| row["caller"] == identity && row["id"] == id)
        .ok_or(JudgeError::UnknownRequestId)?;
    match row["status"].as_str() {
        Some("cancelled") => Err(JudgeError::Cancelled),
        Some("failed") => Err(JudgeError::JudgeUnavailable),
        Some("ready") => Ok(PollState::Ready(verdict_from_json(&row["verdict"]))),
        _ => {
            if E::on_pending_poll(row) {
                save(&data);
            }
            Ok(PollState::Pending)
        }
    }
}

pub fn cancel<E: Engine>(id: String) -> Result<(), JudgeError> {
    let identity = caller::identity();
    let mut data = load();
    prune(&mut data, now_ms());
    let Some(index) = rows(&data)
        .iter()
        .position(|row| row["caller"] == identity && row["id"] == id)
    else {
        return match mine(&data["released"], &identity, &id) {
            Some(_) => Ok(()),
            None => Err(JudgeError::UnknownRequestId),
        };
    };
    match data["rows"][index]["status"].as_str() {
        Some("cancelled") => {}
        Some("ready") | Some("failed") => {
            let row = rows_mut(&mut data).remove(index);
            timers::cancel(row["timer"].as_str().unwrap_or_default());
            list_mut(&mut data, "released").push(json!({"caller":identity,"id":id,"request":row["request"],"expires-at":row["expires-at"]}));
        }
        _ => {
            E::end(&data["rows"][index]);
            data["rows"][index]["status"] = json!("cancelled");
        }
    }
    save(&data);
    Ok(())
}

/// The rows a timer's firing ends: none unless the host fired it (`origin` present; TECHNICAL 4).
pub fn expire_fired(data: &mut Value, origin: Option<String>, timer: &str) -> Vec<Value> {
    if origin.is_none() {
        return Vec::new();
    }
    expire(data, timer)
}

pub fn fired<E: Engine>(id: String) {
    let mut data = load();
    let gone = expire_fired(&mut data, timers::firing_origin(), &id);
    if gone.is_empty() {
        return;
    }
    for row in gone {
        if row["status"] == "pending" {
            E::end(&row);
        }
    }
    save(&data);
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    #[test]
    fn ac2_retention_is_one_day_and_expiry_releases_only_due_request() {
        assert_eq!(RETENTION_MS, 24 * 60 * 60 * 1000);
        assert!(now_ms() > RETENTION_MS);
        let mut data = json!({"rows": [
            {"timer":"judge-expire-0","id":"first"},
            {"timer":"judge-expire-1","id":"second"}
        ]});
        let gone = expire(&mut data, "judge-expire-0");
        assert_eq!(gone[0]["id"], "first");
        assert_eq!(rows(&data).len(), 1);
        assert_eq!(rows(&data)[0]["id"], "second");
        let mut data = json!({"released": [
            {"id":"past","expires-at":100},
            {"id":"future","expires-at":200}
        ]});
        prune(&mut data, 150);
        assert_eq!(data["released"].as_array().unwrap().len(), 1);
        assert_eq!(data["released"][0]["id"], "future");
    }

    #[test]
    fn fired_changes_nothing_unless_the_host_fires_it() {
        let rows = json!({"rows": [
            {"timer":"judge-expire-0","id":"due","status":"pending"},
            {"timer":"judge-expire-1","id":"other","status":"pending"}
        ]});
        let mut data = rows.clone();
        assert!(expire_fired(&mut data, None, "judge-expire-0").is_empty());
        assert_eq!(
            data, rows,
            "a call with no firing origin is not the host's timer"
        );
        let gone = expire_fired(&mut data, Some("host".into()), "judge-expire-0");
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0]["id"], "due");
        assert_eq!(rows_mut(&mut data).len(), 1);
        assert_eq!(data["rows"][0]["id"], "other");
    }

    #[test]
    fn ac3_a_caller_has_256_judged_requests_a_day() {
        let now = 10 * RETENTION_MS;
        let starts = |caller: &'static str, n: usize, at: u64| {
            (0..n).map(move |_| json!({"caller": caller, "at": at}))
        };
        let mut data = json!({"rows": [], "starts": starts("local/a", 255, now - 1)
            .chain(starts("local/b", 300, now - 1))
            .chain(starts("local/a", 10, now - RETENTION_MS))
            .collect::<Vec<_>>()});
        prune(&mut data, now);
        assert!(
            !over_budget(&data, "local/a"),
            "255 today, 10 older than a day"
        );
        list_mut(&mut data, "starts").push(json!({"caller": "local/a", "at": now}));
        assert!(over_budget(&data, "local/a"), "the 257th is over");
        assert!(
            !over_budget(&data, "page"),
            "another caller has its own budget"
        );
        assert_eq!(MAX_PER_DAY, 256);
    }

    #[test]
    fn ac3_32_open_requests_and_tombstones_do_not_count() {
        let row = |status: &str| json!({"caller": "page", "status": status});
        let mut data =
            json!({"rows": (0..31).map(|_| row("pending")).collect::<Vec<_>>(), "starts": []});
        rows_mut(&mut data).push(row("cancelled"));
        assert!(!over_budget(&data, "page"));
        rows_mut(&mut data).push(row("failed"));
        assert!(over_budget(&data, "page"));
    }

    #[test]
    fn verdict_json_round_trips() {
        let v = Verdict {
            stance: Stance::Opposes,
            score: Some(0.25),
            reasons: vec![Reason {
                text: "t".into(),
                basis_ids: vec!["a".into()],
            }],
        };
        let back = verdict_from_json(&verdict_json(&v));
        assert_eq!(back.stance, v.stance);
        assert_eq!(back.score, v.score);
        assert_eq!(back.reasons[0].basis_ids, v.reasons[0].basis_ids);
        let none = verdict_from_json(&json!({"stance":"unsettled","score":null,"reasons":[]}));
        assert_eq!(none.score, None);
    }

    #[test]
    fn valid_refuses_each_scripted_cause_at_its_bound() {
        use crate::exports::mods::system_one::judge::BasisItem;
        let base = || Request {
            id: "id".into(),
            claim: "Claim".into(),
            basis: vec![BasisItem {
                id: "item".into(),
                text: "Text".into(),
                bearing: Bearing::Context,
                answered_by_asker: false,
            }],
            context: None,
        };
        let mut cases: Vec<(&str, Request, bool)> = Vec::new();
        let mut add = |name, change: fn(&mut Request), expected| {
            let mut request = base();
            change(&mut request);
            cases.push((name, request, expected));
        };
        add("empty request id", |r| r.id.clear(), false);
        add("empty claim", |r| r.claim.clear(), false);
        add("empty item id", |r| r.basis[0].id.clear(), false);
        add("empty item text", |r| r.basis[0].text.clear(), false);
        add("request id 128", |r| r.id = "x".repeat(128), true);
        add("request id 129", |r| r.id = "x".repeat(129), false);
        add("item id 128", |r| r.basis[0].id = "x".repeat(128), true);
        add("item id 129", |r| r.basis[0].id = "x".repeat(129), false);
        add("claim 1000", |r| r.claim = "x".repeat(1000), true);
        add("claim 1001", |r| r.claim = "x".repeat(1001), false);
        add(
            "item text 2000",
            |r| r.basis[0].text = "x".repeat(2000),
            true,
        );
        add(
            "item text 2001",
            |r| r.basis[0].text = "x".repeat(2001),
            false,
        );
        add("context 2000", |r| r.context = Some("x".repeat(2000)), true);
        add(
            "context 2001",
            |r| r.context = Some("x".repeat(2001)),
            false,
        );
        assert_eq!(cases.len(), 14);
        for (name, request, expected) in cases {
            assert_eq!(valid(&request), expected, "{name}");
        }
    }
}
