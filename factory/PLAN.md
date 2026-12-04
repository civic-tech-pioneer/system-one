# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S338 system-one upkeep: F-KEY-1 pinned, a verdict shown as advice in the asking mod's own voice (upkeep lane)
Sketched 2026-12-04 07:20 UTC by Deputy Scissors. Upkeep slice (exempt from the size rule): the trace's two open ids. Builder Claude (rule 3: S335 and S337 are Codex), reviewer Codex. Issues: #25 (core), #26 (requirement).
1. #25: a test names F-KEY-1 beside the assertion that checks it: the key and origin are entered on the manager page, can be replaced and removed, are never shown again and never reach a mod. If part has no behaviour behind it, the PR body lists it and says `Refs #25`; else `Fixes #25`.
2. #26: a consumer of the judge interface (the fixture consumer the contract tests use, or the scripted fake's example) shows a verdict as advice in its own agent voice, and the interface offers no path where a verdict approves anything; a test names F-JDG-4. The interface's docs say so for makers. F-JDG-4. Fixes #26.
- Touches: tests, the consumer fixture, docs; ui-src/ only if the manager page needs a test hook. Interfaces: none change (the WIT stays as on main).
- Security boundary (design/TECHNICAL.md 4, the key): F-KEY-1 touches it; the adversary runs if the diff reaches the key's files.

## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

## Waiting on the human

- Ahead (needed by S268 acceptance on real Jev, ~after S268 merges, non-blocking): a Jev key and origin entered on the Mac, so the deputy can run the playground and one deliberation round on real Jev. Recommendation: enter it in the app when S268 is merged; nothing waits on it.

## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
