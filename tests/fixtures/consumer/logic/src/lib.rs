wit_bindgen::generate!({ path: "../wit", world: "judge-consumer", generate_all });
use exports::mods::judge_consumer::probe::Guest;
use exports::watane::host::timer_sink::Guest as TimerGuest;
use mods::system_one::judge::{self, BasisItem, Bearing, Request, Stance, Verdict};
use watane::host::{manage, state, timers};
struct Consumer;
const CLAIM: &str = "The library is open";

/// The verdict as this mod's own advice (F-JDG-4, TECHNICAL 1): what its judge thinks, in its
/// own voice, never a decision. The consumer acts on nothing a verdict says.
fn advice(claim: &str, verdict: &Verdict) -> String {
    let because: Vec<&str> = verdict.reasons.iter().map(|r| r.text.as_str()).collect();
    let score = verdict
        .score
        .map(|s| format!(" ({s:.2})"))
        .unwrap_or_default();
    let because = if because.is_empty() {
        String::new()
    } else {
        format!(", because: {}", because.join("; "))
    };
    let thinks = match verdict.stance {
        Stance::Supports => format!("My judge thinks \"{claim}\" holds{score}{because}."),
        Stance::Opposes => format!("My judge thinks \"{claim}\" does not hold{score}{because}."),
        Stance::Unsettled => format!("My judge cannot settle \"{claim}\" on this basis."),
    };
    format!("{thinks} That is advice; I approve nothing on it.")
}
impl Guest for Consumer {
    fn withdraw() -> bool {
        manage::withdraw(
            "judge-consumer",
            &manage::Grant::Call(manage::Provided {
                interface: "mods:system-one/judge@0.1.0".into(),
                provider: "local/system-one".into(),
            }),
        )
        .is_ok()
    }
    fn start(id: String) -> bool {
        let request = Request {
            id: id.clone(),
            claim: CLAIM.into(),
            basis: vec![BasisItem {
                id: "schedule".into(),
                text: "Schedule says open".into(),
                bearing: Bearing::For,
                answered_by_asker: false,
            }],
            context: None,
        };
        if judge::start(&request).is_err() {
            return false;
        }
        state::put("request", id.as_bytes());
        timers::after("read-judge", 1).is_ok()
    }
    fn read_result() -> String {
        state::get("result")
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default()
    }
}
impl TimerGuest for Consumer {
    fn fired(id: String) {
        if id != "read-judge" {
            return;
        }
        let Some(request) = state::get("request").and_then(|b| String::from_utf8(b).ok()) else {
            return;
        };
        match judge::poll(&request) {
            Ok(judge::PollState::Pending) => {
                let _ = timers::after("read-judge", 1);
            }
            Ok(judge::PollState::Ready(verdict)) => {
                state::put("result", advice(CLAIM, &verdict).as_bytes())
            }
            Err(_) => state::put("result", b"refused"),
        }
    }
}
export!(Consumer);

#[cfg(test)]
mod tests {
    use super::*;
    use mods::system_one::judge::Reason;

    fn verdict(stance: Stance, score: Option<f32>, reasons: &[&str]) -> Verdict {
        Verdict {
            stance,
            score,
            reasons: reasons
                .iter()
                .map(|t| Reason {
                    text: t.to_string(),
                    basis_ids: vec!["schedule".into()],
                })
                .collect(),
        }
    }

    #[test]
    fn f_jdg_4_a_verdict_is_shown_as_advice_in_the_consumers_own_voice() {
        // F-JDG-4: each stance reads as what "my judge" thinks, and approves nothing.
        assert_eq!(
            advice(
                CLAIM,
                &verdict(Stance::Supports, Some(0.75), &["Schedule says open"])
            ),
            "My judge thinks \"The library is open\" holds (0.75), because: Schedule says open. \
             That is advice; I approve nothing on it."
        );
        assert_eq!(
            advice(
                "The bridge is safe",
                &verdict(Stance::Opposes, Some(0.2), &["Damage", "Closed"])
            ),
            "My judge thinks \"The bridge is safe\" does not hold (0.20), because: Damage; Closed. \
             That is advice; I approve nothing on it."
        );
        assert_eq!(
            advice(CLAIM, &verdict(Stance::Unsettled, None, &[])),
            "My judge cannot settle \"The library is open\" on this basis. \
             That is advice; I approve nothing on it."
        );
    }
}
