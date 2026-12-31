# How Body fits together

```
agents ── MCP ──┐
chats ── hooks ─┤
you ── command ─┼── body.sock ── resident ── engine ──┬── probe    the macOS or Linux kernel
the window ─────┘                                     ├── shelf    rules and skills
   │                                                  ├── links    agent settings, Executor, Yoke
window.sock ── body window                            ├── fleet    fleet.json and Tailscale
                                                      ├── share    other machines, through Git
                                                      ├── publish  each agent's global file
                                                      └── scripts  kept here, run by `body`
```

| Folder | Language | What it holds |
| --- | --- | --- |
| `core/` | Blood | Decisions with no files, clock or network: judging how busy a machine is, placing a job, writing the briefing, hiding keys |
| `probe/` | Blood | Processor, memory, disk, heat, battery and processes, straight from the kernel, with one file for each system |
| `engine/` | Blood | Reads files, keeps state and answers requests |
| `cli/` | Blood | The `body` command, the MCP server, the resident, chat hooks, the script runner and login setup |
| `window/` | Blood | The window on a Mac, Prism macOS, and its figure in the menu bar |
| `app/` | Rust and Rune | The window on Omarchy and its figure in Omarchy's bar |
| `vendor/` | Blood | Psychoscript, unchanged apart from where it finds `regex`; its package cannot be fetched by commit because its workspace is in a subfolder |

## One request, one answer

Every surface sends the same thing: one line of JSON with an `ask` field, answered with one line of JSON.

```sh
body ask '{"ask":"place","needs":["windows"],"heavy":true}'
```

The window has no powers of its own: whatever it can do, a request can do. A request that changes a file takes `"dry":true` to say what it would do. A refusal comes back as `{"error":"…","code":"not-found"}`, and the code sets the command's exit code. `body describe` prints both lists from the same tables the program runs on. A change based on something that has moved on, such as a rule edited by someone else, is refused with `conflict`. If the resident is not running, the `body` command answers by itself, but there is no history, no warning in a chat and no scheduled script.

## Seeing and pressing the window

Each window can describe and drive itself, so Body uses that and adds no protocol of its own. It listens at `~/.body/run/window.sock`, which only you can open. On a Mac the window program has a command line of its own, and `body window` runs it and reads its answer: `Body status --live` for what is open, `press:NAME` to click something by name, `shot --live` to read and picture it. On Omarchy Rune describes and drives the window over the same socket. Either way the pointer never moves and the window never comes forward.

A Mac window left running from before an update still speaks Rune's words. Body can tell, because it holds no lock beside the socket. `body window` then says so, `show` replaces it and `quit` ends it.

The resident started at login also keeps the figure in the bar. It opens the app quietly, which means no window, no Dock icon and nothing brought to the front, and every five seconds it checks that something still answers on that socket. On a Mac it runs the window program's own `open --quiet`, which leaves a copy that is already running exactly as it is. `body window quit` and **Quit** in the figure's menu leave a note in `~/.body/run`, so it stays away until the next login. A resident run by hand with `body serve` leaves the app alone. With `menu_bar` off the app quits once its window is closed, so the figure goes too. A Mac window that cannot use its socket does not stay running. Only one quiet start waits or runs at a time, it is given ten seconds and is stopped with the resident, and a start that keeps failing is tried less and less often, up to every five minutes. A start that works, a figure found to be there, and `menu_bar` off each set that count back, so a window that starts and then crashes every time is started again about every five seconds. `body window` and `body status` say why there is no figure.

The dropdown under the figure is a native menu. Its lines come from the `glance` request, asked again at the moment it opens, so they are current. A line without a page is a heading.

On Linux the resident can start before anyone logs in and carry on after they log out, if systemd is set to let their services linger. So it first looks in Hyprland's folder in `$XDG_RUNTIME_DIR` for a desktop that is running, and without one it starts nothing. The note holds that desktop's name, which is what makes it end at the next login. Hyprland starts the app, so the app ends with the desktop and not with the resident.

`body shot` starts a second copy of the app with no window, takes the same steps through the same code, writes the picture and ends. It sends real requests to the resident.

`body window raw` passes anything else straight to the window: on a Mac the words of its own command line, such as `status --live --json`, and on Omarchy a rune-inspect method and its JSON, such as `record.start` or `a11y.audit`.

## What a chat gets

The text comes in two halves. The standing half changes only when you change something: who you are, what loads always and everywhere, a list of what to read when needed and how to ask Body. It goes in each agent's global file, inside a marked block, and nothing outside the block is touched. The live half is true only now: the disk, how busy the machine is, which other machines are on, entries limited to this project and what `start` scripts said. It states facts and gives no advice, because every word of it costs tokens in every chat. A hook adds it as a chat starts. `body context` gives both.

Claude Code and Codex have hooks Body can use. With later messages the hook says nothing unless the machine has become overloaded or the disk low, or either has recovered, or a `message` script has something to say. A hook never breaks a chat: if anything goes wrong it prints nothing, and it does not wait long for a slow script.

Codex runs a new hook only after someone approves it. If the person turns on `codex_approval`, the resident's second thread asks `codex app-server` for its list of hooks, picks out the two whose place, command and fingerprint are exactly what Body wrote, and has Codex record their approval, the same call its `/hooks` screen makes. Right before that call it takes Body's lock and reads the settings and the hook file again. It also gives Codex the version of `config.toml` it saw, and Codex refuses if that has changed. Anything different means it stops and tries again a minute later, so turning the setting off, or a hook off, always wins. A hook the person turned off in Codex stays off. Codex remembers that by the hook's place in the file, which can change, so if anything is switched off for the same moment in a chat and Body cannot tell that it belongs to something else, Body leaves the approval to the person. The approval is made again when Body's command changes.

Body writes an agent's files only while that agent is turned on. The resident rewrites them after a change and checks them about once a minute.

## Changing and undoing

Replacing or dropping something you told Body keeps the earlier version in `~/.body/trash` with the time in its name: settings, rules, who you are, the Yoke team and scripts. So does the first change to an agent's file, and putting back a block someone edited. Ordinary refreshes of the block keep no copy, because it is built from things that do. Files a script writes are the exception: nothing is kept of those. Restoring puts whatever it replaces in the trash, so a restore can be undone too, and lets go of the earlier version only once the restored file reads back the same. If a link now stands where a file was, or the other way round, Body refuses. An agent's own files can be restored only while that agent is off.

Other apps save the same files. Body writes a new file beside the old one and exchanges the two in one step, then looks at what came out. If that is not what it read, another app saved in between: Body puts that save back and starts again from it. The new file is prepared in `~/.body/run/out` with a note of what Body is about to do, so being stopped at any moment leaves nothing behind in the agent's folder and nothing unaccounted for. The file that came out waits there for ten minutes. If another app was still writing into it, that version goes to the trash and `body status` says so. Body never puts one back over a newer file by itself.

One change happens at a time. `~/.body/run/lock` is held from reading the settings to finishing the last file, by the resident and by commands without it.

Settings are `body.json` and `fleet.json` seen as one list of keys. The list is built from the structures the program reads, so a setting cannot exist without a key. A change is checked against both files before either is written, and a file Body cannot read is never written over.

If who you are, the settings, a rule folder or something that always loads was there and is now gone or unreadable, Body leaves what it wrote for every agent as it is and says why in `body agents` and `body status`. Turning an agent off still works.

## Keeping machines in step

`engine/share.blood` shares through an ordinary Git repository, so any Git server will do and nothing new listens on the network. `~/.body/shared` is this machine's checkout of it. Nobody edits there: Body lays it over the real files, one thing at a time.

A thing is one rule, one setting, one script, one skill or one whole file such as `me.md`. For each, `run/agreed.json` holds a fingerprint of what this machine had and what was shared the last time the two were settled. `decide` in `core/share.blood` compares those with now. Only one side changed: that side wins. Both changed: home wins, and a machine that is not home takes what is shared. The version that loses goes to the trash first. If the repository is new, was replaced or lost history, the fingerprints are dropped, so everything is put together again and nothing counts as removed.

A refresh can be stopped at any moment. Before Body changes anything here, or sends anything, it writes down what it is about to do, and the next refresh looks at how far it got. That is how it tells its own unfinished work from an edit. Without that note, a machine stopped just after sending would take the next machine's answer for a clash.

Gone is not always removed. A missing `me.md`, `fleet.json`, team or settings file comes back. So does everything in a folder that is missing or suddenly empty. Away from home, so do cleared settings, missing skills and more than half of a folder. What was dropped through Body is written in `run/drops.json` and always counts as removed. A file that cannot be read, seems to hold a key or links out of its folder is left out and changes nothing for the others.

Each machine also writes its own card, `machines/NAME/about.json`: what it is and the names of the MCP servers its agents have.

Only home says who may share. Its `accepted` setting goes into `shared.json`, which no other machine writes. A machine that is not on that list sends its name, and its checkout stays empty, so there is nothing for its agents to find.

A skill is a folder, so `engine/skills.blood` fingerprints its files and remembers each by its time and size in `run/prints.json`. It updates a skill where it already lives, even behind a link, and otherwise puts it in `~/.agents/skills`. `.env` files, `.git` and `node_modules` are neither sent nor touched. The earlier version goes to the trash as one archive.

When everything is settled, the same process looks after what cannot be copied (`engine/kit.blood`). It installs one missing tool from `tools` with mise, tries a failed one again after an hour, and connects Body to an agent that has it at home. It does that once, so taking the connection out again lasts. Each machine shares the names of its MCP servers, and the others list what they lack.

A refresh is a short-lived `body refresh`, started from the resident's second thread, so requests keep being answered and a network that hangs is cut off. What comes due meanwhile waits its turn. It holds `run/refresh.lock` throughout and Body's own lock only while it changes files. If another machine sent something first, Git refuses the push and the round starts again from the new state.

## The resident

One process and one loop. It takes a reading every five seconds, keeps 24 hours of them in memory and writes them to disk every five minutes, 16 bytes each. Anything that can be slow, such as Tailscale, Executor, a refresh, asking 30 tools for their version or a scheduled script, happens on a second thread, so a request never waits for it. Scheduled scripts run one at a time.

## One program, two systems

The requests and the commands are the same on both. There are two windows with the same pages: `window/` on a Mac and `app/` on Omarchy. Everything else that differs sits in a file named for the system, `mac.blood` or `linux.blood` in `probe/` and `cli/`, and in `app/src/system.rs`. Windows would add files beside them.

| | macOS | Omarchy |
| --- | --- | --- |
| Readings | Kernel calls | `/proc`, `/sys` and one call for disk space |
| Memory running short | The pressure macOS reports | Memory still available, and how long programs wait for it |
| Slowing down to cool off | The thermal state macOS reports | A hot processor that is also being held back |
| Starting at login | A launchd agent | A systemd user service |
| Walls around a script's programs | `sandbox-exec` | `bwrap` |
| Opening the window behind your work | The window program's `open` | Hyprland, on an empty workspace |
| Keeping the figure up | `open --quiet`, whenever the app is gone | Hyprland, whenever the app is gone and a desktop is running |
| The figure | A template picture | A named icon, which the bar tints to match the theme |

A window on a hidden workspace is not drawn until something asks, so `body window shot` asks.

## Judging a machine

A machine is overloaded when load is at least 2.5 for each core, when memory is critically short, when the machine is slowing down to cool off, or when less than 5% of the disk is free. Load average lags, so Body does not trust it alone: if load is falling and the processor has averaged under 70% for the last minute, the machine reads as busy and settling. A load of at least 1.5 for each core that is not settling reads as busy, and so does a processor that has averaged at least 80%. Under 10% of disk free changes the advice but not the reading.

## Who is using it

Body adds up processor time for each process between two readings, then walks up from the process to its parents. The nearest working folder gives the project, following Git worktrees back to their repository. The nearest agent or app gives who started it. That is how a compiler becomes "rustc in lighthouse, started by Claude Code".

## Running a script

A script runs in a short-lived `body` process, never in the resident. Psychoscript has no files, network or processes of its own, so `cli/run.blood` hands it five things: `body`, `run`, `read`, `write` and `list`. `body` can read and change nothing. `run` starts only the programs listed for it. `read`, `write` and `list` stay inside the folders listed for it: `engine/walk.blood` follows a path one folder at a time and remembers each by its place on the disk, so another spelling, a link or a swapped folder cannot lead anywhere else.

Programs run inside walls: a macOS sandbox, or bubblewrap on Omarchy. They may read what you can, except your personal folders and cloud drives, and use the network. They may write only in the script's own folders and temporary folders. They cannot run Body, reach its socket, open apps or start background jobs. On a Mac, everything a program starts carries a mark in its sandbox that it cannot shed, and Body stops whatever still carries it when the script ends. On Omarchy each program has its own process space, and the kernel ends everything in it when the program ends or the script does.

When Body itself reads or writes for a script, a link swapped in at the wrong moment must not lead it elsewhere. On a Mac it names folders by number instead of by path. On Linux it opens the folder, asks the kernel where that folder really is, and works only through the open folder.

Scripts for a chat run side by side, each in its own process, so one that breaks or hangs cannot stop the chat. Every script has a time limit, and three failed runs in a row turn it off.

## Folders it leaves alone

macOS asks before a program looks in Desktop, Documents, Downloads, cloud folders and other drives. Agents often name projects there, so Body takes the project's name from the path and never looks. On Linux nothing asks, but a cloud or network drive can hang whoever opens it, so Body leaves those alone too. `core/guard.blood` holds both lists.

## Memories

Body used to search what every agent remembered, list some of it in each chat and copy it between machines. It came out on 24 December 2026. Claude Code already loads its own memories for a project, so nearly all of that list was there twice, and agents hardly ever searched. Agents keep their own memories, and what all of them must know goes in the project's instructions file. Do not bring it back without evidence that chats need it.

## What comes next

Body is built to live on every machine you own and act as one. The parts that shape that are already here:

- Every machine already has the same shape in `fleet.json`. Today the state of another machine is "not known". It becomes known when that machine runs Body and answers `now`.
- The engine has no window in it, so it can run on a server. What belongs to one system stays in its own files.

None of that is built yet: no readings from other machines and nothing runs on them.
