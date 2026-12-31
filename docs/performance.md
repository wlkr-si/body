# Performance

These builds also read agents' memories, which Body no longer does. The searches are left out.

Measured on 23 December 2026 on an M1 Max with 64 GB, macOS 27.3, Body 0.1.0 as built from commit 3f4281d. The home was made up: 383 memories, 136 skills and 10 rules of filler text. The Mac was busy with other work, with a load average between 15 and 90 on 10 cores.

## Asking the resident

200 requests of each kind over the socket, one after another, connection included.

| Request | Median | 95th percentile |
| --- | --- | --- |
| `now` | 0.03 ms | 0.16 ms |
| `context` | 0.16 ms | 1.45 ms |
| `place` | 0.04 ms | 0.07 ms |
| `fleet` | 0.04 ms | 0.06 ms |
| `links` | 0.06 ms | 0.08 ms |
| `rules` | 0.15 ms | 1.41 ms |
| `start` | 0.13 ms | 0.20 ms |
| `message` | 0.03 ms | 1.31 ms |

## Running the command

100 runs of each, including starting the process.

| Command | Median | 95th percentile |
| --- | --- | --- |
| `body now` | 5.7 ms | 6.4 ms |
| `body context` | 5.7 ms | 7.1 ms |
| `body hook start`, no scripts | 5.8 ms | 6.6 ms |
| `body hook message`, no scripts | 6.2 ms | 8.6 ms |
| `body scripts run`, a one-line script | 8.0 ms | 11.3 ms |
| `body hook start` with that script | 15.8 ms | 26.3 ms |

## Looking at the app without a window

The middle of seven runs of each on 30 December 2026, with Prism macOS as the window and a load average between 7 and 20. The home was the one in `examples/home` with a few more rules and a Yoke team. On Omarchy the figures are further down.

| Command | Time |
| --- | --- |
| `body shot --tree` | 0.33 s |
| `body shot out.png --page context` | 0.23 s |

## At rest

One agent turned on and no scripts.

| | |
| --- | --- |
| Resident memory footprint | 6 MB |
| Resident processor time | 0.16 seconds in 2 minutes, 0.13% of one core |
| `body` on disk | 6.0 MB |
| Body.app on disk, with Prism macOS | 13 MB |
| The Mac window's memory, drawn without a screen | 38 MB |
| The Mac window's processor time while shown, drawn without a screen | 0.1 seconds in 60 seconds |
| The same with only the figure | Nothing measurable in 60 seconds |

Memory is `phys_footprint` from `footprint`. Processor time is the difference between two readings of `ps -o time`.

## On Omarchy

Measured on 23 December 2026 on a Ryzen AI 7 PRO 450 with 24 GB, Omarchy 4.6.1, Linux 7.3.6, Body 0.1.0. The home was made up: 383 memories, 136 skills and 4 rules of filler text. The machine did little else, with a load average under 5 on 16 cores, so these do not compare with the Mac's.

| Request, 200 of each | Median | 95th percentile |
| --- | --- | --- |
| `now` | 0.01 ms | 0.02 ms |
| `context` | 0.10 ms | 0.15 ms |
| `place` | 0.02 ms | 0.02 ms |
| `fleet` | 0.01 ms | 0.02 ms |
| `links` | 0.05 ms | 0.05 ms |
| `rules` | 0.08 ms | 0.10 ms |

| Command, 100 of each | Median | 95th percentile |
| --- | --- | --- |
| `body now` | 0.9 ms | 1.0 ms |
| `body context` | 0.9 ms | 1.5 ms |
| `body hook start`, no scripts | 1.3 ms | 1.6 ms |
| `body scripts run`, a one-line script, 50 runs | 2.0 ms | 2.5 ms |
| `body scripts run`, one that runs a program, 50 runs | 5.4 ms | 6.6 ms |

| Looking at the app without a window, three of each | Time |
| --- | --- |
| `body shot --tree` | 0.10 to 0.22 s |
| `body shot out.png --page context` | 0.19 to 0.24 s |

| At rest | |
| --- | --- |
| Resident memory of its own | 6 MB |
| Resident processor time | 0.10 seconds in 100 seconds, 0.10% of one core |
| The figure with no window, memory of its own | 2 MB, 17 MB with the files it maps |
| The figure with no window, processor time | Nothing measurable in 60 seconds |
| `body` on disk | 7.5 MB |
| Everything on disk | 55 MB |

Memory is `Pss_Anon` from `/proc/PID/smaps_rollup`. Processor time is the difference between two readings of `/proc/PID/stat`.
