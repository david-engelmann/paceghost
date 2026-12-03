# Examples

Every file in this directory is a synthetic recording written for this repository. Each `*-golden.txt` file holds the exact output of one `paceghost` command over the recordings beside it.

## Verify every committed golden output

Build the release binary from the root of a clone and run `examples/verify.sh` to execute all forty committed golden checks byte for byte.

```sh
cargo build --release --bin paceghost
bash examples/verify.sh
```

```text
40 checked, 0 failed
```

The script exits with status `0` when all forty outputs match, status `1` when any output differs, and status `2` when an explicit `PACEGHOST=/path/to/paceghost` override is not executable or building `paceghost` fails.

## Single-run, season, field-day, ladder, and rematch goldens

| Golden file | Command |
| --- | --- |
| `race-golden.txt` | `paceghost race examples/operator-run.json examples/night-fork-run.json` |
| `season-golden.txt` | `paceghost season examples/field.json examples/ghost-run.json` |
| `board-golden.txt` | `paceghost board examples/board-run.json examples/ghost-run.json` |
| `field-day-golden.txt` | `paceghost fieldday examples/field-day.json` |
| `ladder-golden.txt` | `paceghost ladder examples/ladder.json` |
| `rematch-golden.txt` | `paceghost rematch examples/rematch.json` |
| `rematch-held-golden.txt` | `paceghost rematch examples/rematch-held.json` |

`operator-run.json` and `night-fork-run.json` also feed `paceghost show` and `paceghost ghost` in the root `README.md`.

## Multi-day meet goldens

`meet.json` holds three field days (`nineteen` golden files across `meet`, `table`, `reign`, `days`, `forks`, `marks`, `standings`, `traces`, `margins`, `spread`, `middle`, `tails`, `mean`, `median`, `quartiles`, `range`, `midhinge`, `midrange`, and `width`), and `constructed-meet.json` plus `constructed-meet-standings.json` hold multi-competitor meets built to separate order statistics (`fourteen` golden files). See [docs/GUIDE.md](../docs/GUIDE.md) and [schemas/](../schemas/) for all six JSON shapes.
