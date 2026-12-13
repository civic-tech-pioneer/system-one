# system-one: where things are, for agents

A mod that hosts decision-making models (System One models, Jev first) and offers their
capabilities as typed interfaces other mods call under a grant. The gateway adds the key from the vault; the host does not change.

Part of the watane-mods collection. Its first consumer is `deliberation` (`../deliberation`);
the initiative that asked for it is `../initiatives/collective-stack.md` (part P13, contract C8).

## Find the right document

| You need | Read |
|---|---|
| Why, what it owns, order of work | `design/VISION.md` |
| What it does | `design/FUNCTIONAL.md` |
| How: the interfaces, the model, open questions | `design/TECHNICAL.md` |
| What is built, what is next | `factory/PLAN.md` |
| How the build process works | `.claude/factory/README.md` |
| watane's own rules | `spec/` in the watane checkout (`../../watane`) |

## How to treat them

- **The chain decides.** `design/VISION.md`, then `FUNCTIONAL.md`, then `TECHNICAL.md`, then
  code. When two disagree, fix the lower one at once.
- **Open questions** are the `Q<n>` items in `design/TECHNICAL.md`.

## Two mods, one package

The repository root is the real mod, "System One" (Jev, through the gateway);
`fake/` is "System One (scripted)", the scripted fake that consumers build against. Both are
`mods:system-one@0.1.0` and share `logic/src/lifecycle.rs` as a byte-identical copy
(`design/TECHNICAL.md` 2). Edit the root's copy, then `cp logic/src/lifecycle.rs fake/logic/src/`.

## Tests

`./check.sh` is the gate (about 4–6 minutes warm: 265 seconds in review, 286
seconds in the build session and 367 seconds in the round 1 answer on 2026-12-13).
It needs `wasm-tools` 1.264.0 on PATH.
Its levels: Rust unit tests and harness contracts for each mod (`watane-dev test --json`
and `--dir fake`); the consumer journey in a preview (`tests/live_consumer.py`);
the real mod in a preview through the gateway scripted fake
(`tests/preview_judge.py`). The last two run with the released watane CLI and the local gateway
fixture in `tests/fixtures/gateway`.

## Architecture

A watane mod, like the others of the collection: a Rust logic part built to Wasm, a page, and a
WIT world between them. `watane-dev new` and the guide in its template say how each part works.
