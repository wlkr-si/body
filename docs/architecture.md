# How Body fits together

```
agents ── MCP ──┐
you ── command ─┼── body.sock ── resident ── engine ──┬── probe    the macOS kernel
Body.app ───────┘                                     ├── shelf    memories, skills, rules
                                                      ├── links    agent settings, Executor, Yoke
                                                      └── fleet    fleet.json and Tailscale
```

| Folder | Language | What it holds |
| --- | --- | --- |
| `core/` | Blood | Decisions with no files, clock or network: judging how busy a machine is, search, placing a job, writing the briefing, hiding keys |
| `probe/` | Blood | Processor, memory, disk, heat, battery and processes, straight from the kernel |
| `engine/` | Blood | Reads files, keeps state and answers requests |
| `cli/` | Blood | The `body` command, the MCP server, the resident and login setup |
| `app/` | Rust and Rune | The window and menu bar item |

## One request, one answer

Every surface sends the same thing: one line of JSON with an `ask` field, answered with one line of JSON.

```sh
body ask '{"ask":"place","needs":["windows"],"heavy":true}'
```

The app cannot do anything the command line cannot. If the resident is not running, the `body` command answers by itself; it only loses the history.

## The resident

One process and one loop. It takes a reading every five seconds, keeps 24 hours of them in memory and writes them to disk every five minutes, 16 bytes each. Anything that can be slow, such as Tailscale, Executor or asking 30 tools for their version, happens on a second thread, so a request never waits for it.

## Judging a machine

A machine is overloaded when load is at least 2.5 for each core, when memory is critically short, when the machine is slowing down to cool off, or when less than 5% of the disk is free. Load average lags, so Body does not trust it alone: if load is falling and the processor has averaged under 70% for the last minute, the machine reads as busy and settling. With ordinary load, a processor that has averaged at least 80% also reads as busy.

## Who is using it

Body adds up processor time for each process between two readings, then walks up from the process to its parents. The nearest working folder gives the project, following Git worktrees back to their repository. The nearest agent or app gives who started it. That is how a compiler becomes "rustc in lighthouse, started by Claude Code".

## Search

A few hundred small files fit in memory, so there is no index to build or go stale. Body checks which files changed, reads only those and scores every entry by how rare each word is and where it appears. Memories come before skills, and the current project comes first.

## What comes next

Body is built to live on every machine you own and act as one. The parts that shape that are already here:

- Memories are one file for each fact with a stable name, so two machines can merge them without a database.
- Every machine already has the same shape in `fleet.json`. Today the state of another machine is "not known". It becomes known when that machine runs Body and answers `now`.
- The engine has no window in it, so it can run on a server. Only `probe/` is specific to macOS.

None of that is built yet: no syncing between machines, no readings from them and nothing runs on them.
