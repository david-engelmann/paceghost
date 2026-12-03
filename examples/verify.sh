#!/usr/bin/env bash
set -u -o pipefail
cd "$(dirname "$0")/.."

if [ -n "${PACEGHOST:-}" ]; then
  bin="${PACEGHOST}"
  if [ ! -x "$bin" ]; then
    echo "explicit PACEGHOST binary is not executable at $bin" >&2
    exit 2
  fi
else
  target_dir="${CARGO_TARGET_DIR:-./target}"
  rel_dir="$target_dir/release"
  if [ -n "${CARGO_BUILD_TARGET:-}" ]; then
    rel_dir="$target_dir/$CARGO_BUILD_TARGET/release"
  fi
  if [ -x "$rel_dir/paceghost" ]; then
    bin="$rel_dir/paceghost"
  elif [ -x "$rel_dir/paceghost.exe" ]; then
    bin="$rel_dir/paceghost.exe"
  elif command -v paceghost >/dev/null 2>&1; then
    bin="$(command -v paceghost)"
  else
    cargo build --release --locked --bin paceghost || exit 2
    if [ -x "$rel_dir/paceghost" ]; then
      bin="$rel_dir/paceghost"
    elif [ -x "$rel_dir/paceghost.exe" ]; then
      bin="$rel_dir/paceghost.exe"
    else
      echo "no binary built at $rel_dir/paceghost" >&2
      exit 2
    fi
  fi
fi
checked=0
failed=0

check() {
  golden="examples/$1"
  shift
  checked=$((checked + 1))
  if "$bin" "$@" | cmp -s - "$golden"; then
    :
  else
    failed=$((failed + 1))
    echo "FAIL $golden (paceghost $*)"
  fi
}

check race-golden.txt race examples/operator-run.json examples/night-fork-run.json
check season-golden.txt season examples/field.json examples/ghost-run.json
check board-golden.txt board examples/board-run.json examples/ghost-run.json
check field-day-golden.txt fieldday examples/field-day.json
check ladder-golden.txt ladder examples/ladder.json
check rematch-golden.txt rematch examples/rematch.json
check rematch-held-golden.txt rematch examples/rematch-held.json

check meet-golden.txt meet examples/meet.json
for cmd in table reign days forks marks standings traces margins spread middle tails mean median quartiles range midhinge midrange width; do
  check "meet-${cmd}-golden.txt" "$cmd" examples/meet.json
done

for cmd in margins marks mean median middle midhinge midrange quartiles range spread tails width; do
  check "constructed-meet-${cmd}-golden.txt" "$cmd" examples/constructed-meet.json
done
check constructed-meet-standings-golden.txt standings examples/constructed-meet-standings.json
check constructed-meet-traces-golden.txt traces examples/constructed-meet-standings.json

echo "$checked checked, $failed failed"
[ "$checked" -eq 40 ] && [ "$failed" -eq 0 ]
