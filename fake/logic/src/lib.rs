//! The scripted C8 judge, "System One (scripted)" (TECHNICAL 1, 2). No network access or model key.
wit_bindgen::generate!({ path: "../wit", world: "system-one", generate_all });

mod lifecycle;

use crate::lifecycle::{Attempt, Engine};
use crate::watane::host::state;
use exports::mods::system_one::judge::{Guest, JudgeError, Reason, Request, Stance, Verdict};
use serde_json::Value;

struct Mod;
struct Scripted;
impl Engine for Scripted {
    async fn judge(request: &Request) -> Attempt {
        if request.claim == "[[no-account-once]]" {
            let flag = format!("fake-no-account-{}", request.id);
            if state::get(&flag).ok().flatten().is_none() {
                let _ = state::put(&flag, b"1");
                let _ = state::commit();
                return Attempt::Unsent(JudgeError::NoAccount);
            }
        }
        if request.claim == "[[judge-unavailable-once]]" {
            let flag = format!("fake-sent-failure-{}", request.id);
            if state::get(&flag).ok().flatten().is_none() {
                let _ = state::put(&flag, b"1");
                let _ = state::commit();
                return Attempt::Sent(Err(JudgeError::JudgeUnavailable));
            }
        }
        Attempt::Sent(match request.claim.as_str() {
            "[[basis-refused]]" => Err(JudgeError::BasisRefused),
            "[[judge-unavailable]]" => Err(JudgeError::JudgeUnavailable),
            _ => Ok(scripted(&lifecycle::fields(request))),
        })
    }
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
    async fn judge(request: Request) -> Result<Verdict, JudgeError> {
        lifecycle::judge::<Scripted>(request).await
    }
}
export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn ac1_script_scores_and_citations() {
        let r = json!({"claim":"Any claim","basis":[{"id":"a","text":"Source says yes","bearing":"for","answered":false}]});
        let verdict = scripted(&r);
        assert_eq!(verdict.score, Some(0.75));
        assert_eq!(verdict.reasons[0].basis_ids, vec!["a"]);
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
}
