# System One: functional

What the mod does, for people and for other mods. Below `VISION.md`, above `TECHNICAL.md`.

## For the participant

- **F-KEY-1** The participant installs System One, enters the model's key and origin on its
  manager page (watane's Judge key section), and can replace or remove them. The key is never
  shown again and never reaches a mod.
- **F-GRANT-1** When the participant installs a mod that imports a System One interface, the
  consent names it ("lets this mod ask your judge, which uses your key"). Withdrawing that grant
  stops the mod's calls at once.
- **F-TRY-1** On the page, the participant picks one of Jev's query types, fills its inputs,
  sends it, and sees the typed result or the refusal and its cause. In a preview it runs
  against the scripted judge.
- **F-LOOK-1** The page uses the collection's shared UI kit (`../attitudes`): it looks like the
  other mods, minimal and modern.
- **F-SEE-1** The app's manager page lists the mods that may ask (its `Used by`), and the page
  lists recent requests by mod, without their content.

## For a mod that asks

- **F-JDG-1** A granted mod asks for a judgment of a claim on a basis it gives, and gets a
  request id at once. It reads the verdict later with that id, for example from its own timer
  while its page is closed.
- **F-JDG-2** Asking again with the same request id judges once.
- **F-JDG-3** Every refusal names its cause; a refusal by the host (no grant, mod absent) is
  passed through as the host's, never hidden.
- **F-JDG-4** A verdict is advice: the asking mod shows it in its own agent voice and never uses
  it to approve anything.

## For makers

- **F-MAKE-1** A scripted fake and the contract tests ship with each interface, so a consumer
  builds and previews without a key or a network. The fake is its own mod with the same
  interface, told apart from the real one by name; a consumer changes nothing but which of the
  two it is given.
