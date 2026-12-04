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
`over-budget`; so does a caller's 257th judged request within 24 hours
(S268: each judged request spends the participant's key, section 2). Each request, including a retained verdict or tombstone, expires
24 hours after its first start. Closing or reloading the playground does not cancel
its open request: it remains open until the person cancels it before leaving
or its 24-hour expiry. **Not protected:** reload forgets the request id, so
repeated starts and reloads can fill the page identity's 32-open budget for up
to 24 hours; the page cannot cancel those forgotten requests. The limit is per caller identity. The fake
uses the host's durable timer to enforce expiration even while the page is
closed. `cancel` releases a ready verdict immediately. Its repeat is harmless.
The fake removes a ready request's full row and cancels its per-request timer,
retaining an idempotency marker with the full request fingerprint until its
original expiry. It prunes these markers on the next `start` or `cancel` after
expiry. Rows expire on the host's timer, while released markers use wall time;
a forward wall-clock jump can prune a marker early, allowing the same id with
changed fields to be judged again in that caller's bucket (accepted R2.2).

The scripted provider (the mod in `fake/`, section 2) and the real mod refuse `basis-refused` for an empty request id, claim,
or basis item id; an id or basis item id over 128 UTF-8 bytes; a claim over 1000 bytes; more than 32
basis items, empty basis item text or text over 2000 bytes, context over 2000
bytes, or duplicate basis item ids. Exactly 32 basis items are allowed; 33 are
refused. The claim texts `[[basis-refused]]` and `[[judge-unavailable]]` are
the scripted provider's refusal triggers, for testing those causes; the real
mod judges them as any claim.

The basis is a typed list with stable ids, bearing and asker attribution.
The score means likelihood given only that basis; it is finite in [0, 1],
absent only with `unsettled`, and 0.5 when the basis does not settle the claim.
Every reason cites ids from this request's basis. A verdict is content, never
authority for a grant, install or consent (F-JDG-4): the asking mod shows it as advice in its own
agent voice, as the fixture consumer `tests/fixtures/consumer` does ("My judge thinks ... That is
advice; I approve nothing on it."). No function of `judge` takes a verdict back, the provider
imports no `manage`, and the WIT's doc comment says so for makers.

The S246 scripted provider starts pending and becomes ready on its first poll;
the next poll returns its verdict. It uses claim text to select the scripted
case ("The library is open" supports, "The bridge is safe" opposes) when a
matching basis item exists, and otherwise follows the balance of for and
against items or returns unsettled. It never uses a key or network. A
cancelled pending request remains a tombstone until expiry so poll can name
`cancelled`; tombstones do not count toward the 32 open requests.

## 2. The model behind it

Two mods share the package `mods:system-one@0.1.0` and its `judge` WIT, so a consumer imports the
same interface from either; they are told apart by `name` (S268):

| Folder | `name` | Behind `judge` |
|---|---|---|
| `.` (the repository root) | `System One` | Jev, through the host account `judge` (this section) |
| `fake/` | `System One (scripted)` | the scripted provider of section 1; no key, no network |

Both have the slug `system-one`, so a consumer's `deps.json`, WIT and `Call` grant name the same
provider (`local/system-one`, or `<publisher>/system-one` once published) whichever of the two
serves it; which one serves is the installed mod (pkg 4.5; a participant's pick between two
publishers is a bind, host 4.5), and in a preview the folder that the consumer's
`.watane-dev.json` `local_providers` names. The two `logic/` crates share the request lifecycle
of section 1 as one file, `logic/src/lifecycle.rs`, copied byte for byte to `fake/logic/src/lifecycle.rs`
(the gate compares them; a build may read nothing outside its mod folder, dev 6.4). Each crate
adds only its engine: the fake its script (section 1), the real mod the Jev call below.

**The account.** The real mod declares `[http] hosts = ["api.typesafe.ai", "judge.test"]` and
`judge = true` (pkg 4.2), so the app shows its Judge key section (app 19.4; Q4). It calls Jev only
with `https-stream.start` and `account: "judge"` (host 19.4: keyed by this mod's identity, one
origin, POST only, no redirects, the host adds `Authorization`). It never sees the key or the
entered origin. It tries `https://api.typesafe.ai`, then `https://judge.test`, and uses the
first that the host does not refuse `destination` at the call: the host's binding (the entered
origin) decides, before a byte leaves. `judge.test` is the origin of watane's scripted judge in
a preview (host 19.9, dev 18.4); `.test` never resolves publicly (RFC 6761), so in a
participant's home it carries the key only where the participant entered that origin.

**The request.** One `POST <origin>/v1/systemone` per judged request, header `content-type:
application/json` only, body:

```json
{"model": "jev-latest",
 "state": {"kind": "claim", "claim": "<claim>", "context": "<context>",
           "basis": [{"id": "<id>", "text": "<text>", "bearing": "for|against|context",
                      "answered_by_asker": false}]},
 "questions": {
   "holds":  {"type": "noul", "instructions": "Given only the basis items of the state, is the claim true?"},
   "item_1": {"type": "noul", "instructions": "Taken alone, does basis item 1 of the state (id \"<id>\") make the claim more likely to be true?"}}}
```

`context` is left out when absent; there is one `item_<k>` question per basis item, `k` its
position from 1 (the key never holds caller text). The request is the wire shape that
agentic-harness's checked provider uses (its TECHNICAL 10, the V7 probe of 2026-11-25): `noul` is
Jev's yes/no query type, its answer the probability of yes. Jev's other query types stay out
until a story asks (VISION Scope).

**The answer.** The stream's first item is `{"status": <n>, ...}` (host 19.4); the body follows
in items, at most 64 KiB in all (more is unreadable). When the stream ends `closed`, a `200` whose
body is a JSON object with `answers.<question>.noul` a number in [0, 1] for every question asked
is readable; anything else is not. The mapping:

- `holds` >= 0.65: `supports`, score `holds`; reasons: each basis item whose `item_<k>` is above
  0.5, in basis order, as `{text: <its text>, basis-ids: [<its id>]}`.
- `holds` <= 0.35: `opposes`, score `holds`; reasons: each item whose `item_<k>` is below 0.5.
- between: `unsettled`, no score, no reasons.

**Refusals.** An unreadable answer, a Jev error (any status but 200), and every other end of the
stream (`no-account`, `no-app`, `failed`, `idle-timeout`, `gone`) make the request fail: its
`poll` returns `judge-unavailable` until `cancel` or expiry, like a ready verdict. At the call,
`destination` for both origins and any other `start-error` but `full` are `judge-unavailable`;
`full` (the host's 32 open streams per consumer, host 19.2) is `over-budget`. A refused `start`
keeps nothing, so a retry judges anew. The host's refusals of the caller (no grant, mod absent)
never reach this mod: the caller gets them from the host, unwrapped (F-JDG-3).

**Life of a request.** `start` validates, checks the caller's budgets, starts the stream and arms
the expiry timer, all in one call; the verdict arrives later through `stream-sink` (the mod is
the stream's consumer) and is kept on the row. `cancel` and expiry of a pending request cancel
its stream. A preview without the scripted judge has no account: every request fails
`judge-unavailable` (`no-account`); previews and cloud teams use the scripted judge with Jev
answers as `raw` plays (dev 18.3, 18.4; `tests/preview/`).

**The page** (F-TRY-1, F-SEE-1). The playground of S246 on the real mod, and an `activity`
interface for the page only (`wit/activity.wit`; any other caller gets `not-page`): per caller
identity, its requests started in the last 24 hours, its open requests and its last start, and
the cause of the last failed request (`no-account`, a status, ...); never a claim, basis, id or
verdict. The mods that may ask are the app's `Used by` of this mod (APP-F-66): only granted
links count, so the page points there and holds no `manage` grant.

## 3. Open questions

- **Q1 (settled by deputy, S246)** The WIT above is C8's public shape.
- **Q2 (settled for S246)** 24-hour retention and 32 open requests per caller.
- **Q3 (settled by the build team, S268)** How a C8 basis maps onto Jev: section 2. Undo: one
  function of `logic/src/jev.rs`; the public WIT does not change.
- **Q4 (settled by S279)** `judge = true` needs a `watane-dev` and an app from watane S241 on;
  watane v0.1.3 is the first release that carries it, and every watane pin of this repository's
  CI is v0.1.3, whose `watane-dev doctor` and `test` accept the mod with the key declared.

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
- **The key.** It stays in the host's account `judge`; no interface returns it, the entered
  origin, or the judge's replies beyond the verdict (`logic/src/jev.rs`, `logic/src/lib.rs`,
  `wit/`, `mod.toml`). The mod sends the key nowhere itself: it names `account: "judge"` and
  the host's binding (host 19.4) decides where the key goes.
- **Who spends the key.** Every judged request of a granted caller is one Jev request on the
  participant's key. Per caller identity: 32 open requests and 256 judged requests per 24 hours
  (`logic/src/lifecycle.rs`); a repeated `start` with the same fields judges once. **Not protected:**
  a granted caller may spend up to that budget; withdrawing its grant stops it at once
  (F-GRANT-1).
- **The page's view.** `activity` answers only the caller `page` and holds no claim, basis,
  request id or verdict (`logic/src/lib.rs`, `wit/activity.wit`).
