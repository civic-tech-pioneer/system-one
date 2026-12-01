# system-one: where things are, for agents

A mod that hosts decision-making models (System One models, Jev first) and offers their
capabilities as typed interfaces other mods call under a grant. The host keeps the key; the
host does not change.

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

## Architecture

A watane mod, like the others of the collection: a Rust logic part built to Wasm, a page, and a
WIT world between them. `watane-dev new` and the guide in its template say how each part works.
