wit_bindgen::generate!({ path: "../wit", world: "judge-consumer", generate_all });
use exports::mods::judge_consumer::probe::Guest;
use exports::watane::host::timer_sink::Guest as TimerGuest;
use mods::system_one::judge::{self, BasisItem, Bearing, Request};
use watane::host::{manage, state, timers};
struct Consumer;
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
            claim: "The library is open".into(),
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
                state::put("result", format!("{:?}", verdict.stance).as_bytes())
            }
            Err(_) => state::put("result", b"refused"),
        }
    }
}
export!(Consumer);
