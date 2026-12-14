# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S510 system-one upkeep: the fake cannot hide a gateway import, and the gateway is pinned to its publisher (#66, #61, #67)
Upkeep lane. Issues: #66 (guard: S509 r1 R-S509.1), #61 (core: S505 r2 adversary risks, decided below), then #67 (polish). Exempt from the size rule (upkeep; guards on TECHNICAL 4 "The key").
1. A fake whose `world.wit` reaches `mods:gateway/send` through an `include` fails `tests/preview_judge.py` `manifests()`; the exact fake passes (#66; the adversary's red test first). The check reads the resolved fake world, not its text.
2. `deps.json` names the publisher of `mods:gateway` (pkg TECHNICAL 4.3: `Provider { slug, publisher }`), so a gateway from another publisher is refused; a test shows a provider under another publisher key is refused, and the preview and gate still pass with the real gateway (#61 part 2). If pinning needs a gateway release or a lock the factory does not have, stop with `BLOCKED S510` and what is missing.
3. TECHNICAL 4 "The key" records that the binary guard compares import names, not instance types, because the host's component linker type-checks each import at instantiation (#61 part 1, deputy decision below).
4. Each item of #67 holds as its issue states it, or the PR says which it leaves and why (`Refs`).
- Touches: this repository only (`tests/`, `deps.json`, `design/TECHNICAL.md`, `factory/tasks/`; `fake/` only if a fixture needs it). Interfaces: `deps.json` gains a publisher (the provider interface is unchanged).
- Protects: guard (#66, #61), polish (#67).

## Done

- S475 (upkeep, S472 polish): done 2026-12-12 (system-one#53, ac738fce). A sent model failure left unrecorded fails recorded-failures.json at step 33 (F-JDG-6); limit.json names F-JDG-5; R-fake.1/.2 recorded. Fixes #51. Builder Codex, reviewer Claude; r1 0/4 approve (user-sim ACCEPTED). About 1 h in flight. Polish: #54.

## Deputy decisions
- 2026-12-14 (Deputy Rock) security: #61 part 1 (S505 r2 adversary): the binary import guard checks import names, not instance types; recorded as a TECHNICAL 4 line, not built. Test: (1) live data: no, a name bound to another type fails the host linker's type check at instantiation; (2) boundary: no, no attacker reaches the key, the gateway still adds it; (3) undo: no, one doc line. Undo: delete the line, build a type check. #61 part 2 (no publisher pin for mods:gateway) is built in S510, not accepted.
- 2026-12-14 (Deputy Rock) S509 R-S509.1 (fake no-gateway check textual) not accepted: cheap fix, #66. S510 sketched without own spec-check.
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
