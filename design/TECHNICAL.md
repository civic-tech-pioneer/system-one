# System One: technical

How. Below `FUNCTIONAL.md`. Signatures live here once designed.

## 1. The judge interface (collective-stack C8)

Agreed between system-one (provider) and deliberation (consumer), ledger
`../initiatives/collective-stack.md`, contract C8. The public signature is
`wit/judge.wit` in package `mods:system-one@0.1.0`:

```wit
package mods:system-one@0.1.0;

interface judge {
  enum bearing { %for, against, context }
  record basis-item {
    id: string,
    text: string,
    bearing: bearing,
    answered-by-asker: bool,
  }
  record request {
    id: string,
    claim: string,
    basis: list<basis-item>,
    context: option<string>,
  }
  enum stance { supports, opposes, unsettled }
  record reason { text: string, basis-ids: list<string> }
  record verdict {
    stance: stance,
    score: option<f32>,
    reasons: list<reason>,
  }
  variant poll-state { pending, ready(verdict) }
  enum judge-error {
    over-budget,
    unknown-request-id,
    basis-refused,
    judge-unavailable,
    cancelled,
  }
  start: func(request: request) -> result<string, judge-error>;
  poll: func(id: string) -> result<poll-state, judge-error>;
  cancel: func(id: string) -> result<_, judge-error>;
}
```

The caller supplies the request id so a lost `start` response can be retried.
The same caller, id and request fields return the id without judging twice;
different fields under that id yield `basis-refused`. Requests are keyed by
`watane:host/caller.identity` and id, so another caller cannot read them.
After cancel of a pending request, the same-fields `start` still returns
`ok(id)` without judging again, and `poll` returns `cancelled`. After cancel
of a ready request, the same-fields `start` likewise returns `ok(id)` without
judging again, and `poll` returns `unknown-request-id`; different fields under
either retained id remain `basis-refused`.
The host enforces `Call { interface: mods:system-one/judge@0.1.0, provider }`
and passes its own refusals unchanged; `judge-error` names provider refusals.

`poll` returns `pending` until ready and then the same `ready(verdict)` on every
call until `cancel(id)` releases it or retention expires. A later poll gets
`unknown-request-id`. A cancelled in-flight request returns `cancelled` while
its tombstone remains. A caller may hold at most 32 open requests; a 33rd gets
`over-budget`. Each request, including a retained verdict or tombstone, expires
24 hours after its first start. The limit is per caller identity. The fake
uses the host's durable timer to enforce expiration even while the page is
closed. `cancel` releases a ready verdict immediately. Its repeat is harmless.
The fake removes a ready request's full row and cancels its per-request timer,
retaining an idempotency marker with the full request fingerprint until its
original expiry. It prunes these markers on the next `start` or `cancel` after
expiry. Rows expire on the host's timer, while released markers use wall time;
a forward wall-clock jump can prune a marker early, allowing the same id with
changed fields to be judged again in that caller's bucket (accepted R2.2).

The scripted provider refuses `basis-refused` for an empty request id, claim,
or basis item id; an id or basis item id over 128 UTF-8 bytes; a claim over 1000 bytes; more than 32
basis items, empty basis item text or text over 2000 bytes, context over 2000
bytes, or duplicate basis item ids. Exactly 32 basis items are allowed; 33 are
refused. The claim texts `[[basis-refused]]` and `[[judge-unavailable]]` are
scripted refusal triggers, for testing those causes.

The basis is a typed list with stable ids, bearing and asker attribution.
The score means likelihood given only that basis; it is finite in [0, 1],
absent only with `unsettled`, and 0.5 when the basis does not settle the claim.
Every reason cites ids from this request's basis. A verdict is content, never
authority for a grant, install or consent.

The S246 scripted provider starts pending and becomes ready on its first poll;
the next poll returns its verdict. It uses claim text to select the scripted
case ("The library is open" supports, "The bridge is safe" opposes) when a
matching basis item exists, and otherwise follows the balance of for and
against items or returns unsettled. It never uses a key or network. A
cancelled pending request remains a tombstone until expiry so poll can name
`cancelled`; tombstones do not count toward the 32 open requests.

## 2. The model behind it

Jev first, through the host account `judge` (host 19.4: keyed by this mod's identity, one
origin, POST only, no redirects, the host adds `Authorization`). Local and preview installs get
`no-account`; previews and cloud teams use the scripted judge (host 19.9). The mod declares
`judge = true` in `mod.toml` (pkg 4.2) so the app shows its key section.

## 3. Open questions

- **Q1 (settled by deputy, S246)** The WIT above is C8's public shape.
- **Q2 (settled for S246)** 24-hour retention and 32 open requests per caller.

## 4. Boundaries

- **Who may ask.** The host enforces a mod's `Call` grant. This mod checks
  `caller.identity` on every request, so a request id read by another mod
  gives nothing (`logic/`). The judge can also be called by its own page
  (`page` identity), an agent (`agent:<handle>`), or the host (`host`) where
  the host exposes that call. A mod caller uses `local/<slug>` or its
  published `<publisher>/<slug>` identity. Each identity is one shared
  request bucket; individual people using the page, or parties sharing one
  agent handle, are not separately isolated by this mod. The protected
  attackers are an ungranted mod and a mod guessing another caller's id.
  **Not protected:** a granted caller exhausting the shared timer pool or
  state. Ready cancellation removes its row and timer, but pending
  cancellations still retain tombstones and timers until expiry. The host
  alone delivers `timer-sink.fired` for its own timers; the handler returns
  without changing state when `timers.firing-origin` is absent (R2.1).
- **The key.** It stays in the host's account `judge`; no interface returns it or the origin's
  replies beyond the verdict (`logic/`, `wit/`, planned).
