# Body

One understanding of you and your machines, for every agent.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/now-dark.png">
  <img src="docs/now-light.png" alt="Body showing how busy this Mac is, with an hour of processor, load and memory, and which projects and agents are using it">
</picture>

Claude Code remembers one thing, Codex another, and none of them know your machine is already on its knees. Body is a small native resident that reads what is already on your machine and answers for all of them:

- **Who you are** and how you like to work.
- **What has been remembered**, by any agent, in any project. One search across all of it.
- **What this machine can take right now**, and which project and agent is using it.
- **Your other machines**, what they can do, and which one should run a job.
- **What is connected**: MCP servers by agent, installed tools, [Executor](https://executor.sh) and its apps, and Yoke.

Body is not an agent and has no model in it. You keep working in T3 Code, Claude Code, Codex or whatever you like.

```console
$ body now
studio-mac: Apple M1 Max, 10 cores, 64 GB, macOS 27.3
Overloaded: load is 40 on 10 cores. Do not start builds, emulators, browsers or large test runs here. Use another machine, or wait.
- Google Chrome, started by Claude Code: 2.7 cores, 281 MB
- rustc in lighthouse, started by Claude Code: 1.1 cores, 726 MB

$ body place windows
Use thinkpad: not known to be online; has windows; 16 cores; 24 GB.
```

## Install

Body runs on an Apple silicon Mac with macOS 15 or later, and on [Omarchy](https://omarchy.org) on a 64-bit Intel or AMD machine. It is made and tested on macOS 27 and Omarchy 4.6. No other Linux is supported. There is no download yet, so you build it. You need [Blood 0.0.19](https://github.com/anomalyco/blood/releases/tag/v0.0.19), Clang 16 or later and [rustup](https://rustup.rs). The first build takes about ten minutes.

```sh
git clone https://github.com/wlkr-si/body && cd body
tools/install
```

That links the `body` command into `~/.local/bin` and starts the resident, now and at every login. `body down` undoes the last part. Body itself goes in:

| | Body | What starts it at login |
| --- | --- | --- |
| Mac | `~/Applications/Body.app` | `~/Library/LaunchAgents/si.wlkr.body.plist` |
| Omarchy | `~/.local/share/body`, with an entry in the launcher | `~/.config/systemd/user/si.wlkr.body.service` |

While the app is open it also has a figure in the menu bar, or in Omarchy's bar, that lights one bar when the machine is calm, two when it is busy and three when it is overloaded. Closing the window leaves the figure there. Omarchy puts new figures behind the arrow in its bar until you pin them. If you use a Mac utility that quits apps when their last window closes, the figure goes too. The resident keeps running.

Then give it to your agents:

```sh
body connect claude
body connect codex
```

For anything else that speaks MCP, including T3 Code, the server is `body mcp`.

## What agents get

| MCP tool | Command | What it answers |
| --- | --- | --- |
| `context` | `body context` | Everything worth knowing before starting, kept short, with what is remembered about the project |
| `recall` | `body recall deploy worker`, `body read ID` | Memories, skills and rules from every agent |
| `remember` | `body remember "…" --title "…"` | Keeps a fact for all of them |
| `forget` | `body forget ID` | Moves one of Body's own memories to its trash; `body restore` brings it back |
| `machine` | `body now` | How busy this machine is, and with what |
| `where_to_run` | `body place android windows` | Which machine fits a job, and why the others don't |

`body trend`, `body fleet`, `body links`, `body stack`, `body me`, `body trash` and `body status` cover the rest of what the app shows.

## Everything works from a terminal

An agent can set Body up, use it, look at it and fix it without touching the mouse or the screen. `body describe` lists every command, request and exit code, and `body skill` prints a [short guide](skills/body/SKILL.md) for agents.

| To do this | Run |
| --- | --- |
| Say who you are | `body me --set -` and give it the text |
| Change any setting | `body settings list`, then `body settings set machines.attic.can docker,always-on` |
| Change many at once, all or none | `body settings apply changes.json` |
| See what a change would do first | Add `--dry-run` to any command that changes a file |
| Undo | `body trash`, then `body restore ID` |
| Find out what is wrong | `body status` shows files Body could not read, recent errors and the window; `body logs` shows the rest |
| Stop, start and restart it | `body down`, `body up` and `body restart` |
| Take a picture without opening a window | `body shot memory.png --page memory --theme dark` |
| Read a page instead of looking at it | `body shot --tree --page fleet` |
| Try something without opening a window | `body shot --tree --page memory --do "type deploy worker" --do "key down"` |
| Open the real window behind your work | `body window show memory` |
| Use the real window | `body window tree`, then `press`, `type`, `key`, `scroll`, `wait`, `shot` or `hide` |

Nothing takes the mouse or keyboard, and only `body window show --front` takes the front. No command stops to ask a question. Nothing you have told Body is ever deleted, so there is no `--yes`. Commands that answer take `--json`, errors included, and each kind of error has its own exit code. Asking for something that is already so succeeds and says `"changed":false`.

Steps press the real buttons and change your real memories. To practise, set `BODY_HOME` to another folder and run `body serve` there.

## What it reads

Body never copies your files. It reads them where they are and notices when they change.

| Source | Where |
| --- | --- |
| Claude Code memories | `~/.claude/projects/*/memory` |
| Codex memories | `~/.codex/memories` |
| Skills | `~/.claude/skills`, `~/.agents/skills`, `~/.codex/skills`, `~/.config/opencode/skills`, `~/.gemini/skills` |
| Rules | Each agent's own instructions file |
| MCP server names | Claude Code, Codex, OpenCode, Cursor, Gemini, Antigravity and T3 Code settings |
| Other machines | `tailscale status`, if you use Tailscale |

Its own folder is `~/.body`, plain files you can edit by hand or by command. Body follows either:

| File | What it is |
| --- | --- |
| `me.md` | Who you are and how to work with you. Agents get it word for word. |
| `fleet.json` | What each machine is for, what it can do and how to reach it |
| `body.json` | More folders to read, projects whose preferences apply everywhere, and files to point agents at |
| `memory/` | What was remembered through Body, one Markdown file for each fact |

[examples/home](examples/home) has one of each.

## Private by default

- Nothing leaves the machine. There is no account, no telemetry and no network listener. Requests go through a Unix socket in a folder only you can open. The window listens on a second one in the same folder, so other programs you run can read and press what is in it.
- Body needs no macOS permissions and no root on Linux. On a Mac it never opens your Desktop, Documents, Downloads, cloud folders or other drives to work out where a project lives, and on Linux it never opens cloud or network drives. If you add a folder in one of those as a source, macOS asks you once.
- From agent settings Body reads server names and whether they are on. Commands, addresses, headers and keys are never passed on.
- Body refuses to remember anything that looks like a key, and hides anything that looks like one in what it reads. That is a safety net, not a vault: it knows common key shapes and will miss others.
- Any agent you connect can read every memory Body can. Connect the ones you trust with that.

## Fast

Measured with 383 memories and 136 skills. The Mac was busy at the time and the Omarchy machine was not, so this does not compare the two. [How these were measured](docs/performance.md).

| | M1 Max, macOS | Ryzen AI 7 PRO 450, Omarchy |
| --- | --- | --- |
| Full briefing for an agent | 0.16 ms | 0.03 ms |
| Search across everything | 2.3 ms | 0.4 ms |
| `body now`, start to finish | 6.7 ms | 0.7 ms |
| Resident memory | 14 MB | 6 MB |
| Resident processor use at rest | 0.15% of one core | 0.10% of one core |

## Limits

- Body runs on one machine. It knows whether your other machines are online and what you said they can do. It does not know how busy they are, and it does not run anything on them.
- On a Mac, processor use by processes that belong to macOS or another user shows as one line. On Linux that line holds the kernel and programs that came and went between two readings.
- [Blood](https://blood-lang.org) and [Rune](https://github.com/anomalyco/rune) are both pre-release. Body uses neither Blood's cryptography nor its TLS.

## Inside

The engine, command line, MCP server and resident are one Blood program. The window is Rust, drawn by Rune. [How it fits together](docs/architecture.md).

Found something wrong? [Open an issue](https://github.com/wlkr-si/body/issues). MIT licensed.
