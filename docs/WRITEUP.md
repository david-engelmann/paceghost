# Paceghost write-up

This page tells the story of paceghost in the order a listener asks the questions. What is the problem, why does it matter now, how does the tool work, and what did it print when run. Every output below was captured from a real run on the commit this page ships with. Every command can be reproduced from a clone after `cargo build`.

## The problem

A person or an agent does the same task again and again, such as drafting a weekly summary. Each time the work is timed in phases, and each time someone wonders whether this run was a good one. The answer usually comes from memory. Nobody can say which run was the best so far, which phase was lost, or whether a run that felt fast was only fast at the start.

Paceghost keeps the best run as a ghost and lines any other run up against it, phase by phase. The ghost is a fact read from files, so the comparison gives the same answer every time.

## Why it matters now

Agents repeat tasks far more often than people do, and every repeat leaves a timing record almost for free. What is missing is a small, repeatable way to read those records. A reading that can be rerun from the files can be shown to someone else, checked in review, and kept beside the work. Paceghost supplies the reading and nothing more. It does not run tasks, it does not schedule them, and it makes no network calls. Every report is computed from recordings that already exist on disk.

## How it works

A recorded run names a task and a runner and carries a usage window, a total time in seconds, and timed splits for its phases. The tool follows three rules.

1. The ghost for a task is the recorded run with the lowest total. A tie goes to the earliest recorded date, and if the dates also tie, to the run that came first in the input.
2. A race compares a live run to the ghost at each phase and at the finish. Each line says ahead by, behind by, or level at, and the window line says how much time the live run had to spare or how far past its window it ran.
3. Loading is strict. A file with a total that does not equal its final split, or a file that cannot be read, is refused with a defect line and exit code 1.

Field days and meets stack the same ideas over many runs. A field day is a set of runs inside one window and a meet is three or more field days read as one record progression. All arithmetic is exact, so a figure on a boundary is decided by the numbers and not by floating point rounding.

## Results from real runs

The four recordings in `docs/walkthrough/` were written for this page. The standing ghost finishes at 1320 seconds with splits at 240, 780, and 1320. The other three are a fast start, a dead heat, and a run that went over its window.

### A fast start that does not hold

```sh
./target/debug/paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/fast-start.json
```

```text
plan ahead by 60 seconds
draft behind by 60 seconds
polish behind by 180 seconds
window, the live run finished inside its window with 300 seconds to spare
finish behind by 180 seconds
```

The live run leads at the plan phase by 60 seconds, gives that back in the draft phase, and finishes 180 seconds behind. The finish line alone would hide the early lead.

### A dead heat

```sh
./target/debug/paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json
```

```text
plan level at 240 seconds
draft level at 780 seconds
polish level at 1320 seconds
window, the live run finished inside its window with 480 seconds to spare
finish level at 1320 seconds
```

### A run past its window

```sh
./target/debug/paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/over-the-window.json
./target/debug/paceghost show docs/walkthrough/over-the-window.json
```

```text
plan behind by 60 seconds
draft behind by 120 seconds
polish behind by 180 seconds
window, the live run ran 300 seconds past its window
finish behind by 180 seconds
```

```text
task draft the weekly summary
runner over the window
recorded_at 2026-02-05
window_seconds 1200
total_seconds 1500
splits 3
split plan at 300 seconds
split draft at 900 seconds
split polish at 1500 seconds
window, this run ran 300 seconds past its window
```

### Which run stands as the ghost

```sh
./target/debug/paceghost ghost docs/walkthrough/fast-start.json docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json docs/walkthrough/over-the-window.json
```

```text
ghost for task draft the weekly summary
runner standing ghost
recorded_at 2026-02-02
total_seconds 1320
```

The standing ghost and the dead heat both total 1320 seconds. The standing ghost was recorded two days earlier, so it holds the ghost. Listing the dead heat first, as `ghost docs/walkthrough/dead-heat.json docs/walkthrough/standing-ghost.json`, printed the same ghost in the run made for this page.

### A refused recording

A copy of the fast start with its total changed to 1400, while the final split stays at 1500, was written to a scratch file and read with `show`. The reading was refused and the exit code was 1.

```text
invalid recorded run
defect field total_seconds does not equal the final split
```

### A meet

The README shows the reign reading over the three field days in `examples/meet.json`.

```sh
./target/debug/paceghost reign examples/meet.json
```

```text
meet reign, 3 days
spell, operator, first mark at 300 seconds on the first day, last mark at 400 seconds on the first day, 2 marks
spell, dawn fork, first mark at 600 seconds on the first day, last mark at 600 seconds on the first day, 1 marks
spell, operator, first mark at 700 seconds on the first day, last mark at 700 seconds on the first day, 1 marks
spell, night fork, first mark at 900 seconds on the first day, last mark at 300 seconds on the second day, 5 marks
spell, dawn fork, first mark at 400 seconds on the second day, last mark at 600 seconds on the third day, 7 marks
reign counts, marks walked 16, spells 5, holders 3, longest spell 7 marks held by dawn fork
```

## Reproduce

Every command above runs from the root of a clone after `cargo build`. The outputs of the walkthrough recordings can be checked against the files beside them with the loop in [docs/walkthrough/README.md](walkthrough/README.md). On the commit this page shipped with, `cargo test --workspace --no-fail-fast` reported 1008 passed tests and 1 failed on one macOS machine. The failing test writes a file name that macOS refuses, and it fails the same way on main. No timing figures are claimed here.

## What it does not do

Paceghost does not run tasks, does not decide whether a run was correct, and does not rank runners on quality. It reads timings and usage that were recorded elsewhere. A run recorded wrongly gives a wrong report, which is why loading is strict.

## Where to go next

- [GUIDE.md](GUIDE.md) for the command matrix.
- [COOKBOOK.md](COOKBOOK.md) for pipeline recipes.
- [ARCHITECTURE.md](ARCHITECTURE.md) for the module map and the exact arithmetic.
- [../CONTRACT.md](../CONTRACT.md) for every input form and every report.
