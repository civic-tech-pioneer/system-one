# Log of spec changes

A record, newest first: never cite it as a rule.

## 2026-12-08: "Never waiting inside a call" removed (the human)

The human, in watane's sync session, on [agentic-harness#282](https://github.com/civic-tech-pioneer/agentic-harness/issues/282)
(watane's async redesign, S434, lets a call await another mod's answer; this line forbade it):

> Let's just remove the lines altogether. It's not that big of a deal. Or maybe substitute it for the positive version: We rely on well-established Rust concurrency primitives, or something along those lines

- VISION, Never: the line "Never waiting inside a call: a request returns at once, and its result is
  read later." is removed, not replaced. The positive form, idiomatic component-model and Rust async
  forms first, is watane's TC-8, which this mod follows; a copy here would drift from it.
- Not changed now: TECHNICAL's `start`, `poll` and `cancel`; they change with this mod's migration
  part of the async-first initiative (M1).
