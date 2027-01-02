# paceghost

Paceghost is a command line tool that reads recorded task runs and field days from local files and prints reports over them.

A recorded run names a task and a runner and carries a usage window, a total time, and timed splits for its phases. A field day is a set of recorded runs inside one window, and a meet is three or more field days read as one record progression. The tool runs nothing and schedules nothing. Every report is computed from recordings that already exist on disk, and the same input files always print the same reports.

[![ci](https://github.com/david-engelmann/paceghost/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/paceghost/actions/workflows/ci.yml)

```text
$ paceghost reign examples/meet.json
meet reign, 3 days
spell, operator, first mark at 300 seconds on the first day, last mark at 400 seconds on the first day, 2 marks
spell, dawn fork, first mark at 600 seconds on the first day, last mark at 600 seconds on the first day, 1 marks
spell, operator, first mark at 700 seconds on the first day, last mark at 700 seconds on the first day, 1 marks
spell, night fork, first mark at 900 seconds on the first day, last mark at 300 seconds on the second day, 5 marks
spell, dawn fork, first mark at 400 seconds on the second day, last mark at 600 seconds on the third day, 7 marks
reign counts, marks walked 16, spells 5, holders 3, longest spell 7 marks held by dawn fork
```

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/paceghost-lockup-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/media/paceghost-lockup-light.svg">
    <img alt="paceghost" src="docs/media/paceghost-lockup-light.svg" width="360">
  </picture>
</p>

<p align="center">
  <a href="docs/THESIS.md">Thesis</a> ·
  <a href="docs/WRITEUP.md">Write-up</a> ·
  <a href="docs/README.md">Docs</a> ·
  <a href="docs/GUIDE.md">Guide</a> ·
  <a href="docs/COOKBOOK.md">Cookbook</a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="docs/COMPARISON.md">Comparison</a> ·
  <a href="docs/PERFORMANCE.md">Performance</a> ·
  <a href="docs/FAQ.md">FAQ</a> ·
  <a href="docs/DEMO.md">Demo</a> ·
  <a href="schemas/">Schemas</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/paceghost-hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/media/paceghost-hero-light.svg">
    <img alt="paceghost hero overview" src="docs/media/paceghost-hero-light.svg" width="880">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/spectacle-arc-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/media/spectacle-arc-light.svg">
    <img alt="Spectacle Line ecosystem map" src="docs/media/spectacle-arc-light.svg" width="880">
  </picture>
</p>


## Run it

From a clone on Rust `1.82` or newer, build `paceghost` (`77,640` checkpoint projections per second from an `1162 KiB` binary), project mid-run token burn against a standing ghost and window budget, run the in-memory Rust API example, and verify all 40 golden outputs.

```sh
git clone https://github.com/david-engelmann/paceghost.git
cd paceghost
cargo run --release --quiet --bin paceghost -- board examples/board-run.json examples/ghost-run.json
cargo run --quiet --example quickstart
bash examples/verify.sh
```

```text
read 0 at 0 seconds, usage 0, projects no figure
read 1 at 300 seconds, usage 210, projection 1260, past the ghost usage, past the budget
read 2 at 700 seconds, usage 430, projection 1105.714286, inside the ghost usage, inside the budget
read 3 at 1200 seconds, usage 760, projection 1140, inside the ghost usage, inside the budget
finish, actual usage 1090 against a last projection of 1140, inside the ghost usage, inside the budget, the board called it
```

<p align="center">
  <img alt="paceghost selecting a standing ghost, racing splits, and projecting window token burn" src="docs/media/money-shot.gif" width="840">
</p>

The animation is a recorded session of real `paceghost` runs over the files under `examples/`. [docs/DEMO.md](docs/DEMO.md) shows how to record it again.

## Scope and boundaries

| Paceghost does | Paceghost does not |
| --- | --- |
| Select standing ghosts, compare phase splits, and project mid-run window token burn with exact `BigRational` math | Schedule fleet jobs, throttle workers, or run background daemons |
| Score multi-day field days, ladders, rematches, and meets across twenty-seven deterministic reports | Call model APIs, telemetry collectors, or the network |
| Refuse any malformed input file whole with structured `invalid <kind>` and `defect` lines on `stdout` | Suffer binary floating-point rounding drift at projection or quartile boundaries |
| Validate all six version 1 JSON input shapes documented in `CONTRACT.md` and `schemas/*.schema.json` | Mutate any recorded run, field, ladder, rematch, or meet file on disk |

## Related tools

Paceghost is the window-budget pacekeeper and meet statistician in the five-tool Spectacle Line. Read [docs/THESIS.md](docs/THESIS.md) for how exact rational pacing fits into autonomous agent loops.

| Tool | Role in the Spectacle Line |
| --- | --- |
| [myriad](https://github.com/david-engelmann/myriad) | Maps branching open-ended investigations and `dibs` worker claims without ever declaring a winner |
| [stickler](https://github.com/david-engelmann/stickler) | Checks unified diffs against six built-in Python rules and arbitrates multi-route borderline verdicts |
| [grandjury](https://github.com/david-engelmann/grandjury) | Aggregates multi-model jury ballots, abstentions, dissent, and wave swings with exact rational math |
| [deadheat](https://github.com/david-engelmann/deadheat) | Races two competing attempts at one task under an objective pass/fail verification suite |

## Documentation

The full searchable handbook is published at [david-engelmann.github.io/paceghost](https://david-engelmann.github.io/paceghost/).

| Document | What it covers |
| --- | --- |
| [docs/THESIS.md](docs/THESIS.md) | Why exact rational burn telemetry and standing ghosts tame rolling token windows |
| [docs/WRITEUP.md](docs/WRITEUP.md) | The problem, why it matters, how ghost and split rules work, and captured real runs |
| [docs/walkthrough/README.md](docs/walkthrough/README.md) | Four walkthrough recordings (`standing-ghost`, `fast-start`, `dead-heat`, `over-the-window`) and verification loop |
| [docs/README.md](docs/README.md) | The documentation map and design guarantees |
| [docs/GUIDE.md](docs/GUIDE.md) | Installation, 60-second walkthrough, input schemas, and the 27-command matrix |
| [docs/COOKBOOK.md](docs/COOKBOOK.md) | Five-tool Spectacle pipeline and the reusable GitHub Action |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Four-stage pipeline, `BigRational` projection math, and module map |
| [docs/COMPARISON.md](docs/COMPARISON.md) | Spectacle Line 5-tool boundary matrix (`135` commands total) |
| [docs/PERFORMANCE.md](docs/PERFORMANCE.md) | Measured `1162 KiB` release binary and `77,640` checkpoint reads/s throughput |
| [docs/DEMO.md](docs/DEMO.md) | How the terminal demo is recorded and rendered |
| [examples/README.md](examples/README.md) | Fixture tour, 40 golden checks, and `bash examples/verify.sh` |
| [schemas/](schemas/) | Six Draft 2020-12 JSON Schema definitions (`*.schema.json`) |
| [CONTRACT.md](CONTRACT.md) | Normative version 1 input forms and numbered round obligations |
| [CHANGELOG.md](CHANGELOG.md) | Release history |

## Install

Install directly from GitHub or build from a local checkout on Rust `1.82` or newer.

```sh
cargo install --git https://github.com/david-engelmann/paceghost --bin paceghost --locked
```

```sh
git clone https://github.com/david-engelmann/paceghost.git
cd paceghost
cargo build --release
```

The build leaves the binary at target/release/paceghost. To install the command on your PATH, run cargo install --path . in the clone.

Prebuilt `v0.2.0` release binaries on Linux and macOS install with `SHA256SUMS` verification via `install.sh`, and `cargo binstall` activates once `v0.2.0` is also published to crates.io.

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/paceghost/main/install.sh | sh -s -- --version v0.2.0
export PATH="$HOME/.local/bin:$PATH"
```

```sh
cargo binstall paceghost
```

## Testing

The local gate is cargo test, cargo fmt --check, and cargo clippy --all-targets -- -D warnings, run from the repo root. CI runs the same commands.

One pin in the suite, the closed stream pin in rust/tests/test_cli_widths.rs, opens /dev/full and expects the write to fail. The pin stands skipped on a machine where that path is absent or is not a character device, and it names the state it found in its output when it skips.

## Quickstart

From a repository checkout, run the reign command over the example meet that stands in the repo.

```text
$ paceghost reign examples/meet.json
meet reign, 3 days
spell, operator, first mark at 300 seconds on the first day, last mark at 400 seconds on the first day, 2 marks
spell, dawn fork, first mark at 600 seconds on the first day, last mark at 600 seconds on the first day, 1 marks
spell, operator, first mark at 700 seconds on the first day, last mark at 700 seconds on the first day, 1 marks
spell, night fork, first mark at 900 seconds on the first day, last mark at 300 seconds on the second day, 5 marks
spell, dawn fork, first mark at 400 seconds on the second day, last mark at 600 seconds on the third day, 7 marks
reign counts, marks walked 16, spells 5, holders 3, longest spell 7 marks held by dawn fork
```

## Input files

Paceghost reads six kinds of input file, and CONTRACT.md specifies each one. Every form stands at version 1. Fields the contract does not name are ignored. A new required field, a changed refusal, or a changed defect phrase raises the version of a form, and the defect vocabulary is part of the versioned surface, so a changed defect phrase is a version change and never a silent one. The forms are the recorded run of PG-1 with the Round 2 run extension, the field of PG-5, the field day of the Round 3 section of CONTRACT.md, the ladder of the Round 4 section, the rematch of the Round 5 section, and the meet of the Round 6 section.

A recorded run file holds one run, as the shipped example at examples/operator-run.json shows whole.

```json
{
  "task": "draft the weekly summary",
  "window_seconds": 1800,
  "runner": "operator",
  "recorded_at": "2026-01-04",
  "total_seconds": 1500,
  "splits": [
    {"phase": "plan", "elapsed_seconds": 300},
    {"phase": "draft", "elapsed_seconds": 900},
    {"phase": "polish", "elapsed_seconds": 1500}
  ]
}
```


<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/paceghost-architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/media/paceghost-architecture-light.svg">
    <img alt="paceghost architecture" src="docs/media/paceghost-architecture-light.svg" width="880">
  </picture>
</p>

## Usage

A file that does not match the recorded shape is refused. The command prints the defects the loader found, naming each malformed field, and exits with status one. Every command below runs over the synthetic example files that stand in the examples directory, and the output under each command is the output the command prints.

### show

The show command prints one recorded run.

```text
$ paceghost show examples/operator-run.json
task draft the weekly summary
runner operator
recorded_at 2026-01-04
window_seconds 1800
total_seconds 1500
splits 3
split plan at 300 seconds
split draft at 900 seconds
split polish at 1500 seconds
window, this run finished inside its window with 300 seconds to spare
```

### ghost

The ghost command prints the standing ghost for a task, the recorded run with the lowest total, over the run files named.

```text
$ paceghost ghost examples/operator-run.json examples/night-fork-run.json
ghost for task draft the weekly summary
runner night fork
recorded_at 2026-01-05
total_seconds 1320
```

### race

The race command prints one recorded run against a ghost run, split by split and at the finish.

```text
$ paceghost race examples/operator-run.json examples/night-fork-run.json
plan ahead by 60 seconds
draft ahead by 120 seconds
polish ahead by 180 seconds
window, the live run finished inside its window with 480 seconds to spare
finish ahead by 180 seconds
```

### season

The season command prints a report over a field of recorded runs grouped by model and read against a ghost record.

```text
$ paceghost season examples/field.json examples/ghost-run.json
season for task draft the weekly summary
model birch
runs raced 2
inside window 2
inside budget 1
total usage 2170
mean usage 1085
head to head against the ghost, wins 2 of 2
model cedar
runs raced 2
inside window 2
inside budget 2
total usage 2300
mean usage 1150
head to head against the ghost, wins 1 of 2
model atlas
runs raced 3
inside window 2
inside budget 2
total usage 3290
mean usage 1096.666667
head to head against the ghost, wins 1 of 3
```

### board

The board command prints the board for one recorded run that carries timed reads, read against a ghost record.

```text
$ paceghost board examples/board-run.json examples/ghost-run.json
read 0 at 0 seconds, usage 0, projects no figure
read 1 at 300 seconds, usage 210, projection 1260, past the ghost usage, past the budget
read 2 at 700 seconds, usage 430, projection 1105.714286, inside the ghost usage, inside the budget
read 3 at 1200 seconds, usage 760, projection 1140, inside the ghost usage, inside the budget
finish, actual usage 1090 against a last projection of 1140, inside the ghost usage, inside the budget, the board called it
```

### fieldday

The fieldday command prints the record progression of the recorded runs of one field day inside one window.

```text
$ paceghost fieldday examples/field-day.json
field day, window 1800 seconds, 4 runs, operator operator
record at 300 seconds, operator at a projection of 1260
record at 600 seconds, dawn fork at a projection of 1200
record at 700 seconds, operator at a projection of 1105.714286
record at 900 seconds, night fork at a projection of 940
record at 1500 seconds, night fork at a projection of 840
finish, record held by night fork at a projection of 840
record stolen from operator at 900 seconds by night fork, margin 300 at the close
```

### ladder

The ladder command prints one field day read through a list of windows.

```text
$ paceghost ladder examples/ladder.json
field day, window 600 seconds, 4 runs, operator operator
record at 300 seconds, operator at a projection of 420
record at 600 seconds, dawn fork at a projection of 400
finish, record held by dawn fork at a projection of 400
record stolen from operator at 600 seconds by dawn fork, margin 20 at the close
field day, window 900 seconds, 4 runs, operator operator
record at 300 seconds, operator at a projection of 630
record at 600 seconds, dawn fork at a projection of 600
record at 700 seconds, operator at a projection of 552.857143
record at 900 seconds, night fork at a projection of 470
finish, record held by night fork at a projection of 470
record stolen from operator at 900 seconds by night fork, margin 82.857143 at the close
field day, window 1800 seconds, 4 runs, operator operator
record at 300 seconds, operator at a projection of 1260
record at 600 seconds, dawn fork at a projection of 1200
record at 700 seconds, operator at a projection of 1105.714286
record at 900 seconds, night fork at a projection of 940
record at 1500 seconds, night fork at a projection of 840
finish, record held by night fork at a projection of 840
record stolen from operator at 900 seconds by night fork, margin 300 at the close
ladder, the closing holder differs from the first window at 900 seconds, 1800 seconds
```

### rematch

The rematch command prints two field days as one record progression.

```text
$ paceghost rematch examples/rematch.json
rematch, first day window 1800 seconds, 4 runs, second day window 1800 seconds, 3 runs
record at 300 seconds on the first day, operator at a projection of 1260
record at 600 seconds on the first day, dawn fork at a projection of 1200
record at 700 seconds on the first day, operator at a projection of 1105.714286
record at 900 seconds on the first day, night fork at a projection of 940
record at 1500 seconds on the first day, night fork at a projection of 840
record at 400 seconds on the second day, dawn fork at a projection of 675
finish, record held by dawn fork at a projection of 675
record changed hands on the second day at 400 seconds, dawn fork took the record from night fork
```

### meet

The meet command prints three or more field days as one record progression.

```text
$ paceghost meet examples/meet.json
meet, 3 days
record at 300 seconds on the first day, operator at a projection of 1260
record at 600 seconds on the first day, dawn fork at a projection of 1200
record at 700 seconds on the first day, operator at a projection of 1105.714286
record at 900 seconds on the first day, night fork at a projection of 940
record at 1500 seconds on the first day, night fork at a projection of 840
close of the first day, record held by night fork at a projection of 840
record at 400 seconds on the second day, dawn fork at a projection of 675
close of the second day, record held by dawn fork at a projection of 675
record at 450 seconds on the third day, dawn fork at a projection of 560
close of the third day, record held by dawn fork at a projection of 560
finish, record held by dawn fork at a projection of 560
record set on the third day at 450 seconds
days read, 3
```

### table

The table command prints the meet read competitor by competitor, naming the lowest standing projection of each competitor, the count of marks each competitor held the record after, and the standing projection at the close.

```text
$ paceghost table examples/meet.json
meet table, 3 days
competitor operator, lowest standing projection 750, set on the third day at 600 seconds, record held after 3 marks, standing projection 750 at the close
competitor night fork, lowest standing projection 720, set on the third day at 500 seconds, record held after 5 marks, standing projection 720 at the close
competitor dawn fork, lowest standing projection 560, set on the third day at 450 seconds, record held after 8 marks, standing projection 560 at the close
competitor quiet fork, no standing projection at any mark, record held after 0 marks, no standing projection at the close
table counts, competitors 4, record holders 3, marks walked 16
```

### reign

The reign command prints the meet read spell by spell, naming each maximal run of consecutive marks one competitor held the record after.

```text
$ paceghost reign examples/meet.json
meet reign, 3 days
spell, operator, first mark at 300 seconds on the first day, last mark at 400 seconds on the first day, 2 marks
spell, dawn fork, first mark at 600 seconds on the first day, last mark at 600 seconds on the first day, 1 marks
spell, operator, first mark at 700 seconds on the first day, last mark at 700 seconds on the first day, 1 marks
spell, night fork, first mark at 900 seconds on the first day, last mark at 300 seconds on the second day, 5 marks
spell, dawn fork, first mark at 400 seconds on the second day, last mark at 600 seconds on the third day, 7 marks
reign counts, marks walked 16, spells 5, holders 3, longest spell 7 marks held by dawn fork
```

### days

The days command prints the meet read day by day, naming the marks and the handovers of each day and the record that stood at its close.

```text
$ paceghost days examples/meet.json
meet days, 3 days
day, the first day, marks 8, handovers 3, record at the close held by night fork at a projection of 840
day, the second day, marks 5, handovers 1, record at the close held by dawn fork at a projection of 675
day, the third day, marks 3, handovers 0, record at the close held by dawn fork at a projection of 560
days counts, days 3, marks walked 16, handovers 4
```

### forks

The forks command prints the meet read competitor by competitor, naming every standing each competitor set and the record spells it held and the figures of its close.

```text
$ paceghost forks examples/meet.json
meet forks, 3 days, 4 competitors
competitor operator
standing, at a projection of 1260, set at 300 seconds on the first day
standing, at a projection of 1105.714286, set at 700 seconds on the first day
standing, at a projection of 1140, set at 1200 seconds on the first day
standing, at a projection of 1140, set at 300 seconds on the second day
standing, at a projection of 900, set at 800 seconds on the second day
standing, at a projection of 750, set at 600 seconds on the third day
spell, first mark at 300 seconds on the first day, last mark at 400 seconds on the first day, 2 marks
spell, first mark at 700 seconds on the first day, last mark at 700 seconds on the first day, 1 marks
close, days stood in 3, marks stood at 16, spells held 2, standing projection 750 at the close
competitor night fork
standing, at a projection of 1350, set at 400 seconds on the first day
standing, at a projection of 940, set at 900 seconds on the first day
standing, at a projection of 840, set at 1500 seconds on the first day
standing, at a projection of 1152, set at 500 seconds on the second day
standing, at a projection of 1008, set at 1000 seconds on the second day
standing, at a projection of 720, set at 500 seconds on the third day
spell, first mark at 900 seconds on the first day, last mark at 300 seconds on the second day, 5 marks
close, days stood in 3, marks stood at 15, spells held 1, standing projection 720 at the close
competitor dawn fork
standing, at a projection of 1200, set at 600 seconds on the first day
standing, at a projection of 998.181818, set at 1100 seconds on the first day
standing, at a projection of 675, set at 400 seconds on the second day
standing, at a projection of 560, set at 450 seconds on the third day
spell, first mark at 600 seconds on the first day, last mark at 600 seconds on the first day, 1 marks
spell, first mark at 400 seconds on the second day, last mark at 600 seconds on the third day, 7 marks
close, days stood in 3, marks stood at 14, spells held 2, standing projection 560 at the close
competitor quiet fork
close, days stood in 1, marks stood at 0, spells held 0, no standing projection at the close
forks counts, competitors 4, marks stood at 45, spells 5
```

### marks

The marks command prints the meet read mark by mark, naming the place of each mark in the whole walk, the holder after it, the record figure after it, and the standing the mark took against the state that stood before it.

```text
$ paceghost marks examples/meet.json
meet marks, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, set the standing record
mark 2, at 400 seconds on the first day, operator at a projection of 1260, stood below the standing record of 1260
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, took the record from operator, displacing a projection of 1260
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, took the record from dawn fork, displacing a projection of 1200
mark 5, at 900 seconds on the first day, night fork at a projection of 940, took the record from operator, displacing a projection of 1105.714286
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, stood below the standing record of 940
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, stood below the standing record of 940
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, extended its own record, displacing a projection of 940
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, stood below the standing record of 840
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, took the record from night fork, displacing a projection of 840
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, stood below the standing record of 675
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, stood below the standing record of 675
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, stood below the standing record of 675
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, extended its own record, displacing a projection of 675
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, stood below the standing record of 560
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, stood below the standing record of 560
marks counts, marks walked 16, record marks 7, days 3
```

### standings

The standings command prints the meet read at the close of each day, naming every competitor's standing at every day's close and closing each section with the closing line of the meet report for that day.

```text
$ paceghost standings examples/meet.json
meet standings, 3 days, 4 competitors
day, the first day, standings 3
competitor operator, standing projection 1140 at the close
competitor night fork, standing projection 840 at the close
competitor dawn fork, standing projection 998.181818 at the close
competitor quiet fork, no standing projection at the close
close of the first day, record held by night fork at a projection of 840
day, the second day, standings 3
competitor operator, standing projection 900 at the close
competitor night fork, standing projection 1008 at the close
competitor dawn fork, standing projection 675 at the close
competitor quiet fork, no standing projection at the close
close of the second day, record held by dawn fork at a projection of 675
day, the third day, standings 3
competitor operator, standing projection 750 at the close
competitor night fork, standing projection 720 at the close
competitor dawn fork, standing projection 560 at the close
competitor quiet fork, no standing projection at the close
close of the third day, record held by dawn fork at a projection of 560
standings counts, days 3, competitors 4, standings held 9
```

### traces

The traces command prints the meet read competitor by competitor at the close of each day, naming every competitor's standing at the close of each day in one section of its own and the closes at which it held a standing.

```text
$ paceghost traces examples/meet.json
meet traces, 3 days, 4 competitors
competitor operator
the first day, standing projection 1140 at the close
the second day, standing projection 900 at the close
the third day, standing projection 750 at the close
close, standings held at 3 closes, standing projection 750 at the close
competitor night fork
the first day, standing projection 840 at the close
the second day, standing projection 1008 at the close
the third day, standing projection 720 at the close
close, standings held at 3 closes, standing projection 720 at the close
competitor dawn fork
the first day, standing projection 998.181818 at the close
the second day, standing projection 675 at the close
the third day, standing projection 560 at the close
close, standings held at 3 closes, standing projection 560 at the close
competitor quiet fork
the first day, no standing projection at the close
the second day, no standing projection at the close
the third day, no standing projection at the close
close, standings held at 0 closes, no standing projection at the close
traces counts, competitors 4, days 3, standings held 9
```

### margins

The margins command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, the nearest standing held after it by a competitor other than its holder, and the margin by which the record stands ahead of that nearest standing.

```text
$ paceghost margins examples/meet.json
meet margins, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, nearest standing 1350 held by night fork, margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, nearest standing 1260 held by operator, margin 60
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, nearest standing 1200 held by dawn fork, margin 94.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, nearest standing 1105.714286 held by operator, margin 165.714286
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, nearest standing 998.181818 held by dawn fork, margin 58.181818
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, nearest standing 998.181818 held by dawn fork, margin 58.181818
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, nearest standing 998.181818 held by dawn fork, margin 158.181818
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, nearest standing 998.181818 held by dawn fork, margin 158.181818
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, nearest standing 840 held by night fork, margin 165
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, nearest standing 1140 held by operator, margin 465
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, nearest standing 900 held by operator, margin 225
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, nearest standing 900 held by operator, margin 225
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, nearest standing 900 held by operator, margin 340
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, nearest standing 720 held by night fork, margin 160
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, nearest standing 720 held by night fork, margin 160
margins counts, marks walked 16, marks with another standing 15, days 3, closest margin 58.181818 at 1100 seconds on the first day
```

### spread

The spread command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, the count of competitors holding a standing after it, the farthest standing held after it by a competitor other than its holder, and the spread by which that farthest standing stands behind the record.

```text
$ paceghost spread examples/meet.json
meet spread, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, field of 1, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, field of 2, farthest standing 1350 held by night fork, spread 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, field of 3, farthest standing 1350 held by night fork, spread 150
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, field of 3, farthest standing 1350 held by night fork, spread 244.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, field of 3, farthest standing 1200 held by dawn fork, spread 260
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, field of 3, farthest standing 1105.714286 held by operator, spread 165.714286
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, field of 3, farthest standing 1140 held by operator, spread 200
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, field of 3, farthest standing 1140 held by operator, spread 300
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, field of 3, farthest standing 1140 held by operator, spread 300
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, field of 3, farthest standing 1140 held by operator, spread 465
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, field of 3, farthest standing 1152 held by night fork, spread 477
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, field of 3, farthest standing 1152 held by night fork, spread 477
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, field of 3, farthest standing 1008 held by night fork, spread 333
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, field of 3, farthest standing 1008 held by night fork, spread 448
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, field of 3, farthest standing 900 held by operator, spread 340
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, field of 3, farthest standing 750 held by operator, spread 190
spread counts, marks walked 16, marks with another standing 15, days 3, fullest field 3 at 600 seconds on the first day
```

### middle

The middle command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, the middle standing held after it by a competitor other than its holder, and the middle margin by which the record stands ahead of that middle standing.

```text
$ paceghost middle examples/meet.json
meet middle, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, middle standing 1350 held by night fork, middle margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, middle standing 1260 held by operator, middle margin 60
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, middle standing 1200 held by dawn fork, middle margin 94.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, middle standing 1105.714286 held by operator, middle margin 165.714286
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, middle standing 998.181818 held by dawn fork, middle margin 58.181818
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, middle standing 998.181818 held by dawn fork, middle margin 58.181818
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, middle standing 998.181818 held by dawn fork, middle margin 158.181818
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, middle standing 998.181818 held by dawn fork, middle margin 158.181818
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, middle standing 840 held by night fork, middle margin 165
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, middle standing 1140 held by operator, middle margin 465
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, middle standing 900 held by operator, middle margin 225
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, middle standing 900 held by operator, middle margin 225
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, middle standing 900 held by operator, middle margin 340
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, middle standing 720 held by night fork, middle margin 160
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, middle standing 720 held by night fork, middle margin 160
middle counts, marks walked 16, marks with another standing 15, days 3, closest middle margin 58.181818 at 1100 seconds on the first day
```

### tails

The tails command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, the lower tail standing and the upper tail standing held after it by the field behind its holder, and the lower tail margin and the upper tail margin by which the record stands ahead of each tail standing.

```text
$ paceghost tails examples/meet.json
meet tails, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, lower tail standing 1350, lower tail margin 90, upper tail standing 1350, upper tail margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, lower tail standing 1260, lower tail margin 60, upper tail standing 1350, upper tail margin 150
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, lower tail standing 1200, lower tail margin 94.285714, upper tail standing 1350, upper tail margin 244.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, lower tail standing 1105.714286, lower tail margin 165.714286, upper tail standing 1200, upper tail margin 260
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, lower tail standing 998.181818, lower tail margin 58.181818, upper tail standing 1105.714286, upper tail margin 165.714286
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, lower tail standing 998.181818, lower tail margin 58.181818, upper tail standing 1140, upper tail margin 200
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, lower tail standing 998.181818, lower tail margin 158.181818, upper tail standing 1140, upper tail margin 300
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, lower tail standing 998.181818, lower tail margin 158.181818, upper tail standing 1140, upper tail margin 300
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, lower tail standing 840, lower tail margin 165, upper tail standing 1140, upper tail margin 465
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, lower tail standing 1140, lower tail margin 465, upper tail standing 1152, upper tail margin 477
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, lower tail standing 900, lower tail margin 225, upper tail standing 1152, upper tail margin 477
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, lower tail standing 900, lower tail margin 225, upper tail standing 1008, upper tail margin 333
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, lower tail standing 900, lower tail margin 340, upper tail standing 1008, upper tail margin 448
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, lower tail standing 720, lower tail margin 160, upper tail standing 900, upper tail margin 340
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, lower tail standing 720, lower tail margin 160, upper tail standing 750, upper tail margin 190
tails counts, marks walked 16, marks with another standing 15, days 3, closest lower tail margin 58.181818 at 1100 seconds on the first day, closest upper tail margin 90 at 400 seconds on the first day
```

### mean

The mean command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, the mean standing held after it by the field behind its holder, and the mean margin by which the record stands ahead of the mean standing.

```text
$ paceghost mean examples/meet.json
meet mean, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, mean standing 1350, mean margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, mean standing 1305, mean margin 105
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, mean standing 1275, mean margin 169.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, mean standing 1152.857143, mean margin 212.857143
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, mean standing 1051.948052, mean margin 111.948052
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, mean standing 1069.090909, mean margin 129.090909
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, mean standing 1069.090909, mean margin 229.090909
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, mean standing 1069.090909, mean margin 229.090909
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, mean standing 990, mean margin 315
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, mean standing 1146, mean margin 471
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, mean standing 1026, mean margin 351
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, mean standing 954, mean margin 279
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, mean standing 954, mean margin 394
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, mean standing 810, mean margin 250
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, mean standing 735, mean margin 175
mean counts, marks walked 16, marks with another standing 15, days 3, closest mean margin 90 at 400 seconds on the first day
```

### median

The median command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, the median standing held after it by the field behind its holder, and the median margin by which the record stands ahead of the median standing.

```text
$ paceghost median examples/meet.json
meet median, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, median standing 1350, median margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, median standing 1305, median margin 105
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, median standing 1275, median margin 169.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, median standing 1152.857143, median margin 212.857143
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, median standing 1051.948052, median margin 111.948052
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, median standing 1069.090909, median margin 129.090909
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, median standing 1069.090909, median margin 229.090909
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, median standing 1069.090909, median margin 229.090909
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, median standing 990, median margin 315
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, median standing 1146, median margin 471
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, median standing 1026, median margin 351
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, median standing 954, median margin 279
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, median standing 954, median margin 394
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, median standing 810, median margin 250
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, median standing 735, median margin 175
median counts, marks walked 16, marks with another standing 15, days 3, closest median margin 90 at 400 seconds on the first day
```

### quartiles

The quartiles command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, the lower quartile standing and the upper quartile standing held after it by the field behind its holder, and the lower quartile margin and the upper quartile margin by which the record stands ahead of each.

```text
$ paceghost quartiles examples/meet.json
meet quartiles, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, lower quartile standing 1350, lower quartile margin 90, upper quartile standing 1350, upper quartile margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, lower quartile standing 1260, lower quartile margin 60, upper quartile standing 1350, upper quartile margin 150
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, lower quartile standing 1200, lower quartile margin 94.285714, upper quartile standing 1350, upper quartile margin 244.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, lower quartile standing 1105.714286, lower quartile margin 165.714286, upper quartile standing 1200, upper quartile margin 260
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, lower quartile standing 998.181818, lower quartile margin 58.181818, upper quartile standing 1105.714286, upper quartile margin 165.714286
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, lower quartile standing 998.181818, lower quartile margin 58.181818, upper quartile standing 1140, upper quartile margin 200
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, lower quartile standing 998.181818, lower quartile margin 158.181818, upper quartile standing 1140, upper quartile margin 300
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, lower quartile standing 998.181818, lower quartile margin 158.181818, upper quartile standing 1140, upper quartile margin 300
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, lower quartile standing 840, lower quartile margin 165, upper quartile standing 1140, upper quartile margin 465
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, lower quartile standing 1140, lower quartile margin 465, upper quartile standing 1152, upper quartile margin 477
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, lower quartile standing 900, lower quartile margin 225, upper quartile standing 1152, upper quartile margin 477
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, lower quartile standing 900, lower quartile margin 225, upper quartile standing 1008, upper quartile margin 333
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, lower quartile standing 900, lower quartile margin 340, upper quartile standing 1008, upper quartile margin 448
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, lower quartile standing 720, lower quartile margin 160, upper quartile standing 900, upper quartile margin 340
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, lower quartile standing 720, lower quartile margin 160, upper quartile standing 750, upper quartile margin 190
quartiles counts, marks walked 16, marks with another standing 15, days 3, closest lower quartile margin 58.181818 at 1100 seconds on the first day, closest upper quartile margin 90 at 400 seconds on the first day
```

### range

The range command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, and the interquartile range held after it by the field behind its holder, the upper quartile standing less the lower quartile standing of that field.

```text
$ paceghost range examples/meet.json
meet range, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, interquartile range 0
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, interquartile range 90
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, interquartile range 150
mark 5, at 900 seconds on the first day, night fork at a projection of 940, interquartile range 94.285714
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, interquartile range 107.532468
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, interquartile range 141.818182
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, interquartile range 141.818182
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, interquartile range 141.818182
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, interquartile range 300
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, interquartile range 12
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, interquartile range 252
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, interquartile range 108
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, interquartile range 108
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, interquartile range 180
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, interquartile range 30
range counts, marks walked 16, marks with another standing 15, days 3, narrowest interquartile range 0 at 400 seconds on the first day
```

### midhinge

The midhinge command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, and the midhinge standing held after it by the field behind its holder, the mean of the lower quartile standing and the upper quartile standing of that field.

```text
$ paceghost midhinge examples/meet.json
meet midhinge, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, midhinge standing 1350, midhinge margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, midhinge standing 1305, midhinge margin 105
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, midhinge standing 1275, midhinge margin 169.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, midhinge standing 1152.857143, midhinge margin 212.857143
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, midhinge standing 1051.948052, midhinge margin 111.948052
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, midhinge standing 1069.090909, midhinge margin 129.090909
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, midhinge standing 1069.090909, midhinge margin 229.090909
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, midhinge standing 1069.090909, midhinge margin 229.090909
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, midhinge standing 990, midhinge margin 315
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, midhinge standing 1146, midhinge margin 471
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, midhinge standing 1026, midhinge margin 351
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, midhinge standing 954, midhinge margin 279
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, midhinge standing 954, midhinge margin 394
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, midhinge standing 810, midhinge margin 250
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, midhinge standing 735, midhinge margin 175
midhinge counts, marks walked 16, marks with another standing 15, days 3, closest midhinge margin 90 at 400 seconds on the first day
```

### midrange

The midrange command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, and the midrange standing held after it by the field behind its holder, the mean of the nearest standing and the farthest standing of that field.

```text
$ paceghost midrange examples/meet.json
meet midrange, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, midrange standing 1350, midrange margin 90
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, midrange standing 1305, midrange margin 105
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, midrange standing 1275, midrange margin 169.285714
mark 5, at 900 seconds on the first day, night fork at a projection of 940, midrange standing 1152.857143, midrange margin 212.857143
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, midrange standing 1051.948052, midrange margin 111.948052
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, midrange standing 1069.090909, midrange margin 129.090909
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, midrange standing 1069.090909, midrange margin 229.090909
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, midrange standing 1069.090909, midrange margin 229.090909
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, midrange standing 990, midrange margin 315
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, midrange standing 1146, midrange margin 471
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, midrange standing 1026, midrange margin 351
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, midrange standing 954, midrange margin 279
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, midrange standing 954, midrange margin 394
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, midrange standing 810, midrange margin 250
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, midrange standing 735, midrange margin 175
midrange counts, marks walked 16, marks with another standing 15, days 3, closest midrange margin 90 at 400 seconds on the first day
```

### width

The width command prints the meet read mark by mark, naming the holder after each mark, the record figure after it, and the field width held after it by the field behind its holder, the farthest standing less the nearest standing of that field.

```text
$ paceghost width examples/meet.json
meet width, 3 days
day, the first day, marks 8
mark 1, at 300 seconds on the first day, operator at a projection of 1260, and no other standing
mark 2, at 400 seconds on the first day, operator at a projection of 1260, field width 0
mark 3, at 600 seconds on the first day, dawn fork at a projection of 1200, field width 90
mark 4, at 700 seconds on the first day, operator at a projection of 1105.714286, field width 150
mark 5, at 900 seconds on the first day, night fork at a projection of 940, field width 94.285714
mark 6, at 1100 seconds on the first day, night fork at a projection of 940, field width 107.532468
mark 7, at 1200 seconds on the first day, night fork at a projection of 940, field width 141.818182
mark 8, at 1500 seconds on the first day, night fork at a projection of 840, field width 141.818182
day, the second day, marks 5
mark 9, at 300 seconds on the second day, night fork at a projection of 840, field width 141.818182
mark 10, at 400 seconds on the second day, dawn fork at a projection of 675, field width 300
mark 11, at 500 seconds on the second day, dawn fork at a projection of 675, field width 12
mark 12, at 800 seconds on the second day, dawn fork at a projection of 675, field width 252
mark 13, at 1000 seconds on the second day, dawn fork at a projection of 675, field width 108
day, the third day, marks 3
mark 14, at 450 seconds on the third day, dawn fork at a projection of 560, field width 108
mark 15, at 500 seconds on the third day, dawn fork at a projection of 560, field width 180
mark 16, at 600 seconds on the third day, dawn fork at a projection of 560, field width 30
width counts, marks walked 16, marks with another standing 15, days 3, narrowest field width 0 at 400 seconds on the first day
```

## Status

Seeded in October 2026. Setup has landed, and Rounds 1 to 42 have closed, with all slices merged on main. Part of the Spectacle line in the 39 repo storefront perfection programme.

## Programme status

- Closed perfection rounds, 42 of 100. A round counts only when a full cycle of work, audit, review, red team, and approval has closed. Seeding and setup are not rounds.

- The Rust port has landed. It carries the behavior the Python package carried, checked against the same goldens, and the Python tree stands removed under PORT-10.
- Local gate, cargo test, cargo fmt --check, and cargo clippy --all-targets -- -D warnings. CI runs the same commands.

<details>
<summary>Verification and round closure ledger (Rounds 1 to 42)</summary>

- Contract, SETUP-1 to SETUP-4 and PG-1 to PG-8 met. PG-1 to PG-4 stand in full form in CONTRACT.md with the Round 1 repair amendments, and Round 1 closed on the merged slice 2 after three reviews, a repair pass, and an approving re-review. PG-5 and PG-6 stand in full form with the Round 2 repair amendment.
- Contract, PG-7 and PG-8 met. They stand in full form in CONTRACT.md, and Round 3 closed on the merged slice 4 after three reviews, a repair pass, and an approving re-review.
- Contract, PG-9 and PG-10 met. They stand in full form in CONTRACT.md with the Round 4 repair amendments, and Round 4 closed on the merged slice 5 after three reviews, a repair pass, and an approving re-review.
- Contract, PG-11 and PG-12 met. They stand in full form in CONTRACT.md with the Round 5 repair amendment, and Round 5 closed on the merged slice 6 after three reviews, a repair pass, and an approving re-review.
- Contract, PG-13 and PG-14 met. They stand in full form in CONTRACT.md, and Round 6 closed on the merged slice 7 after three reviews, a repair pass, and an approving re-review.
- Contract, PG-15 and PG-16 met. They stand in full form in CONTRACT.md, and Round 7 closed on the merged slice 8 after three reviews approving with no findings.
- Contract, PG-17 and PG-18 met. They stand in full form in CONTRACT.md, and Round 8 closed on the merged slice 9 after three reviews, no repair pass, and the red team condition discharged on executed probes.
- Contract, PG-19 and PG-20 met. They stand in full form in CONTRACT.md, and Round 9 closed on the merged slice 10 after three reviews, no repair pass, and the red team condition discharged on executed probes.
- Contract, PG-21 and PG-22 met. They stand in full form in CONTRACT.md under the Round 10 obligations with the FIX-PG-11 repair amendment, and Round 10 closed on the merged slice 11 after three reviews approving with no findings, with the red team's one observation on the field day report carried to a later round as a fencing candidate.
- Contract, PG-23 and PG-24 met. They stand in full form in CONTRACT.md under the Round 11 obligations with the FIX-PG-12 repair amendment, and Round 11 closed on the merged slice 12 after three reviews, one standards Minor on a test comment repaired, with the red team's one observation on the task, phase, model, and recorded_at fields carried to a later round as a fencing candidate.
- Contract, PG-25 and PG-26 met. They stand in full form in CONTRACT.md under the Round 12 obligations with the FIX-PG-13 and FIX-PG-14 repair amendments, and Round 12 closed on the merged slice 13 after three reviews, one standards Minor on a test comment repaired.
- Contract, PG-27 and PG-28 met. They stand in full form in CONTRACT.md under the Round 13 obligations with the FIX-PG-15 repair amendment, and Round 13 closed on the merged slice 14 after three reviews approving with no findings, with one stable toolchain lint repair on the traces tests at the landing.
- Contract, PG-29 and PG-30 met. They stand in full form in CONTRACT.md under the Round 14 obligations, and Round 14 closed on the merged slice 15 after three reviews approving with findings, with the red team's one Minor recorded as a known envelope limit of the shared seconds formatter.
- Contract, PG-31 and PG-32 met. They stand in full form in CONTRACT.md under the Round 15 obligations, and Round 15 closed on the merged slice 16 after three reviews approving with findings, with the one Minor standing against the design record and not the slice.
- Contract, PG-33 and PG-34 met. They stand in full form in CONTRACT.md under the Round 16 obligations, and Round 16 closed on the merged slice 17 after three reviews, with the standards Minor repaired in the slice and the red team's one Minor standing against the evidence record and not the slice.
- Contract, PG-35 and PG-36 met. They stand in full form in CONTRACT.md under the Round 17 obligations, and Round 17 closed on the merged slice 18 after three reviews, with the M-6 evidence item closed by execution and its record corrected in the slice, the refuted pin 2 header claim restated in the slice by a disclosed repair commit, and the red team's one Major standing against the build record and not the slice.
- Contract, PG-37 and PG-38 met. They stand in full form in CONTRACT.md under the Round 18 obligations, and Round 18 closed on the merged slice 19 after three reviews, with the header postures restated to their executed form and the design plan's README pins landed in the slice.
- Contract, PG-39 and PG-40 met. They stand in full form in CONTRACT.md under the Round 19 obligations, and Round 19 closed on the merged slice 20 after three reviews approving with findings, with the pin headers restated to their executed postures and the generated median pin's record comparison repaired in the slice, and the red team's local execution set carried as named debt to the Round 20 design.
- Contract, PG-41 and PG-42 met. They stand in full form in CONTRACT.md under the Round 20 obligations, and Round 20 closed on the merged slice 21 after three reviews, with the red team approving on recomputation of both quartiles goldens byte for byte, the fifth field's fixture restated under the loader rule its design had not modelled, the note's two missing commands pins carried into the slice, and the assertions that passed under their own negation restated to assertions over the binary's own output.
- Contract, PG-43 and PG-44 met. They stand in full form in CONTRACT.md under the Round 21 obligations, and Round 21 closed on the merged slice 22 after three reviews, with the equality condition of PG-44 restated by the FIX-PG-17 repair amendment and the exact subtraction pin added in the same repair, and both range goldens recomputed byte for byte by the red team.
- Contract, PG-45 and PG-46 met. They stand in full form in CONTRACT.md under the Round 22 obligations, and Round 22 closed on the merged slice 23 after three reviews, with the execution record of PG-45 and the probe executions of PG-46 standing executed in the red team's report and in the second shape run on the merged tree, and with the middle reading's holder-alone pin passing under R-6 against the design record's computed class, its executed posture standing in the red team record pin by pin, and with the closed-stream pins of the second shape run skipped under their stated posture at run time, the hosted gate standing as their deciding read, and with the standards review approving with findings at two Observations and the spec review approving with findings at one Minor standing against the design record and the red team approving with findings at one Minor against the design record and three Observations, and with CodeRabbit's one Major answered by the executions and its one Minor dismissed with reason on the record.
- Slice 2 has landed. It carries the recorded run loader that names every malformed field, the ghost rule, the race report, the ghost change report, and the show, ghost, and race commands, with two synthetic example runs and a golden race report under examples.
- The Round 2 slice has landed. It carries the season report over a recorded field of runs grouped by model and the live board over recorded timed reads, with the season and board commands, a synthetic example field, a synthetic ghost record carrying a usage figure, a synthetic example run carrying timed reads, and golden renderings under examples. PG-5 and PG-6 stand in full form in CONTRACT.md with the Round 2 repair amendment, and Round 2 closed on the merged slice after three reviews, a repair pass, a micro repair, and re-reviews approving the final head. The board reads a finished recording, and watching a real run while it runs remains future work.
- Slice 4 has landed. It carries the field day loader that names every malformed field, the stolen record report that walks the record progression of one window across a field of recorded runs, and the fieldday command, with a synthetic example field day and its golden report under examples.
- Slice 5 has landed. It carries the ladder loader that names every malformed field in a ladder file, the ladder report that reads one field day as it stood at each window in a list and closes with a summary line over the closing holders, and the ladder command, with a synthetic example ladder and its golden report under examples.
- Slice 6 has landed. It carries the rematch loader that names every malformed field in a rematch file, the rematch report that reads two field days as one record progression and closes by naming where the record changed hands between the days, and the rematch command, with two synthetic example rematches and their golden reports under examples.
- Slice 7 has landed. It carries the meet loader that names every malformed field in a meet file, the meet report that reads three or more field days as one record progression and names the closing holder of each day and the day the standing record was set, and the meet command, with a synthetic example meet and its golden report under examples.
- Slice 8 has landed. It carries the meet table that reads a meet competitor by competitor over the one record progression of the meet report, naming the lowest standing projection of each competitor and the day and mark at which it was set, the count of marks each competitor held the record after, and their standing projection at the close, and the table command, with the golden meet table of the standing example meet under examples.
- Slice 9 has landed. It carries the reign reading that reads a meet spell by spell over the one record progression of the meet report, naming each maximal run of consecutive marks one competitor held the record after with the marks it spans and its length, and the count of marks and spells and the longest spell at the close, and the reign command, with the golden reign reading of the standing example meet under examples.
- Slice 10 has landed. It carries the days reading that reads a meet day by day over the one record progression of the meet report, naming the marks and handovers of each day and the record that stood at its close, and the days command, with the golden days reading of the standing example meet under examples, and the README brought to the fleet README standard, its lede, install, quickstart, and usage sections standing with captured output.
- Slice 11 has landed. It carries the forks reading that reads a meet competitor by competitor over the one record progression of the meet report, naming every standing each competitor set and the record spells it held and the figures of its close, and the forks command, with the golden forks reading of the standing example meet under examples, and the label fencing closure of the meet readings under FIX-PG-11, and the README opening paragraph repaired of its lede restatement.
- Slice 12 has landed. It carries the marks reading that reads a meet mark by mark over the one record progression of the meet report, naming the place of each mark in the whole meet and the competitor who held the record after it and the standing the mark took against the state that stood before it, and the marks command, with the golden marks readings of the standing example meet and of a constructed meet under examples, and the label fencing closure of the field day family and the run readings under FIX-PG-12.
- Slice 13 has landed. It carries the standings reading that reads a meet at the close of each day over the one record progression of the meet report, naming every competitor's standing at every day's close and closing each section with the closing line of the meet report for that day, and the standings command, with the golden standings readings of the standing example meet and of a constructed meet under examples, and the file carried fencing closure of the loaders and the summary under FIX-PG-14, and the input forms named at version 1 with the guarded closed stream pin under FIX-PG-13, and the seeded generated fixture family pinned by the closing relations the contract states.
- Slice 14 has landed. It carries the traces reading that reads a meet competitor by competitor at the close of each day over the one record progression of the meet report, naming every competitor's standing at the close of each day in one section of its own and the closes at which it held a standing, and the traces command, with the golden traces readings of the standing example meet and of a constructed meet under examples, and the summary guard order pins completed under FIX-PG-15, and the seeded generated fixture family extended to the traces reading.
- Slice 15 has landed. It carries the margins reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the nearest standing held after it by a competitor other than its holder, and the margin by which the record stands ahead of that nearest standing, and the margins command, with the golden margins readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the nearest standing after each mark, and the seeded generated fixture family extended to the margins reading.
- Slice 16 has landed. It carries the spread reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the count of competitors holding a standing after it, the farthest standing held after it by a competitor other than its holder, and the spread by which that farthest standing stands behind the record, and the spread command, with the golden spread readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the farthest standing and the field after each mark, and the seeded generated fixture family extended to the spread reading.
- Slice 17 has landed. It carries the middle reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the middle standing held after it by a competitor other than its holder, and the middle margin by which the record stands ahead of that middle standing, and the middle command, with the golden middle readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the middle standing after each mark, and the seeded generated fixture family extended to the middle reading.
- Slice 18 has landed. It carries the tails reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the lower tail standing and the upper tail standing held after it by the field behind its holder, and the lower tail margin and the upper tail margin by which the record stands ahead of each tail standing, and the tails command, with the golden tails readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the lower tail standing and the upper tail standing after each mark, and the seeded generated fixture family extended to the tails reading.
- Slice 19 has landed. It carries the mean reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the mean standing held after it by the field behind its holder, and the mean margin by which the record stands ahead of the mean standing, and the mean command, with the golden mean readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the mean standing after each mark, and the seeded generated fixture family extended to the mean reading.
- Slice 20 has landed. It carries the median reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the median standing held after it by the field behind its holder, and the median margin by which the record stands ahead of the median standing, and the median command, with the golden median readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the median standing after each mark, and the seeded generated fixture family extended to the median reading.
- Slice 21 has landed. It carries the quartiles reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the lower quartile standing and the upper quartile standing held after it by the field behind its holder, and the lower quartile margin and the upper quartile margin by which the record stands ahead of each, and the quartiles command, with the golden quartiles readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the lower quartile standing and the upper quartile standing after each mark, and the seeded generated fixture family extended to the quartiles reading, and the record prefix repair across the five standing generated pins, and the README Usage sections for the marks, standings, traces, and margins readings and the standing form guard over the Usage block.
- Slice 22 has landed. It carries the range reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, and the interquartile range held after it by the field behind its holder, the upper quartile standing less the lower quartile standing of that field, and the range command, with the golden range readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the interquartile range after each mark, and the seeded generated fixture family extended to the range reading, and the README range section, and the README badge set.
- Slice 23 has landed. It carries the execution record of the one unexecuted mutation of the Round 21 family and of the census of the opening tree in both shapes, and the probe recompositions of PG-46 over the three probes of the Round 19 record that stood unexecuted as recorded, with no new reading and no new command.
- Contract, PG-47 and PG-48 met. They stand in full form in CONTRACT.md under the Round 23 obligations, and Round 23 closed on the merged slice 24 after three reviews, with FIX-PG-18 spent in the slice on the restatement of PG-47's two first-separation clauses, and with the spec review approving with findings at four Observations standing against records and the standards review approving with findings at one Minor cured in the slice by a comment-only repair and three Observations and the red team approving with findings at four Observations standing against records, its independent transcription reproducing all eight goldens byte for byte and its mutation executions matching the stated splits, and with CodeRabbit's two inline comments standing valid and cured in the slice under FIX-PG-18 and the pin 5 edge case, and with the one erratum the round leaves priced standing as a named records item and not as met work, PG-48's generated paragraph compressing the day-close counts against the family's own computation, its cure standing owed through the amendment mechanism at a later round.
- Contract, PG-49 and PG-50 met. They stand in full form in CONTRACT.md under the Round 24 obligations, and Round 24 closed on the merged slice 25 after three reviews, with FIX-PG-19 spent in the slice on the cure charged at the Round 23 closure, PG-48's generated paragraph standing compressed against the family's own computation, and with FIX-PG-20 spent in the slice on the repairs the round's reviews charged, and with the spec review approving with findings at one Major cured in the slice and one Observation and the standards review approving with findings at one Minor and the red team approving with findings at one Major cured in the slice and one Minor, and with CodeRabbit returning one inline Minor on the slice, posted after the three reviews had read none, standing valid and cured in the slice under FIX-PG-20, and with the charged FIX-PG-19 cure landing as designed and then standing itself miscounted, the design's section 3 account standing true as written and the amendment's conversion carrying one at seven from the first closes alone and fifty-eight from the later closes alone into a by-count partition, the true partition counted on three agreeing instruments at 2 closes at a count of two, 6 at four, 18 at five, 20 at six, 14 at seven, and 7 at nine, with fifty-nine standing at counts of five and more, and with FIX-PG-20 restating the distribution truly in both contract places, and with PG-50's second equality clause standing false in both directions as shipped, pin 1's first mark standing against its necessity and pin 5's fixture standing against its sufficiency, and its restatement to the spread-equals-margin form standing under the same amendment, pin 10 asserting the true condition from its birth and its comment restated to name the parting, and with the build record's two partings standing corrected by the repair report, its pin 10 account's attribution clause and its section 5 repeating the false distribution pair as verified, and with the design note's section 4 carrying the same false pair, standing as a records item since amendments do not reach design notes, and with the Round 22 design record's manifest figure of 73 against the counted 71 standing as a records reconciliation and not as cured work, and with the two stated S postures standing confirmed by execution, pin 5 passing under S-1 whole and the generated pin failing under S-4 at seed 1's tie.
- Contract, PG-51 and PG-52 met. They stand in full form in CONTRACT.md under the Round 25 obligations, and Round 25 closed on the merged slice 26 after three reviews, with the spec review approving with findings at two Observations standing against the design record, and the standards review approving with findings at one Minor and two Observations, and the red team approving with no findings, and with CodeRabbit returning no inline comments on the slice, and with the standards review's Minor standing cured in the slice by the repair commit 85f22890, the cli.rs module doc count restated at twenty seven, comment-only and strip-proven, the census unmoved, and with the design record's seventh section naming two standing command surface pins against the counted three, all three standing restated in the build commit as the landing falsified them, and with pin 8's tie meet standing recomposed in the shipped fixture, the meet as transcribed standing unloadable under the loader's rising-usage rule, every figure the design states standing identical in the shipped lines, and its S-4 discrimination standing proven end to end by the red team on the recomposed fixture itself, and with pin 5's presence in the S-1 and S-6 sets standing on its second edge under the design's own structural rule, its five fixture marks holding under both, and with the day close example pin's split standing as the shape-forced split the execution ran, failing under S-1, S-5, and S-6 and passing under S-2, S-3, and S-4, the design stating it only by reference to the reading pin, and with S-2 and S-3 standing at identical failing sets as honest discrimination stated in the open, the two partners parting from each other by figure inside the round's own fixtures and each standing caught independently at nine pins, a separating fixture standing priced for a later round, and with the three records items standing as records only and not as cured work, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation, and with FIX-PG-21 standing free and unspent through the round.
- Contract, PG-53 and PG-54 met. They stand in full form in CONTRACT.md under the Round 26 obligations, and Round 26, the separation round, closed on the merged slice 27 after three reviews, with the spec review approving with findings at two Observations, and the standards review approving with findings at two Minors and four Observations, with both Minors standing cured in the slice by the repair commit bbb5310a, and the red team approving with no findings on its completion lane's report, its first seating standing incomplete on the write fault and discharged by execution, and with CodeRabbit returning three inline comments on the slice, two standing valid and cured in the repair, the qualifier half of the standards review's first Minor and the quartile standings of its second, and one standing not valid, the exact comparison comment, dismissed on the family's standing print grain tolerance standing at one hundred and thirty one lines of the base's generated file alone, and with the separation standing executed whole, under S-2 the failing set standing at ten with pins 17 and 18 passing, and under S-3 at exactly those ten plus pins 17 and 18, the sets parting at the separating meet's pins and nowhere else, and with the impossibility standing proved at the desk and swept by execution, one thousand five hundred and fourteen meets and three thousand and twenty eight figured marks at no counterexample, the claim's antecedent standing exercised at eight hundred and fifty three marks, and with the two cures standing proven in both directions, pin 16 failing at eight hundred and forty two partings counted against seven hundred and fifty six under disturbances at the tails seat and at the range seat where the unrepaired pin passed whole, and pin 18 failing at its lower quartile assertion under the compensating movement where the unrepaired pin passed, and with the build's fresh extraction re-run standing discharged under the bounded fault limb, the form gate on the identical tree and the hosted gate standing as its verdicts of record, and the repair's own fresh extraction gate standing executed whole at 959 and 0, and with the design note's section 0 base tree string standing for the errata queue, the base commit's tree standing at 7842fa27, and with the three records items of the design note's second section standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation, and with FIX-PG-21 standing free and unspent through the round.
- Contract, PG-55 and PG-56 met. They stand in full form in CONTRACT.md under the Round 27 obligations, and Round 27, the width execution record round, closed on the merged slice 28 after three reviews, the slice standing as pull request 59 merged at a8668aea with main's tree standing verified equal to the repaired slice tree 535193a7 and the census standing at 961, with the spec review approving with findings at three Observations, each standing against the design record and none charged to the slice, and the standards review approving with findings at one Minor and three Observations, the Minor standing charged on the round twenty seven contract pin asserting its headings alone over a round whose whole substance stands in its contract body, and standing cured in the slice by the repair commit 4ad6eef0 extending the pin with ten content assertions over the four PG-55 totals, the posture sentence, and the five W sentences, the cure standing proven in both directions by execution, the repaired pin failing at the falsified S-1 sentence and at the falsified W-2 count where the unrepaired pin passed the whole setup target, and the repair's fresh extraction gate standing executed whole at 961 and 0, and the red team approving with no findings, and with CodeRabbit returning two inline comments on the slice, both standing valid as the standards review's Minor at its two seats and cured in the repair, its LanguageTool sub-notes standing dismissed on the contract's standing spelled out number form, and with the execution record standing confirmed by independent execution whole, under S-1 the suite standing at nine hundred and thirty nine passed and twenty failed, under S-5 at nine hundred and forty passed and nineteen failed, under S-6 at eight hundred and eleven passed and one hundred and forty eight failed standing at one hundred and twenty three distinct names, and under S-4 at nine hundred and fifty five passed and four failed, pins 17 and 18 falling under S-1, S-5, and S-6 and passing under S-4 exactly as the width file's header states, and with the hunt standing executed whole, five fresh edits falling and none passing whole, and the red team's own edit RT-1 falling at ten range family pins as it predicted before its run, and with the tests step standing proven comment only by mechanical stripping and the base and head binaries standing in agreement on two hundred and seventy drives at no parting, and with the design note's fifth section naming a round seven count pin and a Round 27 in flight heading the base's setup file does not carry, the construction standing on the family's executed form and the note's place counts standing exact as occurrence counts, and with the design report's section figure of 7,635 characters standing against the contract side figure of 7,651, the sixteen character difference standing fully accounted and every paragraph standing byte identical between the two spans, and with the standards review's whole family whole obligation cure standing as a priced later round question in the grandjury species, and with the three records items of the Round 26 note's second section standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation, and with the Round 26 design note's section 0 base tree string standing for the errata queue, 0b9e4eea against the true base tree 7842fa27, and with FIX-PG-21 standing free and unspent through the round.
- Contract, PG-57 and PG-58 met. They stand in full form in CONTRACT.md under the Round 28 obligations, PG-57 standing as the whole obligation assertion cure over the contract pins of Rounds 22 through 26 and PG-58 as the hunt record of the field selections beside it, the hunt standing executed whole and no edit passing whole anywhere. The slice standing as pull request 61 merged at f6154458 with main's tree standing verified equal to the repaired slice tree ca0445e8 and the census standing at 963. The spec review approving with findings at one Observation, standing against the design record and none charged to the slice, that PG-58's opening sentence in the design note's fourth section states the hunt's four edits in executed form while its own later sentences stand them computed and carried, the item riding the errata queue. The standards review approving with findings at one Minor and one Observation, the Minor standing charged on the five restated pins carrying no local justification comment naming PG-57 where their alterations land, and standing cured in the slice by the repair commit d5ea2dd9 adding the one comment at each of the five seats in the file's own double slash form naming PG-57 and that the block asserts the standing subsection text whole, the cure standing proven in both directions, and the Observation standing against no text in the slice, the heading count block repeating at six seats in the standing family form and priced forward only. CodeRabbit returning one inline comment on the slice, standing valid as the standards review's Minor at its seat and cured in the same repair. The red team approving with findings at two Observations and nothing charged to the slice, the first standing against the standing record, that the Round 27 contract pin asserts PG-55 and PG-56 by named sentences only with nine sentences of PG-55 and six of PG-56 standing under no literal, priced forward for a later round, and the second naming the helper subsection_span as the cure's one shared component, priced in the open and guarded by its own count assertion. The hunt standing executed whole as first executions, X-1 at the design desk at nine hundred and fifty passed and eleven failed, X-2 at nine hundred and thirty eight passed and twenty three failed, X-3 at nine hundred and forty two passed and nineteen failed at eighteen distinct pins, and X-4 at nine hundred and forty six passed and fifteen failed, every failure an assertion failure and every set standing inside its computed expectation on the single channel ground its edit moves one figure alone. The cure's tightness standing verified by the red team's computation, the twelve span literals standing equal to the spans computed from the head contract under the pins' own semantics, the ten cuts standing re-derived in both directions over every contract reading pin, passing whole at the base and falling on the form at the pin of their own round alone, and the shared span break attempts falling at every seat whose span they move and at no other. The form family standing carried at this closure on the write fault at the attempts the closure report records, the form gate, the ten cuts, the directions d1, d2, r1, rad1, and f57, the candidate legs A and B, and the fresh extraction gate standing unexecuted here as they stood at the build and the red team, their computed sets standing confirmed pin by pin at the red team's desk over every pin that reads the contract text, and the hosted gate on the closure head standing as the verdict of record in their place. The three records items of the Round 26 note's second section standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its day close compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation. The Round 26 design note's section 0 base tree string standing for the errata queue, 0b9e4eea against the true base tree 7842fa27. The Round 27 design record's items standing carried the same way, its note's fifth section naming a round seven count pin and a Round 27 in flight heading the base's setup file does not carry, and its design report's section figure of 7,635 standing against the contract side figure of 7,651. And FIX-PG-21 standing free and unspent through the round.
- Contract, PG-59 and PG-60 met, the two standing in full form in CONTRACT.md under the Round 29 obligations, PG-59 standing as the whole obligation assertion cure over the contract pin of Round 27 and PG-60 as the cut record of the Round 27 cohort beside it, its cuts standing executed whole at their computed seats under the warm up of Round 30, no cut passing whole on the form anywhere, the round standing closed under the rule of PG-60 on that execution. The slice standing as pull request 63 merged at 7a37a2c1 with main's tree standing verified equal to the repaired slice tree d9464174 and the census standing at 965. The spec review approving with findings at one Minor and two Observations, the Minor standing charged to the slice as the wording of the Round 28 hunt ledger carried over Round 29's own family in the standing and slice texts, and standing cured in the slice by the repair commit 4a9a7da3 restating the clause to carried unexecuted at exactly the four seats, two in this file and two in the setup file, the third seat in each file standing as the Round 28 line of PG-58, true of that round and not moved, and the two Observations standing against the design record and the build record with nothing further charged to the slice. The standards review approving with findings at one Minor, two Observations, and one further Minor, the Minor standing charged to the slice as the same wording at its seats and cured in the same repair, the two Observations standing against the design record, its fifth section carrying a false clause over the family it narrates and its seventh section phrasing the construction in five commits where the slice stands in three, and the further Minor standing against the build record, its eighth section's stage tree figures standing nowhere on the remote where the commits' own trees stand read in their place, every blob level claim of the build standing verified whole. The red team approving with findings at one Minor and two Observations, the Minor standing as the same wording at its seats and cured in the same repair, the first Observation standing charged to the slice at no action, that a subsection planted in the Round 27 section outside the two spans passes the restated pin whole, priced in the open, and the second Observation standing against the build record. CodeRabbit returning one inline comment on the slice, standing valid as the same Minor at its seat and cured in the same repair. The cure's tightness standing verified at the red team's desk, the two span literals standing byte-equal to the spans computed from the head contract at 3,479 characters for PG-55 and 2,681 for PG-56, the eight cuts standing re-derived in both directions name for name, and the candidate legs standing read on their whole evaluable surface. The warm up family standing at this closure with one leg executed and the rest carried, the Round 28 form gate standing executed on expectation at the closure's third seating, the whole suite on the Round 28 form tree at 963 passed and 0 failed with the format check and clippy each at exit 0 and no fault signature in its log, and the Round 29 trees standing extracted whole and verified at that seating after ten extraction runs across the closure's three seatings, the base tree and the form tree each at 232 of 232 files matching its remote listing blob for blob, the base tree's last four files standing landed by direct write after their writes refused across twenty one passes of the extractor, the remaining legs standing carried on the write fault, the rate limit stops the closure report records, and the runtime's kills of the hunt's processes mid compile on the contended box, the form gate of Round 29 and its base gate, the ten cuts of Round 28, the directions and the relocation and rad1 and f57 of that round, the eight cuts and directions of Round 29 on its base tree and the ten legs on its form tree including rad1 and f59, and the candidate legs A and B of both rounds standing unexecuted here as they stood at the build and the red team, their computed sets standing confirmed at the red team's desk, and the hosted gate on the closure head standing as the verdict of record in their place. The records items standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, the Round 23 design note's fifth section carrying its day close compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation. The Round 26 design note's section 0 base tree string standing for the errata queue, 0b9e4eea against the true base tree 7842fa27. The Round 27 design record's items standing carried the same way, its note's fifth section namings and its design report's section figure of 7,635 standing against the contract side figure of 7,651. The Round 28 design note's fourth section carrying its PG-58 opening sentence as written. The Round 28 red team's literal counts standing corrected on the record at eight for PG-55 and twelve for PG-56, the extraction standing at five content literals in each body, ten in the two bodies beside the three heading assertions, its sentence counts and its finding standing confirmed whole. And FIX-PG-21 standing free and unspent through the round.
- Contract, PG-61 and PG-62 met, the two standing in full form in CONTRACT.md under the Round 30 obligations, PG-61 standing as the section census cure over the obligations pins of Rounds 22 through 29 and PG-62 as the plant record of the guarded sections beside it, its record standing executed whole at its computed seats under the warm up of Round 30 and the completion execution of PG-64 in Round 31, no plant passing whole on the form inside the guarded sections anywhere, the round standing closed under the rule of PG-62 on that execution. The slice standing as pull request 68 merged at 8aa9462b with main's tree standing verified equal to the repaired slice tree 623cb7ec and the census standing at 967. The spec review approving the slice whole at no finding against it, one Minor and two Observations standing against the design record, the Minor standing as the closed count carried one round early at the slice's status step against the standing form the Round 29 record states, the defect it names standing cured in the slice by the repair the standards review charged, and the two Observations standing as the span figure of PG-61 and the assembled form total each standing one character high in the design desk's assembled copy against the note's printed section the contract step rightly took, and the usage sentence of the note's status section standing in no file at the base or at the head and carrying no seat in the family's status form, with nothing standing against the build record. The standards review approving with findings at one Minor, three Observations, and one further Observation, the Minor standing charged to the slice as the same count at its seats, the README's count line and twenty seven places in the setup file asserting the advanced count of closed rounds while Round 30 stood open, and standing cured in the slice by the repair commit a7ba5f44 restoring the standing count at the count line, at the twenty six carried assertions, and at the born status pin's assertion, the standing and slice lines standing untouched and the census unmoved, the three Observations standing against the design record, its status sections carrying the root wording of the count carry, its span figures standing one character high as the spec review records, and its construction section charging a comment line its helpers section nowhere prints, and the further Observation standing against the build record, its completion seating's sections standing out of numeric order in the banked report with its content standing complete and its cross references reading true. The red team approving with findings at no finding against the slice, two Minors standing against the design record, the span figures as the other axes record them and the Round 29 note's carried family restatement naming the cuts of Round 28 at the status pin of Round 22 and leaving the following rounds' pins unqualified where the Round 28 record prices the obligations pins, and two Majors and one Observation standing against the build record, the warm up's banked Round 28 form tree standing poisoned at its setup file, zeroed by the write fault's silent form after the Round 29 closure ran it whole, the warm up machinery as banked standing unable to complete a single falling leg, its seat table naming status pins for thirteen of the Round 28 family's legs against their records and its failing set reader leaving the separator standing on every failing name it records, and the banked staging transport pricing absence as refusal at twenty seconds a file, the tax that left the build's own warm up standing in its first leg's staging. CodeRabbit returning two inline comments on the slice, the first standing valid as the same Minor at the count line's seat and cured in the same repair, and the second, that the comment above the Round 27 pin should retain its PG-59 attribution beside the PG-61 one, standing dismissed, the comment naming the obligation whose restatement the pin currently stands under in the family's standing single line form, as at every seat at the base. The cure's tightness standing verified at the red team's desk, PG-61's figures standing confirmed by independent derivation at every priced seat, the sixteen whole form spans and the censuses of the eight guarded sections standing re-derived seat by seat, and the census assertions standing enumerated whole over the head tree at exactly their nine charged seats and nowhere else. The warm up family standing at this closure with the carried families of Rounds 28 and 29 standing executed whole on expectation at the red team's hunt and the plant record of this round standing executed in its base direction whole and in nine of its twenty form legs, the Round 28 family standing executed at the hunt's corrected tables on the repaired form tree, its form gate at 963 passed and 0 failed, its ten cuts each at the obligations pin of its own round at 962 passed and 1 failed, its directions at the Round 25 pin, its relocation at the pins of Rounds 25 and 26 together, rad1 passing whole, f57 at the Round 28 obligations pin, and its candidate legs at 961 passed and none failed and at 960 passed and 3 failed on the pins its record prices, the Round 29 family standing executed beside it, its base gate at 963 passed and 0 failed and its eight base legs on their computed splits, its form gate standing executed on its clean re-run at 965 passed and 0 failed after one fault straddled run standing as no evidence for its set, its eight form legs each at the Round 27 obligations pin, rad1 passing whole at 965, f59 at the Round 29 obligations pin, and its candidate legs at 963 passed and none failed and at 962 passed and 3 failed, the plant record of this round standing executed in its base direction, the eight plants at the ends of the sections of Rounds 22 through 29 and the cut of one sentence of the Round 29 surface paragraph each passing the whole suite at 965 passed and none failed, and in its form direction at the nine plants at the ends of the sections of Rounds 22 through 30, each falling at its own section's obligations pin alone at 966 passed and 1 failed, its remaining legs standing carried on the write fault at this closure, the plant before the first obligation of the Round 29 section standing fault straddled once with no test executed and no evidence read off it, and the plant between the second obligation and the surface, the plant inside the span of PG-60, the removal of the Round 29 fixture subsection, the rename of the Round 28 surface subheading, the relocation of the Round 28 fixture subsection into the Round 29 section, the promotion of the Round 29 fixture subsection, the plants at the ends of the sections of Rounds 21 and 12, the surface cut on the form, the control cut of PG-60, and the candidate legs A and B standing unexecuted with the hunt standing in flight on them in their charged order under the red team's driver on the shared ledger, its probe cycles standing against the shut window at this closure's construction, no leg of any family standing fallen anywhere but its computed seat at any execution in the record, and the hosted gate on the closure head standing as the verdict of record in their place. The records items standing carried forward named with no cure charged, the Round 29 design note's fifth section carrying its part executed clause over the cuts of PG-60 where nothing stood executed, the root wording of the Minor its reviews charged and its slice cured, its seventh section speaking of five commits where the slice as built stood in three, the Round 29 build report's three stage tree figures standing nowhere on the remote against the true stage trees, the Round 28 red team's literal counts of eight and twelve standing against the extracted five content literals in each body, the Round 30 design record's span figure of PG-61 at 2,841 characters and its form total at 433,775 standing against the measured 2,840 and 433,774, and the Round 29 note's carried family restatement standing as the red team prices it in its review. And FIX-PG-21 standing free and unspent through the round.
- Contract, PG-63 and PG-64 met, the two standing in full form in CONTRACT.md under the Round 31 obligations, PG-63 standing as the earned met forms of the standing lines of Rounds 29 and 30 and PG-64 as the completion record of the plant family of PG-62 beside it, its relocation leg standing executed at its corrected construction at its priced seat, no leg of the plant family standing carried, the round standing closed under the rule of PG-64 on that execution.
- Contract, PG-65 and PG-66 met, the two standing in full form in CONTRACT.md under the Round 32 obligations, PG-65 standing as the paragraph text extension over the guarded sections and PG-66 as the extension record of the guarded sections' texts beside it, its sixty five legs standing executed whole at their computed seats under the red team's execution after the slice landed, no cut of a guarded section's standing texts passing whole on the form anywhere, the round standing closed under the rule of PG-66 on that execution. The slice standing as pull request 76 merged at 8123f189 with main's tree standing verified equal to the slice tree a0c67f95 and the census standing at 971. The spec review approving the slice whole at no finding against it, one Minor standing against the design record, the note and its report stating the base commit at a hash that stands nowhere on the remote with two parents where the remote's main stands at the true base commit single parented on the Round 31 closure, the tree the note charges standing byte identical to the tree that main carries, with nothing standing against the build record. The standards review approving with findings at one Observation, the Observation standing priced in the open and not charged, the helper section_span repeating the opening shape of the standing helper subsection_span, the shared head standing as the seat PG-65's own text prices and the two helpers parting at the seat the extension exists for, one Minor standing against the design record at the same base commit seat the spec review records, with nothing standing against the build record. The red team approving the slice whole at no finding against it across its three seatings, its verdict standing seated at the third, the sixty five legs standing executed whole at their computed seats as the opening movement states, three Minors standing against the design record, the base commit's stated identity at the seat the other axes record, the thirty texts standing measured at 24,096 characters under the join measure at the base against the note's printed 24,097 with the fixture paragraph of Round 27 at 9,591 against its printed 9,592, the whole parting standing at the Round 31 fixture span at the file's end, and candidate leg B standing computed at 968 passed and 3 failed against its executed 967 passed and 4 failed, the fourth fall standing at the obligations pin of Round 31, the design's own priced position seat standing omitted from the computation, and one Minor standing against the build record, its fourth section claiming the join measure's exactness in sum at the base against its own fifth section's measure of 338 characters at that seat. CodeRabbit returning a summary comment on the slice stating no actionable comments, no inline comment standing on the pull request and no finding standing from it. The cure's tightness standing verified at the red team's desk, the thirty texts standing re-derived over the head contract seat by seat under the helper's join measure, the spans of the guarded sections standing re-derived under both measures, the discrimination standing re-summed at 65 legs with no dud, and the census standing recounted at 971 over the head tree. PG-66's paragraph standing restated to its executed form at this closure under the swap its own text states, the swap standing named in the closure's report, its whole span literal standing restated beside it in the born obligations pin. The two executions the verdict lane left carried standing carried again at this closure on the write fault, the whole run of the Round 27 fixture leg standing attempted four times at this seating in its own fresh target directories, every attempt standing refused at the build on the fault's signatures with no test standing executed and no assertion standing fallen, and its staging standing refused whole across this seating's copy passes, the hosted gate on the closure head standing as the verdict of record in their place. The records items standing carried forward named with no cure charged, the design note's eighth section carrying the setup obligations preamble standing read at 13 sentences under the design desk's grain against the 22 the Round 30 note states for that section's body, and the design record's and the build record's Minors standing as their reviews record them for the errata queue. And FIX-PG-21 standing free and unspent through the round.
- Contract, PG-67 and PG-68 met, the two standing in full form in CONTRACT.md under the Round 33 obligations, PG-67 standing as the guarded form cure over the sections of Rounds 13 through 21 and PG-68 as the cure record of those sections beside it, its one hundred and two legs standing executed in four of their seats at this closure and carried in the remaining ninety eight under the write fault, the carrying standing charged forward from this close exactly as the evidence leaves it, the round standing closed on the counted fault evidence with the hosted gate as the verdict of record for every carried leg. The slice standing as pull request 80 merged at a76ecf92 with main's tree standing verified equal to the repaired slice tree 8abe17cd and the census standing at 973. The spec review approving the slice whole at no finding against it, one Minor standing against the design record, the guarded cohort figure standing at twenty in the note's first and third sections against the twenty one the contract's own precedent seats fix, and one Minor standing against the build record, the warm up's carrying standing honestly named at every place it touches and discharged on the build report's counted fault evidence with the hosted gate as verdict of record. The standards review approving at no finding against the slice, the design record, or the build record, its reading of the CodeRabbit comment standing as its one dispute, the comment's proposed figure standing at no place in the slice's texts at its seat. The red team approving with one Major standing against the slice and the design record at the same seat, PG-67's closing sentence and the born pin's matching literal stating the cohort at twenty sections where PG-63 states ten at Round 31's close and PG-65 eleven at Round 32's close in the identical sentence form, the stating round's own section standing inside the count at both seats, so the figure stands checkable false from the contract's own text alone, the Major standing cured in the slice by the repair commit c7ab2b83 restating the one word in the contract and in the pin's literal together, and the cure standing re-verified entire at no residual finding, the figure standing at twenty one in both texts at the repaired head. CodeRabbit returning one inline comment on the slice, standing valid as the same figure at its seat and cured in the same repair, its style notes standing as no defect under the family's standing prose form and dismissed silently. The cure's tightness standing verified at the red team's desk, the witness form standing verified pin by pin over the nine restated pins and the born pin, the enumeration's figures standing re-derived whole, the eighteen obligations at 433 sentences and the twenty seven standing texts at 162 sentences and 37,070 characters, the position seat standing at its exact measure, and the discrimination standing re-derived by an independent mirror over the slice's own pins at one hundred and eight evaluations with no deviation. PG-68's paragraph standing in its carried form whole at this closure, no swap standing made, its text and its whole span literal standing as the slice left them, the execution and the swap standing charged forward beside the legs themselves. The executions standing run at this closure in the design record's order, the fault free whole run of the Round 27 fixture leg standing executed at its computed seat of 970 passed and one failed after its carrying across two closures, the fresh extraction gate standing at 971 passed and none failed over the base tree, the base gate and the form gate standing whole at 971 passed and none failed and at 973 passed and none failed, the cuts of PG-27, of PG-28, and of the preamble in the Round 13 section standing executed whole on the base at 971 passed and none failed each, and the cut of PG-27 in the Round 13 section standing executed on the form at 972 passed and one failed at the obligations pin of Round 13 alone, the remaining ninety eight legs of the record standing carried named at their counted attempts in the closure's report beside the two candidate legs and the fresh extraction gate over the slice head standing carried at five counted attempts each, no leg standing fallen anywhere but its computed seat at any execution of this closure and the stopping rule of PG-68 standing unfired. The records items standing carried forward named with no cure charged, the design note's first and third sections and the design report's fourth section carrying the cohort figure of twenty as written, the shipped seats standing cured by the repair, and the Round 32 design record's and build record's items standing in the errata queue as their reviews record them. And FIX-PG-21 standing free and unspent through the round.
- Contract, PG-69 and PG-70 met, the two standing in full form in CONTRACT.md under the Round 34 obligations, PG-69 standing as the guarded form cure over the sections of Rounds 1 through 12, its twelve obligations pins standing born in the guarded form at the slice and asserting their sections whole, and PG-70 as the cure record of those sections beside it, its one hundred and twenty eight legs standing carried unexecuted whole under the write fault beside the inherited ledger of PG-68 standing carried whole again, no leg of either record standing executed at the build or at this closure, the round standing closed on the counted fault evidence with the hosted gate as the verdict of record for every carried leg. The slice standing as pull request 85 merged at 1074dba6 with main's tree standing verified equal to the repaired slice tree 8ff682c6 and the census standing at 987. The spec review approving the slice with two Minors, each a form parting against an express charge of the design, the born block standing seated between the Round 13 pin and its standing head comment so the comment headed the round one born pin and the Round 13 pin stood bare, and the standing line standing appended after the slice line in place of its charged seat at the standing run's end, both Minors standing cured entire in the slice by the two repair commits, each a pure line move proven at its seat, and the cure standing re-verified entire at no residual finding, one Minor standing against the design record, its sixth section's summary sentence stating the inherited ledger's per leg attempts at one hundred and twenty eight where its own itemization sums to one hundred and sixteen, and one Observation standing against the build record, the fresh extraction gate standing executed in place over the verified extraction in place of a materialized copy, its substance standing verified whole at the reviews' hands. The standards review approving at no finding against the slice or the design record and one Observation against the build record, its corrections standing in later sections in the family's append only form. The red team approving with one Observation against the slice, the cure record standing unexecuted in its carried form under the design's own carried course, and two Observations against the build record, the per attempt refusal evidence standing unbanked on disk with the discharge resting on the state files' structure and the lanes' narrated probes, and the inherited figure of one hundred and sixteen standing reconciled only beside the Round 33 closure ledger's itemization. CodeRabbit returning four inline comments on the slice, each a Minor quick win in the setup file, each standing dismissed in the build record under the owner's standing disposition, the born pins standing in the design's charged witness form, priced and executed at the reviews' hands, and no argument standing posted. The hunt standing carried on the counted fault evidence of the build record, the driver standing under supervision with its state files standing at done empty and deviation null in both phases at this closure's read, the first leg of the first phase, the surface cut of the Round 13 section on the base, standing at 5,471 counted attempts with the phase's attempts standing at 5,585 in sum and the second phase standing at five counted attempts over four legs with its remaining legs at none, every refusal standing a fault signature at the materialize seat, no totals standing parted and no set standing deviated at any completed run, there standing none, and the stopping rules of PG-68 and PG-70 standing unfired. The candidate leg of the status step standing executed at this closure as a first execution over the base tree the round opens from, at 983 passed and 4 failed, its falls standing at the obligations pin of Round 34 as born, the status pin of Round 34 as born, the round four status pin on its restated count, and the obligations pin of Round 33 on its refreshed fixture literal, exactly its computed set, every fall standing by assertion at its pin's own seat and no fault fall standing beside the set, its sibling candidate leg of the tests step standing carried at one counted attempt. The paragraphs of PG-70 and of PG-68 standing in their carried forms whole at this closure, no swap standing made, their texts and their whole span literals standing as the slice left them, the executions and the swaps standing charged forward beside the legs themselves. The records items standing carried forward named with no cure charged, the design record's sixth section figure standing as written, the build record's Observations standing as their reviews record them, and the slice's carried posture standing as the round's open record. And FIX-PG-22 standing free and unspent through the round.
- Contract, PG-71 and PG-72 met, the two standing in full form in CONTRACT.md under the Round 35 obligations, PG-71 standing as the guarded form cure over the amendment sections, its eleven amendment pins standing born in the guarded form at the slice and asserting their sections whole, the obligations pin of Round 17 standing restated over the body of FIX-PG-16 inside its section and the obligations pin of Round 34 standing on its one refreshed fixture literal, and PG-72 as the cure record of those sections beside it, its seventy four legs standing in their split form at this closure, the control leg and the form cut of the first sentence of FIX-PG-1 standing executed at the build at their computed seats, six proof legs of the base direction standing executed at the design desk at theirs, and the remaining sixty six legs standing carried unexecuted under the write fault, beside the inherited ledger of PG-68 standing carried in part again, four of its one hundred and two legs standing executed at the build at their computed seats and its remaining ninety eight standing carried at their counted attempts, and the cure record of PG-70 standing carried whole again, no leg of it standing executed at any seat of the round, no swap of any of the three records standing fired at any seat, the round standing closed on the counted fault evidence with the hosted gate as the verdict of record for every carried leg. The slice standing as pull request 89 merged at 6dd93db3 with main's tree standing verified equal to the reviewed slice tree 58168041 and the census standing at 1,000. The spec review approving the slice at no finding against it, two Minors standing against the design record, the standing and slice lines standing two high in its fifth section's figures against its own persisted forms, and the born pins' label loop form standing unpriced against the crate's lint gate, the parting standing cured on the slice by the one repair commit, and one Observation standing against the build record, its closing summary compressing the design desk's executions of the round's own family. The standards review approving with one Observation against the slice, the eleven born pins standing in two binding forms for the one label assertion, the direct form at the seven single body pins standing forced by the lint and stated in the open, one Observation standing against the design record, and one against the build record. The red team approving with one Observation against the slice, the carried posture itself standing as the design's own carried course followed and disclosed in the open, one Minor standing against the design record on the same two figures, and one Observation standing against the build record, the per attempt refusal lines for the first leg's last three counted attempts standing unbanked on disk, the unbanked gap of the round before standing narrowed to those attempts with no figure standing wrong. The repair standing as one commit on the slice, restating the seven single body amendment pins' label assertions in the direct form the lint prescribes, confined to exactly seven hunks with no assertion, span, or census standing moved, the suite standing green whole over the repaired head and both hosted gates standing at success on it. CodeRabbit returning no inline comment on the slice, its disposition standing empty at the owner's own read. The hunt standing carried on the counted fault evidence of the build record, its state files standing at done empty and deviation null in both phases at this closure's read, the first phase standing at one hundred and sixty four legs with attempts summing to 5,587, its first leg, the surface cut of the Round 13 section on the base, standing at 5,473 counted attempts, and the second phase standing at seventy one legs with five counted attempts over four legs, every refusal standing a fault signature at the materialize seat, no totals standing parted and no set standing deviated at any completed run, and the stopping rules of PG-68, of PG-70, and of PG-72 standing unfired. The candidate leg of the status step standing executed at this closure as a first execution over the base tree the round opens from, at 996 passed and 4 failed, its falls standing at the obligations pin of Round 35 standing born, the status pin of Round 35 standing born, the round four status pin on its restated count, and the obligations pin of Round 34 on its refreshed fixture literal, exactly its computed set, every fall standing by assertion at its pin's own seat and no fault fall standing beside the set, its sibling candidates standing executed at the build, candidate A at 997 passed and one failed at the obligations pin of Round 34 alone and candidate B at 996 passed and four failed at its four computed pins. The paragraphs of PG-72, of PG-70, and of PG-68 standing in their carried forms whole at this closure, no swap standing made, their texts and their whole span literals standing as the slice left them, the executions and the swaps standing charged forward beside the legs themselves. The records items standing carried forward named with no cure charged, the design record's two Minors standing as written, the slice's two binding forms standing as its open record, the narrowed unbanked attempts standing as the hunt's open record, and the carried posture standing as the round's open record. And FIX-PG-22 standing free and unspent through the round.
- Contract, PG-73 and PG-74 met, the two standing in full form in CONTRACT.md under the Round 36 obligations, PG-73 standing as the guarded form cure over the port section and PG-74 as the cure record of that section beside it, its thirty four legs standing executed whole at their computed seats, the assembled contract standing at 491,259 characters and parting from the design record's persisted assembly in the paragraph of PG-74 alone, the round standing closed under the rule of PG-74. The owner's dismissal of CodeRabbit finding 4732481805 on pull request 94 stands recorded here, the finding asking the obligations to state forty eight guarded sections, where PG-73's own text states the guarded sections standing at forty seven at this round's close, the thirty five sections of the rounds, the eleven sections of repair amendments, and the port section, the port pin's census assertion agreeing, the suite standing green whole at the slice head on that text, and the finding's forty eight resting on counting thirty six round sections where the contract's census stands at thirty five.
- Contract, PG-75 and PG-76 met, the two standing in full form in CONTRACT.md under the Round 37 obligations, PG-75 standing as the guarded form cure over the stub form section and PG-76 as the cure record of that section beside it, its twenty two legs standing executed whole at their computed seats, four of them standing proven in their base direction at the design desk and eighteen of them standing as first executions at the warm up of the build beside candidate A, the assembled contract standing at 501,475 characters and parting from the design record's persisted assembly at 501,113 characters in the paragraph of PG-76 alone, that paragraph standing at 3,998 characters against the 3,636 of its carried form, the round standing closed under the rule of PG-76. The three reviews of the slice stand approving whole, the spec fidelity review approving the slice diff at no finding and the build record with two Observations, the first seating's parted setup figure and the hosted sentence naming fewer runs than the head's full list, the standards review approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, and the red team approving the slice diff at no finding and the build record with one Observation on the parted setup figure. CodeRabbit finding 4746742162 on pull request 98 stands cured inside the slice, the finding claiming that a subsection planted inside the stub form section fails on the span equality of the stub pin and never reaches its census, against the failure seat PG-75 states for it, the owner's verification lane confirming the finding at the interior seat it names, the cure standing as one added commit seating the pin's census assertion before its span equality, and the cure re-verification grading the cure CURED ENTIRE at no finding, the interior plant now failing on the census as PG-75 states, a sentence cut still failing on the span equality, and the end seat standing unmoved. The owner's dismissal of CodeRabbit finding 4733679279 on pull request 96 stands recorded here, the finding attacking the release installer form the storefront fold carried in from the launch draft, that installer resolving to a v0.1.0 release carrying no assets, the form failing today only because the v0.2.0 tags and cargo publish stand held for David's explicit sign-off with the release workflow standing ready and dry-run verified, the same form standing in the other four repos' READMEs. The owner's dismissal of CodeRabbit finding 4733679281 on pull request 96 stands recorded here, the finding attacking the cargo binstall form the fold carried in from the launch draft, that form naming the paceghost crate standing unpublished today for the same held reason, with the release workflow standing ready and dry-run verified.
- Contract, PG-77 and PG-78 met, the two standing in full form in CONTRACT.md under the Round 38 obligations, PG-77 standing as the guarded form cure over the setup obligations section and PG-78 as the cure record of that section beside it, its twenty legs standing executed whole at their computed seats, seven of them standing proven in their base direction at the design desk, the four cuts of the descriptive sentences of the bullets of SETUP-1 through SETUP-4 passing the whole suite whole, the subsection planted at the end of the setup obligations section passing whole, the section heading standing renamed passing whole, and the bullet of SETUP-1 standing removed whole falling at the standing setup pin alone on its label check, and thirteen of them standing as first executions at the warm up of the build beside candidate A, the four cuts of the same sentences falling at the setup pin born under PG-77 alone on its span equality, the subsection planted at the end of the section falling at that pin alone on its census, the section heading standing renamed falling at that pin alone on its heading assertion, the bullet of SETUP-1 standing removed whole falling at that pin alone on its span equality, the removal standing at its executed seat against the two pins its first pricing carried, the label of SETUP-1 standing at four places in the assembled contract with three standing once the bullet stands removed, so the standing pin's label check passes over the form, the three cuts of the Round 38 section's own texts, its preamble, its command line surface paragraph, and its generated fixture family paragraph, falling at the obligations pin of Round 38 alone, the two boundary legs over the reading note, a cut of its first sentence and a subsection planted at its end, passing the whole suite whole, and the control cut of PG-75 falling at the obligations pin of Round 37 alone, the assembled contract standing at 512,129 characters and parting from the design record's persisted assembly at 511,659 characters in the paragraph of PG-78 alone, that paragraph standing at 4,040 characters against the 3,570 of its carried form, the round standing closed under the rule of PG-78. cand38-status stands executed whole as a first execution at exactly its computed set of four, the obligations pin of Round 38 falling on its absent section, the obligations pin of Round 37 falling on its refreshed fixture literal, the fixture span of the Round 37 section standing at 329 characters in the contract the round opened from against the 330 the slice seats, the status pin of Round 38 falling on its absent standing and slice lines, and the status pin of round four falling on its restated count alone. The three reviews of the slice stand approving, the spec fidelity review approving the slice diff at no finding and the build record with one Observation on the hosted sentence naming fewer runs than the head's full list, the standards review approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, and the red team approving the slice diff with one Minor and the build record with one Minor and one Observation on the same hosted sentence, the Minor standing at the parted figure of the label of SETUP-1, the form direction sentence of PG-78 as swapped stating the label at three further places in the section's own texts beside the bullet and the fourth section of the build record stating the label at four places in the assembled contract with three standing after the removal, where the executed contract the slice ships carries the label at five further places beside the bullet, six places in the contract in all, with five standing after the removal, the correction the record adopts standing confirmed by re-execution over the shipped tree at exactly its corrected seat, the born pin alone, the parted figures moving no pin, no leg, and no gate, and the cure of the figure standing charged to the desk of Round 39, this closure's diff standing at README.md and the setup file alone. The owner's dismissal of CodeRabbit finding 4760976353 on pull request 103 stands recorded here, the finding standing as a Minor at the Round 38 standing line and attacking that line's open form for stating the twenty legs of PG-78 standing carried unexecuted under the write fault beside the slice line below it stating the record executed whole, the standing line seating the persisted open form of the design verbatim, the family's charged slice-head posture, asserted whole by the status pin, the identical posture standing clean at the Round 37 slice head and the identical species standing dismissed by the owner on stickler finding 4750300235 on pull request 148 of that repo, and restating the line inside the slice breaking the pin that asserts it whole and the priced restatement of this closure, so the finding stands dismissed.
- Contract, PG-79 and PG-80 met, the two standing in full form in CONTRACT.md under the Round 39 obligations, PG-79 standing as the census cure of the label figure of PG-78, the sentence of PG-78 standing restated from three further places to five and the census pin standing born to assert the census of the label of SETUP-1 seat by seat at one, one, four, none, none, none, and none over its seven seats, and PG-80 as the cure record of that census beside it, its fifteen legs standing executed whole at the desk of the design of this round and re-executed whole at the warm up of the build as its stopping rule, beside candidate A, the tests step candidate, standing executed as a first execution at the warm up at exactly its seat, the obligations pin of Round 38 alone at 1,009 passed and one failed over 1,010, the census pin passing whole over the base contract beside it, the fifteen legs standing at their computed seats, six of them in the base direction over the tree the round opens from, the cut of the form direction sentence of PG-78 falling at the obligations pin of Round 38 alone, the cut of the sentence of PG-77 naming the labels falling at that pin alone, the removal of the bullet of SETUP-1 falling at the setup pin born under PG-77 alone, the label standing at five places in that contract with the census pin not yet born to count them, the plant of the label in the reading note passing the whole suite whole, the cut of the descriptive sentence of the bullet of SETUP-2 falling at that setup pin alone, and the control cut of PG-75 falling at the obligations pin of Round 37 alone, and nine of them in the form direction over the slice tree, its plain control passing whole at 1,012 passed and none failed, the cut of the restated sentence of PG-78 falling at the obligations pin of Round 38 and at the census pin, the reversion of the restated figure from five back to three falling at the obligations pin of Round 38 alone, the census pin standing unmoved on its counts, the plant of the label in the reading note falling at the census pin alone, the same plant that passed whole over the base, the pair standing as the cure's discrimination in both directions, the removal of the bullet of SETUP-1 falling at the census pin and at the setup pin born under PG-77, the cut of the descriptive sentence of the bullet of SETUP-2 falling at that setup pin alone, the duplication of the sentence of PG-77 inside its own span falling at the obligations pin of Round 38 and at the census pin, the cut of the sentence of the preamble of the Round 39 section naming PG-79 and PG-80 falling at the obligations pin of Round 39 alone, the cut of the first sentence of the reading note passing the whole suite whole, that section standing outside the guarded cohort at this round's close still, and the control cut of PG-75 falling at the obligations pin of Round 37 alone, no leg falling anywhere but its computed seat, the assembled contract standing at 522,305 characters and byte equal to the persisted assembled form of the design, the span of PG-80 standing at 5,100 characters and its carried form standing unneeded, the round standing closed under the rule of PG-80. cand39-status stands executed whole as a first execution at exactly its computed set of four, the obligations pin of Round 39 falling on its absent section, the obligations pin of Round 38 falling on its refreshed literals, its span literal of PG-78 standing restated in the slice head's file against the shipped text at the base and its fixture literal standing at 331 characters against the base contract's 330, the status pin of Round 39 falling on its absent standing and slice lines, and the status pin of round four falling on its restated count alone. The hosted accounting of the slice head stands read whole at this closure, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, every one completed success, and twenty check runs, the nineteen standing at the reads of the three reviews, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, beside the twentieth check, the Trunk Merge Queue check the landing itself added, standing at completed success on the head, the thinner hosted sentence of the build record standing cured in this accounting. The three reviews of the slice stand approving, the spec fidelity review approving the slice diff at no finding and the build record with two Observations, one on the hosted sentence naming fewer runs than the head's full list and one on the formatting adoption the build record discloses, the head setup file parting from the persisted status form of the design at exactly one assertion's whitespace, the reading note census assertion of the born census pin standing in the expanded form of the formatter against the persisted chained form and token identical to it with all whitespace removed, the standards review approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, and the red team approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, its gate standing re-executed whole at its hand at 1,012 passed and none failed, three of the fifteen legs standing re-executed whole at its hand at their seats, and cand39-status standing executed at its hand at exactly its computed set.
- Contract, PG-81 and PG-82 met. PG-81 stands in full form in CONTRACT.md under the Round 40 obligations, and PG-82 stands in full form beside it as the cure record of the preamble cure of PG-81. Round 40 stands closed on the merged slice 41 after three reviews, the cure of one finding taken in the slice before the merge, and the owner's approval. PG-81 standing as the guarded form cure over the preamble of the contract, the title and the introductory paragraph of the contract, 214 characters in the one span, standing asserted whole in place by the pin born under it, test_contract_carries_the_preamble_in_full, the preamble standing at the round's base as the one text of the contract outside the cohort of its guarded sections that every other span already stood inside, and PG-82 as the cure record of that cure beside it, its eighteen legs standing executed whole at the desk of the design of this round and re-executed whole at the warm up of the build as its stopping rule, nine of them in the base direction over the tree the round opens from, the cut of the second sentence of the introductory paragraph, the renamed title line, the subsection planted at the end of the preamble, the section planted inside the preamble, the removed introductory paragraph, the moved first sentence, the cut of the first sentence of the reading note, and the section planted after the blank line that closes the preamble each passing the whole suite whole at 1,012 passed and none failed, no pin standing at that tree to read the preamble, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,011 passed and one failed, and nine of them in the form direction over the slice tree, the cut of the second sentence of the introductory paragraph falling at the preamble pin alone on its span equality at 1,014 passed and one failed, the renamed title line at that pin alone on its heading assertion at the same figures, the planted subsection at that pin alone on its census at the same figures, the section planted inside the preamble, the removed introductory paragraph, and the moved first sentence each at that pin alone on its span equality at the same figures, the cut of the first sentence of the reading note passing the whole suite whole, that note standing outside the guarded cohort, the control cut of PG-75 falling at the obligations pin of Round 37 alone at the same figures, and the section planted after the blank line that closes the preamble passing the whole suite whole, the plant seats standing split at the blank line in the parting the design adopted, no leg falling anywhere but its computed seat, the assembled contract standing at 534,196 characters and byte equal to the persisted assembled form of the design, the round standing closed under the rule of PG-82. cand40-status stands executed as a first execution at exactly its four pins over the cured setup text of the slice head seated over the tree of the round's base, at 1,011 passed and four failed over 1,015, the obligations pin of Round 40 falling on its absent section, the contract standing at the base without the label of PG-81, the obligations pin of Round 39 falling on its refreshed fixture literal, the status pin of Round 40 falling on its absent standing line, and the status pin of round four falling on its round status segment count, the base README standing at zero of the segment phrase against the pin's one. The hosted accounting of the cured slice head stands read whole at this closure, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, ci, cross-platform, docs, clean-install, and the Trunk dynamic run of pull request 113, every one completed success, and twenty check runs, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the re-verification of the cure read before the merge. The three reviews of the slice stand approving, the spec fidelity review approving the slice diff and the build record at no finding, the standards review approving the slice diff at no finding and the build record with one Observation on its thin accounting of the hosted wave, and the red team approving the slice diff with one Minor, the one finding of CodeRabbit on the slice sustained in substance at its hand, and the build record with two Observations, one on the same thin accounting and one on the figure of the span of PG-55 standing in the prose of the design at 3,330 characters against the span's measured 3,479, its gate standing re-executed whole at its hand at 1,015 passed and none failed, one seat of PG-82 standing re-executed whole at its hand at its seat, and the carried families standing recounted whole at its hand. The one finding of CodeRabbit on the slice, 6430149806, standing in its review body with no inline comment beside it, stands sustained in substance by the red team at Minor weight and sustained at the owner's gate, the Tests section of the repo's own AGENTS.md standing read whole at the red team's hand and requiring the justification written where a test alteration lands, the refreshed fixture literal of the obligations pin of Round 39 standing at the slice head with no comment at its seat while the same diff's other alteration, the count of the status pin of round four, carried exactly such a comment, the spec fidelity and standards reviews standing at not sustained beside it on their stated grounds, no obligations pin in the file carrying a local comment at a span literal seat in any round beyond the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal, that comment standing as the record the cure of Round 40 made of the refresh at the pin's own seat and as no justification at a span literal seat and the justification standing written in the text of PG-81 itself, and the cure stands taken in the slice before the merge, one comment of six lines standing inserted immediately before the assertion of the refreshed literal in the words of PG-81, moving no span, count, figure, or assertion, the cured head 03dc8607 standing over the reviewed slice head 0abff90b, and the re-verification of the cure standing at cured entire seat by seat, its gate standing re-executed whole over the cured head at 1,015 passed and none failed and no new finding standing on the cured head in either list. The two findings of CodeRabbit on the closure of Round 39, its review 6426897103 on pull request 111, each Minor and each marked low value by the bot itself with no inline comment beside them, stand not sustained on all three axes of the reviews of that closure and at the owner's gate, the first proposing the restatement of the ledger summary line below one round before its charged seat, a movement the record of that closure named in the open as reserved to this closure under the owner's uniform ruling and the finding itself acknowledging the deferral, its restatement standing taken at this closure in its charged form, and the second proposing local comments beside the advanced count assertions of that closure and inside its status pin, the justification standing in the met line and the record of that closure in the family's standing form, the like seats of the closure of Round 38 standing uncommented in the same form. The ledger summary line of the README stands restated at this closure from Rounds 1 to 38 to Rounds 1 to 40 under the owner's uniform ruling, the binding pin test_readme_carries_the_ledger_summary_line standing born at this closure at the end of the setup file beside the status pin of this round, asserting the count of the restated line over the whole README at exactly one, its discrimination standing executed in both directions at the hand of this closure, the closure candidate standing with the line at its base figure falling at the ledger pin alone at 1,015 passed and one failed over 1,016, and the restated line standing planted at a second place in the README and standing removed whole from it each falling at the ledger pin alone on its count.
- Contract, PG-83 and PG-84 met. PG-83 stands in full form in CONTRACT.md under the Round 41 obligations, and PG-84 stands in full form beside it as the cure record of the section census cure of PG-83. Round 41 stands closed on the merged slice 42 after three reviews and the owner's approval. PG-83 standing as the guarded form cure over the census of the sections of the contract, the count of the section headings of the contract over the whole file at fifty six and the count of its subheadings over the whole file at one hundred and ninety two standing asserted by the pin born under it, test_contract_carries_the_section_census_in_full, the census of the contract whole standing asserted by no pin at any seat at the round's base, as PG-81 states in its own text and as the record of PG-82 states beside it, so that a section planted at a seam of the contract or inside the reading note passed the whole suite whole at that base, the born pin carrying no seat of the whole file helpers of the setup file and its two counts resting on the line measure of the file alone, and the fixture span of the section of Round 40, standing last in the contract at the round's base and closing at the file's end, this round's append moving that span's trailing lines alone, its pin's one literal standing refreshed at the tests step as the append's named mechanical consequence, and PG-84 as the cure record of that cure beside it, its eighteen legs standing executed whole at the desk of the design of this round and re-executed whole at the warm up of the build as its stopping rule, nine of them in the base direction over the tree the round opens from, the section planted after the blank line that closes the preamble, the section planted at the seam before the section of Round 21, the section planted inside the reading note, the subsection planted inside the reading note, the section planted at the seam before the setup obligations section, and the cut of the first sentence of the reading note each passing the whole suite whole at 1,016 passed and none failed, the section planted at the end of the file falling at the obligations pin of Round 40 alone on its fixture span at 1,015 passed and one failed, the subsection planted at the end of the section of Round 17 falling at the obligations pin of Round 17 alone on its census at the same figures, and the control cut of PG-75 falling at the obligations pin of Round 37 alone on its span equality at the same figures, and nine of them in the form direction over the slice tree, the section planted after the blank line that closes the preamble, the section planted at the seam before the section of Round 21, the section planted inside the reading note, and the section planted at the seam before the setup obligations section each falling at the census pin alone on its section count at 1,018 passed and one failed, the subsection planted inside the reading note falling at that pin alone on its subheading count at the same figures, the section planted at the end of the file falling at the census pin on its section count and at the obligations pin of Round 41 on its fixture span beside it at 1,017 passed and two failed, the subsection planted at the end of the section of Round 17 falling at the obligations pin of Round 17 on its census and at the census pin on its subheading count beside it at the same figures, the cut of the first sentence of the reading note passing the whole suite whole at 1,019 passed and none failed, that note standing outside the guarded cohort still, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,018 passed and one failed, no leg falling anywhere but its computed seat, the tests step candidate standing beside them at 1,015 passed and two failed over 1,017 at exactly the census pin and the obligations pin of Round 40, the assembled contract standing at 546,295 characters and byte equal to the persisted assembled form of the design with PG-84 in its executed form, the round standing closed under the rule of PG-84. cand41-status stands executed as a first execution at exactly its five pins over the setup text of the slice head seated over the tree of the round's base, at 1,014 passed and five failed over 1,019, the obligations pin of Round 41 falling on its absent section, the contract standing at the base without the label of PG-83, the census pin falling on its section count at fifty five against fifty six, the obligations pin of Round 40 falling on its refreshed fixture literal, the status pin of Round 41 falling on its absent standing line, and the status pin of round four falling on its round status segment count, the base README standing at zero of the segment phrase against the pin's one, the falls standing unmoved by the formatting of the census pin under the format step of the slice. The format step of the slice stands stated at its full weight. The persisted forms of the design desk carried two format hunks inside the census pin, at the pin's two count expressions in the seated status form of the setup file, the formatter collapsing each hand wrapped chain onto one line, the base setup file standing formatter clean and the tests form carrying the same two hunks at the same seats, and the build cured them in the slice in the family's repair step form, a fourth step seating the formatter's own output over the status head, its diff confined to rust/tests/test_setup.rs and within it to the census pin's two expressions, ten lines standing changed and no other line of the file, no assertion, count, literal, or seat moving under the formatter's form, the two expressions standing as the same filter chains over the same line measure at the same counts of fifty six and one hundred and ninety two, and the helper seats of the file standing unmoved between the two forms, the raw counts standing at 196, 284, and 65 in each. One phrase of PG-83 as shipped stands corrected in this record at records weight. The guarded sections of the contract stand stated in PG-83 at fifty five of fifty five at this round's close beside the preamble, where the contract carries fifty six sections by the census pin's own line measure, fifty five of them guarded whole with the reading note alone outside the guarded form, as PG-83's own following sentences state in terms, so the guarded sections stand at fifty five of fifty six under the family's standing convention, which counts the reading note in the second figure, as PG-79 states fifty three of fifty four at its close and PG-81 states fifty four of fifty five at its close, each second figure the whole section count of its contract. The phrase stands at exactly two seats, in the contract at its line 1264 and in the matching literal of the obligations pin of Round 41 at line 4169 of the setup file, and its cure moves both seats together and no other. The slice carries the designed text byte for byte, the phrase standing in the design desk's persisted section draft, so no build deviation and no slice defect stands, and the owner ruled on 2026-12-26 that no cure stands taken in the slice, the defect standing carried whole in this met line and its cure standing priced at the design of Round 42, in the species of the PG-55 prose figure of the Round 39 design. The three reviews of the slice stand approving with that one figure between them, the spec fidelity review approving the slice diff at no finding and the build record with one Minor on the figure, the standards review approving the slice diff with one Minor on the figure as a copy fact and the build record with one Observation on its thin accounting of the hosted wave, and the red team approving the slice diff with one Minor on the figure and the build record with one Observation on the same thin accounting, its gate standing re-executed whole at its hand at 1,019 passed and none failed, one leg of the warm up standing re-executed whole at its hand at its banked set, and the format step's confinement standing verified at its hand. The two findings of CodeRabbit on the slice, standing in the body of its one COMMENTED review 6518115853 on pull request 117 with no review comment standing apart, stand disposed as follows. The first, asking for a comment beside the refreshed fixture literal of the obligations pin of Round 40 at line 4116 of the setup file, stands not sustained on all three axes and at the owner's gate, the claimed asymmetry failing at the reviewers' hands, the text it names at lines 243 to 247 standing as the round four pin's standing count chain comment, a different seat and a different species, no obligations pin in the file carrying a local comment at a span literal seat in any round beyond the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal, that comment standing as the record the cure of Round 40 made of the refresh at the pin's own seat and as no justification at a span literal seat, the guideline it cites standing as the bot's own default with no configuration file from this repository applied, and the justification for the refresh standing written in PG-83's own contract text, in the design record, and in the build record in the family's form. The second, naming the guarded sections figure, stands sustained in substance on all three axes as the Minor each carries, its correction standing charged onward as this line states above. The hosted accounting of the slice head stands read whole at this closure, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, every one completed success, and twenty check runs, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the three reviews read before the merge. The hosted accounting of the Round 40 closure head stands beside it, five workflow runs standing on the head 0b3301f7, the ci run on the push event completed at success and on the pull request wave the docs run, the ci run, and the clean-install run completed at success and the cross-platform run completed at failure, and seventeen check runs, gate and gate-stable each standing twice over at completed success, build-and-smoke on macos standing cancelled, deploy-pages standing skipped, and every other run standing at completed success, the failure conclusion of the cross-platform run standing as the arithmetic of its one cancelled leg alone, the macos job standing cancelled at zero steps and no failed step standing under the run. The ledger summary line of the README stands restated at this closure from Rounds 1 to 40 to Rounds 1 to 41 under the owner's uniform ruling, the literal of its binding pin test_readme_carries_the_ledger_summary_line standing restated in the same step, its discrimination standing executed in both directions at the hand of this closure, the closure candidate standing with the line at its base figure falling at the ledger pin alone at 1,018 passed and one failed over 1,019, and the restated line standing planted at a second place in the README and standing removed whole from it each falling at the ledger pin alone on its count. The closed round count stands in the line above.
- Contract, PG-85 and PG-86 met. They stand in full form in CONTRACT.md under the Round 42 obligations, and Round 42 closed on the merged slice 43 after three reviews and the owner's approval. PG-85 stands as the statement of the three carried cures of this cure round and PG-86 stands beside it as their record. The first cure restates the guarded sections figure of PG-83 at its two seats together, the phrase fifty five of fifty five standing restated to fifty five of fifty six in the text of PG-83 in the contract and in the span literal of the obligations pin of Round 41 in the setup file in the same step, the span of PG-83 moving from 5,677 characters to 5,676, the census pin born under PG-83 standing restated at the tests step at its two counts alone, the sections at fifty seven and the subheadings at one hundred and ninety six, as the named mechanical consequence of the round's append, and the fixture literal of the obligations pin of Round 40 standing refreshed at the same step from 339 characters to 340 as the same consequence, no other word of PG-83 moving. The second cure qualifies the instance of Round 41 of the dismissal clause at both of its seats inside the one restated met line of Round 41, that line standing at 11,392 characters against its shipped 11,113, the qualification naming the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal at lines 4039 to 4044 of the setup file, that comment standing inserted by the cure of Round 40 as that cure's own record of the refresh at the pin's own seat and standing as no justification at a span literal seat, and the dismissal the clause stands inside standing untouched on its own verified grounds. The third cure repoints the closing sentence of that line at both of its seats, the word below standing restated to above, the closed round count standing above the line at line 871 of the README and the line below it standing as the landed line of Slice 24 carrying no count, and the sentence standing at no place in the shipped met line of Round 40, which closes on its discrimination sentence, its lineage standing in the persisted met forms of the design desks of Rounds 40 and 41, of which only the composed line of the Round 41 closure carries it into the shipped texts. PG-86 stands executed whole at its seventeen legs in two directions beside the base control, the design desk standing at twenty one executions in all with the two candidates and the two controls beside the seventeen legs, and the warm up of the build standing re-executed whole at eighteen rows all at MATCH under the stopping rule PG-86 states, the slice standing constructed in three trailered steps, contract, tests, and status, its head contract standing at 554,796 characters and byte equal to the persisted assembled form of the design, the removal of the appended section and the restoration of the phrase reproducing the shipped contract byte for byte, and the census standing at 1,021 with the setup file at 115 pins, the two pins of Round 42 standing born at the status step and no pin standing born or retired at the tests step. cand42-status stands executed as a first execution at exactly its six pins over the setup text of the slice head seated over the tree of the round's base, at 1,015 passed and six failed over 1,021, the census pin falling on its section count at fifty six against fifty seven, the obligations pin of Round 42 falling on its label, the contract standing at the base without the label of PG-85, the obligations pin of Round 41 falling on its span assertion over PG-83, the base span carrying the shipped phrase, the status pin of Round 41 falling on its standing assertion, the base README carrying the shipped met line of Round 41 in its place, the status pin of Round 42 falling on its standing assertion, the standing line standing absent from the base README, and the status pin of round four falling on its count at zero against one, the base README standing at zero of the segment phrase against the pin's one. The three reviews of the slice stand approving the slice diff at no finding on every axis, the spec fidelity review approving the build record with one Observation on its thin accounting of the hosted wave, the standards review approving the build record with one Observation on the same thin accounting, and the red team approving the build record with one Observation on the same thin accounting, its gate standing re-executed whole at its hand at 1,021 passed and none failed and its discrimination standing reproduced at its hand in two legs at their desk sets. The one finding of CodeRabbit on the slice, standing in the body of its one COMMENTED review 6524183291 on pull request 121 with no review comment standing apart, stands not sustained on all three axes, the justification for every alteration of the slice standing written in the contract obligations and the round records in the family's form, and the guideline it cites standing as the bot's own default with no configuration file from this repository applied. The hosted accounting of the slice head stands read whole at this closure at its finished state, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, every one completed success, and twenty check runs, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the three reviews read before the merge. The hosted accounting of the Round 41 closure head stands beside it, six workflow runs standing on the head f9b62c7c, the ci run on the push event completed at success and on the pull request wave the docs run, the ci run, and the clean-install run completed at success and the cross-platform run completed at failure, and twenty check runs, gate and gate-stable each standing twice over at completed success, build-and-smoke on macos standing cancelled, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the closure reviews of Round 41 read before its merge, and the failure conclusion of the cross-platform run standing as the arithmetic of its one cancelled leg alone, the macos job standing cancelled with an empty runner at zero steps and no failed step standing under the run. The instance of Round 40 of the dismissal clause stands priced and declined at the desk of the design, its sentence carrying the exception in its own continuation where the instance of Round 41 stands bare, and its qualification form stands banked seat by seat in that record for a later round. The filename item of the claim of the Round 41 closure stands carried at records weight, the closure record of that round naming its claim at 2026-12-27T0455Z where the filed claim stands at 2026-12-27T0451Z at 760 bytes with its substance exact and no figure resting on the parting. The declines of the round stand repriced whole, PG-68 at ninety eight legs, PG-70 at one hundred and twenty eight legs, and PG-72 at sixty six legs standing declined as larger than the round and closing no unguarded seat, their sections standing guarded whole under the enumeration, the reading note standing declined on its standing ground verified fresh, the launch surface standing declined on its trigger check, the command table standing at twenty seven with width last, the check flag at its one standing seat, and no consumer calling, and the census of the SETUP labels standing declined, each label's seats standing inside spans asserted whole since PG-77 with the census of PG-79 complete over SETUP-1. The ledger summary line of the README stands restated at this closure from Rounds 1 to 41 to Rounds 1 to 42 under the owner's uniform ruling, the literal of its binding pin test_readme_carries_the_ledger_summary_line standing restated in the same step, its discrimination standing executed in both directions at the hand of this closure in the family's three leg form, the closure candidate standing with the line at its base figure falling at the ledger pin alone at 1,020 passed and one failed over 1,021, and the restated line standing planted at a second place in the README and standing removed whole from it each falling at the ledger pin alone on its count at the same figures. The closed round count stands in the line above.
- Contract, PG-87 and PG-88 not yet met. PG-87 stands in full form in CONTRACT.md under the Round 43 obligations, PG-88 stands open by its own rule while its twelve legs stand executed whole at the desk of the round's design and their re-execution stands charged to the warm up of the build, and Round 43 stands open. Slice 44, when it lands, carries the dismissal clause qualification over the instance of Round 40.
- Slice 24 has landed. It carries the midhinge reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the midhinge standing held after it by the field behind its holder, the mean of the lower quartile standing and the upper quartile standing of that field, and the midhinge margin by which the record stands ahead of that standing, and the midhinge command, with the golden midhinge readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the midhinge standing after each mark, and the seeded generated fixture family extended to the midhinge reading, and the README midhinge section.
- Slice 25 has landed. It carries the midrange reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the midrange standing held after it by the field behind its holder, the mean of the nearest standing and the farthest standing of that field, and the midrange margin by which the record stands ahead of that standing, and the midrange command, with the golden midrange readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the midrange standing after each mark, and the seeded generated fixture family extended to the midrange reading, and the README midrange section.
- Slice 26 has landed. It carries the width reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, and the field width held after it by the field behind its holder, the farthest standing less the nearest standing of that field, and the width command, with the golden width readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the field width after each mark, and the seeded generated fixture family extended to the width reading, and the README width section.
- Slice 27 has landed. It carries the separating meet of PG-53, a hand built meet whose third mark holds the five figure field that separates the width reading's two partners, the range standing at the field width at every mark of the meet and the difference of the tails standing below it at the third, and the coincidence pin of PG-54 over the generated fixture family, with no reading and no command added.
- Slice 28 has landed. It carries the execution record of PG-55, the four mutations of the Round 25 family standing executed against the width file's pins with the header's stated splits for the separating meet pin and the separation relation pin confirmed whole and no parting standing, and the hunt record of PG-56 over the width reading's neighbourhood, five fresh edits falling and none passing whole, with no reading and no command added.
- Slice 29 has landed. It carries the whole obligation assertion cure of PG-57, the contract pins of Rounds 22 through 26 standing restated to assert the whole text of their two obligations each, and the hunt record of PG-58 over the field selections standing part executed and part carried under the write fault, with no reading and no command added.
- Slice 30 has landed. It carries the whole obligation assertion cure of PG-59, the contract pin of Round 27 standing restated to assert the whole text of its two obligations, and the cut record of PG-60 over the Round 27 cohort standing carried unexecuted under the write fault, with no reading and no command added.
- Slice 31 has landed. It carries the section census cure over the obligations pins of Rounds 22 through 29, each pin asserting the standing census of its round's section beside every assertion it already carried, and the plant record of the guarded sections standing carried under the write fault, with no reading and no command added.
- Slice 32 has landed. It carries the earned met forms of PG-63, the standing lines of Rounds 29 and 30 standing restated to the standings their executions earned, and the completion record of PG-64 over the plant family of PG-62 standing executed whole at its corrected construction, with no reading and no command added.
- Slice 33 has landed. It carries the paragraph text extension of PG-65, the obligations pins of Rounds 22 through 31 standing restated to assert their sections' standing texts whole, and the extension record of PG-66 over the guarded sections' texts standing executed whole at its computed seats, with no reading and no command added.
- Slice 34 has landed. It carries the guarded form cure of PG-67, the obligations pins of Rounds 13 through 21 standing restated to assert their sections whole, and the cure record of PG-68 over those sections standing executed in four of its one hundred and two legs and carried in the rest, with no reading and no command added.
- Slice 35 has landed. It carries the guarded form cure of PG-69, the obligations pins of Rounds 1 through 12 standing born to assert their sections whole, and the cure record of PG-70 over those sections standing carried under the write fault, with no reading and no command added.
- Slice 36 has landed. It carries the guarded form cure of PG-71, the amendment pins standing born to assert the amendment sections whole and the pin of Round 17 standing restated over FIX-PG-16, and the cure record of PG-72 over those sections standing carried in part under the write fault, its control leg and the cut of the first sentence of FIX-PG-1 standing executed at their computed seats, with no reading and no command added.
- Slice 37 has landed. It carries the guarded form cure of PG-73, the port pin standing born to assert the port section whole, and the cure record of PG-74 over that section standing executed whole at its computed seats, with no reading and no command added.
- Slice 38 has landed. It carries the guarded form cure of PG-75, the stub pin standing born to assert the stub form section whole, and the cure record of PG-76 over that section standing executed whole at its computed seats, with no reading and no command added.
- Slice 39 has landed. It carries the guarded form cure of PG-77, the setup pin standing born to assert the setup obligations section whole, and the cure record of PG-78 over that section standing executed whole at its computed seats, with no reading and no command added.
- Slice 40 has landed. It carries the census cure of PG-79, the sentence of PG-78 standing restated to the executed census of the label of SETUP-1 and the census pin standing born to assert that census seat by seat, and the cure record of PG-80 over that census standing executed whole at its computed seats, with no reading and no command added.
- Slice 41 has landed. It carries the preamble cure of PG-81, the title and the introductory paragraph of the contract standing asserted whole by the pin born under it, and the cure record of PG-82 over that cure standing executed whole at its computed seats, with no reading and no command added.
- Slice 42 has landed. It carries the section census cure of PG-83, the census of the sections of the contract whole and of its subheadings whole standing asserted by the pin born under it, and the cure record of PG-84 over that cure standing executed whole at its computed seats, with no reading and no command added.
- Slice 43 has landed. It carries the guarded sections figure cure of PG-85 over PG-83, the phrase of PG-83 and the two statements of the met line of Round 41 standing restated at both of their seats together, and the cure record of PG-86 over that cure standing executed whole at its computed seats, with no reading and no command added.
- Slice 44 is built and in review. It carries the dismissal clause qualification of PG-87 over the instance of Round 40 of the dismissal clause, the met line of Round 40 and the matching literal of its status pin standing restated at both of their seats together, and the cure record of PG-88 over that cure standing executed whole at its computed seats, with no reading and no command added.

</details>

## License

MIT. See [LICENSE](LICENSE).
