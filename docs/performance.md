# Performance

Measured on 23 December 2026 on an M1 Max with 64 GB, macOS 27.3, Body 0.1.0. The home held 383 memories, 136 skills and 10 rules. The Mac was busy with other work at the time, with a load average of 28 on 10 cores.

## Asking the resident

200 requests of each kind over the socket, one after another, connection included.

| Request | Median | 95th percentile |
| --- | --- | --- |
| `now` | 0.07 ms | 0.47 ms |
| `context` | 0.16 ms | 0.29 ms |
| `place` | 0.05 ms | 0.09 ms |
| `fleet` | 0.05 ms | 0.10 ms |
| `links` | 0.04 ms | 0.10 ms |
| `recall`, three words | 2.25 ms | 3.03 ms |

## Running the command

100 runs of each, including starting the process.

| Command | Median | 95th percentile |
| --- | --- | --- |
| `body now` | 6.7 ms | 8.8 ms |
| `body context` | 7.9 ms | 12.4 ms |
| `body recall deploy worker` | 12.8 ms | 22.7 ms |

400 searches from 20 processes at once finished in 0.84 seconds.

## Looking at the app without a window

One run of each, including starting and ending a hidden copy of the app, with load averages between 40 and 200.

| Command | Time |
| --- | --- |
| `body shot --tree` | 0.13 s |
| `body shot out.png --page context` | 0.54 s |
| `body shot --tree` with a search and three presses | 1.3 s |

## At rest

| | |
| --- | --- |
| Resident memory footprint | 14 MB |
| Resident processor time | 0.18 seconds in 2 minutes, 0.15% of one core |
| App memory footprint, window open | 54 MB |
| App processor time, window open and hidden behind others | 0.01 seconds in 28 seconds |
| `body` on disk | 2.0 MB |
| Body.app on disk | 38 MB |

Shipping the parts that let agents see and drive the window costs 2 MB on disk and 3 MB of memory.

Memory is `phys_footprint` from `footprint`. Processor time is the difference between two readings of `ps -o time`.

## On Omarchy

Measured on 23 December 2026 on a Ryzen AI 7 PRO 450 with 24 GB, Omarchy 4.6.1, Linux 7.3.6, Body 0.1.0. The home was made up: 383 memories, 136 skills and 4 rules of filler text. The machine was otherwise idle, with a load average under 1 on 16 cores, so these do not compare with the Mac's.

| Request, 200 of each | Median | 95th percentile |
| --- | --- | --- |
| `now` | 0.01 ms | 1.09 ms |
| `context` | 0.03 ms | 0.05 ms |
| `place` | 0.02 ms | 0.02 ms |
| `fleet` | 0.02 ms | 0.02 ms |
| `links` | 0.02 ms | 0.02 ms |
| `recall`, three words | 0.41 ms | 0.48 ms |

| Command, 100 of each | Median | 95th percentile |
| --- | --- | --- |
| `body now` | 0.7 ms | 1.0 ms |
| `body context` | 0.7 ms | 0.7 ms |
| `body recall deploy worker` | 0.7 ms | 0.9 ms |

400 searches from 20 processes at once finished in 0.10 seconds.

| Looking at the app without a window, three of each | Time |
| --- | --- |
| `body shot --tree` | 0.09 to 0.10 s |
| `body shot out.png --page context` | 0.19 to 0.20 s |
| `body shot --tree` with a search and two presses | 0.37 to 0.38 s |

| At rest | |
| --- | --- |
| Resident memory of its own | 6 MB |
| Resident processor time | 0.10 seconds in 100 seconds, 0.10% of one core |
| App memory, window open | 11 MB of its own, 51 MB with its share of libraries |
| App processor time, window open | 0.04 seconds in 30 seconds |
| App processor time, window closed | Under 0.01 seconds in 30 seconds |
| `body` on disk | 2.6 MB |
| Everything on disk | 50 MB |

Memory is `Pss_Anon` and `Pss` from `/proc/PID/smaps_rollup`. Processor time is the difference between two readings of `/proc/PID/stat`.
