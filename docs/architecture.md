# How Body fits together

```
agents ── MCP ──┐
you ── command ─┼── body.sock ── resident ── engine ──┬── probe    the macOS kernel
Body.app ───────┘                                     ├── shelf    memories, skills, rules
   │                                                  ├── links    agent settings, Executor, Yoke
window.sock ── body window                            └── fleet    fleet.json and Tailscale
```

| Folder | Language | What it holds |
| --- | --- | --- |
| `core/` | Blood | Decisions with no files, clock or network: judging how busy a machine is, search, placing a job, writing the briefing, hiding keys |
| `probe/` | Blood | Processor, memory, disk, heat, battery and processes, straight from the kernel |
| `engine/` | Blood | Reads files, keeps state and answers requests |
| `cli/` | Blood | The `body` command, the MCP server, the resident and login setup |
| `app/` | Rust and Rune | The window and menu bar item |
| `vendor/` | Blood | Psychoscript, unchanged apart from where it finds `regex`; its package cannot be fetched by commit because its workspace is in a subfolder |

## One request, one answer

Every surface sends the same thing: one line of JSON with an `ask` field, answered with one line of JSON.

```sh
body ask '{"ask":"place","needs":["windows"],"heavy":true}'
```

The window has no powers of its own: whatever it can do, a request can do. A request that changes a file takes `"dry":true` to say what it would do. A refusal comes back as `{"error":"…","code":"not-found"}`, and the code sets the command's exit code. `body describe` prints both lists from the same tables the program runs on. If the resident is not running, the `body` command answers by itself; it only loses the history.

## Seeing and pressing the window

Rune can describe and drive a window over a socket, so Body uses that and adds no protocol of its own. The app listens at `~/.body/run/window.sock`, which only you can open. `body window tree` reads the elements, and `press` clicks one by its key through Rune, so the pointer never moves and the window never comes forward.

`body shot` starts a second copy of the app with no window, takes the same steps through the same code, writes the picture and ends. It sends real requests to the resident.

`body window raw METHOD PARAMS` passes anything else straight to Rune, such as `record.start` or `a11y.audit`.

## Changing and undoing

Body never deletes. Replacing or forgetting a memory, or changing who you are, moves the earlier file to `~/.body/trash` with the time in its name. Restoring moves it back and puts whatever it replaces in the trash, so a restore can be undone too.

Settings are `body.json` and `fleet.json` seen as one list of keys. The list is built from the structures the program reads, so a setting cannot exist without a key. A change is checked against both files before either is written, and a file Body cannot read is never written over.

## The resident

One process and one loop. It takes a reading every five seconds, keeps 24 hours of them in memory and writes them to disk every five minutes, 16 bytes each. Anything that can be slow, such as Tailscale, Executor or asking 30 tools for their version, happens on a second thread, so a request never waits for it.

## Judging a machine

A machine is overloaded when load is at least 2.5 for each core, when memory is critically short, when the machine is slowing down to cool off, or when less than 5% of the disk is free. Load average lags, so Body does not trust it alone: if load is falling and the processor has averaged under 70% for the last minute, the machine reads as busy and settling. With ordinary load, a processor that has averaged at least 80% also reads as busy. Under 10% of disk free changes the advice but not the reading.

## Who is using it

Body adds up processor time for each process between two readings, then walks up from the process to its parents. The nearest working folder gives the project, following Git worktrees back to their repository. The nearest agent or app gives who started it. That is how a compiler becomes "rustc in lighthouse, started by Claude Code".

## Running a script

A script runs in a short-lived `body` process, never in the resident. Psychoscript has no files, network or processes of its own, so `cli/run.blood` hands it five things: `body`, `run`, `read`, `write` and `list`. Every path is followed link by link and checked before anything is opened. Programs run inside a macOS sandbox that cannot write in Body's folder, reach its socket or open a folder macOS guards. Scripts for a chat run side by side, each in its own process, so one that breaks or hangs cannot stop the chat.

## Folders it leaves alone

macOS asks before a program looks in Desktop, Documents, Downloads, cloud folders and other drives. Agents often name projects there, so Body takes the project's name from the agent's own notes and never looks. `core/guard.blood` holds the list.

## Search

A few hundred small files fit in memory, so there is no index to build or go stale. Body checks which files changed, reads only those and scores every entry by how rare each word is and where it appears. Memories come before skills, the current project comes first, and anything scoring under a tenth of the best match is left out.

## What comes next

Body is built to live on every machine you own and act as one. The parts that shape that are already here:

- Memories are one file for each fact with a stable name, so two machines can merge them without a database.
- Every machine already has the same shape in `fleet.json`. Today the state of another machine is "not known". It becomes known when that machine runs Body and answers `now`.
- The engine has no window in it, so it can run on a server. Only `probe/` is specific to macOS.

None of that is built yet: no syncing between machines, no readings from them and nothing runs on them.
