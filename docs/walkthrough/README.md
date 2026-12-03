# Walkthrough recordings

Four recordings in this folder tell one story. The standing ghost finishes at 1320 seconds. A fast start leads early and finishes behind. A dead heat matches the ghost at every phase. A third run goes past its window. Each output file is named for the command that printed it.

| Output | Command that prints it |
|---|---|
| `fast-start-race.txt` | `paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/fast-start.json` |
| `dead-heat-race.txt` | `paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json` |
| `over-the-window-race.txt` | `paceghost race docs/walkthrough/standing-ghost.json docs/walkthrough/over-the-window.json` |
| `over-the-window-show.txt` | `paceghost show docs/walkthrough/over-the-window.json` |
| `ghost.txt` | `paceghost ghost docs/walkthrough/fast-start.json docs/walkthrough/standing-ghost.json docs/walkthrough/dead-heat.json docs/walkthrough/over-the-window.json` |

The outputs are quoted in the [write-up](../WRITEUP.md). From the root of a clone after `cargo build`, this loop reruns the five commands and compares each output with the file beside it. It needs bash.

```sh
export PATH="$PWD/target/debug:$PATH"
checked=0; differ=0
while IFS='|' read -r _ out cmd _; do
  out=$(echo "$out" | tr -d ' `'); cmd=$(echo "$cmd" | sed 's/^ *`//; s/` *$//')
  checked=$((checked + 1))
  $cmd 2>&1 | diff -q - "docs/walkthrough/$out" > /dev/null || { echo "differs: $out"; differ=$((differ + 1)); }
done < <(grep '^| `.*\.txt` |' docs/walkthrough/README.md)
echo "checked $checked outputs, $differ differ"
```

```text
checked 5 outputs, 0 differ
```
