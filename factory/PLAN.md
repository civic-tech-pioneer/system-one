# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S307: system-one upkeep, playground release and look (#6, #7)

Sketched 2026-12-03 05:22 UTC by Deputy Scissors. Upkeep lane, exempt from the size rule (no story is ready on the ledger). Builder codex (rule 3: S305 is Claude, S306 Codex; Codex builds two in three), reviewer claude. spec-check: not rerun (one TECHNICAL 1 line at most).
Issues: #6 (a reload or close with a request open leaves it open 24 h: best-effort `judge.cancel` on pagehide, or record it in TECHNICAL 1 beside the 32-open rule), #7 (the playground's primary buttons and eyebrow follow the Drift house style, as the mod template now ships it, instead of the kit accent).
Outcomes (user-sim, on the real programs):
1. Closing or reloading the playground with a request open either cancels it (the next poll of that id reports cancelled) or TECHNICAL 1 says plainly that it stays open up to 24 h; the PR names which and why (#6).
2. The playground's primary buttons and eyebrow match Drift's rules (one pri button per view, tokens as they are, 4.5:1 text in light and dark) (#7). The PR body lists `Fixes #n` per issue closed.
Touches: the playground page (`ui/`, `ui-src/` if present), `design/TECHNICAL.md` 1 (only if #6 is recorded instead of fixed), `factory/tasks/`. Interfaces: none (C8 unchanged; `cancel` is already in it).
Constraints: no edits outside system-one; C8 and the host account path unchanged. `deputy compares`: the playground in light and dark at 1280 and 375 px against Drift (screenshots on the PR).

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
