# A sample home

`examples/home` belongs to Robin, who does not exist. It holds who Robin is, three machines, settings and two rules. Try it without touching your own:

```sh
HOME=$PWD/examples/home body context
HOME=$PWD/examples/home body rules
```

`rules/writing.md` loads into every chat. `rules/releases.md` is listed to be read when needed, and only in the `lighthouse` project.

To try anything that changes files, copy the folder somewhere else and set both `HOME` and `BODY_HOME` (its `.body`) to the copy, so agent files are written there too.
The pictures in the README use this home. The machine readings and the running apps in them are made up.
