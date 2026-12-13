# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S505 system-one upkeep: S492 and S475 polish (#58, #54)
Sketched 2026-12-13 by Deputy Scissors. Upkeep lane (size rule exempt): system-one has no slice in flight; its main line waits on the human's rc.9 Mac test. Builder Codex, reviewer Claude.
1. The preview's import guard checks the built component's imports (`wasm-tools component wit logic.wasm`) against an allow-list, so an `include`, a named or multi-line import, or a raw `wasm_import_module` extern fails it (#58, core for the guard).
2. `error_cases` runs in one preview with distinct ids instead of five, and AGENTS.md states the gate time; `tests/destination.json` no longer duplicates `full.json` (#58).
3. TECHNICAL 2 names both once-flags in R-fake.1, gives R-fake.2 its reason, keeps the known-limits paragraph at the end of section 2, and the runner says why step 33 matters (#54; polish).
- Touches: `tests/`, `fake/tests/`, `AGENTS.md`, `design/TECHNICAL.md` 2. Interfaces: none.
- Constraints: each issue's text is its check; PR body `Fixes #58 #54` (Refs for any left in part).

### Initiative part: collective-stack / P26: built (S492), the ST7b demo (outcome 5): v0.1.5-rc.9 is out (2026-12-13); the demo runs with the human's rc.9 Mac test (watane PLAN, Waiting on the human: key paste and grant approval)

## Done

- S475 (upkeep, S472 polish): done 2026-12-12 (system-one#53, ac738fce). A sent model failure left unrecorded fails recorded-failures.json at step 33 (F-JDG-6); limit.json names F-JDG-5; R-fake.1/.2 recorded. Fixes #51. Builder Codex, reviewer Claude; r1 0/4 approve (user-sim ACCEPTED). About 1 h in flight. Polish: #54.

## Deputy decisions
- 2026-12-13 Paper: S492 kept the builder's VISION lines beyond the approved Q2 sentence (participant enters the key in a vault; the page no longer holds the key section; "Never a host change" without accounts) as consequences of Q2; reported for the human's veto. Accepted R1.a (a host refusal of the gateway import leaves the reservation open), R1.b (unsent/sent split trusts the real gateway), R3.a (std WASI imports, same as R1.5).
- 2026-12-12 Paper: S472 merged on r1 approve 0/3; accepted R-fake.1 (fake once-flag keyed by raw request id across callers, test-only) and R-fake.2 (fake flags never expire, same kind as R2.1); both to TECHNICAL 2 with #51.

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
- S355: fake suite 6.2 s -> 13.8 s (+120%); cause: the full-share load and save on each call (~430 ms at 3 MB), not `limit.json` (S453 measured). #42.
- S453: `preview-judge` 7m50 -> 11m (full-share preview check, ruled). Fake suite unchanged.
