# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S279: system-one upkeep (judge = true on watane v0.1.3, judge and guard tests, poll after an edit)

Sketched 2026-12-02 by Deputy Scissors. Upkeep lane: exempt from the size rule. Issues, guards first: #11 (core; closes collective-stack P13 outcome 1), #10, #4, #5. Left out: #7 (kit accent: waits for the Drift look the kit is getting in attitudes S262), #6 (accepted risk R3.1).
Outcomes (each issue's check):
1. #11: `mod.toml` declares `judge = true`; every watane pin in CI is v0.1.3; `watane-dev doctor` and `watane-dev test` accept the mod (CI log shows it).
2. #10: the preview_judge test asserts the scripted judge received the host's fixture key and no mod-supplied Authorization header.
3. #4: a test pins the firing-origin guard (`logic/src/lib.rs:203`): a call from another origin is refused, and the test fails when the guard is removed.
4. #5: after an unsent edit, Poll shows no verdict of the old request under the new claim text (empty or marked stale); a test pins it.
Touches: `mod.toml`, `.github/workflows/`, `logic/`, `tests/`, the playground's poll view in `ui-src/` only as far as #5 needs. Interfaces: none changed (the judge WIT stays `mods:system-one/judge@0.1.0`).
Constraints: no real Jev key needed (the scripted judge); the PR body lists `Fixes #11`, `#10`, `#4`, `#5`.

## Sketched

## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

## Waiting on the human

- Ahead (needed by S268 acceptance on real Jev, ~after S268 merges, non-blocking): a Jev key and origin entered on the Mac, so the deputy can run the playground and one deliberation round on real Jev. Recommendation: enter it in the app when S268 is merged; nothing waits on it.

## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
