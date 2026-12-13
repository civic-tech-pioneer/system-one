# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### Initiative part: collective-stack / P26 (the Jev mod through the gateway, ST7b)
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md (commit d1d1434). Copied 2026-12-13 by Deputy Rock. Story ST7b: Alice's judge reaches Jev through her gateway; the Jev mod never reads `jev.key`. Builds on P25 (gateway, merged gateway#6 7bed375, `mods:gateway@0.1.0`) and P24b (watane, in v0.1.5-rc.8). Line, verbatim:
| ST7b | system-one | P26: the Jev mod sends its Jev requests through `secrets:gateway` `send` (C12) under a call grant and a request scope naming `api.jev.ai`, never reading the key and setting no `Authorization` of its own; each C12 error mapped to a refusal cause of C8, so C8 is unchanged for deliberation, triage and rating; the scripted judge keeps previews working; the ST7b demo: the triage top or deliberation on real Jev through the gateway on a real install | owns "the one mod that reaches the participant's System One models (Jev first) ..." (wording change proposed, Open questions) | P25, P24b | no | agreed 2026-12-12; vision wording approved by the human 2026-12-12 (applied with the slice through spec-change); waits on P25, P24b | |
Contracts, verbatim:
| C8 | system-one (P13) | deliberation (P6); later the checked claude-code provider | The judge capability. `start(claim, basis, optional context) -> request id`, `poll(request id)`, `cancel(request id)`; every call returns within its budget; a retry of `start` with the same request id judges once. The basis is plain text: the claim to judge (one sentence); a short list of items bearing on it, each with a stable id, its text and `for`, `against` or `context`; optionally crux answers already given, as items marked "answered by the asker". The verdict is a record the Jev mod keeps until read: `supports`, `opposes` or `unsettled`; a score in [0, 1] for "how likely the claim is true given only this basis" (0.5: the basis does not settle it; may be absent with `unsettled`); reasons as short texts, each citing the basis item ids it rests on. The Jev mod's own refusals each name their cause (over budget, unknown request id, basis refused, judge unavailable, cancelled); the host's refusal of an ungranted, withdrawn or absent call is watane's, passed through as its own case, never wrapped. A verdict is content: no consumer lets it approve a grant, an install or a consent. Reached only with watane's `Call { interface, provider }` grant (pkg 4.5). | owned by system-one: C8 contract tests and the scripted fake that passes them, before P13; P13 passes them too | agreed |
| C12 | gateway | system-one (P26) | `secrets:gateway` `send` on `watane:host@0.2.0`: one awaited call taking a `wasi:http` request to a host the caller's approved request scope names; the gateway adds the route's credential from the vault at each use and forwards the response; errors not-in-scope, missing-credential, vault-unavailable, bad-request, upstream-failure; a consumer's own `Authorization`, `Cookie`, `Proxy-*` refused, `set-cookie` dropped; no credential ever in an error. The scope line at install names hosts, one per line (`api.jev.ai`) | gateway-owned contract tests and a scripted fake; system-one's mapping of each error to a C8 refusal tested against the fake | agreed 2026-12-12 (gateway ACCEPT with WIDEN upstream-failure, system-one ACCEPT) |

### S492 system-one: the Jev mod sends through the gateway (collective-stack P26, C12, C8)
Sketched 2026-12-13 by Deputy Rock. Main line: ST7b's last build part. Builder Codex, reviewer Claude. The adversary runs (the mod stops holding any credential path; spec 6).
1. The Jev mod sends each Jev request through `secrets:gateway` `send` under a call grant and a request scope naming `api.jev.ai` (one host per line in `mod.toml`), setting no `Authorization`, `Cookie` or `Proxy-*` of its own and never reading `jev.key`; the install consent shows `api.jev.ai`.
2. Each C12 error (not-in-scope, missing-credential, vault-unavailable, bad-request, upstream-failure) maps to a C8 refusal cause, tested against the gateway's scripted fake; C8 is unchanged for deliberation, triage and rating (their contract tests pass as they are).
3. The scripted judge still serves previews with no gateway and no key.
4. The vision sentence the human approved on 2026-12-12 (ST7b-Q2: "never a key in this mod: the gateway adds it"; consumes C12 instead of the host account `judge`) is applied through spec-change, with FUNCTIONAL and TECHNICAL following.
5. The ST7b demo: the triage top or deliberation on real Jev through the gateway on a real install. Needs a watane release carrying S491 (watane#723, PR #726); until then the last task records it as pending and the slice may merge on outcomes 1 to 4.
- Touches: the Jev mod's source, `mod.toml`, tests and specs in this repository. Interfaces consumed: `secrets:gateway` send (C12, as built: whole-body records, option (a), approved by the human 2026-12-13 on gateway#8), C8 provided unchanged.
- Constraints: build against the gateway's scripted fake (`mods:gateway@0.1.0`); no change to C8; P24c (retire `judge` in watane) is not this slice.
- spec-check: not run; the first task applies the approved vision wording.

## Done

- S475 (upkeep, S472 polish): done 2026-12-12 (system-one#53, ac738fce). A sent model failure left unrecorded fails recorded-failures.json at step 33 (F-JDG-6); limit.json names F-JDG-5; R-fake.1/.2 recorded. Fixes #51. Builder Codex, reviewer Claude; r1 0/4 approve (user-sim ACCEPTED). About 1 h in flight. Polish: #54.

## Deputy decisions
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
