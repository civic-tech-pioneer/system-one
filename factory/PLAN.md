# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched
### Initiative part: async-first / M1 (ready 2026-12-11)
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/async-first.md (commit ce3917b). Builds on: A4, A5. Status: ready 2026-12-11 (watane A4 ed5538d2, A5 09b99536 done).
Part, verbatim: "M1: the judge on 0.2.0 answering D-AF3a: one awaited call, a charge-once record per caller and request key in the mod's own state, its per-caller budgets kept, Jev reached through the host's account until ST7b; C8's contract tests and scripted fake updated first"
Story AF3, verbatim: "Bo opens a question in deliberation, closes the page and quits watane mid-round; when he opens watane again the round goes on from its last finished step, and the judge's answer arrives without any polling". Demo: "deliberation's page on a real install, the app quit and reopened between steps (ST6's demo)".
Contract C-host2 (provider watane), verbatim: "`watane:host@0.2.0`, S434 section 1.3: host streams, `stream-sink`, `stream-producer` and `https-stream` removed; `wasi:http@0.3` to the exact hosts of a mod's grants and account-bound HTTPS for an account the host holds; sessions and toolsets as host resources with today's owner checks; `state.commit`; `timers` kept, `timer-sink.fired` async; collect and subscription functions stay sync. The memory limit only". Contract tests: "watane-dev's Harness fakes and contract tests for async functions (A5); A1's record for the concurrency, cancellation and grant-check facts of D-AF1 and D-AF4".
Contract C8-async (provider system-one), verbatim: "C8 (collective-stack) as one awaited call: a claim, its basis and a request key the caller chooses and keeps across restarts in; C8's verdict, score in [0, 1] and reasons out, or a typed error; no start, poll or timer for the caller; the same caller and key again returns the recorded result without spending budget; a call grant shown at install, withdrawable. Its form is system-one's to design in M1". Contract tests: "owned by system-one: C8's contract tests and scripted fake, updated before the mod; deliberation builds on them, not on a copy".
Hold (ledger Decisions): "**the hold** binds every mod part of this initiative. Until its own migration part starts, a project builds no new work on host streams, `https-stream`, host durable requests, or timers used to poll for an answer. Work in flight may finish; timers for other uses stay. Reason: under the clean break the human accepted (C1, watane#528), each such use is rewritten in that project's part; this carries watane's own hold (watane PLAN, 2026-12-08) to the mods. No consult found work in flight that it stops." M1 is this project's migration part and has started with this sketch.

### S355 system-one: the judge as one awaited call on watane 0.2.0 (async-first M1)
Sketched 2026-12-11 by Deputy Paper. Main line. Builder Codex, reviewer Claude. Initiative part: async-first / M1.
1. A granted mod asks the judge about a claim and its basis with a request key it chose, and the verdict, score and reasons come back as the result of that one call: no id to keep, no poll, no timer (F-JDG-1, F-JDG-4).
2. The same mod asks again with the same key, also after a restart of watane, and gets the same recorded result with no further spend of the participant's key; a different claim under that key is refused (F-JDG-2).
3. A refusal names its cause: no grant, over a caller's budget (32 open, 256 judged in 24 hours as kept now), a model failure; the host's own refusal passes through unchanged (F-JDG-3).
4. Alice installs a consumer: the consent names the judge call, and withdrawing it stops the caller's next call at once; the playground still runs a query against the scripted judge in a preview and the activity page lists requests without content (F-GRANT-1, F-TRY-1, F-SEE-1, F-MAKE-1).
- Touches: `wit/` and `fake/wit/` (judge and host copies), `logic/`, `fake/logic/` (byte-identical `lifecycle.rs`, AGENTS.md rule), `ui/`, `tests/`, `design/TECHNICAL.md` 1 and 2.
- Interfaces: changes `mods:system-one/judge` to C8-async (form designed here; start, poll, cancel go). Contract tests and the scripted fake are updated first, in the first task; deliberation M4 builds on them. Contract tests: C8's contract files (`watane-dev test --json`, `--dir fake`), then A5's async contract tests.
- Constraints: built on `watane:host@0.2.0` as merged (S448, S449); Jev through the host's account `judge` until ST7b; no start/poll/expiry, host timers or stream-sink; the charge-once record lives in the mod's own state; real Jev not used in cloud tests (watane's scripted judge only); leaves the round's durability to A6 and M4.
- First task (spec to the agreed part): bring `design/FUNCTIONAL.md` and `design/TECHNICAL.md` to M1 and C8-async before code: F-JDG-1's request id, later read and own timer become one awaited call; add ids for the per-caller budgets and the charge-once record. The budgets stay as they are now (32 open, 256 judged in 24 hours) until the human answers whether the 24-hour window stays (asked 2026-12-11; undoable). Move every CI pin of watane (`factory-ci.yml`, `preview-judge.yml`) to `v0.1.5-rc.5` (it carries A4 and A5).
- Size: medium (about 1,500 lines with tests).




## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

- 2026-12-08 (the human, relayed by the sync session): **hold: watane async redesign** (lifted for M1 on 2026-12-11: watane A4 and A5 done, v0.1.5-rc.5) ("It's async design first, then safety can come after."). Until watane's design document lands, sketch no slice that adds to or depends on watane host streams (host TECHNICAL 19.2), the call limits (6.2, 6.3), host durable requests (19.6) or system-one's start/poll/expiry. The judge moves from start/poll/24-hour expiry to a future: sketch no slice on start/poll/expiry until the design lands.
- 2026-12-05 12:10 UTC (Deputy Rock): real-Jev probe part 2 PASS on the human's app: deliberation opened "Should our town keep the public library open on Sundays?" (two positions), governed with judge jev and no roles; two raised claims were judged by Jev (claims 19% and 14%, edges 85% and 88%), labelled "judge (Jev) for you" / "Jev judged for a participant", basis assessment, and the answer moved (Yes 20% to 23.1%). Part 1 (System One playground) passed earlier. Ledger: watane-mods#30. Seen: the Claim field keeps its text after Raise claim.

- **2026-12-04 ~17:45 CET, the human (relayed by the sync session): the real-Jev check is a standing go.** "Yes, and before you ask again. Next time it's go too." Never ask again. watane 0.1.3 and watane-dev 0.1.3 (with the judge mark) have been in `~/.cargo/bin` since 2026-12-02. The deputy starts the app on `~/.watane`, runs `watane-dev install --home ~/.watane --dir watane-mods/system-one`, and tells the human that the Judge key section is ready (origin https://api.typesafe.ai). The human pastes the key. Agents never type or read it. Then one deliberation round runs on real Jev (ST4, ST6).
## Waiting on the human


## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
