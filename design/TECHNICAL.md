# System One: technical

How. Below `FUNCTIONAL.md`. Signatures live here once designed.

## 1. The judge interface (collective-stack C8, async-first M1)

Realises: F-JDG-*

The public signature is `wit/judge.wit` in package `mods:system-one@0.1.0`:

```wit
interface judge {
  enum bearing { %for, against, context }
  record basis-item { id: string, text: string, bearing: bearing, answered-by-asker: bool }
  record request { id: string, claim: string, basis: list<basis-item>, context: option<string> }
  enum stance { supports, opposes, unsettled }
  record reason { text: string, basis-ids: list<string> }
  record verdict { stance: stance, score: option<f32>, reasons: list<reason> }
  enum judge-error { over-budget, basis-refused, judge-unavailable, no-account, no-app, consent-refused, destination }
  judge: async func(request: request) -> result<verdict, judge-error>;
}
```

The caller chooses and keeps `request.id` as its request key across restarts. A single awaited
call returns the verdict or typed provider error. The host enforces the `Call` grant and leaves
its own refusals as host errors. No caller poll, timer or host durable request is involved.
The provider validates the request as before: nonempty id and claim; ids at most 128 UTF-8 bytes,
claim at most 1000 bytes, at most 32 unique, nonempty basis items, text at most 2000 bytes,
context at most 2000 bytes. Invalid input and reuse of the same caller/key with changed fields
return `basis-refused`.

The mod's state holds one capped value per `caller.identity`, with a hashed request key,
fingerprint of the request fields, reservation metadata, and the outcome. It never keeps the
claim, basis or context. A repeat with identical fields returns the recorded outcome, including
a model failure, without calling Jev or charging budget. The reservation commits before a
gateway send and secures space for the largest possible outcome. A conflict before send refuses
without spending; after a response it retries saving the outcome without another send. A
concurrent repeat while the first call is open returns `judge-unavailable`. A reservation
without an outcome stops counting as open 24 hours after its start, but a retry under its key
still returns `judge-unavailable` without spending. It is removed 30 days after its start.
A result stays for 48 hours after its outcome, then may be removed; a later repeat is judged
and charged again. The 256 calls in a rolling 24-hour window count sent reservations; 32 open
calls per caller count outcome-less records from the last 24 hours. Unsent attempts release
their reservations. Each caller share is capped below the host's 4 MiB value limit; it is
released before the Jev await. A completed row counts only its stored size, and a full share
returns `over-budget` before send. The page aggregates bounded activity summaries without
copying full outcomes (F-JDG-5, F-JDG-6).

The score is finite in [0, 1], absent only for `unsettled`, and reasons cite only this request's
basis ids. The scripted fake returns the same defined cases as before, now in one call, and
recognizes `[[basis-refused]]` and `[[judge-unavailable]]` as provider error fixtures.
The verdict is advice, never authority for a grant, install or consent (F-JDG-4).

## 2. The model behind it

Realises: F-KEY-1, F-JDG-3, F-MAKE-1, F-SEE-1, F-TRY-1

The real mod and `fake/` are both `mods:system-one@0.1.0`, share the judge WIT and
byte-identical `logic/src/lifecycle.rs`, and differ only in their engine. The fake is local,
scripted, and makes no network call. VISION's `secrets:gateway` send (C12) is built as
`mods:gateway/send@0.1.0`; the real mod imports it and requests scope `api.jev.ai` in
`mod.toml`. Its one C12 `send` call is
`POST https://api.jev.ai/v1/systemone`, with JSON content type and no credential header. The gateway
adds `jev.key` from the vault under its own grant and route; the Jev mod never reads a key or
origin. The host enforces the call grant and supplies the approved request scope to the gateway.
C8's WIT and the scripted System One fake are unchanged (F-KEY-1, F-MAKE-1).
The ST7b real-install demo remains pending a watane release carrying S491 (watane#723,
PR #726); the gateway fake covers the preview path until then.

The Jev request remains one POST to `https://api.jev.ai/v1/systemone`, content type
`application/json`, with the `jev-latest` model, the claim, optional context, and typed
basis in `state`, plus a `holds` noul question and one `item_<k>` noul question per basis
item. The response is at most 64 KiB and must be HTTP 200 JSON with a finite [0, 1]
`answers.<question>.noul` for every question. `holds >= 0.65` supports, `<= 0.35`
opposes, otherwise unsettled. Supports cite basis items with `item_<k> > 0.5`; opposes cite
those with `< 0.5`, in basis order.

C12 `not-in-scope` becomes C8 `consent-refused`, `missing-credential` becomes `no-account`,
`vault-unavailable` and `bad-request` become `judge-unavailable`. These four are unsent:
the reservation is released so a corrected scope, credential or route can retry. C12
`upstream-failure` becomes a sent, recorded `judge-unavailable`, since a send may have occurred.
A non-200 or unreadable Jev response is likewise recorded as `judge-unavailable`.
The real mod no longer produces C8 `destination` or `no-app`; those enum cases remain for
C8 compatibility. No C12 error text or credential reaches C8. The page-only `activity`
interface reports caller counts, last call and last failure cause, without content; only `page`
may read it (F-SEE-1).

Known fake limits (#51): R-fake.1, the `[[judge-unavailable-once]]` and
`[[no-account-once]]` flags are keyed by raw request id across callers (test-only),
so one caller's use can change another caller's first answer for that id. R-fake.2,
fake flags never expire; they remain in state. Only `[[judge-unavailable-once]]`
is a sent call subject to the 256-per-day caller budget. `[[no-account-once]]`
is unsent and releases its reservation; its flags are bounded only by the mod's
state quota, the same kind of limit as R2.1.

## 3. Open questions

Realises: –  the questions the human answers.

- **Q1 (settled by S355)** C8 is one awaited judge call. `request.id` remains the caller's key;
  the result or typed provider error is recorded in this mod's state.
- **Q2 (settled for S355)** The per-caller 32 open and 256 judged in 24 hours budgets remain.
- **Q3 (settled by S268)** C8 basis maps to Jev as in section 2.
- **Q4 (settled by S279, superseded by S492)** The host owned the judge key; the gateway now
  adds it from the vault.

## 4. Boundaries

Realises: F-KEY-1, F-GRANT-1, F-JDG-2, F-JDG-4, F-JDG-5, F-SEE-1

- **Who may ask.** The host enforces the `Call` grant before entering `judge`. The provider
  keys records by `caller.identity` and hashed request key (`logic/src/lifecycle.rs`), so one
  caller cannot read or replay another's outcome. It retains outcomes for 48 hours.
  R1.1: A granted caller can fill its share; the full share refuses `over-budget` before send.
- **The key.** The gateway adds the credential. The real mod imports only
  `mods:gateway/send@0.1.0` for Jev and imports nothing that reads a credential
  (`logic/src/jev.rs`, `logic/src/lib.rs`, `wit/`, `mod.toml`, `deps.json`).
  The preview's binary import guard compares import names, not instance types:
  the host component linker type-checks each import at instantiation. The fake's
  no-gateway check in `manifests()` reads its resolved WIT world, including any included
  worlds, rather than `logic.wasm`; it relies on watane-dev's build-import rule of
  exactly one world and the `build.imports` check.
  `tests/preview_judge.py` checks the real mod's effective `mod.toml` request scope and
  declared and built imports against this boundary.
  R1.5: Watane is assumed to give the mod an empty environment and no preopened folders.
  R3.a (accepted): The built component also imports generated `watane:host/refusal`
  and Rust standard library WASI interfaces for environment, CLI types, standard
  streams, terminal handles, `wasi:cli/exit` and clocks beyond the world's three
  declared imports.
  Filesystem types may also be added by std; the current built component does not
  import them. These have the same empty-environment and no-preopened-folders limit
  as R1.5. The preview guard uses pinned `wasm-tools` 1.264.0 to check the
  resolved world and the current built component's decoded and binary imports.
- **Who spends the key.** Per caller, at most 32 open calls and 256 judged calls in 24 hours.
  A committed reservation precedes gateway send; a repeat with the same caller and key does
  not send again (`logic/src/lifecycle.rs`).
  R1.2: Another caller's steady commits can exhaust 16 outcome-save retries.
  R6.2 (accepted): An outcome-save retry that conflicts can leave a stale page notice for one
  call; the judged result remains recorded before return.
  R1.3: Concurrent different keys for one caller can each pass the budget check.
  R1.a (accepted): A host refusal of the gateway import ends this mod's instance after the
  reservation commits. It leaves the request key unavailable for 30 days and can exhaust a
  caller's open-call budget; the call fails closed without a second send or page notice.
  R1.4: Each `agent:<name>` identity receives its own 256-in-24-hours budget.
  R2.1: The mod-wide 256 MiB state quota can be filled by many caller identities, including
  `agent:<name>` identities.
  R4.2: About 64 caller identities holding 4 MiB shares can fill that quota; a granted caller
  may then receive `over-budget`.
  R1.b (accepted; replaces R2.2): The unsent/sent split trusts C12: only `upstream-failure`
  may follow a send, checked against the scripted gateway fake only.
  R3.1: Near-maximal requests may fill one caller's share before it reaches 256 newly judged
  calls in a day.
  R3.2: An oversized argument can trap the shared instance before this mod validates it; the
  host must cap lifted arguments.
  R3.3: Several caller identities with 32 maximal calls each in flight may approach the shared
  64 MiB instance limit.
  R4.1: Loading and saving a full 4 MiB caller share can transiently hold about 12–16 MiB per call.
  R7.1 (accepted): An uncontended fresh sent judge call reads and writes its caller share twice:
  once to commit the reservation before send, then again to record the outcome before return.
  The scripted fake measured about 430 ms of share I/O at about 3 MiB. A blind post-await write
  could erase another call's reservation (watane S434 2.3); removing the repeated share I/O
  needs a split of outcomes and budget metadata, a storage redesign requiring its own decision.
- **The page's view.** `activity` is page-only and returns no claim, basis, request key or
  verdict (`logic/src/lib.rs`, `wit/activity.wit`).
  The aggregate is not protected against suppression when its registry is full.
  R6.1 (accepted): A full-share caller can attempt new ids without hitting the sent or open-call
  budgets. It loads its share for each refusal; it writes `last-problem` only when its value
  differs from `share-full`. The remaining load is unbounded by those budgets.
  R5.1 (accepted): A caller with a full 4 MiB share can replace a `missing-credential` or
  other page notice with `share-full` on each new call. The notice does not name
  the caller; the next fresh failed call records its own cause. A per-caller notice is
  outside this slice.

## Not designed yet

- F-LOOK-1: the page follows the shared UI kit as attitudes designs it; no section of its own.
