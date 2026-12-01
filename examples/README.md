# Examples

Every file here is a synthetic recording written for this repo. Each `-golden.txt` file is the exact output of one command over the recordings beside it. Run any command below from the root of a clone after `cargo build`, with `./target/debug/paceghost` in place of `paceghost` if it is not installed.

## Runs and field days

| Golden | Command that prints it |
|---|---|
| `race-golden.txt` | `paceghost race examples/operator-run.json examples/night-fork-run.json` |
| `season-golden.txt` | `paceghost season examples/field.json examples/ghost-run.json` |
| `board-golden.txt` | `paceghost board examples/board-run.json examples/ghost-run.json` |
| `field-day-golden.txt` | `paceghost fieldday examples/field-day.json` |
| `ladder-golden.txt` | `paceghost ladder examples/ladder.json` |
| `rematch-golden.txt` | `paceghost rematch examples/rematch.json` |
| `rematch-held-golden.txt` | `paceghost rematch examples/rematch-held.json` |

`operator-run.json` and `night-fork-run.json` are also the inputs of the `show` and `ghost` commands in the main README.

## Meets

| Golden | Command that prints it |
|---|---|
| `meet-golden.txt` | `paceghost meet examples/meet.json` |
| `meet-READING-golden.txt` | `paceghost READING examples/meet.json` |
| `constructed-meet-READING-golden.txt` | `paceghost READING examples/constructed-meet.json` |
| `constructed-meet-standings-golden.txt` and `constructed-meet-traces-golden.txt` | `paceghost standings` and `paceghost traces` over `examples/constructed-meet-standings.json` |

READING is the meet report named in the file, for example `meet-width-golden.txt` is the output of `paceghost width examples/meet.json`. `meet.json` holds three field days. The constructed meets are small meets built to exercise particular readings.
