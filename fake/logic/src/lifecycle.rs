//! C8 charge-once lifecycle shared byte for byte by the real and scripted providers.
use crate::exports::mods::system_one::judge::{
    Bearing, JudgeError, Reason, Request, Stance, Verdict,
};
use crate::watane::host::refusal::Code;
use crate::watane::host::state::StateError;
use crate::watane::host::{caller, state};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

const KEY: &str = "judge-requests-v2";
pub const RETENTION_MS: u64 = 86_400_000;
const MAX_OPEN: usize = 32;
const MAX_PER_DAY: usize = 256;

pub trait Engine {
    async fn judge(request: &Request) -> Result<Verdict, JudgeError>;
}

fn decode(bytes: Option<Vec<u8>>) -> Result<Value, JudgeError> {
    match bytes {
        None => Ok(json!({"rows": []})),
        Some(bytes) => {
            let data: Value =
                serde_json::from_slice(&bytes).map_err(|_| JudgeError::JudgeUnavailable)?;
            if !data["rows"].is_array() {
                return Err(JudgeError::JudgeUnavailable);
            }
            Ok(data)
        }
    }
}
pub fn load() -> Result<Value, JudgeError> {
    decode(state::get(KEY).map_err(|_| JudgeError::JudgeUnavailable)?)
}
fn state_error(error: StateError) -> JudgeError {
    match error {
        StateError::Conflict => JudgeError::JudgeUnavailable,
        StateError::Refused(Code::LimitStateSize | Code::LimitStateQuota) => JudgeError::OverBudget,
        StateError::Refused(_) => JudgeError::JudgeUnavailable,
    }
}
fn save(data: &Value) -> Result<(), JudgeError> {
    state::put(KEY, &serde_json::to_vec(data).expect("state JSON")).map_err(state_error)?;
    state::commit().map_err(state_error)
}
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn bearing(b: &Bearing) -> &'static str {
    match b {
        Bearing::For => "for",
        Bearing::Against => "against",
        Bearing::Context => "context",
    }
}
pub fn fingerprint(r: &Request) -> Value {
    json!({"claim": r.claim, "basis": r.basis.iter().map(|b| json!({"id":b.id,"text":b.text,"bearing":bearing(&b.bearing),"answered":b.answered_by_asker})).collect::<Vec<_>>(), "context":r.context})
}
pub fn valid(r: &Request) -> bool {
    let mut ids = Vec::new();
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
                && if ids.contains(&b.id.as_str()) {
                    false
                } else {
                    ids.push(b.id.as_str());
                    true
                }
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
    json!({"stance": stance_text(&v.stance), "score": v.score, "reasons": v.reasons.iter().map(|r| json!({"text":r.text,"basis-ids":r.basis_ids})).collect::<Vec<_>>()})
}
fn verdict_from_json(v: &Value) -> Verdict {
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
fn error_text(e: &JudgeError) -> &'static str {
    match e {
        JudgeError::OverBudget => "over-budget",
        JudgeError::BasisRefused => "basis-refused",
        JudgeError::JudgeUnavailable => "judge-unavailable",
    }
}
fn error_from_text(s: &str) -> JudgeError {
    match s {
        "over-budget" => JudgeError::OverBudget,
        "basis-refused" => JudgeError::BasisRefused,
        _ => JudgeError::JudgeUnavailable,
    }
}
fn existing(data: &Value, who: &str, id: &str) -> Option<usize> {
    data["rows"]
        .as_array()?
        .iter()
        .position(|row| row["caller"] == who && row["id"] == id)
}
fn over_budget(data: &Value, who: &str, now: u64) -> bool {
    let rows = data["rows"].as_array().expect("rows");
    let recent = rows
        .iter()
        .filter(|r| {
            r["caller"] == who
                && r["at"]
                    .as_u64()
                    .is_some_and(|at| at.saturating_add(RETENTION_MS) > now)
        })
        .collect::<Vec<_>>();
    recent.len() >= MAX_PER_DAY
        || recent.iter().filter(|r| r["outcome"].is_null()).count() >= MAX_OPEN
}
pub async fn judge<E: Engine>(request: Request) -> Result<Verdict, JudgeError> {
    if !valid(&request) {
        return Err(JudgeError::BasisRefused);
    }
    let who = caller::identity().map_err(|_| JudgeError::JudgeUnavailable)?;
    let mut data = load()?;
    let fp = fingerprint(&request);
    if let Some(i) = existing(&data, &who, &request.id) {
        let row = &data["rows"][i];
        if row["request"] != fp {
            return Err(JudgeError::BasisRefused);
        }
        return if let Some(outcome) = row.get("outcome") {
            if outcome["ok"].is_object() {
                Ok(verdict_from_json(&outcome["ok"]))
            } else {
                Err(error_from_text(outcome["err"].as_str().unwrap_or_default()))
            }
        } else {
            Err(JudgeError::JudgeUnavailable)
        };
    }
    let now = now_ms();
    if over_budget(&data, &who, now) {
        return Err(JudgeError::OverBudget);
    }
    data["rows"]
        .as_array_mut()
        .expect("rows")
        .push(json!({"caller":who,"id":request.id,"request":fp,"at":now}));
    save(&data)?; // Reserve durably before any spend or await.
    let outcome = E::judge(&request).await;
    // A different caller may commit the shared state key while Jev runs. A conflict drops
    // this transaction; reread the committed record and retry without sending to Jev again.
    for _ in 0..16 {
        let mut data = load()?;
        let Some(i) = existing(&data, &who, &request.id) else {
            return Err(JudgeError::JudgeUnavailable);
        };
        data["rows"][i]["outcome"] = match &outcome {
            Ok(v) => json!({"ok":verdict_json(v)}),
            Err(e) => json!({"err":error_text(e)}),
        };
        match save(&data) {
            Ok(()) => return outcome,
            Err(JudgeError::JudgeUnavailable) => continue,
            Err(error) => return Err(error),
        }
    }
    Err(JudgeError::JudgeUnavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn f_jdg_6_ac2_corrupt_state_fails_closed_before_spend() {
        // F-JDG-6: an unreadable record cannot be treated as a fresh key.
        assert!(decode(Some(b"not json".to_vec())).is_err());
        assert!(decode(Some(b"{}".to_vec())).is_err());
        assert!(decode(None).is_ok());
    }
    #[test]
    fn ac2_fingerprint_and_validation_bind_a_key_to_all_fields() {
        use crate::exports::mods::system_one::judge::BasisItem;
        let mut r = Request {
            id: "key".into(),
            claim: "Claim".into(),
            basis: vec![BasisItem {
                id: "a".into(),
                text: "Evidence".into(),
                bearing: Bearing::For,
                answered_by_asker: false,
            }],
            context: None,
        };
        assert!(valid(&r));
        let first = fingerprint(&r);
        r.basis[0].answered_by_asker = true;
        assert_ne!(fingerprint(&r), first);
        r.basis[0].id = "".into();
        assert!(!valid(&r));
    }
    #[test]
    fn ac3_budgets_are_per_caller_and_rolling_day() {
        // F-JDG-5: both budgets are per caller and the judged window rolls.
        let now = 10 * RETENTION_MS;
        let mut data = json!({"rows": (0..255).map(|_| json!({"caller":"a","at":now-1,"outcome":{"ok":{}}})).collect::<Vec<_>>()});
        assert!(!over_budget(&data, "a", now));
        data["rows"]
            .as_array_mut()
            .unwrap()
            .push(json!({"caller":"a","at":now-1}));
        assert!(over_budget(&data, "a", now));
        assert!(!over_budget(&data, "b", now));
        data["rows"] = json!(
            (0..32)
                .map(|_| json!({"caller":"a","at":now-1}))
                .collect::<Vec<_>>()
        );
        assert!(over_budget(&data, "a", now));
        assert!(!over_budget(&data, "a", now + RETENTION_MS));
    }
}
