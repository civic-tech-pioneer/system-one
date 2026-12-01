# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight


## Sketched

### S268: the real Jev mod behind `judge` (Initiative part: collective-stack / P13, second part)

Sketched 2026-12-01 ~23:30 UTC by Deputy Scissors. Builder claude (rule 3: S266 and S267 were Codex), reviewer codex. spec-lint PASS at ffaae19 (25 warnings: cross-repo cites, spec not adopted); spec-check not run (docs one day old, S246 reviewed them).
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md, part P13 and contracts C7, C8, copied verbatim in `DONE.md` (S246); unchanged since. This part: "then the mod" of P13; VISION order of work 2.
Story: ST6. Deliberation (P6) builds on S246's fake; ST6 is done only on the real Jev mod.

Outcomes:
1. The mod declares `judge = true` and the judge's origin under `[http]` (pkg 4.2); installed, the app shows its Judge key section, and the key and origin the participant enters there reach Jev only through the host's account `judge` (C7, host 19.4). The mod never reads the key (F-KEY-1).
2. A granted mod's `start` on the real mod sends one request to Jev (`jev-latest`, typed questions, as agentic-harness's checked provider does: `provider-checked/logic/src/judge.rs`, its TECHNICAL 10) and its `poll` later reads a C8 verdict: stance, score, reasons citing basis ids. How a C8 basis maps onto Jev's questions is the foreman's design, written into `design/TECHNICAL.md` section 2; C8's public WIT does not change.
3. The same C8 contract tests that S246's fake passes pass on the real mod against watane's scripted judge (host 19.9) in a preview: retry judges once, poll before and after, unknown id, cancel, each refusal by its cause. `no-account`, an unreachable judge, and a Jev error each map to `judge unavailable` (or the cause C8 names); a host refusal passes through unwrapped.
4. The playground (F-TRY-1) runs on the real mod: in a preview it reaches the scripted judge; the manager page lists the mods that may ask and recent requests by mod, without their content (F-SEE-1). Styled as S246's page.
5. The fake stays installable for consumers (F-MAKE-1); the real mod and the fake are told apart by name, and a consumer switches by grant alone.

Touches: `logic/`, `mod.toml`, `ui-src/` and `ui/`, `tests/`, `design/TECHNICAL.md` sections 2 and 4. Interfaces: `judge` (C8) unchanged; consumes watane's account `judge` (C7) as on main.
Constraints: no host change (VISION Never). Cloud teams use the scripted judge only; no real key in CI. A run on real Jev is a deputy probe with the human's key after merge (Waiting on the human), and blocks nothing. Watane PR #328 (vault, awaiting the human) proposes moving the `judge` account and mark to a vault secret: build on main as it is; if #328 merges first, the foreman follows it (the Jev mod is its adapter pattern), and says so. Jev's other query types stay out: no story asks yet (VISION Scope).

## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

## Waiting on the human

- Ahead (needed by S268 acceptance on real Jev, ~after S268 merges, non-blocking): a Jev key and origin entered on the Mac, so the deputy can run the playground and one deliberation round on real Jev. Recommendation: enter it in the app when S268 is merged; nothing waits on it.

## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
