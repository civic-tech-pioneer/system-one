# System One: technical

How. Below `FUNCTIONAL.md`. Signatures live here once designed.

## 1. The judge interface (collective-stack C8)

Agreed between system-one (provider) and deliberation (consumer), ledger
`../initiatives/collective-stack.md`, contract C8. Not yet a WIT file: the first slice designs
it once (a public interface, costly to undo) against this text:

- `start(claim, basis, optional context) -> request id`; `poll(request id)`;
  `cancel(request id)`. Each call returns within its budget; a repeated `start` with the same
  request id judges once.
- The basis is plain text: the claim (one sentence); a short list of items bearing on it, each
  with a stable id, its text and `for`, `against` or `context`; optionally crux answers already
  given, marked "answered by the asker".
- The verdict is a record kept until read: `supports`, `opposes` or `unsettled`; a score in
  [0, 1] ("how likely the claim is true given only this basis"; 0.5 when the basis does not
  settle it; may be absent with `unsettled`); reasons as short texts, each citing basis item
  ids.
- Its own refusals name their cause: over budget, unknown request id, basis refused, judge
  unavailable, cancelled. A host refusal (ungranted, withdrawn, mod absent) is the host's.
- Reached only through watane's `Call { interface, provider }` grant (pkg 4.5).

## 2. The model behind it

Jev first, through the host account `judge` (host 19.4: keyed by this mod's identity, one
origin, POST only, no redirects, the host adds `Authorization`). Local and preview installs get
`no-account`; previews and cloud teams use the scripted judge (host 19.9). The mod declares
`judge = true` in `mod.toml` (pkg 4.2) so the app shows its key section.

## 3. Open questions

- **Q1** The WIT shape of C8 (record vs. text basis, the error variant), settled once in the
  first slice, Door C.
- **Q2** How long an unread verdict is kept, and how many open requests a mod may have.

## 4. Boundaries

- **Who may ask.** Only a mod the participant granted `Call` on this mod's interface reaches it;
  the host enforces the grant, and this mod checks the caller identity on every request so a
  request id read by another mod gives nothing (`logic/`, planned). Attacker: a mod installed
  without the grant, or one that guesses another's request id.
- **The key.** It stays in the host's account `judge`; no interface returns it or the origin's
  replies beyond the verdict (`logic/`, `wit/`, planned).
