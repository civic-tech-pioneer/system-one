# Done

Merged slices, oldest first (deputy skill, section 6).

### S246: the judge contract, its scripted fake, and a playground page to try it (Initiative part: collective-stack / P13, first part)

Sketched 2026-12-01 ~14:50 UTC by Deputy Rock. Builder codex (rule 3: of the last two, S244 was Claude), reviewer claude. First slice of this repository. spec-check not run: the three design documents were written today from the ledger and the human's words.
Ledger part P13 (verbatim, ledger https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md): | ST6, ST4 | system-one | P13: the judge capability: a System One mod that hosts decision-making models (Jev first), the only mod that reaches the judge, through watane's host account `judge` (the host keeps the key); it offers the judge interface of C8 to any mod granted a call to it. First its C8 contract tests and a scripted fake (verdicts per claim text, matching host 19.9), then the mod. The interface is public and costly to undo: designed once (Door C) in the slice. A verdict is content, never an approval or a boundary. | owns "decision-making models as a capability: the one mod that reaches the participant's System One models (Jev first) through the host's account, and the typed interfaces other mods call under a grant" | P11 | no | agreed, ready (system-one adopted 2026-12-01) | |
Contract C8 (verbatim): | C8 | system-one (P13) | deliberation (P6); later the checked claude-code provider | The judge capability. `start(claim, basis, optional context) -> request id`, `poll(request id)`, `cancel(request id)`; every call returns within its budget; a retry of `start` with the same request id judges once. The basis is plain text: the claim to judge (one sentence); a short list of items bearing on it, each with a stable id, its text and `for`, `against` or `context`; optionally crux answers already given, as items marked "answered by the asker". The verdict is a record the Jev mod keeps until read: `supports`, `opposes` or `unsettled`; a score in [0, 1] for "how likely the claim is true given only this basis" (0.5: the basis does not settle it; may be absent with `unsettled`); reasons as short texts, each citing the basis item ids it rests on. The Jev mod's own refusals each name their cause (over budget, unknown request id, basis refused, judge unavailable, cancelled); the host's refusal of an ungranted, withdrawn or absent call is watane's, passed through as its own case, never wrapped. A verdict is content: no consumer lets it approve a grant, an install or a consent. Reached only with watane's `Call { interface, provider }` grant (pkg 4.5). | owned by system-one: C8 contract tests and the scripted fake that passes them, before P13; P13 passes them too | agreed |
Story: ST6, Bo opens a question in deliberation; a proposer and a judge build the map. Deliberation (P6) builds on this slice's fake before the real Jev mod exists.

Outcomes:
1. The `judge` interface (C8) exists as this mod's exported WIT, designed once: it is public and costly to undo (Door C), so the foreman writes the design to the deputy before code (Q1 of design/TECHNICAL.md). It follows C8's text: start, poll, cancel; the basis shape; the verdict, score and reasons; the refusal causes.
2. Contract tests owned here run against a scripted fake of `judge` (verdicts per claim text, matching watane's scripted judge, host 19.9): a repeated start with the same request id judges once; poll before the verdict, after it, and with an unknown id; cancel; each refusal by its cause; a verdict is only content. A consumer can install the fake in a preview with `watane-dev` and build against it.
3. A granted fixture mod calls `judge` through watane's `Call` grant (pkg 4.5) on the real host and reads the verdict from its own timer; the same call from an ungranted mod is refused by the host, and that refusal reaches the caller as the host's.
4. The mod's page is a simple playground: pick the query type (`judge` for now), fill the claim and basis items, send, and see the verdict, score, reasons or the refusal and its cause, against the scripted judge in a preview. Styled like the other mods: slick, modern, minimal, from attitudes' shared UI kit (copied and checked like attitudes' consumers do). `deputy compares` it with attitudes' page before merge.

Touches: everything (new repository): `wit/`, `logic/`, `ui-src/` and `ui/`, `tests/`, `design/TECHNICAL.md` (C8's signatures once designed). Interfaces: `judge` (public, new: Door C).
Constraints: no real Jev and no key in this slice: the real Jev mod on the host account `judge` (with `judge = true` in mod.toml, its key section) and Jev's other query types are the next slice. The UI kit lives on attitudes' `slice/S243` (PR civic-tech-pioneer/attitudes#24, in review): build against it as it is there, and take it from attitudes main once S243 merges. No fakes beyond the scripted judge.

Digest: a mod can call the judge capability (C8) against its scripted fake and contract tests, and a person can try it on the playground page. Builder codex, reviewer claude; r1 2/7, r2 1/5 (stalled; last round ruled), r3 0/2 approve, user-sim ACCEPTED, adversary HELD. Merged PR #2 2026-12-01 ~21:00 UTC (rebase), ~4 h in flight (3 macOS runner cancels). Polish #4-#7; R3.1 accepted (#6). Initiative part P13: first part done; the real Jev mod is next.

### S268: the real Jev mod behind `judge` (Initiative part: collective-stack / P13, second part)

Sketched 2026-12-01 ~23:30 UTC by Deputy Scissors. Builder claude (rule 3: S266 and S267 were Codex), reviewer codex. spec-lint PASS at ffaae19 (25 warnings: cross-repo cites, spec not adopted); spec-check not run (docs one day old, S246 reviewed them).
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md, part P13 and contracts C7, C8, copied verbatim in `DONE.md` (S246); unchanged since. This part: "then the mod" of P13; VISION order of work 2.
Story: ST6. Deliberation (P6) builds on S246's fake; ST6 is done only on the real Jev mod.

Outcomes:
1. The mod declares `judge = true` and the judge's origin under `[http]` (pkg 4.2); installed, the app shows its Judge key section, and the key and origin the participant enters there reach Jev only through the host's account `judge` (C7, host 19.4). The mod never reads the key (F-KEY-1).
2. A granted mod's `start` on the real mod sends one request to Jev (`jev-latest`, typed questions, as agentic-harness's checked provider does: `provider-checked/logic/src/judge.rs`, its TECHNICAL 10) and its `poll` later reads a C8 verdict: stance, score, reasons citing basis ids. How a C8 basis maps onto Jev's questions is the foreman's design, written into `design/TECHNICAL.md` section 2; C8's public WIT does not change.
3. The same C8 contract tests that S246's fake passes pass on the real mod against watane's scripted judge (host 19.9) in a preview: retry judges once, poll before and after, unknown id, cancel, each refusal by its cause. `no-account`, an unreachable judge, and a Jev error each map to `judge unavailable` (or the cause C8 names); a host refusal passes through unwrapped.
4. The playground (F-TRY-1) runs on the real mod: in a preview it reaches the scripted judge; the manager page lists the mods that may ask and recent requests by mod, without their content (F-SEE-1). Styled as S246's page.
5. The fake stays installable for consumers (F-MAKE-1); the real mod and the fake are told apart by name, and a consumer switches by grant alone.

Touches: `logic/`, `mod.toml`, `ui-src/` and `ui/`, `tests/`, `design/TECHNICAL.md` sections 2 and 4. Interfaces: `judge` (C8) unchanged; consumes watane's account `judge` (C7) as on main.
Constraints: no host change (VISION Never). Cloud teams use the scripted judge only; no real key in CI. A run on real Jev is a deputy probe with the human's key after merge (Waiting on the human), and blocks nothing. Watane PR #328 (vault, awaiting the human) proposes moving the `judge` account and mark to a vault secret: build on main as it is; if #328 merges first, the foreman follows it (the Jev mod is its adapter pattern), and says so. Jev's other query types stay out: no story asks yet (VISION Scope).

Digest: a granted mod's `judge` call now reaches the real Jev mod (C8 contract tests pass on it in a preview against watane's scripted judge); a consumer switches from the fake to the real mod by grant alone; the playground runs on the real mod. Builder claude, reviewer codex; r1 0/1 approve, user-sim ACCEPTED (by inspection; CI preview-judge ran the real mod), adversary HELD. Merged PR #9 2026-12-02 ~01:35 UTC (rebase 987061bb), ~2 h in flight. Polish #10. Accepted risk: shared timer pool exhaustion (already TECHNICAL 4, not protected). Outcome 1 partial, accepted: `judge = true` stays commented until watane v0.1.3 reads it (after watane S267); then uncomment as upkeep. Initiative part P13: done except that mark; real-Jev probe waits on the human's key.

### S279: system-one upkeep (judge = true on watane v0.1.3, judge and guard tests, poll after an edit)

Sketched 2026-12-02 by Deputy Scissors. Upkeep lane: exempt from the size rule. Issues, guards first: #11 (core; closes collective-stack P13 outcome 1), #10, #4, #5. Left out: #7 (kit accent: waits for the Drift look the kit is getting in attitudes S262), #6 (accepted risk R3.1).
Outcomes (each issue's check):
1. #11: `mod.toml` declares `judge = true`; every watane pin in CI is v0.1.3; `watane-dev doctor` and `watane-dev test` accept the mod (CI log shows it).
2. #10: the preview_judge test asserts the scripted judge received the host's fixture key and no mod-supplied Authorization header.
3. #4: a test pins the firing-origin guard (`logic/src/lib.rs:203`): a call from another origin is refused, and the test fails when the guard is removed.
4. #5: after an unsent edit, Poll shows no verdict of the old request under the new claim text (empty or marked stale); a test pins it.
Touches: `mod.toml`, `.github/workflows/`, `logic/`, `tests/`, the playground's poll view in `ui-src/` only as far as #5 needs. Interfaces: none changed (the judge WIT stays `mods:system-one/judge@0.1.0`).
Constraints: no real Jev key needed (the scripted judge); the PR body lists `Fixes #11`, `#10`, `#4`, `#5`.
Merged 2026-12-02 PR #13. System One installs as the judge-key mod (`judge = true`, accepted by watane v0.1.3), and the playground no longer shows an old verdict under an edited claim. Closes collective-stack P13 outcome 1. Builder claude, reviewer codex (user-sim in Codex for the first time); r1 0/1 approve (P1.1 unused import: not worth an issue). ~0.8 h in flight.

### S307: system-one upkeep, playground release and look (#6, #7)

Sketched 2026-12-03 05:22 UTC by Deputy Scissors. Upkeep lane, exempt from the size rule (no story is ready on the ledger). Builder codex (rule 3: S305 is Claude, S306 Codex; Codex builds two in three), reviewer claude. spec-check: not rerun (one TECHNICAL 1 line at most).
Issues: #6 (a reload or close with a request open leaves it open 24 h: best-effort `judge.cancel` on pagehide, or record it in TECHNICAL 1 beside the 32-open rule), #7 (the playground's primary buttons and eyebrow follow the Drift house style, as the mod template now ships it, instead of the kit accent).
Outcomes (user-sim, on the real programs):
1. Closing or reloading the playground with a request open either cancels it (the next poll of that id reports cancelled) or TECHNICAL 1 says plainly that it stays open up to 24 h; the PR names which and why (#6).
2. The playground's primary buttons and eyebrow match Drift's rules (one pri button per view, tokens as they are, 4.5:1 text in light and dark) (#7). The PR body lists `Fixes #n` per issue closed.
Touches: the playground page (`ui/`, `ui-src/` if present), `design/TECHNICAL.md` 1 (only if #6 is recorded instead of fixed), `factory/tasks/`. Interfaces: none (C8 unchanged; `cancel` is already in it).
Constraints: no edits outside system-one; C8 and the host account path unchanged. `deputy compares`: the playground in light and dark at 1280 and 375 px against Drift (screenshots on the PR).
Merged 2026-12-03 PR #17 (7b407364). The playground now says truthfully that a closed or reloaded page leaves its request open until it expires 24 h after sending, and its actions and eyebrow follow Drift in light and dark. Builder codex, reviewer claude; r1 0/5 approve, deputy compare sent back D1.1 (dark border) and D1.2 (note wording), r2 0/1 approve. A1.1 reload lockout accepted (TECHNICAL 1, not protected). Polish -> #18, #19. ~1.0 h in flight.

### S326 system-one upkeep: requirement pins, a style test that reads tokens right, one mono font everywhere (upkeep lane)
Sketched 2026-12-04 02:35 UTC by Deputy Scissors. Upkeep slice (exempt from the size rule). Builder Codex (rule 3), reviewer Claude. Issues: #21 (core), #19, #18.
1. #21: a test names each id of design/FUNCTIONAL that it checks, beside the assertion that checks it; each id with no behaviour behind it is listed in the PR body, not built. Fixes #21.
2. #19: `ui-src/src/styles.test.ts` finds a token written with a space after the colon, and checks the default buttons' text contrast (`--kit-ink` on `--kit-surface`) to WCAG AA. Fixes #19.
3. #18: the eyebrow renders in the same monospace font on every platform: either the named font ships with the page, or the token names only fonts that exist. Fixes #18.
- Touches: tests, ui-src/ (styles, tests), ui/ (rebuilt). Interfaces: none change. If a token lives in the copied attitudes kit, change the page's own styles, never the kit copy (kit-sync stays green).
- Security boundary (design/TECHNICAL.md 4): untouched; the adversary is not needed unless the diff reaches it.

Done 2026-12-04 (PR #24, 783f20c7): requirement pins sit beside the assertions that prove them (trace: 8 built, F-KEY-1 claimed, F-JDG-4 untraced, both listed in the PR), the style test reads tokens with spaces and checks button contrast, and the eyebrow renders in the bundled Space Mono everywhere. Builder Codex, reviewer Claude, 2 rounds (1/6, 0/2). About 45 min in flight.

### S338 system-one upkeep: F-KEY-1 pinned, a verdict shown as advice in the asking mod's own voice (upkeep lane)
Sketched 2026-12-04 07:20 UTC by Deputy Scissors. Upkeep slice (exempt from the size rule): the trace's two open ids. Builder Claude (rule 3: S335 and S337 are Codex), reviewer Codex. Issues: #25 (core), #26 (requirement).
1. #25: a test names F-KEY-1 beside the assertion that checks it: the key and origin are entered on the manager page, can be replaced and removed, are never shown again and never reach a mod. If part has no behaviour behind it, the PR body lists it and says `Refs #25`; else `Fixes #25`.
2. #26: a consumer of the judge interface (the fixture consumer the contract tests use, or the scripted fake's example) shows a verdict as advice in its own agent voice, and the interface offers no path where a verdict approves anything; a test names F-JDG-4. The interface's docs say so for makers. F-JDG-4. Fixes #26.
- Touches: tests, the consumer fixture, docs; ui-src/ only if the manager page needs a test hook. Interfaces: none change (the WIT stays as on main).
- Security boundary (design/TECHNICAL.md 4, the key): F-KEY-1 touches it; the adversary runs if the diff reaches the key's files.

Done 2026-12-04 (PR #28, 1cc02dcc): a maker reads in the judge WIT and sees in the fixture consumer that a verdict is advice shown in the asking mod's own voice; this mod's part of F-KEY-1 is pinned, the rest is watane APP-F-86 (#25 closed as placed there). Builder Claude, reviewer Codex; 1 round (0/1). Polish #29. ~1 h in flight.

### S354 system-one upkeep: the live consumer checks the whole advice sentence (#29) (upkeep lane)
Sketched 2026-12-04 13:20 UTC by Deputy Rock. Builder Codex (rule 3: S353 Claude), reviewer Claude. Upkeep lane; exempt from the size rule.
1. #29: `tests/live_consumer.py` asserts the complete expected advice sentence of the real-mod journey, so a missing or wrong score or cited reason fails (a mutant shows it red first). Fixes #29.
- Touches: `tests/live_consumer.py` only. No behaviour or interface change. No page change: no deputy compare.

Done 2026-12-04 (PR #31, 2ed610ed): the live consumer asserts the whole advice sentence, so a wrong score or reason fails (mutant shown red). Builder Codex, reviewer Claude; 1 round (1/2, the CI constant fix checked by the deputy, no r2). Fixes #29. About 30 min in flight.

### Initiative part: async-first / M1 (ready 2026-12-11)
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/async-first.md (commit ce3917b). Builds on: A4, A5. Status: done 2026-12-11 (S355, 1d467107).
Part, verbatim: "M1: the judge on 0.2.0 answering D-AF3a: one awaited call, a charge-once record per caller and request key in the mod's own state, its per-caller budgets kept, Jev reached through the host's account until ST7b; C8's contract tests and scripted fake updated first"
Story AF3, verbatim: "Bo opens a question in deliberation, closes the page and quits watane mid-round; when he opens watane again the round goes on from its last finished step, and the judge's answer arrives without any polling". Demo: "deliberation's page on a real install, the app quit and reopened between steps (ST6's demo)".
Contract C-host2 (provider watane), verbatim: "`watane:host@0.2.0`, S434 section 1.3: host streams, `stream-sink`, `stream-producer` and `https-stream` removed; `wasi:http@0.3` to the exact hosts of a mod's grants and account-bound HTTPS for an account the host holds; sessions and toolsets as host resources with today's owner checks; `state.commit`; `timers` kept, `timer-sink.fired` async; collect and subscription functions stay sync. The memory limit only". Contract tests: "watane-dev's Harness fakes and contract tests for async functions (A5); A1's record for the concurrency, cancellation and grant-check facts of D-AF1 and D-AF4".
Contract C8-async (provider system-one), verbatim: "C8 (collective-stack) as one awaited call: a claim, its basis and a request key the caller chooses and keeps across restarts in; C8's verdict, score in [0, 1] and reasons out, or a typed error; no start, poll or timer for the caller; the same caller and key again returns the recorded result without spending budget; a call grant shown at install, withdrawable. Its form is system-one's to design in M1". Contract tests: "owned by system-one: C8's contract tests and scripted fake, updated before the mod; deliberation builds on them, not on a copy".
Hold (ledger Decisions): "**the hold** binds every mod part of this initiative. Until its own migration part starts, a project builds no new work on host streams, `https-stream`, host durable requests, or timers used to poll for an answer. Work in flight may finish; timers for other uses stay. Reason: under the clean break the human accepted (C1, watane#528), each such use is rewritten in that project's part; this carries watane's own hold (watane PLAN, 2026-12-08) to the mods. No consult found work in flight that it stops." M1 is this project's migration part and has started with this sketch.

### S355 system-one: the judge as one awaited call on watane 0.2.0 (async-first M1)
Sketched 2026-12-11 by Deputy Paper. Main line. Builder Codex, reviewer Claude. Initiative part: async-first / M1.
1. A granted mod asks the judge about a claim and its basis with a request key it chose, and the verdict, score and reasons come back as the result of that one call: no id to keep, no poll, no timer (F-JDG-1, F-JDG-4).
2. The same mod asks again with the same key, also after a restart of watane, and gets the same recorded result with no further spend of the participant's key; a different claim under that key is refused (F-JDG-2).
3. A refusal names its cause: no grant, over a caller's budget (32 open, 256 judged in 24 hours as kept now), a model failure; the host's own refusal passes through unchanged (F-JDG-3).
4. Alice installs a consumer: the consent names the judge call, and withdrawing it stops the caller's next call at once; the playground still runs a query against the scripted judge in a preview and the activity page lists requests without content (F-GRANT-1, F-TRY-1, F-SEE-1, F-MAKE-1).
- Touches: `wit/` and `fake/wit/` (judge and host copies), `logic/`, `fake/logic/` (byte-identical `lifecycle.rs`, AGENTS.md rule), `ui/`, `tests/`, `design/TECHNICAL.md` 1 and 2.
- Interfaces: changes `mods:system-one/judge` to C8-async (form designed here; start, poll, cancel go). Contract tests and the scripted fake are updated first, in the first task; deliberation M4 builds on them. Contract tests: C8's contract files (`watane-dev test --json`, `--dir fake`), then A5's async contract tests.
- Constraints: built on `watane:host@0.2.0` as merged (S448, S449); Jev through the host's account `judge` until ST7b; no start/poll/expiry, host timers or stream-sink; the charge-once record lives in the mod's own state; real Jev not used in cloud tests (watane's scripted judge only); leaves the round's durability to A6 and M4.
- First task (spec to the agreed part): bring `design/FUNCTIONAL.md` and `design/TECHNICAL.md` to M1 and C8-async before code: F-JDG-1's request id, later read and own timer become one awaited call; add ids for the per-caller budgets and the charge-once record. The budgets stay as they are now (32 open, 256 judged in 24 hours) until the human answers whether the 24-hour window stays (asked 2026-12-11; undoable). Move every CI pin of watane (`factory-ci.yml`, `preview-judge.yml`) to `v0.1.5-rc.5` (it carries A4 and A5).
- Size: medium (about 1,500 lines with tests).

Done 2026-12-11 (PR #41, 1d467107): a granted mod asks the judge in one awaited call with its own request key and gets verdict, score and reasons back; a repeat (also after a restart) returns the recorded result without spending, records kept 48 hours. Builder Codex, reviewer Claude; 4 rounds (2/9, 2/7, 1/6 then cut, 0/2). Fake suite 13.8 s (+120%). About 3.5 h in flight (PR open 11:36Z to 14:58Z). Leftovers: #42.

### S453 system-one upkeep: S355 leftovers (#42) (upkeep lane)
Sketched 2026-12-11 15:15 UTC by Deputy Rock. Upkeep slice, exempt from the size rule. Builder Codex, reviewer Claude. Issue: #42.
1. The page stops saying "No judge key yet" once a call with the key succeeds (P2.6); the user-sim red test `regress_S355_stale_no_account` goes green.
2. `register` keeps the registry when `state::get` errs (matches `Ok(None)` only) (P3.5); a refused caller with a full share sees on the activity page why it was refused (P3.6).
3. Rule 1 (`charge_stored_row`) has a test that fails without it, in both copies (P4.1); the reserve test is named for what it checks (P4.2); `state_full.json` steps carry `returns` (P3.3); `activity_of` loses its unused `now` (P3.4); "Last asked" agrees with "Last 24 hours" (r4).
4. `design/TECHNICAL.md` 4 records R4.1 beside R3.3 and R4.2 beside R2.1. The fake suite time (13.8 s after S355) does not grow, and `limit.json`'s cost is explained or cut. Fixes #42 (or `Refs` with what is left).
- Touches: `logic/`, `fake/logic/` (byte-identical `lifecycle.rs`), `fake/tests/`, `ui-src/` and `ui/` (rebuilt), `tests/`, `design/TECHNICAL.md` 4. Interfaces: none change (`mods:system-one/judge` stays as S355 merged it).
- Security boundary (design/TECHNICAL.md 4): items 2 and 4 touch its files; the adversary runs if the diff reaches the budget or key code.

Done 2026-12-11 (PR #44, 285ed0e7): the page clears 'No judge key yet' only after a fresh call with the key, a full-share refusal shows on the activity page, and the budget/replay order is tested again. Builder Codex, reviewer Claude; 2 rounds (3/5, 0/2). R5.1, R6.1, R6.2 accepted. About 1.5 h in flight. Leftovers: #42 (share cost), #45.

### S454 system-one upkeep: one share read per judge call; S453 leftovers (#42, #45) (upkeep lane)
Sketched 2026-12-11 17:10 UTC by Deputy Rock. Upkeep slice, exempt from the size rule. Builder Codex, reviewer Claude. Issues: #42 (what is left), #45.
1. A judge call reads and writes the caller's share once each, not twice; `state_full.json` and the full-share preview check get faster, and the PR states the fake suite and `preview-judge` times before and after (#42).
2. A full-share refusal writes `last-problem` only when the stored value differs (#45, R6.1's cheap option); R6.1 and R6.2 recorded in `design/TECHNICAL.md` 4 (#45).
3. `regress_S453_replay_clears_no_account` renamed to `regress_S453_replay_keeps_failure_notice` (#45).
- Touches: `logic/`, `fake/logic/` (byte-identical `lifecycle.rs`), `fake/tests/`, `tests/`, `design/TECHNICAL.md` 4. Interfaces: none change.
- Security boundary (design/TECHNICAL.md 4, who spends the key): item 1 touches the budget code; the adversary runs.

Done 2026-12-11 (PR #47, 072002a8): a judge call's share layout stays as is, with its double read/write recorded as a known limit in design/TECHNICAL.md 4 (#42 closed as not planned by deputy ruling); the S453 leftovers in #45 are fixed. Builder Codex, reviewer Claude; 1 round (0/2) after one BLOCK ruled. Adversary HELD, user-sim ACCEPTED. No new accepted risks. PR open 17:10Z to 17:41Z.

### S472 system-one: judge limits and recorded results, proven by id
Sketched 2026-12-12 by Deputy Paper. Trace lane (*core*): S355 built both, no test names them; the main line (ST7b P26) waits on gateway P25 and watane P24b. Builder Codex, reviewer Claude. Size exempt: a pin slice, plus any gap it finds.
1. A caller with 32 open judge calls is refused a 33rd, and one with 256 newly judged requests in 24 hours is refused the next new one, each with its cause; a repeat of a recorded key is not counted as new (F-JDG-5).
2. Every result, a model failure included, is in this mod's state under caller and request key before the call returns, and a repeat after a restart returns that record (F-JDG-6).
3. A test names each id it checks; an id found with no behaviour behind it is built here.
- Touches: `fake/tests/`, `tests/`, `design/TECHNICAL.md` 4 (known limits only). Interfaces: none (the public `judge` WIT unchanged).
- Constraints: Fixes #48.

Done 2026-12-12 (PR #50, a31a5b06 rebase; Fixes #48). Digest: tests now name F-JDG-5 and F-JDG-6: per-caller limits and recorded results (verdicts and model failures replay after a restart). Builder Codex, reviewer Claude, 1 round (0/3); polish #51. About 40 minutes in flight. Trace lane (core).

### Initiative part: collective-stack / P26 (the Jev mod through the gateway, ST7b)
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md (commit d1d1434). Copied 2026-12-13 by Deputy Rock. Story ST7b: Alice's judge reaches Jev through her gateway; the Jev mod never reads `jev.key`. Builds on P25 (gateway, merged gateway#6 7bed375, `mods:gateway@0.1.0`) and P24b (watane, in v0.1.5-rc.8). Line, verbatim:
| ST7b | system-one | P26: the Jev mod sends its Jev requests through `secrets:gateway` `send` (C12) under a call grant and a request scope naming `api.jev.ai`, never reading the key and setting no `Authorization` of its own; each C12 error mapped to a refusal cause of C8, so C8 is unchanged for deliberation, triage and rating; the scripted judge keeps previews working; the ST7b demo: the triage top or deliberation on real Jev through the gateway on a real install | owns "the one mod that reaches the participant's System One models (Jev first) ..." (wording change proposed, Open questions) | P25, P24b | no | agreed 2026-12-12; vision wording approved by the human 2026-12-12 (applied with the slice through spec-change); waits on P25, P24b | |
Contracts, verbatim:
| C8 | system-one (P13) | deliberation (P6); later the checked claude-code provider | The judge capability. `start(claim, basis, optional context) -> request id`, `poll(request id)`, `cancel(request id)`; every call returns within its budget; a retry of `start` with the same request id judges once. The basis is plain text: the claim to judge (one sentence); a short list of items bearing on it, each with a stable id, its text and `for`, `against` or `context`; optionally crux answers already given, as items marked "answered by the asker". The verdict is a record the Jev mod keeps until read: `supports`, `opposes` or `unsettled`; a score in [0, 1] for "how likely the claim is true given only this basis" (0.5: the basis does not settle it; may be absent with `unsettled`); reasons as short texts, each citing the basis item ids it rests on. The Jev mod's own refusals each name their cause (over budget, unknown request id, basis refused, judge unavailable, cancelled); the host's refusal of an ungranted, withdrawn or absent call is watane's, passed through as its own case, never wrapped. A verdict is content: no consumer lets it approve a grant, an install or a consent. Reached only with watane's `Call { interface, provider }` grant (pkg 4.5). | owned by system-one: C8 contract tests and the scripted fake that passes them, before P13; P13 passes them too | agreed |
| C12 | gateway | system-one (P26) | `secrets:gateway` `send` on `watane:host@0.2.0`: one awaited call taking a `wasi:http` request to a host the caller's approved request scope names; the gateway adds the route's credential from the vault at each use and forwards the response; errors not-in-scope, missing-credential, vault-unavailable, bad-request, upstream-failure; a consumer's own `Authorization`, `Cookie`, `Proxy-*` refused, `set-cookie` dropped; no credential ever in an error. The scope line at install names hosts, one per line (`api.jev.ai`) | gateway-owned contract tests and a scripted fake; system-one's mapping of each error to a C8 refusal tested against the fake | agreed 2026-12-12 (gateway ACCEPT with WIDEN upstream-failure, system-one ACCEPT) |

### S492 system-one: the Jev mod sends through the gateway (collective-stack P26, C12, C8)
Sketched 2026-12-13 by Deputy Rock. Main line: ST7b's last build part. Builder Codex, reviewer Claude. The adversary runs (the mod stops holding any credential path; spec 6).
1. The Jev mod sends each Jev request through `secrets:gateway` `send` under a call grant and a request scope naming `api.jev.ai` (one host per line in `mod.toml`), setting no `Authorization`, `Cookie` or `Proxy-*` of its own and never reading `jev.key`; the install consent shows `api.jev.ai`.
2. Each C12 error (not-in-scope, missing-credential, vault-unavailable, bad-request, upstream-failure) maps to a C8 refusal cause, tested against the gateway's scripted fake; C8 is unchanged for deliberation, triage and rating (their contract tests pass as they are).
3. The scripted judge still serves previews with no gateway and no key.
4. The vision sentence the human approved on 2026-12-12 (ST7b-Q2: "never a key in this mod: the gateway adds it"; consumes C12 instead of the host account `judge`) is applied through spec-change, with FUNCTIONAL and TECHNICAL following.
5. The ST7b demo: the triage top or deliberation on real Jev through the gateway on a real install. Needs a watane release carrying S491 (watane#723, PR #726); until then the last task records it as pending and the slice may merge on outcomes 1 to 4.
- Touches: the Jev mod's source, `mod.toml`, tests and specs in this repository. Interfaces consumed: `secrets:gateway` send (C12, as built: whole-body records, option (a), approved by the human 2026-12-13 on gateway#8), C8 provided unchanged.
- Constraints: build against the gateway's scripted fake (`mods:gateway@0.1.0`); no change to C8; P24c (retire `judge` in watane) is not this slice.
- spec-check: not run; the first task applies the approved vision wording.

Done 2026-12-13 (PR #57, c8e6ae95 rebase). Digest: the Jev mod sends through the gateway (`mods:gateway/send@0.1.0`, built from VISION's `secrets:gateway` send C12), never reads a key, maps each C12 error to a C8 cause; the page explains missing-credential and not-in-scope. Outcome 5 (real-install ST7b demo) pending: waits v0.1.5-rc.9 (watane S491). Builder Codex, reviewer Claude; 3 rounds (r1 1/7, r2 1/4, r3 0/1); adversary HELD, user-sim ACCEPTED 1-4. Polish: #58. About 2 h in flight.

### S505 system-one upkeep: S492 and S475 polish (#58, #54)
Sketched 2026-12-13 by Deputy Scissors. Upkeep lane (size rule exempt): system-one has no slice in flight; its main line waits on the human's rc.9 Mac test. Builder Codex, reviewer Claude.
1. The preview's import guard checks the built component's imports (`wasm-tools component wit logic.wasm`) against an allow-list, so an `include`, a named or multi-line import, or a raw `wasm_import_module` extern fails it (#58, core for the guard).
2. `error_cases` runs in one preview with distinct ids instead of five, and AGENTS.md states the gate time; `tests/destination.json` no longer duplicates `full.json` (#58).
3. TECHNICAL 2 names both once-flags in R-fake.1, gives R-fake.2 its reason, keeps the known-limits paragraph at the end of section 2, and the runner says why step 33 matters (#54; polish).
- Touches: `tests/`, `fake/tests/`, `AGENTS.md`, `design/TECHNICAL.md` 2. Interfaces: none.
- Constraints: each issue's text is its check; PR body `Fixes #58 #54` (Refs for any left in part).

### Initiative part: collective-stack / P26: built (S492), the ST7b demo (outcome 5): v0.1.5-rc.9 is out (2026-12-13); the demo runs with the human's rc.9 Mac test (watane PLAN, Waiting on the human: key paste and grant approval)
Done 2026-12-14 (PR #60, rebase, b62e8474; builder Codex, reviewer Claude, 2 rounds: 1/6, 0/3). Digest: the import guard reads the resolved component WIT graph and compares depth-one binary imports exactly against the allow-list (F1.1; adversary R1.a not accepted, fixed); one preview for error cases (57 s to 11 s). Adversary r2 held on the guard; a pre-existing substring scope check breached: #63 (guard). Spec-decision risks: #61. Polish: #62. ~2.5 h in flight.

### S509 system-one upkeep: the gateway-scope check cannot be fooled (#63, #62)
Upkeep lane. Issues: #63 (guard: S505 r2 adversary breach of a pre-existing check), then #62 (polish). Smaller than the size rule: a guard on the manifest check that keeps system-one's gateway grant to `api.jev.ai`.
1. A `mod.toml` that keeps the exact gateway scope in a comment and widens the real `request_scopes` (or the `judge` or `[http]` lines) fails `tests/preview_judge.py` `manifests()`; the exact manifest passes (#63; red test first, as #63 describes). TECHNICAL 4, "The key".
2. Each item of #62 holds as its issue states it, or the PR says which it leaves and why (`Refs`).
- Touches: this repository only (`tests/`, `check.sh`, `fake/tests/`, `factory/tasks/`). Interfaces: none changed.
- Constraints: #61 (instance types behind import names; no publisher pin for `mods:gateway`) is out: it waits for a deputy spec decision.
- Protects: guard (#63), polish (#62).
Done 2026-12-14 (PR #65, rebase, 22da2bcb; builder Codex, reviewer Claude, 1 round: 0/6). Digest: manifests() parses mod.toml with tomllib and requires the exact gateway scope, judge and [http] lines; #62 polish done. Adversary held on the real key boundary; pre-existing textual fake check: #66 (guard). Polish: #67. ~1 h in flight.

### S510 system-one upkeep: the fake cannot hide a gateway import, and the gateway is pinned to its publisher (#66, #61, #67)
Upkeep lane. Issues: #66 (guard: S509 r1 R-S509.1), #61 (core: S505 r2 adversary risks, decided below), then #67 (polish). Exempt from the size rule (upkeep; guards on TECHNICAL 4 "The key").
1. A fake whose `world.wit` reaches `mods:gateway/send` through an `include` fails `tests/preview_judge.py` `manifests()`; the exact fake passes (#66; the adversary's red test first). The check reads the resolved fake world, not its text.
2. `deps.json` names the publisher of `mods:gateway` (pkg TECHNICAL 4.3: `Provider { slug, publisher }`), so a gateway from another publisher is refused; a test shows a provider under another publisher key is refused, and the preview and gate still pass with the real gateway (#61 part 2). If pinning needs a gateway release or a lock the factory does not have, stop with `BLOCKED S510` and what is missing.
3. TECHNICAL 4 "The key" records that the binary guard compares import names, not instance types, because the host's component linker type-checks each import at instantiation (#61 part 1, deputy decision below).
4. Each item of #67 holds as its issue states it, or the PR says which it leaves and why (`Refs`).
- Touches: this repository only (`tests/`, `deps.json`, `design/TECHNICAL.md`, `factory/tasks/`; `fake/` only if a fixture needs it). Interfaces: `deps.json` gains a publisher (the provider interface is unchanged).
- Protects: guard (#66, #61), polish (#67).
Done 2026-12-14 (PR #69, rebase, b506301a; builder Codex, reviewer Claude, 1 round: 0/4). Digest: a fake that reaches mods:gateway/send through an include or any resolved-world path now fails the preview judge; TECHNICAL 4 records the name-only binary guard (linker type-checks); #67 polish done. Outcome 2 (publisher pin) moved to #70. Polish: #71. Gate 187 s, CI gate 8m15. About 2 h in flight.

### S517 system-one: upkeep (S510 polish, R-S510.1 spec line)
Sketched 2026-12-14 by Deputy Scissors. Upkeep lane (exempt from the size rule). Builder Codex, reviewer Claude.
1. The S510 AC1 test pins the resolved-world check: a gateway import that reaches the world through an included world is found, and a world.wit that does not name gateway/send textually is still checked; the text-search mutant fails it (P1.1, guard).
2. preview_judge names the fake when fake/mod.toml does not parse (P1.2), prints one notice after either node_modules branch with a symlink case in tests (P1.3), and a wasm-tools failure shows its stderr (P1.4).
3. design/TECHNICAL.md 4 "The key" carries R-S510.1 as #71 words it. Fixes #71.
- Touches: `tests/`, `design/TECHNICAL.md` 4.
- Constraints: no change to the gate's verdicts or to logic/; #70 (pin gateway's publisher) waits for a gateway release and is not part of this slice. Protects: guard (P1.1), polish (rest).
Done 2026-12-14: system-one#73 merged e099848f (Fixes #71). A failing wasm-tools call can no longer pass as a guard verdict: it raises its own WasmToolsError. Builder Codex, reviewer Claude, 2 rounds (1/4, 0/3). Polish: #74.

### S551: system-one upkeep (#61, #77, #74)
Upkeep lane. Sketched 2026-12-15 by Deputy Scissors, without a spec-check (upkeep: each item is its issue's own check). Builder Codex, reviewer Claude.
1. Core first: #61 item (1): the binary import guard must check the instance types behind a mod's imports, not only their names, with an adversary-style test that a renamed import of the wrong type is refused. Item (2), the gateway publisher pin, stays with #70 (waits for a gateway release). Then #77: F-KEY-1's changed definition: check the build meets the new words, a test names the id, or report on the issue that no behaviour is behind it.
2. Then #74 (S517 r2 polish P2.1 to P2.3, A2.1).
- Touches: system-one's guard (the binary import check), its tests, `design/TECHNICAL.md`. Interfaces: none changed.
- Protects: guard (#61), core (#77), else polish. The adversary runs on the guard change.
- PR body: `Fixes #<n>` for each issue fixed, `Refs #61` (item 2 stays open with #70).
- Done 2026-12-15 (PR #81, rebase ab270eb3; builder Codex, reviewer Claude, 2 rounds: r1 1/3 (adversary BREACHED 1: resources compared by a bare name), r2 0/0 (adversary HELD, user-sim ACCEPTED); about 1 h from dispatch to merge). Digest: the binary import guard now checks the instance types behind each allowed import, resources by owning interface and name, and refuses a same-named import of another type, naming the import and member; F-KEY-1 pinned; S517 polish done. #61 item 2 stays with #70.
