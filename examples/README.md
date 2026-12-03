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
| `constructed-meet-margins-golden.txt` | `paceghost margins examples/constructed-meet.json` |
| `constructed-meet-marks-golden.txt` | `paceghost marks examples/constructed-meet.json` |
| `constructed-meet-mean-golden.txt` | `paceghost mean examples/constructed-meet.json` |
| `constructed-meet-median-golden.txt` | `paceghost median examples/constructed-meet.json` |
| `constructed-meet-middle-golden.txt` | `paceghost middle examples/constructed-meet.json` |
| `constructed-meet-midhinge-golden.txt` | `paceghost midhinge examples/constructed-meet.json` |
| `constructed-meet-midrange-golden.txt` | `paceghost midrange examples/constructed-meet.json` |
| `constructed-meet-quartiles-golden.txt` | `paceghost quartiles examples/constructed-meet.json` |
| `constructed-meet-range-golden.txt` | `paceghost range examples/constructed-meet.json` |
| `constructed-meet-spread-golden.txt` | `paceghost spread examples/constructed-meet.json` |
| `constructed-meet-standings-golden.txt` | `paceghost standings examples/constructed-meet-standings.json` |
| `constructed-meet-tails-golden.txt` | `paceghost tails examples/constructed-meet.json` |
| `constructed-meet-traces-golden.txt` | `paceghost traces examples/constructed-meet-standings.json` |
| `constructed-meet-width-golden.txt` | `paceghost width examples/constructed-meet.json` |
| `meet-days-golden.txt` | `paceghost days examples/meet.json` |
| `meet-forks-golden.txt` | `paceghost forks examples/meet.json` |
| `meet-golden.txt` | `paceghost meet examples/meet.json` |
| `meet-margins-golden.txt` | `paceghost margins examples/meet.json` |
| `meet-marks-golden.txt` | `paceghost marks examples/meet.json` |
| `meet-mean-golden.txt` | `paceghost mean examples/meet.json` |
| `meet-median-golden.txt` | `paceghost median examples/meet.json` |
| `meet-middle-golden.txt` | `paceghost middle examples/meet.json` |
| `meet-midhinge-golden.txt` | `paceghost midhinge examples/meet.json` |
| `meet-midrange-golden.txt` | `paceghost midrange examples/meet.json` |
| `meet-quartiles-golden.txt` | `paceghost quartiles examples/meet.json` |
| `meet-range-golden.txt` | `paceghost range examples/meet.json` |
| `meet-reign-golden.txt` | `paceghost reign examples/meet.json` |
| `meet-spread-golden.txt` | `paceghost spread examples/meet.json` |
| `meet-standings-golden.txt` | `paceghost standings examples/meet.json` |
| `meet-table-golden.txt` | `paceghost table examples/meet.json` |
| `meet-tails-golden.txt` | `paceghost tails examples/meet.json` |
| `meet-traces-golden.txt` | `paceghost traces examples/meet.json` |
| `meet-width-golden.txt` | `paceghost width examples/meet.json` |

`meet.json` holds three field days. The constructed meets are small meets built to exercise particular readings.

## Check the goldens

From the root of a clone after `cargo build`, this loop reruns every command in the tables above and compares its output with the golden beside it. It needs bash.

```sh
export PATH="$PWD/target/debug:$PATH"
checked=0; differ=0
while IFS='|' read -r _ golden cmd _; do
  golden=$(echo "$golden" | tr -d ' `'); cmd=$(echo "$cmd" | sed 's/^ *`//; s/` *$//')
  checked=$((checked + 1))
  $cmd 2>&1 | diff -q - "examples/$golden" > /dev/null || { echo "differs: $golden"; differ=$((differ + 1)); }
done < <(grep '^| `.*-golden.txt` |' examples/README.md)
echo "checked $checked goldens, $differ differ"
```

```text
checked 40 goldens, 0 differ
```
