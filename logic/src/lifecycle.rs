//! C8 charge-once lifecycle shared byte for byte by the real and scripted providers.
use crate::exports::mods::system_one::judge::{
    Bearing, JudgeError, Reason, Request, Stance, Verdict,
};
use crate::watane::host::refusal::Code;
use crate::watane::host::state::StateError;
use crate::watane::host::{caller, state};
use ed25519_compact::sha512::Hash;
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

const REGISTRY: &str = "judge-callers-v3";
pub const LAST_PROBLEM: &str = "last-problem";
const CALLER_CAP: usize = 4_030_000; // Below the host's 4 MiB value limit; no share is held across the await.
const ACTIVITY_CAP: usize = 128_000;
pub const DAY_MS: u64 = 86_400_000;
pub const RETENTION_MS: u64 = 30 * DAY_MS; // Outcome-less reservations.
const OUTCOME_RETENTION_MS: u64 = 2 * DAY_MS;
const MAX_OPEN: usize = 32;
const MAX_PER_DAY: usize = 256;

pub enum Attempt {
    Sent(Result<Verdict, JudgeError>),
    Unsent(JudgeError),
}
pub trait Engine {
    async fn judge(request: &Request) -> Attempt;
}

fn digest(bytes: &[u8]) -> String {
    Hash::hash(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn key(who: &str) -> String {
    format!("judge-caller-v3-{}", digest(who.as_bytes()))
}
fn request_key(id: &str) -> String {
    digest(id.as_bytes())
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
fn load_key(key: &str) -> Result<Value, JudgeError> {
    decode(state::get(key).map_err(|_| JudgeError::JudgeUnavailable)?)
}
fn state_error(error: StateError) -> JudgeError {
    match error {
        StateError::Conflict => JudgeError::JudgeUnavailable,
        StateError::Refused(Code::LimitStateSize | Code::LimitStateQuota) => JudgeError::OverBudget,
        StateError::Refused(_) => JudgeError::JudgeUnavailable,
    }
}
fn save(key: &str, data: &Value) -> Result<(), JudgeError> {
    let bytes = serde_json::to_vec(data).expect("state JSON");
    if bytes.len() > CALLER_CAP {
        return Err(JudgeError::OverBudget);
    }
    state::put(key, &bytes).map_err(state_error)?;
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
pub fn fields(r: &Request) -> Value {
    json!({"claim":r.claim,"basis":r.basis.iter().map(|b| json!({"id":b.id,"text":b.text,"bearing":bearing(&b.bearing),"answered":b.answered_by_asker})).collect::<Vec<_>>(),"context":r.context})
}
pub fn fingerprint(r: &Request) -> String {
    digest(&serde_json::to_vec(&fields(r)).expect("request JSON"))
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
    json!({"stance":stance_text(&v.stance),"score":v.score,"reasons":v.reasons.iter().map(|r| json!({"text":r.text,"basis-ids":r.basis_ids})).collect::<Vec<_>>()})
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
        JudgeError::NoAccount => "no-account",
        JudgeError::NoApp => "no-app",
        JudgeError::ConsentRefused => "consent-refused",
        JudgeError::Destination => "destination",
    }
}
fn error_from_text(s: &str) -> JudgeError {
    match s {
        "over-budget" => JudgeError::OverBudget,
        "basis-refused" => JudgeError::BasisRefused,
        "no-account" => JudgeError::NoAccount,
        "no-app" => JudgeError::NoApp,
        "consent-refused" => JudgeError::ConsentRefused,
        "destination" => JudgeError::Destination,
        _ => JudgeError::JudgeUnavailable,
    }
}
fn existing(data: &Value, id: &str) -> Option<usize> {
    data["rows"]
        .as_array()?
        .iter()
        .position(|row| row["key"] == id)
}
fn recorded(row: &Value) -> Result<Verdict, JudgeError> {
    if let Some(outcome) = row.get("outcome") {
        if outcome["ok"].is_object() {
            Ok(verdict_from_json(&outcome["ok"]))
        } else {
            Err(error_from_text(outcome["err"].as_str().unwrap_or_default()))
        }
    } else {
        Err(JudgeError::JudgeUnavailable)
    }
}
fn prune(data: &mut Value, now: u64) {
    data["rows"].as_array_mut().expect("rows").retain(|r| {
        if let Some(at) = r["result-at"].as_u64() {
            at.saturating_add(OUTCOME_RETENTION_MS) > now
        } else {
            r["at"]
                .as_u64()
                .is_some_and(|at| at.saturating_add(RETENTION_MS) > now)
        }
    });
}
fn over_budget(data: &Value, now: u64) -> bool {
    let rows = data["rows"].as_array().expect("rows");
    rows.iter()
        .filter(|r| {
            r["at"]
                .as_u64()
                .is_some_and(|at| at.saturating_add(DAY_MS) > now)
        })
        .count()
        >= MAX_PER_DAY
        || rows
            .iter()
            .filter(|r| {
                r["outcome"].is_null()
                    && r["at"]
                        .as_u64()
                        .is_some_and(|at| at.saturating_add(DAY_MS) > now)
            })
            .count()
            >= MAX_OPEN
}
fn charge_stored_row(row: &mut Value) {
    // Include the charge field itself and the row's separator in its actual footprint.
    let mut charge = serde_json::to_vec(row).expect("state JSON").len() + 1;
    loop {
        row["charge"] = json!(charge);
        let next = serde_json::to_vec(row).expect("state JSON").len() + 1;
        if next == charge {
            break;
        }
        charge = next;
    }
}
fn record_outcome(
    data: &mut Value,
    i: usize,
    outcome: &Result<Verdict, JudgeError>,
    result_at: u64,
) -> Result<(), JudgeError> {
    let reserved = serde_json::to_vec(data).expect("state JSON").len();
    data["rows"][i].as_object_mut().expect("row").remove("pad");
    data["rows"][i]["result-at"] = json!(result_at);
    data["rows"][i]["outcome"] = match outcome {
        Ok(v) => json!({"ok":verdict_json(v)}),
        Err(e) => json!({"err":error_text(e)}),
    };
    charge_stored_row(&mut data["rows"][i]);
    if serde_json::to_vec(data).expect("state JSON").len() > reserved {
        return Err(JudgeError::JudgeUnavailable);
    }
    Ok(())
}
fn reserve_bytes(request: &Request) -> usize {
    // Either Jev or the fake can cite each supplied basis item once. Serialize the
    // longest possible answer using the actual strings, including JSON escaping.
    let reasons = request
        .basis
        .iter()
        .map(|b| Reason {
            text: b.text.clone(),
            basis_ids: vec![b.id.clone()],
        })
        .collect();
    let worst = Verdict {
        stance: Stance::Supports,
        score: Some(1.0),
        reasons,
    };
    serde_json::to_vec(&verdict_json(&worst))
        .expect("verdict JSON")
        .len()
        + 512
}
fn extended_registry(read: Result<Option<Vec<u8>>, StateError>, who: &str) -> Option<Vec<u8>> {
    let mut callers = match read {
        Ok(Some(bytes)) => serde_json::from_slice::<Vec<String>>(&bytes).ok()?,
        Ok(None) => Vec::new(),
        Err(_) => return None,
    };
    if callers.iter().any(|c| c == who) {
        return None;
    }
    callers.push(who.to_owned());
    let bytes = serde_json::to_vec(&callers).ok()?;
    (bytes.len() < ACTIVITY_CAP).then_some(bytes)
}
fn register(who: &str) {
    // The page's aggregate is telemetry only. A full registry must not block a caller.
    if let Some(bytes) = extended_registry(state::get(REGISTRY), who)
        && state::put(REGISTRY, &bytes).is_ok()
    {
        let _ = state::commit();
    }
}
fn activity_summary(who: &str, data: &Value, now: u64) -> Value {
    let rows = data["rows"].as_array().expect("rows");
    let recent = rows
        .iter()
        .filter(|r| {
            r["at"]
                .as_u64()
                .is_some_and(|at| at.saturating_add(DAY_MS) > now)
        })
        .count();
    let open = rows
        .iter()
        .filter(|r| {
            r["outcome"].is_null()
                && r["at"]
                    .as_u64()
                    .is_some_and(|at| at.saturating_add(DAY_MS) > now)
        })
        .count();
    let last_at = rows
        .iter()
        .filter_map(|r| {
            r["at"]
                .as_u64()
                .filter(|at| at.saturating_add(DAY_MS) > now)
        })
        .max()
        .unwrap_or(0);
    json!({"caller":who,"recent":recent,"open":open,"last-at":last_at})
}
#[allow(dead_code)] // The real mod exports activity; the byte-identical fake does not.
pub fn activity_rows() -> Result<Value, JudgeError> {
    let callers = state::get(REGISTRY)
        .map_err(|_| JudgeError::JudgeUnavailable)?
        .filter(|b| b.len() < ACTIVITY_CAP)
        .and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok())
        .unwrap_or_default();
    let now = now_ms();
    let mut summaries = Vec::new();
    let mut size = 16usize;
    for who in callers {
        let Ok(data) = load_key(&key(&who)) else {
            continue;
        };
        let summary = activity_summary(&who, &data, now);
        let bytes = serde_json::to_vec(&summary).expect("activity JSON").len();
        if size.saturating_add(bytes) > ACTIVITY_CAP {
            break;
        }
        size += bytes;
        summaries.push(summary);
    }
    Ok(json!({"callers":summaries}))
}
fn should_record_share_full(read: Result<Option<Vec<u8>>, StateError>) -> bool {
    matches!(read, Ok(None)) || matches!(read, Ok(Some(bytes)) if bytes != b"share-full")
}
enum Reservation {
    Replay(Result<Verdict, JudgeError>),
    Fresh,
}
fn reserve(
    request: &Request,
    who: &str,
    state_key: &str,
    id: &str,
    fp: &str,
    now: u64,
) -> Result<Reservation, JudgeError> {
    let mut data = load_key(state_key)?;
    prune(&mut data, now);
    if let Some(i) = existing(&data, id) {
        let row = &data["rows"][i];
        if row["fingerprint"] != fp {
            return Err(JudgeError::BasisRefused);
        }
        return Ok(Reservation::Replay(recorded(row)));
    }
    if over_budget(&data, now) {
        return Err(JudgeError::OverBudget);
    }
    let charge = reserve_bytes(request) + 320;
    let used: usize = data["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| r["charge"].as_u64().unwrap_or(0) as usize)
        .sum();
    if used.saturating_add(charge) > CALLER_CAP {
        if should_record_share_full(state::get(LAST_PROBLEM))
            && state::put(LAST_PROBLEM, b"share-full").is_ok()
        {
            let _ = state::commit();
        }
        return Err(JudgeError::OverBudget);
    }
    data["rows"].as_array_mut().expect("rows").push(
        json!({"key":id,"fingerprint":fp,"at":now,"pad":" ".repeat(reserve_bytes(request)),"charge":charge}),
    );
    save(state_key, &data)?; // Reserve worst-case outcome room before any send.
    register(who);
    Ok(Reservation::Fresh)
}
pub async fn judge<E: Engine>(request: Request) -> Result<Verdict, JudgeError> {
    if !valid(&request) {
        return Err(JudgeError::BasisRefused);
    }
    let who = caller::identity().map_err(|_| JudgeError::JudgeUnavailable)?;
    let state_key = key(&who);
    let id = request_key(&request.id);
    let fp = fingerprint(&request);
    let now = now_ms();
    match reserve(&request, &who, &state_key, &id, &fp, now)? {
        Reservation::Replay(result) => return result,
        Reservation::Fresh => {}
    }
    let attempt = E::judge(&request).await;
    for _ in 0..16 {
        let mut data = load_key(&state_key)?;
        let Some(i) = existing(&data, &id) else {
            return Err(JudgeError::JudgeUnavailable);
        };
        match &attempt {
            Attempt::Unsent(_) => {
                data["rows"].as_array_mut().expect("rows").remove(i);
            }
            Attempt::Sent(outcome) => record_outcome(&mut data, i, outcome, now_ms())?,
        }
        match save(&state_key, &data) {
            Ok(()) => {
                return match attempt {
                    Attempt::Sent(outcome) => outcome,
                    Attempt::Unsent(e) => Err(e),
                };
            }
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
        assert!(!fingerprint(&r).contains("Evidence"));
        r.basis[0].id = "".into();
        assert!(!valid(&r));
    }
    #[test]
    fn f_jdg_2_retains_result_for_48_hours_after_outcome() {
        let at = 5 * DAY_MS;
        let mut data = json!({"rows":[{"result-at":at,"outcome":{"err":"judge-unavailable"}}]});
        prune(&mut data, at + 2 * DAY_MS - 1);
        assert_eq!(data["rows"].as_array().unwrap().len(), 1);
        prune(&mut data, at + 2 * DAY_MS);
        assert!(data["rows"].as_array().unwrap().is_empty());
        let mut d = json!({"rows":[{"at":at}]});
        prune(&mut d, at + RETENTION_MS - 1);
        assert_eq!(d["rows"].as_array().unwrap().len(), 1);
        prune(&mut d, at + RETENTION_MS);
        assert!(d["rows"].as_array().unwrap().is_empty());
    }
    #[test]
    fn f_see_1_activity_open_uses_the_same_24_hour_window() {
        let now = 5 * DAY_MS;
        let data = json!({"rows":[{"at":now-DAY_MS},{"at":now-DAY_MS+1}]});
        let summary = activity_summary("page", &data, now);
        assert_eq!(summary["recent"], 1);
        assert_eq!(summary["open"], 1);
        assert_eq!(summary["last-at"], now - DAY_MS + 1);
        let old = json!({"rows":[{"at":now-DAY_MS}]});
        assert_eq!(activity_summary("page", &old, now)["last-at"], 0);
    }
    #[test]
    fn f_see_1_s453_ac1_registry_read_error_preserves_registry() {
        assert!(extended_registry(Err(StateError::Conflict), "page").is_none());
        assert_eq!(
            extended_registry(Ok(None), "page"),
            Some(b"[\"page\"]".to_vec())
        );
        assert_eq!(
            extended_registry(Ok(Some(b"[\"page\"]".to_vec())), "page"),
            None
        );
        assert_eq!(
            extended_registry(Ok(Some(b"[\"page\"]".to_vec())), "agent:a"),
            Some(b"[\"page\",\"agent:a\"]".to_vec())
        );
    }
    #[test]
    fn f_jdg_2_s453_ac2_outcome_charges_its_stored_row() {
        let mut data = json!({"rows":[{"key":"k","at":1,"charge":999,"pad":" ".repeat(512)}]});
        let result = Ok(Verdict {
            stance: Stance::Unsettled,
            score: None,
            reasons: vec![],
        });
        record_outcome(&mut data, 0, &result, 2).unwrap();
        let row = &data["rows"][0];
        assert_eq!(
            row["charge"].as_u64().unwrap() as usize,
            serde_json::to_vec(row).unwrap().len() + 1
        );
    }
    #[test]
    fn f_see_1_s454_ac1_unchanged_share_full_notice_skips_write() {
        assert!(!should_record_share_full(Ok(Some(b"share-full".to_vec()))));
        assert!(should_record_share_full(Ok(Some(b"no-account".to_vec()))));
        assert!(should_record_share_full(Ok(None)));
        assert!(!should_record_share_full(Err(StateError::Conflict)));
    }
    #[test]
    fn f_jdg_5_callers_have_distinct_state_shares() {
        assert_ne!(key("page"), key("agent:one"));
        assert_eq!(key("page").len(), key("agent:one").len());
    }
    #[test]
    fn val_f_jdg_5_three_days_of_modest_requests_fit_the_share() {
        use crate::exports::mods::system_one::judge::BasisItem;
        let mut r = Request {
            id: "k".into(),
            claim: "c".repeat(200),
            basis: (0..8)
                .map(|i| BasisItem {
                    id: format!("b{i}"),
                    text: "t".repeat(500),
                    bearing: Bearing::For,
                    answered_by_asker: false,
                })
                .collect(),
            context: None,
        };
        let outcome = Ok(Verdict {
            stance: Stance::Supports,
            score: Some(0.75),
            reasons: r
                .basis
                .iter()
                .map(|b| Reason {
                    text: b.text.clone(),
                    basis_ids: vec![b.id.clone()],
                })
                .collect(),
        });
        let start = 100 * DAY_MS;
        let reserve = reserve_bytes(&r);
        let charge = reserve + 320;
        let mut template_data = json!({"rows":[{"key":request_key(&r.id),
            "fingerprint":fingerprint(&r),"at":start,"pad":" ".repeat(reserve),"charge":charge}]});
        record_outcome(&mut template_data, 0, &outcome, start).unwrap();
        let template = template_data["rows"][0].clone();
        let stored_charge = template["charge"].as_u64().unwrap() as usize;
        let mut data = json!({"rows": []});
        for day in 0..3 {
            let now = start + day * DAY_MS;
            prune(&mut data, now);
            assert_eq!(
                data["rows"].as_array().unwrap().len(),
                if day < 2 {
                    day as usize * MAX_PER_DAY
                } else {
                    MAX_PER_DAY
                },
                "completed rows must expire 48 hours after the outcome"
            );
            let mut used: usize = data["rows"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row["charge"].as_u64().unwrap() as usize)
                .sum();
            for k in 0..MAX_PER_DAY {
                r.id = format!("day-{day}-request-{k}");
                assert!(valid(&r));
                assert!(
                    !over_budget(&data, now),
                    "day {day}, request {k}: daily budget"
                );
                assert!(
                    used + charge <= CALLER_CAP,
                    "day {day}, request {k}: {used} + {charge} exceeds caller cap {CALLER_CAP}"
                );
                let mut row = template.clone();
                row["key"] = json!(request_key(&r.id));
                row["fingerprint"] = json!(fingerprint(&r));
                row["at"] = json!(now);
                row["result-at"] = json!(now);
                data["rows"].as_array_mut().unwrap().push(row);
                used += stored_charge;
            }
        }
    }
    #[test]
    fn ac3_reserve_has_a_synchronous_signature() {
        fn synchronous(request: &Request) -> Result<Reservation, JudgeError> {
            reserve(request, "page", "key", "id", "fp", 0)
        }
        let _ = synchronous as fn(&Request) -> _;
    }
    #[test]
    fn f_jdg_5_ac1_open_and_sent_limits_are_per_caller_and_rolling_day() {
        let now = 10 * DAY_MS;
        let mut data = json!({"rows":(0..255).map(|_| json!({"at":now-1,"outcome":{"ok":{}}})).collect::<Vec<_>>()});
        assert!(!over_budget(&data, now));
        data["rows"]
            .as_array_mut()
            .unwrap()
            .push(json!({"at":now-1,"outcome":{"ok":{}}}));
        // F-JDG-5: the 257th new judgment is over budget.
        assert!(over_budget(&data, now));
        data["rows"] = json!((0..31).map(|_| json!({"at":now-1})).collect::<Vec<_>>());
        assert!(!over_budget(&data, now));
        data["rows"]
            .as_array_mut()
            .unwrap()
            .push(json!({"at":now-1}));
        // F-JDG-5: the 33rd open judgment is over budget.
        assert!(over_budget(&data, now));
        assert!(!over_budget(&data, now + DAY_MS));
        data["rows"] = json!(
            (0..32)
                .map(|_| json!({"at":now-1,"outcome":{"ok":{}}}))
                .collect::<Vec<_>>()
        );
        assert!(!over_budget(&data, now + DAY_MS));
    }

    #[test]
    fn f_jdg_6_ac2_verdict_and_model_failure_survive_state_serialization() {
        use std::collections::HashMap;

        let who = "mod:caller-one";
        assert_ne!(key(who), key("mod:caller-two"));
        let id = request_key("request-one");
        assert_ne!(id, "request-one");
        let mut data = json!({"rows":[{"key":id,"at":1,"pad":" ".repeat(512),"charge":700}]});
        let verdict = Ok(Verdict {
            stance: Stance::Unsettled,
            score: None,
            reasons: vec![],
        });
        record_outcome(&mut data, 0, &verdict, 2).unwrap();
        let mut state = HashMap::new();
        state.insert(key(who), serde_json::to_vec(&data).unwrap());
        assert_eq!(
            decode(state.get(&key("mod:caller-two")).cloned()).unwrap()["rows"],
            json!([])
        );
        // F-JDG-6: reload the caller's committed bytes as a restarted instance does.
        let stored = decode(state.get(&key(who)).cloned()).unwrap();
        let row = &stored["rows"][existing(&stored, &id).unwrap()];
        assert_eq!(
            row["outcome"]["ok"],
            verdict_json(verdict.as_ref().unwrap())
        );
        assert_eq!(row["result-at"], 2);
        assert_eq!(
            verdict_json(&recorded(row).unwrap()),
            verdict_json(verdict.as_ref().unwrap())
        );

        let failure = Err(JudgeError::JudgeUnavailable);
        let mut data = json!({"rows":[{"key":id,"at":1,"pad":" ".repeat(512),"charge":700}]});
        record_outcome(&mut data, 0, &failure, 3).unwrap();
        state.insert(key(who), serde_json::to_vec(&data).unwrap());
        let stored = decode(state.get(&key(who)).cloned()).unwrap();
        let row = &stored["rows"][existing(&stored, &id).unwrap()];
        assert_eq!(row["outcome"]["err"], "judge-unavailable");
        assert_eq!(row["result-at"], 3);
        assert!(matches!(recorded(row), Err(JudgeError::JudgeUnavailable)));
    }
}
