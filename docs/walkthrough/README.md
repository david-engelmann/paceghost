# Walkthrough recordings

Four recordings in this folder tell one story. The standing ghost finishes at 1320 seconds. A fast start leads early and finishes behind. A dead heat matches the ghost at every phase. A third run goes past its window. Each output file is named for the command that printed it.

| Output | Command that prints it |
|---|---|
| `fast-start-race.txt` | `paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/fast-start.json` |
| `dead-heat-race.txt` | `paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json` |
| `over-the-window-race.txt` | `paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/over-the-window.json` |
| `over-the-window-show.txt` | `paceghost show docs/walkthrough/over-the-window.json` |
| `ghost.txt` | `paceghost ghost docs/walkthrough/fast-start.json docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json docs/walkthrough/over-the-window.json` |

The outputs are quoted in the [write-up](../WRITEUP.md). From the root of a clone after `cargo build`, this loop reruns the five commands in `bash` and compares each output and exit status with the file beside it.

```bash
set -u
export PATH="$PWD/target/debug:$PATH"
tmp_out="$(mktemp)"
trap 'rm -f "$tmp_out"' EXIT INT TERM
checked=0; differ=0
run_case() {
  local out_file="$1"
  shift
  checked=$((checked + 1))
  "$@" >"$tmp_out" 2>&1
  local rc=$?
  if [ "$rc" -ne 0 ] || ! cmp -s "$tmp_out" "docs/walkthrough/$out_file"; then
    echo "differs, $out_file"
    differ=$((differ + 1))
  fi
}
run_case fast-start-race.txt paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/fast-start.json
run_case dead-heat-race.txt paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json
run_case over-the-window-race.txt paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/over-the-window.json
run_case over-the-window-show.txt paceghost show docs/walkthrough/over-the-window.json
run_case ghost.txt paceghost ghost docs/walkthrough/fast-start.json docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json docs/walkthrough/over-the-window.json
echo "checked $checked outputs, $differ differ"
[ "$differ" -eq 0 ]
```

```text
checked 5 outputs, 0 differ
```
