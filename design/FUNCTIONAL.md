# System One: functional

What the mod does, for people and for other mods. Below `VISION.md`, above `TECHNICAL.md`.

## 1. Terms

| Term | Meaning |
|---|---|
| judgment | A verdict on a claim, given a basis: supports, opposes or unsettled, a score and reasons. |
| request key | The key a calling mod chooses for one judgment and keeps across restarts. |
| caller | The mod that asks, as the host names it. |
| scripted fake | The stand-in mod with the same interface that answers from a script, without a key or a network. |

## 2. Requirements

### 2.1 For the participant (serves V2, V3)

- **F-KEY-1** The participant enters `jev.key` in a vault and configures a gateway route for
  `api.typesafe.ai`. System One requests that host in its gateway call scope, sends Jev through the
  gateway, sets no credential header, and never reads the key. Its page and C8 replies never show
  the key. The participant sees the gateway and host scope at install.
- **F-GRANT-1** When the participant installs a mod that imports a System One interface, the
  consent names it ("lets this mod ask your judge, which uses your key"). Withdrawing that grant
  stops the mod's calls at once.
- **F-TRY-1** On the page, the participant picks one of Jev's query types, fills its inputs,
  sends it, and sees the typed result or the refusal and its cause. In a preview it runs
  against the scripted System One fake without a gateway. The real mod's preview uses the
  gateway's scripted fake; an unscripted gateway returns `judge-unavailable`.
- **F-LOOK-1** The page uses the collection's shared UI kit (`../attitudes`): it looks like the
  other mods, minimal and modern.
- **F-SEE-1** The app's manager page lists the mods that may ask (its `Used by`), and the page
  lists recent requests by mod, without their content.

### 2.2 For a mod that asks (serves V1)

- **F-JDG-1** A granted mod asks for a judgment of a claim on a basis it gives, with a request key it chose, and gets the verdict, score and reasons as the result of that one awaited call. The caller needs no poll or timer.
- **F-JDG-2** Asking again with the same caller and request key returns the recorded result without judging or spending the key again, even after watane restarts. Changed fields under that key are refused. A result is retained for 48 hours after the result; after that, a repeat is judged and charged again.
- **F-JDG-3** Every refusal names its cause; a refusal by the host (no grant, mod absent) is
  passed through as the host's, never hidden. Gateway `not-in-scope` becomes `consent-refused`,
  `missing-credential` becomes `no-account`, and `vault-unavailable`, `bad-request` and
  `upstream-failure` become `judge-unavailable`. No C12 error text or credential is passed on.
- **F-JDG-5** Each caller has at most 32 open judge calls and 256 newly judged requests in 24 hours.
- **F-JDG-6** A result, including a model failure, is recorded by caller and request key in this mod’s state before it is returned.
- **F-JDG-4** A verdict is advice: the asking mod shows it in its own agent voice and never uses
  it to approve anything.

### 2.3 For makers (serves V4)

- **F-MAKE-1** A scripted fake and the contract tests ship with each interface, so a consumer
  builds and previews without a key or a network. The fake is its own mod with the same
  interface, told apart from the real one by name; a consumer changes nothing but which of the
  two it is given.

## 3. Journeys

**Deliberation asks for a judgment.** Alice installs deliberation, and the consent says it may ask
her judge, which uses her key. A question's round asks System One about each new claim with a
request key it keeps; the verdict, score and reasons come back as the result of that one call.
Watane restarts mid-round; deliberation asks again with the same key and gets the recorded result
without a second charge. (F-GRANT-1, F-JDG-1, F-JDG-2, F-JDG-6)

**Alice tries Jev and withdraws a mod.** On System One's page Alice picks a query type, fills its
inputs and sees the typed result. The manager page lists deliberation as a mod that may ask; she
withdraws its grant, and its next call is refused with the host's cause. (F-TRY-1, F-SEE-1,
F-GRANT-1, F-JDG-3)

**A maker builds a consumer.** A maker previews a new mod against the scripted fake, without a key
or a network, then swaps in the real mod and changes nothing else. (F-MAKE-1)
