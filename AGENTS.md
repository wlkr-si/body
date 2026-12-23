# Body

This is the worked example for agent-operable apps, built to the level of [Hex](https://github.com/anomalyco/hex): an agent can run, look at and drive all of it by command. Keep it there.

One understanding of a person and their machines, for every agent. Read [docs/architecture.md](docs/architecture.md) first.

- Run `tools/check` before a commit. `tools/check --core` skips the app. `tools/install` builds, installs and restarts it, and `tools/install --core` does so without rebuilding the window.
- Body runs on macOS and Omarchy. Code for one system goes in a file named for it, `mac.blood` or `linux.blood`, or in `app/src/system.rs`, behind a function that reads the same on both. From Linux, `blood build body.cli.main --target aarch64-apple-darwin --emit ir -o build/mac.ll` shows the Mac command still compiles, and `cargo clippy --locked --target aarch64-apple-darwin -- -D warnings` in `app` does the same for the window.
- `core/` stays pure: no files, clock, network or processes.
- A new ability is a new `ask` in `engine/engine.blood`. Give it words in `engine/tell.blood`, a command in `cli/main.blood` and, if agents need it, a tool in `cli/mcp.blood` in the same change. The app only sends requests.
- Everything the window does must also work as a command. Anything that changes a file takes `dry`, says whether it `changed` anything and puts the earlier version in the trash. A new setting is a field in `Config` or a machine field in `engine/settings.blood`, with a kind and a meaning.
- Keep `skills/body/SKILL.md` true. It ships inside the app and `body skill` prints it. Refuse with a `code` from `engine/guide.blood`, which sets the exit code.
- Agents press things by their key, such as `tab-memory` or `new`. Give every control a plain, lasting key.
- Requests answer from memory. Anything that starts a program goes in the lane in `cli/serve.blood`.
- MCP tools cost every session tokens. Keep them few and their descriptions short.
- From agent settings pass on names and on or off, never commands, addresses, headers or environment. Everything from a file goes through `body.veil` before it leaves.
- Body writes only inside its own folder. It never edits another agent's files.
- Never open a folder macOS guards, or a cloud or network drive on Linux. Check `left_alone` in `engine/home.blood` before listing or looking inside a path that came from a process, an agent's memory or a request.
- On a Mac, `tools/bundle` signs with your Apple Development certificate, or `BODY_SIGN_IDENTITY`, so macOS keeps its answers between builds. After a change to what Body reads, install twice and confirm the privacy log has no prompt: `log show --last 5m --info --debug --predicate 'subsystem == "com.apple.TCC" AND eventMessage CONTAINS "PROMPTING"' | grep -i body`.
- Judge the app with real data and no window: `tools/bundle`, then `build/Body.app/Contents/Helpers/body shot out.png --page memory --theme dark`, or `build/Body/bin/body` on Linux. Check light, dark and `--size 720x520`. Never drive the desktop to check it.
- To try a change that writes, set `BODY_HOME` to a scratch folder and run `body serve` there.
- The window is for working in: no artwork, no oversized headlines. If a screen has room, give it to live numbers and trends. Type, colours and spacing match [wlkr/ui](https://ui.wlkr.si). Green, amber and red only mean calm, busy and overloaded.
- The icon is a normal Mac icon, not glass: a head over three level bars. Edit `app/assets/Body.icon` in Icon Composer, then run `tools/icon`, which needs Xcode for the Mac icon and draws the Linux ones anywhere. The mark in the menu bar and Omarchy's bar is the same figure and lights one bar when calm, two when busy and three when overloaded.
- Never commit real memories, machine names or home folder paths. Pictures use `examples/home`.
- No comments in code. No automated test suites.
