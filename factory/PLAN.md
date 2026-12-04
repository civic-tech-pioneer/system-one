# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S326 system-one upkeep: requirement pins, a style test that reads tokens right, one mono font everywhere (upkeep lane)
Sketched 2026-12-04 02:35 UTC by Deputy Scissors. Upkeep slice (exempt from the size rule). Builder Codex (rule 3), reviewer Claude. Issues: #21 (core), #19, #18.
1. #21: a test names each id of design/FUNCTIONAL that it checks, beside the assertion that checks it; each id with no behaviour behind it is listed in the PR body, not built. Fixes #21.
2. #19: `ui-src/src/styles.test.ts` finds a token written with a space after the colon, and checks the default buttons' text contrast (`--kit-ink` on `--kit-surface`) to WCAG AA. Fixes #19.
3. #18: the eyebrow renders in the same monospace font on every platform: either the named font ships with the page, or the token names only fonts that exist. Fixes #18.
- Touches: tests, ui-src/ (styles, tests), ui/ (rebuilt). Interfaces: none change. If a token lives in the copied attitudes kit, change the page's own styles, never the kit copy (kit-sync stays green).
- Security boundary (design/TECHNICAL.md 4): untouched; the adversary is not needed unless the diff reaches it.

## Done

## Deputy decisions

- 2026-12-01 (Deputy Rock, rung 1, Door C, S246 BLOCKED a9c0f618): the public `judge` WIT (`mods:system-one/judge@0.1.0`) is approved as the build team proposed it from C8 (caller-supplied request id so a retry judges once; typed basis items with id, bearing and asker flag; stance supports/opposes/unsettled; score absent only with unsettled; provider-only `judge-error`; host refusals passed through; requests kept per caller identity), with one change: a ready verdict stays readable by `poll` until the caller cancels it or retention expires, so a lost poll response loses nothing. Rung 1, not a deliberation: it is C8 as the two parties agreed it in decompose. Undo: cheap until deliberation imports it.

## Human answers

## Waiting on the human

- Ahead (needed by S268 acceptance on real Jev, ~after S268 merges, non-blocking): a Jev key and origin entered on the Mac, so the deputy can run the playground and one deliberation round on real Jev. Recommendation: enter it in the app when S268 is merged; nothing waits on it.

## Friction

- S246 P1.5: `watane-dev` JSON `deliver` lists `timer-sink.fired` but refuses to call it (`no_function`); expiry is pinned by a Rust unit test, while the live consumer test proves host timers fire.

## Suite time
