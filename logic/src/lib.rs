//! Scripted C8 judge. No network access or model key.
wit_bindgen::generate!({ path: "../wit", world: "system-one", generate_all });

use exports::mods::system_one::judge::{
    Bearing, Guest, JudgeError, PollState, Reason, Request, Stance, Verdict,
};
use exports::watane::host::timer_sink::Guest as TimerGuest;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};
use watane::host::{caller, state, timers};

struct Mod;
const KEY: &str = "judge-requests-v1";
const RETENTION_MS: u64 = 86_400_000;
const MAX_OPEN: usize = 32;

fn load() -> Value {
    state::get(KEY)
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(|| json!({"next": 0, "rows": [], "released": []}))
}
fn save(data: &Value) {
    state::put(KEY, &serde_json::to_vec(data).expect("state JSON"));
}
fn rows(data: &Value) -> &Vec<Value> {
    data["rows"].as_array().expect("rows array")
}
fn rows_mut(data: &mut Value) -> &mut Vec<Value> {
    data["rows"].as_array_mut().expect("rows array")
}
fn released_mut(data: &mut Value) -> &mut Vec<Value> {
    if !data["released"].is_array() {
        data["released"] = json!([]);
    }
    data["released"].as_array_mut().expect("released array")
}
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn prune_released(data: &mut Value, now: u64) {
    released_mut(data).retain(|row| row["expires-at"].as_u64().is_some_and(|end| end > now));
}
fn expire(data: &mut Value, timer_id: &str) {
    rows_mut(data).retain(|row| row["timer"] != timer_id);
}
fn bearing(b: &Bearing) -> &'static str {
    match b {
        Bearing::For => "for",
        Bearing::Against => "against",
        Bearing::Context => "context",
    }
}
fn fingerprint(r: &Request) -> Value {
    json!({"claim": r.claim, "basis": r.basis.iter().map(|b| json!({"id":b.id,"text":b.text,"bearing":bearing(&b.bearing),"answered":b.answered_by_asker})).collect::<Vec<_>>(), "context":r.context})
}
fn valid(r: &Request) -> bool {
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
fn scripted(r: &Value) -> Verdict {
    let claim = r["claim"].as_str().unwrap_or_default();
    let basis = r["basis"].as_array().expect("basis array");
    let supporting: Vec<_> = basis.iter().filter(|b| b["bearing"] == "for").collect();
    let opposing: Vec<_> = basis.iter().filter(|b| b["bearing"] == "against").collect();
    let (stance, score, chosen) = if claim == "The library is open" && !supporting.is_empty() {
        (Stance::Supports, Some(0.75), supporting)
    } else if claim == "The bridge is safe" && !opposing.is_empty() {
        (Stance::Opposes, Some(0.25), opposing)
    } else if supporting.len() > opposing.len() && !supporting.is_empty() {
        (Stance::Supports, Some(0.75), supporting)
    } else if opposing.len() > supporting.len() && !opposing.is_empty() {
        (Stance::Opposes, Some(0.25), opposing)
    } else {
        (Stance::Unsettled, None, Vec::new())
    };
    let reasons = chosen
        .into_iter()
        .map(|item| Reason {
            text: item["text"].as_str().unwrap_or_default().to_owned(),
            basis_ids: vec![item["id"].as_str().unwrap_or_default().to_owned()],
        })
        .collect();
    Verdict {
        stance,
        score,
        reasons,
    }
}
impl Guest for Mod {
    fn start(request: Request) -> Result<String, JudgeError> {
        if !valid(&request) || request.claim == "[[basis-refused]]" {
            return Err(JudgeError::BasisRefused);
        }
        if request.claim == "[[judge-unavailable]]" {
            return Err(JudgeError::JudgeUnavailable);
        }
        let identity = caller::identity();
        let mut data = load();
        let now = now_ms();
        prune_released(&mut data, now);
        let fp = fingerprint(&request);
        if let Some(old) = rows(&data)
            .iter()
            .find(|row| row["caller"] == identity && row["id"] == request.id)
        {
            return if old["request"] == fp {
                Ok(request.id)
            } else {
                Err(JudgeError::BasisRefused)
            };
        }
        if let Some(old) = data["released"].as_array().and_then(|rows| {
            rows.iter()
                .find(|row| row["caller"] == identity && row["id"] == request.id)
        }) {
            return if old["request"] == fp {
                Ok(request.id)
            } else {
                Err(JudgeError::BasisRefused)
            };
        }
        if rows(&data)
            .iter()
            .filter(|row| row["caller"] == identity && row["status"] != "cancelled")
            .count()
            >= MAX_OPEN
        {
            return Err(JudgeError::OverBudget);
        }
        let next = data["next"].as_u64().unwrap_or(0);
        let timer = format!("judge-expire-{next}");
        timers::after(&timer, RETENTION_MS).map_err(|_| JudgeError::OverBudget)?;
        data["next"] = json!(next + 1);
        rows_mut(&mut data).push(json!({"caller":identity,"id":request.id,"request":fp,"status":"pending","timer":timer,"expires-at":now.saturating_add(RETENTION_MS)}));
        save(&data);
        Ok(request.id)
    }
    fn poll(id: String) -> Result<PollState, JudgeError> {
        let identity = caller::identity();
        let mut data = load();
        let row = rows_mut(&mut data)
            .iter_mut()
            .find(|row| row["caller"] == identity && row["id"] == id)
            .ok_or(JudgeError::UnknownRequestId)?;
        if row["status"] == "cancelled" {
            return Err(JudgeError::Cancelled);
        }
        if row["status"] == "pending" {
            row["status"] = json!("ready");
            save(&data);
            return Ok(PollState::Pending);
        }
        Ok(PollState::Ready(scripted(&row["request"])))
    }
    fn cancel(id: String) -> Result<(), JudgeError> {
        let identity = caller::identity();
        let mut data = load();
        prune_released(&mut data, now_ms());
        let Some(index) = rows(&data)
            .iter()
            .position(|row| row["caller"] == identity && row["id"] == id)
        else {
            return if data["released"].as_array().is_some_and(|rows| {
                rows.iter()
                    .any(|row| row["caller"] == identity && row["id"] == id)
            }) {
                Ok(())
            } else {
                Err(JudgeError::UnknownRequestId)
            };
        };
        if data["rows"][index]["status"] == "pending"
            || data["rows"][index]["status"] == "cancelled"
        {
            data["rows"][index]["status"] = json!("cancelled");
        } else if data["rows"][index]["status"] == "ready" {
            let row = rows_mut(&mut data).remove(index);
            timers::cancel(row["timer"].as_str().unwrap_or_default());
            released_mut(&mut data).push(json!({"caller":identity,"id":id,"request":row["request"],"expires-at":row["expires-at"]}));
        }
        save(&data);
        Ok(())
    }
}
impl TimerGuest for Mod {
    fn fired(id: String) {
        if timers::firing_origin().is_none() {
            return;
        }
        let mut data = load();
        expire(&mut data, &id);
        save(&data);
    }
}
export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ac1_script_scores_and_citations() {
        let r = json!({"claim":"Any claim","basis":[{"id":"a","text":"Source says yes","bearing":"for","answered":false}]});
        let verdict = scripted(&r);
        assert_eq!(verdict.score, Some(0.75));
        assert_eq!(verdict.reasons[0].basis_ids, vec!["a"]);
    }

    #[test]
    fn ac2_retention_is_one_day_and_expiry_releases_only_due_request() {
        assert_eq!(RETENTION_MS, 24 * 60 * 60 * 1000);
        assert!(now_ms() > RETENTION_MS);
        let mut data = json!({"rows": [
            {"timer":"judge-expire-0","id":"first"},
            {"timer":"judge-expire-1","id":"second"}
        ]});
        expire(&mut data, "judge-expire-0");
        assert_eq!(rows(&data).len(), 1);
        assert_eq!(rows(&data)[0]["id"], "second");
        let mut data = json!({"released": [
            {"id":"past","expires-at":100},
            {"id":"future","expires-at":200}
        ]});
        prune_released(&mut data, 150);
        assert_eq!(data["released"].as_array().unwrap().len(), 1);
        assert_eq!(data["released"][0]["id"], "future");
    }

    #[test]
    fn ac1_scripted_cases_pin_stance_score_and_cited_ids() {
        let item = |id: &str, bearing: &str| json!({"id":id,"text":format!("Reason {id}"),"bearing":bearing,"answered":false});
        let cases = [
            (
                "The library is open",
                vec![item("a", "for"), item("b", "against"), item("c", "against")],
                Stance::Supports,
                Some(0.75),
                vec!["a"],
            ),
            (
                "The bridge is safe",
                vec![item("a", "for"), item("b", "for"), item("c", "against")],
                Stance::Opposes,
                Some(0.25),
                vec!["c"],
            ),
            (
                "Other claim",
                vec![item("a", "for"), item("b", "for"), item("c", "against")],
                Stance::Supports,
                Some(0.75),
                vec!["a", "b"],
            ),
            (
                "Other claim",
                vec![item("a", "for"), item("b", "against"), item("c", "against")],
                Stance::Opposes,
                Some(0.25),
                vec!["b", "c"],
            ),
            (
                "Other claim",
                vec![item("a", "for"), item("b", "against")],
                Stance::Unsettled,
                None,
                vec![],
            ),
            (
                "Other claim",
                vec![item("a", "context")],
                Stance::Unsettled,
                None,
                vec![],
            ),
        ];
        for (claim, basis, stance, score, ids) in cases {
            let verdict = scripted(&json!({"claim":claim,"basis":basis}));
            assert_eq!(verdict.stance, stance, "{claim}");
            assert_eq!(verdict.score, score, "{claim}");
            let cited: Vec<_> = verdict
                .reasons
                .iter()
                .flat_map(|reason| reason.basis_ids.iter().map(String::as_str))
                .collect();
            assert_eq!(cited, ids, "{claim}");
        }
    }

    #[test]
    fn valid_refuses_each_scripted_cause_at_its_bound() {
        use exports::mods::system_one::judge::BasisItem;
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
