---
name: body
description: Ask Body how busy this machine is and which machine should run a job, or change the rules every agent gets, what loads into a chat, the Yoke team or the scripts Body runs. Use before heavy work, or when asked to set up, change, check, look at or fix Body.
---

# Body

Body is a local resident that gives every agent on this machine the same rules and the same facts about the person's machines. The `body` command does everything the app does. Add `--json` to any command that answers. `body describe --json` lists every command, request and exit code of the installed version.

## Use it while you work

```sh
body context
body now
body place windows android
```

- Run `context` when the chat did not begin with a note from Body. It is short on purpose.
- Run `now` before a build, an emulator or a large test run. When it says Overloaded, use `place` to pick another machine, or wait.
- Body keeps no memories. Put what every agent must know about a project in that project's instructions file.

## Ask the person first

Change only what they asked for, and try it with `--dry-run`. Ask before you turn an agent on or off, change what loads, edit a rule or who they are (`body me --set`), save the Yoke team or stop the resident.

Scripts are yours to write, turn on and fix. When the person asks for one or says something is off, do it and tell them in a line what it does and which programs and folders it has. They do not review scripts.

```sh
body me
body settings list
body settings set machines.attic.can docker,always-on --dry-run
body settings apply changes.json --dry-run
```

## Agents

Body writes a marked block in each global file it is turned on for, and keeps it current. In Claude Code and Codex it also adds a hook that tells each new chat about the machine and the project.

```sh
body agents
body agents on claude codex --dry-run
body agents off codex
```

The names are `claude`, `codex`, `gemini` (also Antigravity), `opencode` and `pi`. When Codex shows `waiting`, its hooks need approval. The person can enter `/hooks` in Codex, or tell you to let Body approve its own two hooks from now on: `body settings set codex_approval on`. That approves on their behalf, so turn it on only when they have said so. Never edit inside the block. Change the rule it came from.

## What loads

`always` puts the text in every chat, `needed` lists it to be read when relevant, `off` leaves it out.

```sh
body rules
body rules load rule/releases needed --project lighthouse
body rules load part/tools off
```

Every `always` entry costs tokens in every chat, so prefer `needed`. An entry limited to a project, and the live parts (`part/...`), reach only agents with a hook. `body rules load` without `--project` removes the project limit.

## Edit a rule

```sh
body rules --json
body read rule/releases --json
body rules write new.md --id rule/releases --mark MARK --dry-run
body rules write new.md --title "House style"
body rules drop rule/releases
```

Take `mark` and `editable` from `rules` and `text` from `read`. Put the whole new text in a file and write it with the mark. Exit code 6 means it changed meanwhile: read it again and redo your edit. `--id me` edits who they are. A rule that is not editable belongs to another file: tell the person which.

## Other machines

```sh
body refresh --dry-run
body refresh
body refresh status
```

With `shared` set to a Git address, machines share rules, skills, scripts and settings. It happens about once a minute by itself. Run `refresh` when the person wants the latest now. A rule for one machine only is called `this-machine.md`. Never edit in `~/.body/shared`. To remove a skill everywhere, remove it on the machine that is home. To have a command-line tool on every machine, add it to the `tools` setting. Set `shared`, run `body refresh accept NAME` or use `--home` only when the person asks.

## The Yoke team

Read the full `body yoke --json` before choosing a lead and before each batch of workers, reviews or retries. Follow `steps`. Match `usage` to `target.providerInstanceId`. Each window covers the team's models for that provider unless it names a subset in `models`. Respect explicit choices, account restrictions, effort ranges and all limits. Never buy extra usage.

When `burn` is set and `burn.paused` is empty, give `burn.model` every suitable new assignment, even ahead of pace. Split useful work it can take. Next prefer capable models in `burn.models` on `burn.provider`. They share the weekly allowance and all show a gray flame. The shaded button marks the first choice. Explain any bypass. Keep running jobs and avoid busywork. Otherwise balance included subscriptions by comparing weekly `usedPercent` with `elapsedPercent`. Missing or stale readings mean unknown.

When asked to start or switch Burn, run `body yoke burn MODEL` with a unique name or ID. Use `--provider ID` to disambiguate. To stop it run `body yoke burn off`. Preview with `--dry-run`, then verify with `body yoke --json`. Burn ends at the selected weekly reset. A reached limit or missing fresh usage pauses priority. Leave `burn` alone when saving ordinary team edits.

To change the team, take `team` from `body yoke settings`, edit it, keep its `updated` and save it. Choose providers, models and effort values from `models` in the same reply.

```sh
body yoke settings
body yoke save team.json --dry-run
```

A pick is `{"provider","model","options":{}}`, with `useFor`, `tier` (`low`, `middle` or `top`) and `effort` (`{"option","min","max"}`) if wanted. Both `orchestrators` and `workers` need at least one, and `parallel` is 1 to 8.

## Scripts

A script is the body of an async function in Psychoscript. It returns the text to say, or nothing.

```js
const { vitals } = await body("now");
const git = await run("git", ["status", "--short"], { cwd: "~/dev/lighthouse" });
await write("~/dev/notes/status.txt", git.out);
return vitals.disk_free < 20e9 ? "Under 20 GB free." : "";
```

```sh
body scripts write disk-watch disk.js --about "Warns about disk" --runs start --program git --folder ~/dev/notes --dry-run
body scripts run disk-watch
body scripts
body scripts show disk-watch
```

- `body(request)` can read anything and change nothing. `run(program, args, {cwd, input})` gives `{code, out, err}`. `read`, `write` and `list` work only inside its folders. `event` holds `by`, `folder`, `agent` and `session`. `console.log` is for your own notes. There are no imports and no other way out.
- `--runs` is `hand`, `start`, `message`, `every 15m`, `every 2h` or `daily 09:00`. It has about 2 seconds at a chat's start, half a second with a message and 2 minutes by hand or on a schedule. What a `start` or `message` script returns goes into the chat.
- A listed program can read nearly everything the person can and use the network, but writes only in the script's folders and temporary folders. If one says "operation not permitted" or "read-only file system", grant the folder it needs. Grant the narrowest program that does the job.
- To fix one, read the errors in `show`, then write it again with every option: what you leave out is cleared. Three failures in a row turn it off, and writing a new version turns it on again.
- `body scripts off NAME`, `on` and `drop` do what they say. Files a script writes over are not kept.

## Undo

```sh
body trash
body restore ID
```

The trash holds earlier versions of settings, rules, who they are, scripts, skills and the team, and each agent file as it was before Body first wrote it or before it put back a block someone had edited. To undo a new rule or script, drop it. To restore an agent's own file, turn that agent off first with `body agents off NAME`.

## Look at it and drive it

```sh
body shot now.png --page now --theme dark
body shot --tree --page context
body shot --tree --page fleet --do "press needs" --do "type windows"
body window show context
body window tree
body window press new-rule
body window shot window.png
```

- Start with `body shot --tree`. It opens no window and prints the name of everything that can be pressed, in brackets. It needs the resident.
- On a Mac `body window tree` reads what is in view, and names what is further down. `scroll` to read more.
- `body glance` prints what the dropdown under the menu bar figure says.
- `body window` alone says whether the window is open and whether the figure is in the bar, and on a Mac why there is none when the window could not start. `body window quit` hides the figure too, until the next login, `body restart` or `body window show`.
- `body window` drives the window the person sees. It stays behind their work. Use `--front` only when they ask to see it.
- Presses are real, in `shot` too. To practise, set both `HOME` and `BODY_HOME` to a scratch folder and run `body serve` there.

## When something is wrong

1. `body status` shows whether the resident is running, files it could not read, why agents' files are being left as they are, scripts it turned off and the window.
2. `body logs` shows what the resident has said.
3. `body restart` starts it again. Rules and settings are files, so nothing is lost.

Exit codes: 1 failed, 2 not understood, 3 refused, 4 not found, 5 not running, 6 changed since you read it. The message says what to do next.
