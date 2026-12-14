# Log of spec changes

A record, newest first: never cite it as a rule.

## 2026-12-14: history out of the contracts

Form only: each rule stays, said as what holds today; its story moved to `NOTES.md`.
- TECHNICAL: "async-first M1", "as before", "no longer", the ST7b and S491 status, and the review-risk ids (R1.1 and the like) removed; each risk keeps its words, accepted ones marked "Accepted". Section 3's settled questions moved to NOTES.md; the rules they settled were already in sections 1, 2 and 4. A `## Decisions` section points at the accepted risks.
- `[spec] vendored` lists the byte copies of attitudes' UI kit, whose `TECHNICAL 6` citations are attitudes' (plugin 0.1.37 reads it; older ones report five M9 errors there).
- split check: none (complexity: one interface and one model; the root mod and `fake/` share `lifecycle.rs`, so no part can be built from its own documents).

## 2026-12-14: adopted by spec-adopt

The human (Merlijn, in the project thread): "I would rather have it done consistently. So, It's fine to try it as a pilot, but then we immediately need to test it, and if it's successful, we should implement it across everything."

Form only, no meaning changed:
- `[spec] levels` and `records` in `factory/config.toml`, replacing the `spec` list.
- FUNCTIONAL: a terms table (inferred from the requirements' own words: review it); the three audience headings became areas 2.1 to 2.3 under Requirements. The VISION has no goals yet, so the areas cite none until the vision proposal (C1 gap).
- Each TECHNICAL section has a `Realises:` line (inferred); `## Not designed yet` added.

## 2026-12-08: "Never waiting inside a call" removed (the human)

The human, in watane's sync session, on [agentic-harness#282](https://github.com/civic-tech-pioneer/agentic-harness/issues/282)
(watane's async redesign, S434, lets a call await another mod's answer; this line forbade it):

> Let's just remove the lines altogether. It's not that big of a deal. Or maybe substitute it for the positive version: We rely on well-established Rust concurrency primitives, or something along those lines

- VISION, Never: the line "Never waiting inside a call: a request returns at once, and its result is
  read later." is removed, not replaced. The positive form, idiomatic component-model and Rust async
  forms first, is watane's TC-8, which this mod follows; a copy here would drift from it.
- Not changed now: TECHNICAL's `start`, `poll` and `cancel`; they change with this mod's migration
  part of the async-first initiative (M1).

## 2026-12-13: S492, ST7b P26

The human approved the vision wording on 2026-12-12: “never a key in this mod: the gateway adds
it”; consumes C12 instead of the host account `judge`. Applied to VISION, F-KEY-1 and TECHNICAL
2/4. The C8 signature remains unchanged.
