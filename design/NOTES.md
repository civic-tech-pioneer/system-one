# System One: notes

A record, not a contract: history that used to sit in the contracts, and the old ids of its limits.
Read it to learn why; the rule in force is in the contract.

## The human's words that shaped the mod

- 2026-12-01: "Just make a system one mod. It can host decision-making models and expose those
  capabilities to other mods that need it."
- 2026-12-01: "We don't have to make this one very ambitious. Just enough for what we need right
  now." (now VISION non-goal VB6)
- 2026-12-12: approved "never a key in this mod: the gateway adds it" (S492, ST7b part P26).

## Settled questions (TECHNICAL 3)

- Q1, settled by S355 (async-first M1): C8 is one awaited judge call; `request.id` stays the caller's
  key; the result or typed provider error is recorded in state.
- Q2, settled for S355: the per-caller 32 open and 256 judged in 24 hours budgets remain.
- Q3, settled by S268: C8 basis maps to Jev as in TECHNICAL 2.
- Q4, settled by S279, superseded by S492: the host owned the judge key; the gateway now adds it from
  the vault.

## Status that sat in the contracts

- The ST7b real-install demo waited on a watane release carrying S491 (watane#723, PR #726); the
  gateway fake covered the preview until then.
- The vision's order of work: step 1 (the judge contract, its tests, the scripted fake and the
  playground; collective-stack part P13) and step 2 (the Jev mod through the gateway) are built.
  Step 3 is under VISION Later.
- The vision said "Status: incubating"; watane-mods `projects.toml` holds the project's status.

## Risk ids from reviews (TECHNICAL 4 and 2)

The contract states each risk without its id. In order of TECHNICAL 4: R1.1 (full share refuses
`over-budget`), R1.5 (empty environment, no preopened folders), R3.a (accepted; std WASI imports;
cited by `tests/preview_judge.py`), R1.2 (16 outcome-save retries), R6.2 (accepted; stale notice),
R1.3 (concurrent keys pass the budget), R1.a (accepted; host refusal of the gateway import), R1.4
(budget per `agent:<name>`), R2.1 (256 MiB quota), R4.2 (64 callers fill it), R1.b (accepted,
replaced R2.2; the unsent/sent split trusts C12), R3.1, R3.2, R3.3, R4.1, R7.1 (accepted; share I/O
twice), R6.1 (accepted), R5.1 (accepted; "a per-caller notice is outside this slice"). TECHNICAL 2:
R-fake.1 (once-flags keyed by raw request id), R-fake.2 (fake flags never expire).
