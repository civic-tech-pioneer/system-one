//! Scripted C8 judge. No network access or model key.
wit_bindgen::generate!({ path: "../wit", world: "system-one", generate_all });

use exports::mods::system_one::judge::{
    Bearing, Guest, JudgeError, PollState, Reason, Request, Stance, Verdict,
};
use exports::watane::host::timer_sink::Guest as TimerGuest;
use serde_json::{Value, json};
use std::collections::HashSet;
use watane::host::{caller, state, timers};

struct Mod;
const KEY: &str = "judge-requests-v1";
const RETENTION_MS: u64 = 86_400_000;
const MAX_OPEN: usize = 32;

fn load() -> Value {
    state::get(KEY)
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(|| json!({"next": 0, "rows": []}))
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
    let (stance, score, chosen) = if (claim == "The library is open" && !supporting.is_empty())
        || (supporting.len() > opposing.len() && !supporting.is_empty())
    {
        (Stance::Supports, Some(0.75), supporting)
    } else if (claim == "The bridge is safe" && !opposing.is_empty())
        || (opposing.len() > supporting.len() && !opposing.is_empty())
    {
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
        if rows(&data)
            .iter()
            .filter(|row| {
                row["caller"] == identity
                    && row["status"] != "cancelled"
                    && row["status"] != "released"
            })
            .count()
            >= MAX_OPEN
        {
            return Err(JudgeError::OverBudget);
        }
        let next = data["next"].as_u64().unwrap_or(0);
        let timer = format!("judge-expire-{next}");
        timers::after(&timer, RETENTION_MS).map_err(|_| JudgeError::OverBudget)?;
        data["next"] = json!(next + 1);
        rows_mut(&mut data).push(json!({"caller":identity,"id":request.id,"request":fp,"status":"pending","timer":timer}));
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
        if row["status"] == "released" {
            return Err(JudgeError::UnknownRequestId);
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
        let Some(index) = rows(&data)
            .iter()
            .position(|row| row["caller"] == identity && row["id"] == id)
        else {
            return Err(JudgeError::UnknownRequestId);
        };
        if data["rows"][index]["status"] == "pending"
            || data["rows"][index]["status"] == "cancelled"
        {
            data["rows"][index]["status"] = json!("cancelled");
        } else if data["rows"][index]["status"] == "ready" {
            data["rows"][index]["status"] = json!("released");
        }
        save(&data);
        Ok(())
    }
}
impl TimerGuest for Mod {
    fn fired(id: String) {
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
        let mut data = json!({"rows": [
            {"timer":"judge-expire-0","id":"first"},
            {"timer":"judge-expire-1","id":"second"}
        ]});
        expire(&mut data, "judge-expire-0");
        assert_eq!(rows(&data).len(), 1);
        assert_eq!(rows(&data)[0]["id"], "second");
    }

    #[test]
    fn scripted_bridge_claim_opposes_even_when_for_items_outnumber() {
        let r = json!({"claim":"The bridge is safe","basis":[
            {"id":"a","text":"Painted","bearing":"for","answered":false},
            {"id":"b","text":"New lights","bearing":"for","answered":false},
            {"id":"c","text":"Inspection found damage","bearing":"against","answered":false}]});
        let v = scripted(&r);
        assert!(matches!(v.stance, Stance::Opposes));
        assert_eq!(v.reasons[0].basis_ids, vec!["c"]);
    }
}
