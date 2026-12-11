# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched
### S453 system-one upkeep: S355 leftovers (#42) (upkeep lane)
Sketched 2026-12-11 15:15 UTC by Deputy Rock. Upkeep slice, exempt from the size rule. Builder Claude (S355 was Codex), reviewer Codex. Issue: #42.
1. The page stops saying "No judge key yet" once a call with the key succeeds (P2.6); the user-sim red test `regress_S355_stale_no_account` goes green.
2. `register` keeps the registry when `state::get` errs (matches `Ok(None)` only) (P3.5); a refused caller with a full share sees on the activity page why it was refused (P3.6).
3. Rule 1 (`charge_stored_row`) has a test that fails without it, in both copies (P4.1); the reserve test is named for what it checks (P4.2); `state_full.json` steps carry `returns` (P3.3); `activity_of` loses its unused `now` (P3.4); "Last asked" agrees with "Last 24 hours" (r4).
4. `design/TECHNICAL.md` 4 records R4.1 beside R3.3 and R4.2 beside R2.1. The fake suite time (13.8 s after S355) does not grow, and `limit.json`'s cost is explained or cut. Fixes #42 (or `Refs` with what is left).
- Touches: `logic/`, `fake/logic/` (byte-identical `lifecycle.rs`), `fake/tests/`, `ui-src/` and `ui/` (rebuilt), `tests/`, `design/TECHNICAL.md` 4. Interfaces: none change (`mods:system-one/judge` stays as S355 merged it).
- Security boundary (design/TECHNICAL.md 4): items 2 and 4 touch its files; the adversary runs if the diff reaches the budget or key code.

## Done

## Deputy decisions

- 2026-12-11 (Deputy Scissors, S355 r3 cut, ruling 7622886975): F-JDG-2 retention is 48 hours, and a completed row counts at its stored size against the caller's share (replaces the 30-day retention ruled in r1). The budgets 32 open / 256 judged per 24 h stay (TECHNICAL Q2). Undo: cheap, one constant.

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

- 2026-12-08 (the human, relayed by the sync session): **hold: watane async redesign** (lifted for M1 on 2026-12-11: watane A4 and A5 done, v0.1.5-rc.5) ("It's async design first, then safety can come after."). Until watane's design document lands, sketch no slice that adds to or depends on watane host streams (host TECHNICAL 19.2), the call limits (6.2, 6.3), host durable requests (19.6) or system-one's start/poll/expiry. The judge moves from start/poll/24-hour expiry to a future: sketch no slice on start/poll/expiry until the design lands.
- 2026-12-05 12:10 UTC (Deputy Rock): real-Jev probe part 2 PASS on the human's app: deliberation opened "Should our town keep the public library open on Sundays?" (two positions), governed with judge jev and no roles; two raised claims were judged by Jev (claims 19% and 14%, edges 85% and 88%), labelled "judge (Jev) for you" / "Jev judged for a participant", basis assessment, and the answer moved (Yes 20% to 23.1%). Part 1 (System One playground) passed earlier. Ledger: watane-mods#30. Seen: the Claim field keeps its text after Raise claim.

- **2026-12-04 ~17:45 CET, the human (relayed by the sync session): the real-Jev check is a standing go.** "Yes, and before you ask again. Next time it's go too." Never ask again. watane 0.1.3 and watane-dev 0.1.3 (with the judge mark) have been in `~/.cargo/bin` since 2026-12-02. The deputy starts the app on `~/.watane`, runs `watane-dev install --home ~/.watane --dir watane-mods/system-one`, and tells the human that the Judge key section is ready (origin https://api.typesafe.ai). The human pastes the key. Agents never type or read it. Then one deliberation round runs on real Jev (ST4, ST6).
## Waiting on the human


## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
- S355: fake suite 6.2 s -> 13.8 s (+120%, over the 20% guide; `limit.json` 6.3 -> 11.0 s, cause not isolated). Upkeep #42.
