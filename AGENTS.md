# Body

This is the worked example for agent-operable apps, built to the level of [Hex](https://github.com/anomalyco/hex): an agent can run, look at and drive all of it by command. Keep it there.

One understanding of a person and their machines, for every agent. Read [docs/architecture.md](docs/architecture.md) first.

- Build Body with Anomaly's tools. This is a hard rule: [Blood](https://github.com/anomalyco/blood) for the engine, command and resident, [Rune](https://github.com/anomalyco/rune) for the window and [Psychoscript](https://github.com/anomalyco/psychoscript) for every script Body runs. Rust is only for what Rune needs. Before adding or building anything else, look for an Anomaly tool that does it.
- Run `tools/check` before a commit. `tools/check --core` skips the app. `tools/install` builds, installs and restarts it, and `tools/install --core` does so without rebuilding the window.
- Body runs on macOS and Omarchy. Code for one system goes in a file named for it, `mac.blood` or `linux.blood`, or in `app/src/system.rs`, behind a function that reads the same on both. From Linux, `blood build body.cli.main --target aarch64-apple-darwin --emit ir -o build/mac.ll` shows the Mac command still compiles, and `cargo clippy --locked --target aarch64-apple-darwin -- -D warnings` in `app` does the same for the window.
- Text for every chat has two halves: what stays true goes in the global files, what is true only now goes through the hook. A hook must never break a chat.
- `core/` stays pure: no files, clock, network or processes.
- A new ability is a new `ask` in `engine/engine.blood`. Give it words in `engine/tell.blood`, a command in `cli/main.blood` and, if agents need it, a tool in `cli/mcp.blood` in the same change. The app only sends requests.
- Everything the window does must also work as a command. Anything that changes a file takes `dry`, says whether it `changed` anything and puts the earlier version in the trash. A new setting is a field in `Config` or a machine field in `engine/settings.blood`, with a kind and a meaning.
- Keep `skills/body/SKILL.md` true. It ships inside the app and `body skill` prints it. Refuse with a `code` from `engine/guide.blood`, which sets the exit code.
- Agents press things by their key, such as `tab-context` or `new-rule`. Give every control a plain, lasting key.
- A step the person has to do by hand is a bug in Body. Do it for them. If it needs their say, ask for it once as a setting, then keep it working without asking again.
- Requests answer from memory. Anything that starts a program goes in the lane in `cli/serve.blood`.
- MCP tools cost every session tokens. Keep them few and their descriptions short.
- What a chat starts with costs tokens every time. The note states facts, never advice, and nothing joins it without evidence that chats need it.
- Body does not read, keep, search or copy memories. Agents keep their own.
- From agent settings pass on names and on or off, never commands, addresses, headers or environment. Everything from a file goes through `body.veil` before it leaves.
- Outside its own folder the engine writes only five things: its marked block in an agent's global file and its own hook in that agent's settings, both only while the person has that agent on, and a rule file in a folder it is pointed at or Yoke's `team.json`, both only when asked to or when a refresh brings another machine's change, a skill's folder and the links to it when a refresh brings that skill, plus whatever `restore` puts back. With `codex_approval` on, which the person has to choose, the resident also asks Codex to approve Body's own two hooks and never any other. Everything else in those files stays exactly as it was. The first time Body touches a file it keeps the earlier version in the trash. Setup adds the login item, the app and the command link, and a script writes where it was allowed to. The list in the README's privacy section must stay exactly true.
- A script and the programs it runs write only in the script's folders and temporary folders. Its programs can read what the person can and use the network. Never say otherwise.
- An agent's global file lives in the real home, so to try anything that writes, set both `HOME` and `BODY_HOME` to a scratch folder. Stop a test resident by its process id, never by name.
- Never open a folder macOS guards, or a cloud or network drive on Linux. Check `left_alone` in `engine/home.blood` before listing or looking inside a path that came from a process or a request.
- On a Mac, `tools/bundle` signs with your Apple Development certificate, or `BODY_SIGN_IDENTITY`, so macOS keeps its answers between builds. After a change to what Body reads, install twice and confirm the privacy log has no prompt: `log show --last 5m --info --debug --predicate 'subsystem == "com.apple.TCC" AND eventMessage CONTAINS "PROMPTING"' | grep -i body`.
- Judge the app with real data and no window: `tools/bundle`, then `build/Body.app/Contents/Helpers/body shot out.png --page context --theme dark`, or `build/Body/bin/body` on Linux. Check light, dark and `--size 720x520`. Never drive the desktop to check it.
- The window is for working in: no artwork, no oversized headlines. If a screen has room, give it to live numbers and trends. Type, colours and spacing match [wlkr/ui](https://ui.wlkr.si). Green, amber and red only mean calm, busy and overloaded.
- The icon is a normal Mac icon, not glass: a head over three level bars. Edit `app/assets/Body.icon` in Icon Composer, then run `tools/icon`, which needs Xcode for the Mac icon and draws the Linux ones anywhere. The mark in the menu bar and Omarchy's bar is the same figure and lights one bar when calm, two when busy and three when overloaded.
- Body is built in public. Never commit real memories, home folder paths, or the names of real people, machines, clients or projects. Pictures use `examples/home`, but their list of running apps is real, so read it before saving one. Search every commit, not only the last, before a push.
- No comments in code. No automated test suites.
