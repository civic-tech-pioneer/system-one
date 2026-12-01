# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S246: the judge contract, its scripted fake, and a playground page to try it (Initiative part: collective-stack / P13, first part)

Sketched 2026-12-01 ~14:50 UTC by Deputy Rock. Builder codex (rule 3: of the last two, S244 was Claude), reviewer claude. First slice of this repository. spec-check not run: the three design documents were written today from the ledger and the human's words.
Ledger part P13 (verbatim, ledger https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md): | ST6, ST4 | system-one | P13: the judge capability: a System One mod that hosts decision-making models (Jev first), the only mod that reaches the judge, through watane's host account `judge` (the host keeps the key); it offers the judge interface of C8 to any mod granted a call to it. First its C8 contract tests and a scripted fake (verdicts per claim text, matching host 19.9), then the mod. The interface is public and costly to undo: designed once (Door C) in the slice. A verdict is content, never an approval or a boundary. | owns "decision-making models as a capability: the one mod that reaches the participant's System One models (Jev first) through the host's account, and the typed interfaces other mods call under a grant" | P11 | no | agreed, ready (system-one adopted 2026-12-01) | |
Contract C8 (verbatim): | C8 | system-one (P13) | deliberation (P6); later the checked claude-code provider | The judge capability. `start(claim, basis, optional context) -> request id`, `poll(request id)`, `cancel(request id)`; every call returns within its budget; a retry of `start` with the same request id judges once. The basis is plain text: the claim to judge (one sentence); a short list of items bearing on it, each with a stable id, its text and `for`, `against` or `context`; optionally crux answers already given, as items marked "answered by the asker". The verdict is a record the Jev mod keeps until read: `supports`, `opposes` or `unsettled`; a score in [0, 1] for "how likely the claim is true given only this basis" (0.5: the basis does not settle it; may be absent with `unsettled`); reasons as short texts, each citing the basis item ids it rests on. The Jev mod's own refusals each name their cause (over budget, unknown request id, basis refused, judge unavailable, cancelled); the host's refusal of an ungranted, withdrawn or absent call is watane's, passed through as its own case, never wrapped. A verdict is content: no consumer lets it approve a grant, an install or a consent. Reached only with watane's `Call { interface, provider }` grant (pkg 4.5). | owned by system-one: C8 contract tests and the scripted fake that passes them, before P13; P13 passes them too | agreed |
Story: ST6, Bo opens a question in deliberation; a proposer and a judge build the map. Deliberation (P6) builds on this slice's fake before the real Jev mod exists.

Outcomes:
1. The `judge` interface (C8) exists as this mod's exported WIT, designed once: it is public and costly to undo (Door C), so the foreman writes the design to the deputy before code (Q1 of design/TECHNICAL.md). It follows C8's text: start, poll, cancel; the basis shape; the verdict, score and reasons; the refusal causes.
2. Contract tests owned here run against a scripted fake of `judge` (verdicts per claim text, matching watane's scripted judge, host 19.9): a repeated start with the same request id judges once; poll before the verdict, after it, and with an unknown id; cancel; each refusal by its cause; a verdict is only content. A consumer can install the fake in a preview with `watane-dev` and build against it.
3. A granted fixture mod calls `judge` through watane's `Call` grant (pkg 4.5) on the real host and reads the verdict from its own timer; the same call from an ungranted mod is refused by the host, and that refusal reaches the caller as the host's.
4. The mod's page is a simple playground: pick the query type (`judge` for now), fill the claim and basis items, send, and see the verdict, score, reasons or the refusal and its cause, against the scripted judge in a preview. Styled like the other mods: slick, modern, minimal, from attitudes' shared UI kit (copied and checked like attitudes' consumers do). `deputy compares` it with attitudes' page before merge.

Touches: everything (new repository): `wit/`, `logic/`, `ui-src/` and `ui/`, `tests/`, `design/TECHNICAL.md` (C8's signatures once designed). Interfaces: `judge` (public, new: Door C).
Constraints: no real Jev and no key in this slice: the real Jev mod on the host account `judge` (with `judge = true` in mod.toml, its key section) and Jev's other query types are the next slice. The UI kit lives on attitudes' `slice/S243` (PR civic-tech-pioneer/attitudes#24, in review): build against it as it is there, and take it from attitudes main once S243 merges. No fakes beyond the scripted judge.

## Sketched

## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

## Waiting on the human

## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
