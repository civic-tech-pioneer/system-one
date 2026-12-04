//! The Jev call (TECHNICAL 2): the request, the reading of its answer and the mapping to a C8
//! verdict. Pure functions; the host calls live in `lib.rs`.

use crate::exports::mods::system_one::judge::{Reason, Stance, Verdict};
use serde_json::{Map, Value, json};

/// Tried in order; the first that the host does not refuse `destination` is used (TECHNICAL 2).
pub const ORIGINS: [&str; 2] = ["https://api.typesafe.ai", "https://judge.test"];
/// The model alias Jev requires in every request; the answer may name another version.
const MODEL: &str = "jev-latest";
/// The most body bytes read from an answer; more is unreadable.
pub const MAX_BODY: usize = 65_536;
const SUPPORTS_AT: f64 = 0.65;
const OPPOSES_AT: f64 = 0.35;

fn item_key(k: usize) -> String {
    format!("item_{k}")
}

/// The `https-stream.start` request for a request's fields as kept on its row
/// (`{claim, basis: [{id, text, bearing, answered}], context}`).
pub fn request(origin: &str, fields: &Value) -> String {
    let basis: Vec<Value> = fields["basis"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|b| json!({"id": b["id"], "text": b["text"], "bearing": b["bearing"], "answered_by_asker": b["answered"]}))
        .collect();
    let mut questions = Map::new();
    questions.insert(
        "holds".into(),
        json!({"type": "noul", "instructions": "Given only the basis items of the state, is the claim true?"}),
    );
    for (i, b) in basis.iter().enumerate() {
        let id = b["id"].as_str().unwrap_or_default();
        questions.insert(
            item_key(i + 1),
            json!({"type": "noul", "instructions": format!("Taken alone, does basis item {} of the state (id {}) make the claim more likely to be true?", i + 1, json!(id))}),
        );
    }
    let mut state = json!({"kind": "claim", "claim": fields["claim"], "basis": basis});
    if let Some(context) = fields["context"].as_str() {
        state["context"] = json!(context);
    }
    let body = json!({"model": MODEL, "state": state, "questions": questions}).to_string();
    json!({
        "url": format!("{origin}/v1/systemone"),
        "method": "POST",
        "headers": {"content-type": "application/json"},
        "body": body,
        "account": "judge",
    })
    .to_string()
}

/// `holds` and each `item_<k>` (k from 1 to `items`) as the probability of yes, from a 200 answer;
/// `None` for any other status, a body that is not JSON, or a question missing or outside [0, 1].
pub fn read(status: u64, body: &[u8], items: usize) -> Option<(f64, Vec<f64>)> {
    if status != 200 || body.len() > MAX_BODY {
        return None;
    }
    let v: Value = serde_json::from_slice(body).ok()?;
    let answers = v.get("answers")?;
    let noul = |name: &str| {
        let p = answers.get(name)?.get("noul")?.as_f64()?;
        (0.0..=1.0).contains(&p).then_some(p)
    };
    let holds = noul("holds")?;
    let each = (1..=items)
        .map(|k| noul(&item_key(k)))
        .collect::<Option<Vec<_>>>()?;
    Some((holds, each))
}

/// The C8 verdict of TECHNICAL 2: the stance and score from `holds`, the reasons from the items
/// that Jev rates on the stance's side, each with its own text and id.
pub fn map(holds: f64, items: &[f64], basis: &[Value]) -> Verdict {
    let (stance, side): (Stance, fn(f64) -> bool) = if holds >= SUPPORTS_AT {
        (Stance::Supports, |p| p > 0.5)
    } else if holds <= OPPOSES_AT {
        (Stance::Opposes, |p| p < 0.5)
    } else {
        return Verdict {
            stance: Stance::Unsettled,
            score: None,
            reasons: Vec::new(),
        };
    };
    let reasons = basis
        .iter()
        .zip(items)
        .filter(|(_, p)| side(**p))
        .map(|(b, _)| Reason {
            text: b["text"].as_str().unwrap_or_default().to_owned(),
            basis_ids: vec![b["id"].as_str().unwrap_or_default().to_owned()],
        })
        .collect();
    Verdict {
        stance,
        score: Some(holds as f32),
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> Value {
        json!({"claim": "The library is open", "basis": [
            {"id": "a", "text": "Schedule says open", "bearing": "for", "answered": false},
            {"id": "b\"x", "text": "Door was shut", "bearing": "against", "answered": true}
        ], "context": null})
    }

    #[test]
    fn ac1_request_is_a_post_on_the_judge_account_with_only_the_content_type() {
        let r: Value = serde_json::from_str(&request("https://judge.test", &fields())).unwrap();
        assert_eq!(r["url"], "https://judge.test/v1/systemone");
        assert_eq!(r["method"], "POST");
        // F-KEY-1: the mod names the host's account; the host adds the key (TECHNICAL 2).
        assert_eq!(r["account"], "judge");
        // F-KEY-1: no authorization of its own: the key never reaches the mod.
        assert_eq!(r["headers"], json!({"content-type": "application/json"}));
        assert_eq!(r.as_object().unwrap().len(), 5);
        let b: Value = serde_json::from_str(r["body"].as_str().unwrap()).unwrap();
        assert_eq!(b["model"], "jev-latest");
        assert_eq!(
            b["state"],
            json!({"kind": "claim", "claim": "The library is open", "basis": [
                {"id": "a", "text": "Schedule says open", "bearing": "for", "answered_by_asker": false},
                {"id": "b\"x", "text": "Door was shut", "bearing": "against", "answered_by_asker": true}
            ]})
        );
        let q = b["questions"].as_object().unwrap();
        assert_eq!(q.keys().collect::<Vec<_>>(), ["holds", "item_1", "item_2"]);
        assert!(q.values().all(|q| q["type"] == "noul"));
        assert!(
            q["item_2"]["instructions"]
                .as_str()
                .unwrap()
                .contains(r#"basis item 2 of the state (id "b\"x")"#)
        );
    }

    #[test]
    fn ac1_context_is_sent_only_when_given_and_an_empty_basis_asks_only_holds() {
        let with = json!({"claim": "c", "basis": [], "context": "Monday"});
        let r: Value = serde_json::from_str(&request("https://api.typesafe.ai", &with)).unwrap();
        let b: Value = serde_json::from_str(r["body"].as_str().unwrap()).unwrap();
        assert_eq!(b["state"]["context"], "Monday");
        assert_eq!(b["questions"].as_object().unwrap().len(), 1);
        let r: Value = serde_json::from_str(&request("https://x", &fields())).unwrap();
        let b: Value = serde_json::from_str(r["body"].as_str().unwrap()).unwrap();
        assert!(b["state"].get("context").is_none());
    }

    fn answer(holds: &str, items: &[&str]) -> Vec<u8> {
        let mut answers = format!(r#""holds":{{"type":"noul","noul":{holds}}}"#);
        for (i, p) in items.iter().enumerate() {
            answers.push_str(&format!(
                r#","item_{}":{{"type":"noul","noul":{p}}}"#,
                i + 1
            ));
        }
        format!(r#"{{"model":"jev-1.14.0","answers":{{{answers}}},"usage":{{"input_tokens":1,"output_tokens":1}}}}"#).into_bytes()
    }

    #[test]
    fn ac2_read_takes_only_a_200_with_every_question_in_range() {
        assert_eq!(
            read(200, &answer("0.75", &["0.9", "0.1"]), 2),
            Some((0.75, vec![0.9, 0.1]))
        );
        assert_eq!(read(200, &answer("0", &[]), 0), Some((0.0, vec![])));
        assert!(read(200, &answer("1", &["0.5"]), 1).is_some());
        assert!(read(400, br#"{"detail":"bad"}"#, 0).is_none());
        assert!(read(500, &answer("0.5", &[]), 0).is_none());
        assert!(
            read(200, &answer("0.5", &["0.9"]), 2).is_none(),
            "item_2 missing"
        );
        assert!(read(200, &answer("1.01", &[]), 0).is_none());
        assert!(read(200, &answer("-0.1", &[]), 0).is_none());
        assert!(read(200, &answer("\"0.5\"", &[]), 0).is_none());
        assert!(read(200, &answer("null", &[]), 0).is_none());
        assert!(read(200, b"{}", 0).is_none());
        assert!(read(200, b"not json", 0).is_none());
        assert!(read(200, b"", 0).is_none());
        let mut big = answer("0.5", &[]);
        big.resize(MAX_BODY + 1, b' ');
        assert!(read(200, &big, 0).is_none());
    }

    #[test]
    fn ac2_map_uses_the_bounds_and_cites_the_items_on_the_stance_side() {
        let basis = fields()["basis"].as_array().unwrap().clone();
        let ids = |v: &Verdict| -> Vec<String> {
            v.reasons.iter().flat_map(|r| r.basis_ids.clone()).collect()
        };
        let v = map(0.65, &[0.9, 0.1], &basis);
        assert_eq!(
            (v.stance, v.score, ids(&v)),
            (Stance::Supports, Some(0.65), vec!["a".to_string()])
        );
        assert_eq!(v.reasons[0].text, "Schedule says open");
        let v = map(0.35, &[0.9, 0.1], &basis);
        assert_eq!(
            (v.stance, v.score, ids(&v)),
            (Stance::Opposes, Some(0.35), vec!["b\"x".to_string()])
        );
        let v = map(0.64, &[0.9, 0.1], &basis);
        assert_eq!(
            (v.stance, v.score, v.reasons.len()),
            (Stance::Unsettled, None, 0)
        );
        let v = map(0.36, &[0.9, 0.1], &basis);
        assert_eq!(v.stance, Stance::Unsettled);
        let v = map(0.9, &[0.5, 0.5], &basis);
        assert_eq!((v.stance, v.reasons.len()), (Stance::Supports, 0));
    }
}
