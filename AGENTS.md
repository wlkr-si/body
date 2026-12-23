# Body

One understanding of a person and their machines, for every agent. Read [docs/architecture.md](docs/architecture.md) first.

- Run `tools/check` before a commit. `tools/check --core` skips the app. `tools/install` builds, installs and restarts it.
- `core/` stays pure: no files, clock, network or processes.
- A new ability is a new `ask` in `engine/engine.blood`. Give it words in `engine/tell.blood`, a command in `cli/main.blood` and, if agents need it, a tool in `cli/mcp.blood` in the same change. The app only sends requests.
- Requests answer from memory. Anything that starts a program goes in the lane in `cli/serve.blood`.
- MCP tools cost every session tokens. Keep them few and their descriptions short.
- From agent settings pass on names and on or off, never commands, addresses, headers or environment. Everything from a file goes through `body.veil` before it leaves.
- Body writes only inside its own folder. It never edits another agent's files.
- Judge the app with real data: `app/target/debug/Body --snap out.png --scene memory --theme dark --size 1080x760 --scale 2 --settle`. Check light, dark and 720 by 520.
- The window is for working in: no artwork, no oversized headlines. If a screen has room, give it to live numbers and trends. Type, colours and spacing match [wlkr/ui](https://ui.wlkr.si). Green, amber and red only mean calm, busy and overloaded.
- The icon is a normal Mac icon, not glass: a head over three level bars. Edit `app/assets/Body.icon` in Icon Composer, then run `tools/icon`, which needs Xcode. The menu bar mark is the same figure and lights one bar when calm, two when busy and three when overloaded.
- Never commit real memories, machine names or home folder paths. Pictures use `examples/home`.
- No comments in code. No automated test suites.
