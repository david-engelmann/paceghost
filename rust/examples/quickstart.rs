//! Minimal library example for `paceghost`.
//!
//! Run from a clone with `cargo run --quiet --example quickstart`.

use paceghost::runs::{load_run_text, race_report, select_ghost};
use paceghost::season::board_report;

fn main() {
    let ghost_json = r#"{
  "task": "index the schema catalog",
  "window_seconds": 1800,
  "runner": "baseline-ghost",
  "recorded_at": "2026-01-04",
  "total_seconds": 900,
  "usage": 24000,
  "budget": 50000,
  "splits": [{"phase": "scan", "elapsed_seconds": 300}, {"phase": "emit", "elapsed_seconds": 900}]
}"#;
    let live_json = r#"{
  "task": "index the schema catalog",
  "window_seconds": 1800,
  "runner": "candidate-fork",
  "recorded_at": "2026-01-05",
  "total_seconds": 750,
  "usage": 19500,
  "budget": 50000,
  "splits": [{"phase": "scan", "elapsed_seconds": 250}, {"phase": "emit", "elapsed_seconds": 750}],
  "reads": [{"elapsed_seconds": 250, "usage": 7000}, {"elapsed_seconds": 750, "usage": 19500}]
}"#;

    let (ghost, g_def) = load_run_text(ghost_json);
    let (live, l_def) = load_run_text(live_json);
    assert!(g_def.is_empty() && l_def.is_empty());
    let runs = [ghost.unwrap(), live.unwrap()];
    let standing = select_ghost(&runs).expect("standing ghost");
    println!(
        "standing ghost runner, {}",
        standing.runner.to_display_string()
    );

    for line in race_report(&runs[0], &runs[1]) {
        println!("{}", line);
    }
    let ghost_usage = runs[0].usage.as_ref().expect("ghost usage");
    for line in board_report(&runs[1], ghost_usage) {
        println!("{}", line);
    }
}
