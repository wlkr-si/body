# Body

This is the worked example for agent-operable apps, built to the level of [Hex](https://github.com/anomalyco/hex): an agent can run, look at and drive all of it by command. Keep it there.

One understanding of a person and their machines, for every agent. Read [docs/architecture.md](docs/architecture.md) first.

- Build Body with Anomaly's tools. This is a hard rule: [Blood](https://github.com/anomalyco/blood) for the engine, command and resident, [Rune](https://github.com/anomalyco/rune) for the window and [Psychoscript](https://github.com/anomalyco/psychoscript) for every script Body runs. Rust is only for what Rune needs. Before adding or building anything else, look for an Anomaly tool that does it.
- Run `tools/check` before a commit. `tools/check --core` skips the app. `tools/install` builds, installs and restarts it, and `tools/install --core` does so without rebuilding the window.
- `core/` stays pure: no files, clock, network or processes.
- A new ability is a new `ask` in `engine/engine.blood`. Give it words in `engine/tell.blood`, a command in `cli/main.blood` and, if agents need it, a tool in `cli/mcp.blood` in the same change. The app only sends requests.
- Everything the window does must also work as a command. Anything that changes a file takes `dry`, says whether it `changed` anything and puts the earlier version in the trash. A new setting is a field in `Config` or a machine field in `engine/settings.blood`, with a kind and a meaning.
- Keep `skills/body/SKILL.md` true. It ships inside the app and `body skill` prints it. Refuse with a `code` from `engine/guide.blood`, which sets the exit code.
- Agents press things by their key, such as `tab-memory` or `new`. Give every control a plain, lasting key.
- Requests answer from memory. Anything that starts a program goes in the lane in `cli/serve.blood`.
- MCP tools cost every session tokens. Keep them few and their descriptions short.
- From agent settings pass on names and on or off, never commands, addresses, headers or environment. Everything from a file goes through `body.veil` before it leaves.
- Outside its own folder Body writes only four things, and only once the person turns them on: its marked block in an agent's global file, its own hook in that agent's settings, the rule files it is pointed at and Yoke's `team.json`. Everything else in those files stays exactly as it was. The first time Body touches a file it keeps the earlier version in the trash.
- An agent's global file lives in the real home, so to try anything that writes, set both `HOME` and `BODY_HOME` to a scratch folder.
- Never open a folder macOS guards. Check `body.guarded` before listing or looking inside a path that came from a process, an agent's memory or a request.
- `tools/bundle` signs with your Apple Development certificate, or `BODY_SIGN_IDENTITY`, so macOS keeps its answers between builds. After a change to what Body reads, install twice and confirm the privacy log has no prompt: `log show --last 5m --info --debug --predicate 'subsystem == "com.apple.TCC" AND eventMessage CONTAINS "PROMPTING"' | grep -i body`.
- Judge the app with real data and no window: `tools/bundle`, then `build/Body.app/Contents/Helpers/body shot out.png --page memory --theme dark`. Check light, dark and `--size 720x520`. Never drive the desktop to check it.
- The window is for working in: no artwork, no oversized headlines. If a screen has room, give it to live numbers and trends. Type, colours and spacing match [wlkr/ui](https://ui.wlkr.si). Green, amber and red only mean calm, busy and overloaded.
- The icon is a normal Mac icon, not glass: a head over three level bars. Edit `app/assets/Body.icon` in Icon Composer, then run `tools/icon`, which needs Xcode. The menu bar mark is the same figure and lights one bar when calm, two when busy and three when overloaded.
- Never commit real memories, machine names or home folder paths. Pictures use `examples/home`.
- No comments in code. No automated test suites.
