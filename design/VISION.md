# System One: vision

Why this mod exists, what it owns and the order of work. With `FUNCTIONAL.md` (what) and
`TECHNICAL.md` (how) it is this mod's spec chain, in that order of truth. Status: incubating.
Paths such as `spec/…` are watane's.

## Why

Many mods need a quick, cheap judgment: does this claim hold given these reasons, which of
these items matters most, is this text on topic. System One models such as Jev turn natural
language and state into typed judgments and probabilities. Each mod that wants one should not
hold the participant's key, speak a vendor's protocol, or ask the host for a new kind of
authority.

So one mod does it for all of them. System One reaches the participant's decision-making
models through the host's existing account (the host keeps the key), and offers each model's
capability as a typed interface. Another mod that needs a judgment imports that interface and
gets the host's ordinary call grant: the participant sees it at install and can withdraw it.
The host does not change.

The human, 2026-12-01: "Just make a system one mod. It can host decision-making models and
expose those capabilities to other mods that need it."

## Who

- **Makers of mods** that need a judgment: deliberation first (a judge's impressions on claims),
  later rating, triage and the checked claude-code provider of agentic-harness, so that there
  is one judge path.
- **The participant**, whose key pays for each call, who enters it once on this mod's manager
  page, and who decides which mods may ask.

## Owns

- Decision-making models as a capability: the one mod that reaches the participant's System One
  models (Jev first) through the host's account, and the typed interfaces other mods call under
  a grant.
- The contract tests and a scripted fake that each interface's consumers build against.

## Never

- Never a boundary: a judgment is content. It never approves a grant, an install or a consent.
- Never a key in a mod: the host keeps it.
- Never a host change: it runs on the host's accounts, grants and timers as they are.
- Never waiting inside a call: a request returns at once, and its result is read later.
- Never one vendor's protocol as the interface: a model's own request format stays inside.
- Never a statement in a person's name.

## Provides and consumes

- Provides `judge` (collective-stack contract C8): a claim and its basis in; a verdict
  (supports, opposes, unsettled), a score in [0, 1] and reasons out. Other interfaces join as
  stories need them.
- Consumes from watane: the host account `judge` keyed by this mod (host TECHNICAL 19.4), call
  grants (pkg TECHNICAL 4.5), durable timers (host 19.6), the scripted judge for previews (19.9).

## Order of work

1. **The judge contract.** The `judge` interface designed once (it is public and costly to
   undo), its contract tests, and a scripted fake that passes them, so deliberation can build
   on it (initiative collective-stack, part P13).
2. **The Jev mod.** The real mod behind the same interface, on the host's `judge` account, with
   its key section; it passes the same contract tests. Deliberation's demo then runs on real Jev
   (a deputy probe on the Mac; cloud teams use the scripted judge).
3. Later, as stories need them: the checked claude-code provider moves its judging here; more
   models and more interfaces.
