---
name: body
description: Ask Body who you are working for, what any agent has remembered, how busy this Mac is and which machine should run a job, or run, look at and drive the Body app by command. Use at the start of a task, before heavy work, before asking the person something they may have answered already, or when asked to set up, change, check or fix Body.
---

# Body

Body is a local resident that gives every agent on this Mac the same understanding of the person, their machines and what has been remembered. The `body` command does everything the app does. Add `--json` to any command that answers. `body describe --json` lists every command, request and exit code of the installed version.

## Use it while you work

```sh
body context
body recall deploy worker
body read ID
body now
body place windows android
body remember "The fact, why it matters and when to use it" --title "Short title"
```

- Run `context` when the chat did not begin with a note from Body. It is short on purpose.
- Run `recall` before asking the person something. Read an entry in full before relying on it, and check anything it says about files.
- Run `now` before a build, an emulator or a large test run. When it says Overloaded, use `place` to pick another machine, or wait.
- Remember one fact in each entry. The same title replaces the earlier version. Passwords and keys are refused: remember where they are kept instead.

## Change it

Read first, and change only what the person asked for.

```sh
body me
body settings list
body settings get machines.attic
body settings set machines.attic.can docker,always-on --dry-run
body settings apply changes.json --dry-run
body trash
body restore ID
```

Ask the person before changing who they are (`body me --set`), forgetting a memory or turning the resident off. Every change to a file keeps the earlier version in the trash.

## Look at it and drive it

```sh
body shot now.png --page now --theme dark
body shot --tree --page memory --do "type yoke" --do "key down"
body window show memory
body window tree
body window press new
body window shot window.png
```

- Start with `body shot --tree`. It opens no window and prints the name of everything that can be pressed, in brackets.
- `body window` drives the window the person sees. It stays behind their work. Use `--front` only when they ask to see it.
- Presses are real, in `shot` too. To practise, set `BODY_HOME` to an empty folder and run `body serve` there.

## When something is wrong

1. `body status` shows whether the resident is running, files it could not read, recent errors and the window.
2. `body logs` shows what the resident has said.
3. `body restart` starts it again. Memories and settings are files, so nothing is lost.

Exit codes: 1 failed, 2 not understood, 3 refused, 4 not found, 5 not running. The message says what to do next.
