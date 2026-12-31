# Body

One understanding of you and your machines, for every agent.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/now-dark.png">
  <img src="docs/now-light.png" alt="Body showing how busy this Mac is, with an hour of processor, load and memory, and which projects and agents are using it">
</picture>

Every agent has its own copy of your rules, and none of them know your machine is already on its knees. Body is a small native resident that keeps one set of rules for all of them and answers for your machines:

- **Who you are** and how you like to work.
- **Your rules**, written once and kept current for every agent.
- **How busy this machine is**, and which project and agent is using it.
- **Your other machines**, what they can do, and which one should run a job.
- **What is connected**: MCP servers by agent, installed tools, [Executor](https://executor.sh) and its apps, and Yoke.

It also holds the team of models Yoke runs, and runs small scripts that agents write for you.

Body is not an agent and has no model in it. You keep working in T3 Code, Claude Code, Codex or whatever you like.

```console
$ body now
studio-mac: Apple M1 Max, 10 cores, 64 GB, macOS 27.3
Overloaded: load is 40 on 10 cores.
- Google Chrome, started by Claude Code: 2.7 cores, 281 MB
- rustc in lighthouse, started by Claude Code: 1.1 cores, 726 MB

$ body place windows
Use thinkpad: not known to be online; has windows; 16 cores; 24 GB.
```

## Install

Body runs on an Apple silicon Mac with macOS 15 or later, and on [Omarchy](https://omarchy.org) on a 64-bit Intel or AMD machine. It is made and tested on macOS 27 and Omarchy 4.6. A server without a desktop can run it too, [without the window](#on-a-server). Body is built from source: there is no download. You need [Blood 0.0.21](https://github.com/anomalyco/blood/releases/tag/v0.0.21) and Clang 16 or later. A Mac also needs [Blood 0.0.28](https://github.com/anomalyco/blood/releases/tag/v0.0.28) for the window, which `blood toolchain install 0.0.28` adds beside the other. Omarchy also needs [rustup](https://rustup.rs), and its first build takes about ten minutes.

```sh
git clone https://github.com/wlkr-si/body && cd body
tools/install
```

On a machine without a compiler, copy the folder with its `build` from one of the same kind and run `tools/install --built`.

That links the `body` command into `~/.local/bin` and starts the resident, now and at every login. `body down` undoes the last part. Body itself goes in:

| | Body | What starts it at login |
| --- | --- | --- |
| Mac | `~/Applications/Body.app` | `~/Library/LaunchAgents/si.wlkr.body.plist` |
| Omarchy | `~/.local/share/body`, with an entry in the launcher | `~/.config/systemd/user/si.wlkr.body.service` |

A figure in the menu bar, or in Omarchy's bar, lights one bar when the machine is calm, two when it is busy and three when it is overloaded. It is there from login, with no window, and no Dock icon on a Mac until you open one. Click it for a small dropdown: how this machine is doing, what is using the most and which of your other machines are online. Pick a line to open the window on that page. `body glance` prints the same words.

Closing the window leaves the figure there, and if something quits the app, Body brings it back within seconds. **Quit** in the dropdown hides it until the next login, and `body settings set menu_bar off` takes it away for good.

It can still sit out of sight. When a Mac's menu bar is full, macOS keeps some icons behind its « arrow, and this can be one of them. Omarchy puts new figures behind the arrow in its bar until you pin them.

Then give it to your agents:

```sh
body connect claude
body connect codex
```

For anything else that speaks MCP, including T3 Code, the server is `body mcp`.

### On a server

A 64-bit Intel or AMD server can keep the same rules, skills and settings as your other machines. It gets everything but the window and the figure. It has been tried on Ubuntu 24.04, with processors back to 2009.

```sh
tools/deploy HOST
tools/deploy HOST BUILD_HOST
```

That builds the command in Docker, here or on `BUILD_HOST`, copies it to `HOST` over SSH and starts it. For it to run while nobody is logged in, turn on lingering there once with `sudo loginctl enable-linger`. Scripts that start programs need `bubblewrap`, which Ubuntu 24.04 blocks until you allow it in AppArmor.

## One set of rules for every agent

Each agent reads its own global file. Body can write all of them from one place: who you are, the rules you set to load always, a short list of things to read when needed, and how to ask Body for more. It writes nowhere until you turn an agent on.

```sh
body agents on claude codex gemini opencode pi --dry-run
body agents on claude codex
```

| Agent | Global file | Live facts in chats |
| --- | --- | --- |
| Claude Code | `~/.claude/CLAUDE.md` | Yes |
| Codex | `~/.codex/AGENTS.md` | Yes, once its hooks are approved: enter `/hooks` in Codex, or let Body do it with `body settings set codex_approval on` |
| Gemini and Antigravity | `~/.gemini/GEMINI.md` | No |
| OpenCode | `~/.config/opencode/AGENTS.md` | No |
| Pi | `~/.pi/agent/AGENTS.md` | No |

Body keeps to its own marked block and leaves the rest of each file as it was. `body agents off claude` takes the block out again.

You decide what loads: **always**, **when needed** or **never**, everywhere or only in the projects you name. That goes for rules, skills and the live facts. A guide that one of your always-loaded rules already names is not listed again.

```sh
body rules
body rules load rule/releases needed --project lighthouse
body rules write house-style.md --title "House style"
```

In Claude Code and Codex, a new chat is also told the facts of the moment: how much disk is left, how busy the machine is and which of your other machines are on. It is two lines, and it gives no advice:

```text
studio-mac: 412 GB of disk free. Apple M1 Max, 10 cores, 64 GB, macOS 27.3. Processor 20%, load 7.2. Memory 58% used of 64 GB.

On now: attic. Off: thinkpad.
```

After that Body stays quiet, except when the machine gets overloaded or the disk gets low, and when either is fine again. Anything limited to a project reaches only these two.

## Every machine the same

Work on one machine, sit down at another, press **Refresh** and it is set up like the first one. Machines share through a Git repository of yours. Any address Git can reach will do, on your own server or anywhere else. Start with an empty one, on the machine you call home:

```sh
body settings set shared ADDRESS
body refresh
```

Do the same on the next machine. It sends its name and waits. Accept it once, on the Fleet page at home or by command, and from then on they keep in step:

```sh
body refresh accept attic
```

| Shared | How |
| --- | --- |
| Who you are, rules, scripts, your machines and the Yoke team | Both ways |
| Skills, in the folders listed under [What it reads](#what-it-reads) | Both ways. Remove one at home to remove it everywhere. Those a machine had before it joined stay on it unless you change them |
| Settings: which agents are on, what loads, rule folders, pointers, `tools`, `yoke` and `codex_approval` | Both ways |
| What agents remember, a rule called `this-machine.md`, a skill's `.env` files, the machine's name and its other settings | Never |

It refreshes by itself about once a minute and soon after you change something in Body. If two machines changed the same thing, home wins. Whatever is replaced or removed goes to the trash of the machine it was on. Anything that looks like it holds a password or key stays where it is, and so does a rule or script that is only a link to somewhere else. Body says which. `body refresh --dry-run` shows what would move, and `body refresh --home` makes another machine home.

Name the command-line tools you want everywhere and a refresh installs the missing ones with [mise](https://mise.jdx.dev), one at a time and without root:

```sh
body settings set tools bun,go,vercel
```

If Claude Code or Codex can ask Body at home, a refresh connects it on the other machines too. It cannot bring your other MCP servers, because Body never passes on their commands or keys, so it lists the ones that are missing.

## Your Yoke team

Yoke runs a job through a team of models. Body keeps the team in `~/.body/yoke`. Open `body window show yoke` to choose who leads, who works and how many workers can run at once.

`body yoke` shows the team and the latest subscription readings T3 Code has on this machine. Before choosing a lead or assigning a batch of work, agents read `body yoke --json`. The `usage` list gives each provider's last check, the percentage used, when each limit resets and how much of its time has elapsed when T3 knows the duration. Models can share a limit. A missing reading means the usage is unknown.

To use a subscription before it resets, hover over a model or tab to its flame and click **Burn**. Every team model sharing that weekly allowance shows a gray flame. A shaded button marks the first choice wherever it appears. Click another flame to make that model first, or click the first choice again to stop. This takes effect immediately without saving other edits. You can also run `body yoke burn MODEL` with a model ID or a unique part of its name, and `body yoke burn off`. Add `--dry-run` to preview either change.

Burn puts that model first for every suitable new assignment, followed by other models on the same included allowance. The saved order, running jobs, effort ranges, account restrictions and spending limits stay in place. Burn ends at the weekly reset shown when you select it. A full limit, an unavailable model or missing usage pauses it. A reading older than 30 minutes counts as missing.

Body leaves the choice to the agent. The selection instructions are in `steps`, separate from the numbers. The team shares the selected provider, model, weekly window and deadline. Each machine checks its own T3 readings. `body yoke --json` shows `burn` as null when off, or the selection with a summary and a `paused` reason that is empty while active. `burn.models` lists the selected model first and the other team models that share its allowance on that provider. Usage percentages stay out of the saved team, shared files and chat startup note.

## Scripts

Agents can write small [Psychoscript](https://github.com/anomalyco/psychoscript) scripts that run when a chat starts, with a message, on a schedule or by hand.

```js
const { vitals } = await body("now");
return `${(vitals.disk_free / 1e9).toFixed(0)} GB free`;
```

```sh
body scripts write disk disk.js --runs "daily 09:00"
body scripts run disk
```

A script gets only the programs and folders listed for it, and Body turns it off after three failures in a row. **A listed program can read what you can and use the network**. It can write only in the script's folders and temporary folders.

## What agents get

| MCP tool | Command | What it answers |
| --- | --- | --- |
| `context` | `body context` | Everything worth knowing before starting, kept short |
| `machine` | `body now` | How busy this machine is, and with what |
| `where_to_run` | `body place android windows` | Which machine fits a job, and why the others don't |

Body leaves memories to the agents. Claude Code and Codex each keep their own, and Body neither reads nor stores them. What every agent has to know about a project belongs in that project's instructions file.

`body read`, `body trend`, `body glance`, `body fleet`, `body refresh`, `body links`, `body stack`, `body me`, `body rules`, `body agents`, `body yoke`, `body scripts`, `body trash` and `body status` cover the rest of what the app shows.

## Everything works from a terminal

An agent can set Body up, use it, look at it and fix it without touching the mouse or the screen. `body describe` lists every command, request and exit code, and `body skill` prints a [short guide](skills/body/SKILL.md) for agents.

| To do this | Run |
| --- | --- |
| Say who you are | `body me --set -` and give it the text |
| Turn an agent on or off | `body agents on codex`, `body agents off codex` |
| Change what loads | `body rules`, then `body rules load ID always`, `needed` or `off` |
| Read and fix a script | `body scripts show NAME`, then `body scripts write NAME FILE` |
| Bring this machine in step with the others | `body refresh`, and `body refresh status` to see how it went |
| Change any setting | `body settings list`, then `body settings set machines.attic.can docker,always-on` |
| Change many at once, all or none | `body settings apply changes.json` |
| See what a change would do first | Add `--dry-run` to any command that changes a file |
| Undo | `body trash`, then `body restore ID` |
| Find out what is wrong | `body status` shows files Body could not read, recent errors and the window; `body logs` shows the rest |
| Stop, start and restart it | `body down`, `body up` and `body restart` |
| Take a picture without opening a window | `body shot now.png --page now --theme dark` |
| Read a page instead of looking at it | `body shot --tree --page fleet` |
| Try something without opening a window | `body shot --tree --page fleet --do "press needs" --do "type windows"` |
| Open the real window behind your work | `body window show context` |
| Use the real window | `body window tree`, then `press`, `type`, `key`, `scroll`, `wait`, `shot` or `hide` |

Nothing takes the mouse or keyboard, and only `body window show --front` takes the front. No command stops to ask a question. What Body replaces or removes of yours goes to its trash, so there is no `--yes`. Commands that answer take `--json`, errors included, and each kind of error has its own exit code, such as 6 when something changed since you read it. Asking for something that is already so succeeds and says `"changed":false`.

Steps press the real buttons and change your real files. To practise, set both `HOME` and `BODY_HOME` to another folder and run `body serve` there.

## What it reads

Body reads your files where they are and notices when they change. It copies one only to keep the earlier version before changing it.

| Source | Where |
| --- | --- |
| Skills | `~/.claude/skills`, `~/.agents/skills`, `~/.codex/skills`, `~/.config/opencode/skills`, `~/.gemini/skills` |
| Rules | Each agent's own instructions file |
| MCP server names | Claude Code, Codex, OpenCode, Cursor, Gemini, Antigravity and T3 Code settings |
| Other machines | `tailscale status`, if you use Tailscale |
| Executor | Its local address and `executor apps list` |
| What your machines share | The Git repository you name in `shared`, if you set one |
| Yoke models and subscription usage | T3 Code's local provider cache, including model options, usage percentages, window lengths and reset times |
| Codex hook approval | `~/.codex/config.toml` |

Its own folder is `~/.body`, plain files you can edit by hand or by command. Body follows either:

| File | What it is |
| --- | --- |
| `me.md` | Who you are and how to work with you. Agents get it word for word. |
| `fleet.json` | What each machine is for, what it can do and how to reach it |
| `body.json` | Settings: what loads, which agents are on, more folders to read, and files to point agents at |
| `rules/` | Your rules, one Markdown file each |
| `scripts/` | Each script and what it may use |
| `yoke/` | Your Yoke team |
| `shared/` | This machine's copy of what your machines share. Change the real thing instead: Body writes over this one |
| `trash/` | Earlier versions |

[examples/home](examples/home) is a small made-up one.

## Private by default

- Body sends nothing off the machine unless you set `shared`. There is no account, no telemetry and no network listener. Requests go through a Unix socket in a folder only you can open. The window listens on a second one in the same folder, so other programs you run can read and press what is in it. The resident keeps in `~/.body/run` the reason it could not start the window, until the window is up. On a Mac the window also keeps a lock there, so that only one copy answers, the reason it last stopped while starting, until a start succeeds, and a picture of itself while a command is reading it.
- With `shared` set, Body uses Git to send what the table above lists to that one address, and nowhere else. Git keeps every earlier version there, so something you remove later is still in its history. Anyone who can read that repository can read your rules and skills. **Anyone who can write to it can change what your agents are told and which scripts run on your machines**, so keep it as private as the machines themselves. Until home accepts it, a machine sends only its name, and Body there shows nothing from the others. That is not a lock: the repository's own access is.
- What an agent reads from Body, in its global file, in a chat or by asking, goes wherever that agent sends its chats, usually to its model provider.
- A script's listed programs can read your files, except the folders below, and use the network. They can write only in the script's own folders and temporary folders. They cannot run Body, reach its socket, open apps or start background jobs. They can still ask a server you already run, such as Docker, to do something for them. On Omarchy the closed folders are the same personal ones, unless you list one for the script, along with cloud and network drives.
- Body needs no macOS permissions and no root on Linux. On a Mac it never opens your Desktop, Documents, Downloads, cloud folders or other drives to work out where a project lives, and on Linux it never opens cloud or network drives. If you add a source in one of those, macOS asks you once.
- From agent settings it passes on only the names of MCP servers and whether they are on. Commands, addresses, headers and keys are never passed on.
- Body refuses to save anything that looks like a key, and hides anything that looks like one in what it reads and writes for agents. That is a safety net, not a vault: it knows common key shapes and will miss others.

Outside its own folder, this is everything Body changes:

| What | When |
| --- | --- |
| Its marked block in an agent's global file, from the table above | While that agent is on: kept current after a change and about once a minute. Turning it off takes the block out, and removes the file if Body made it and nothing else is in it |
| Its own hook in `~/.claude/settings.json` and `~/.codex/hooks.json` | While that agent is on. Turning it off takes the hook out |
| Approval of its own two hooks, in Codex's `~/.codex/config.toml` | Only if you turn on `codex_approval`, which is off to begin with. Codex normally asks you to look at a new hook first. Body asks Codex itself to record the approval, for those two exact commands and no others. Just before that it checks again that you still want it and that nothing has changed. A hook you turned off in Codex stays off. Turning Codex off in Body leaves the record, which matches nothing else |
| A rule file in a rules folder you pointed it at | When you change, add, remove or restore that rule, or another of your machines did and `shared` is set |
| A skill's own folder, or `~/.agents/skills` for one this machine did not have, with links to it in `~/.claude/skills` and `~/.gemini/config/skills` if you use those agents | When another of your machines changed, added or removed that skill and `shared` is set, or when you restore one |
| Yoke's `team.json` | When you change Burn, save or restore the team, or another of your machines did and `shared` is set |
| The Git repository you named in `shared` | At each refresh with something to send |
| `~/Library/LaunchAgents/si.wlkr.body.plist`, or `~/.config/systemd/user/si.wlkr.body.service` on Omarchy | `body up` and `body restart` write it, `body down` removes it |
| `~/Applications/Body.app` and `~/.local/bin/body` | `tools/install` |
| On Omarchy, `body`, `applications/si.wlkr.body.desktop` and the `si.wlkr.body` icons in `~/.local/share`, instead of the app | `tools/install` |
| An agent's MCP settings | `body connect`, which asks the agent's own command to add Body. A refresh does the same once for Claude Code and Codex, if home has it |
| Tools, and the list of them in `~/.config/mise/config.toml` | When a refresh finds that one named in `tools` is missing. It asks `mise` to install it |
| Folders listed for a script, and temporary folders | When that script runs |
| A picture | Where you tell `shot` or `window shot` to write it. On a Mac, `shot`, `window shot` and some other `window` commands first draw one in your temporary folder, then move or remove it |
| Any file above that has an earlier version in the trash | When you bring it back with `body restore` |

If one of those agent files is a link, Body writes to the file it points at. The first time Body writes one, it keeps a copy in its trash exactly as it was, anything secret in it included. Codex's `config.toml` is the exception: Codex writes that one, and Body keeps no copy. What a script writes over is not kept.

## Fast

Measured on an M1 Max with a made-up home of 136 skills and 10 rules, when Body also read agents' memories. Omarchy is quicker still. [How these were measured](docs/performance.md).

| | |
| --- | --- |
| Full briefing for an agent | 0.16 ms |
| `body now`, start to finish | 5.7 ms |
| What a chat's start waits for, with no scripts | 5.8 ms |
| Resident memory | 6 MB |
| Resident processor use at rest | 0.13% of one core |

## Limits

- Body knows whether your other machines are online and what you said they can do. It does not know how busy they are, and it does not run anything on them.
- A refresh does not carry MCP servers other than Body's own. It says which are missing.
- On a Mac, processor use by processes that belong to macOS or another user shows as one line. On Linux that line holds the kernel and programs that came and went between two readings.
- Gemini, Antigravity, OpenCode and Pi get the global file only: no live facts, warnings or chat scripts.
- [Blood](https://blood-lang.org), its UI toolkit and [Rune](https://github.com/anomalyco/rune) are all pre-release. From Blood's cryptography, which nobody has audited, Body uses only SHA-256 and SHA-1, to notice when a file has changed, whether Codex has approved its hook and what Git calls a file. It uses none of its TLS.

## Inside

The engine, command line, MCP server and resident are one Blood program, and scripts run on Psychoscript inside it. The window on a Mac is Prism macOS, written in Blood and built in Blood UI. On Omarchy it is Rust, drawn by Rune. [How it fits together](docs/architecture.md).

Found something wrong? [Open an issue](https://github.com/wlkr-si/body/issues). MIT licensed.
