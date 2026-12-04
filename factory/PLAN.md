# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched


### S354 system-one upkeep: the live consumer checks the whole advice sentence (#29) (upkeep lane)
Sketched 2026-12-04 13:20 UTC by Deputy Rock. Builder Codex (rule 3: S353 Claude), reviewer Claude. Upkeep lane; exempt from the size rule.
1. #29: `tests/live_consumer.py` asserts the complete expected advice sentence of the real-mod journey, so a missing or wrong score or cited reason fails (a mutant shows it red first). Fixes #29.
- Touches: `tests/live_consumer.py` only. No behaviour or interface change. No page change: no deputy compare.

## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

## Waiting on the human

- Ahead (needed by S268 acceptance on real Jev, ~after S268 merges, non-blocking): a Jev key and origin entered on the Mac, so the deputy can run the playground and one deliberation round on real Jev. Recommendation: enter it in the app when S268 is merged; nothing waits on it.

## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
