# Exact Rational Window Pacing Against Rate-Limit Cliffs

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/spectacle-arc-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/spectacle-arc-light.svg">
    <img alt="Spectacle Line ecosystem map" src="media/spectacle-arc-light.svg" width="840">
  </picture>
</p>

## Why Agent Runs Die at Minute 58 of a 60-Minute Window

Autonomous coding and research workloads operate inside hard rolling walls, including provider token-per-hour quotas, CI job timeouts, and interactive SLA budgets. Most observability dashboards report cumulative token totals after a run finishes or plot smoothed IEEE-754 floating-point burn averages. Neither answers the operational question a supervisor needs mid-flight. **At our current checkpoint velocity, will this run finish inside both its time window and its token budget, or is it pacing into a wall?**

Paceghost evaluates that question post-run over completed local recordings on disk (live run tailing stands outside its offline scope), holding a strict architectural boundary against its Fleet Operations neighbour `thirdshift`. **`thirdshift` schedules the fleet through a usage window, while `paceghost` never schedules work and strictly keeps score.**

| Epistemic question | Wrong collapse | Spectacle instrument | Core invariant |
| --- | --- | --- | --- |
| What does the search space look like before candidate answers exist? | Forcing early majority votes or head-to-head races that prune novel branches | [myriad](https://github.com/david-engelmann/myriad) | `open`, `taken` (`+ finding`), and `abandoned` (`+ reason`) trees with `dibs` worker claims that never declare a winner |
| Does this diff violate unambiguous hygiene or sit on a contextual boundary? | Paying frontier models to catch `except:` or letting rigid regexes reject intentional idioms | [stickler](https://github.com/david-engelmann/stickler) | Six zero-token deterministic smell rules paired with confidence-gated model escalation on three borderline patterns |
| What does a diverse panel conclude on a finite choice without forced guessing? | Simple majority voting over uncalibrated guesses that turns coin-flips into fake certainty | [grandjury](https://github.com/david-engelmann/grandjury) | Sub-`0.5` confidence responses convert to explicit abstentions, spoiled ballots stay isolated, and shares stay exact `Ratio<BigInt>` |
| Which of two concrete implementations actually wins on the task? | Single-sample `pass@1` leaderboards that confound harness jitter with model strength | [deadheat](https://github.com/david-engelmann/deadheat) | Paired workspace duels where `green` beats non-`green`, `<= 5%` gaps require `>= 0.8` adjudication, and loser patches survive via `adopt` |
| Will an active run finish inside its rate-limit or latency window? | IEEE-754 floating-point dashboards that drift across hosts and miss mid-run burn cliffs | [paceghost](https://github.com/david-engelmann/paceghost) | Arbitrary-precision `BigRational` checkpoint projections (`usage * window / elapsed`), standing ghosts, and multi-day meet order statistics |

## Arbitrary-Precision `BigRational` Projections (`PG-1` Through `PG-8`)

Linear burn-rate projection (`projected_usage = usage * window_seconds / elapsed_seconds`) looks deceptively simple until floating-point rounding hits boundary thresholds. Under IEEE-754 binary64 arithmetic, dividing by `300`, `700`, or `1320` seconds introduces repeating binary fractions whose rounding direction can flip `"inside the budget"` vs `"past the budget"` depending on operand order or CPU FPU fused-multiply-add behavior.

Paceghost represents every timestamp, token count, budget cap, and mid-run projection as an exact arbitrary-precision rational `Ratio<BigInt>`.

- **Boundary comparisons (`inside`, `level`, `past`)** run over exact cross-multiplied integers before a single decimal digit is formatted, guaranteeing that a run sitting `1` billionth of a token past its budget is classified identically on x86_64 Linux, Apple Silicon macOS, and Windows.
- **Honest post-hoc board auditing (`paceghost board`)** compares every intermediate checkpoint projection against the standing ghost and budget, then compares the last checkpoint projection against the actual final usage on the budget boundary (`the board called it` when both land on the same side of the budget and `the board missed it` when they diverge).

## Standing Ghosts, Window Ladders, and Stolen-Record Rematches

Rather than comparing runs against arbitrary synthetic baselines, Paceghost anchors pacing against **the standing ghost** (`paceghost ghost`), defined under `PG-2` as the recorded run of the same task with the lowest `total_seconds` (breaking ties deterministically by standing order).

- **`paceghost race`** walks phase splits (`plan`, `draft`, `verify`) side by side against the ghost, showing exactly which phase gained or bled seconds.
- **`paceghost ladder`** replays a field day across ascending window tiers (`900s`, `1800s`, `3600s`) so operators can choose the smallest window tier where throughput plateaus without stranding runs.
- **`paceghost rematch`** audits whether a challenger stole the ghost record cleanly or left the previous holder standing.

## Chaser-Pack Tail Distributions Across Multi-Day Meets (`27` Commands)

When benchmarking a fleet of candidate agent forks across three to ten consecutive field days (`paceghost meet`), the record holder tells only half the story. Across nineteen meet readings, eight progression and summary reports (`meet`, `table`, `reign`, `days`, `forks`, `marks`, `standings`, and `traces`) pair with eleven chaser-pack distribution readings (`margins`, `spread`, `middle`, `tails`, `mean`, `median`, `quartiles`, `range`, `midhinge`, `midrange`, and `width`) that compute exact rational order statistics over the non-leading chaser pack at every checkpoint mark, revealing whether trailing forks are converging tightly behind the leader or diverging into heavy-tailed stragglers.
