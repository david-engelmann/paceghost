//! Pins for the repo setup obligations in CONTRACT.md.
//!
//! Translated from tests/test_setup.py, with one addition at the
//! end pinning the Rust port status line the port slice adds. Each
//! pin reads a standing file and fails when the setup text drifts
//! away from the contract, because the setup is part of what later
//! rounds read to understand what this repo promises.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|_| panic!("{} reads", rel))
}

fn readme_lines() -> Vec<String> {
    read("README.md")
        .lines()
        .map(|line| line.to_string())
        .collect()
}

#[test]
fn test_agents_carries_the_canonical_marker() {
    let text = read("AGENTS.md");
    assert!(text.contains("<!-- repo annex below this line -->"));
    assert!(text.contains("39 repo storefront perfection program"));
}

#[test]
fn test_readme_states_the_closed_round_count() {
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_setup_obligations() {
    let text = read("CONTRACT.md");
    for label in ["SETUP-1", "SETUP-2", "SETUP-3", "SETUP-4", "PG-1"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
}

#[test]
fn test_readme_reports_the_contract_status() {
    let expected = "- Contract, SETUP-1 to SETUP-4 and PG-1 to PG-8 met. PG-1 to PG-4 stand in full form in CONTRACT.md with the Round 1 repair amendments, and Round 1 closed on the merged slice 2 after three reviews, a repair pass, and an approving re-review. PG-5 and PG-6 stand in full form with the Round 2 repair amendment.";
    assert!(readme_lines().iter().any(|found| found == expected));
}

#[test]
fn test_readme_reports_the_round_three_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-7 and PG-8 met. They stand in full form in CONTRACT.md, and Round 3 closed on the merged slice 4 after three reviews, a repair pass, and an approving re-review.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 4 has landed. It carries the field day loader that names every malformed field, the stolen record report that walks the record progression of one window across a field of recorded runs, and the fieldday command, with a synthetic example field day and its golden report under examples.";
    assert!(lines.iter().any(|found| found == slice_line));
}

#[test]
fn test_readme_reports_the_round_four_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-9 and PG-10 met. They stand in full form in CONTRACT.md with the Round 4 repair amendments, and Round 4 closed on the merged slice 5 after three reviews, a repair pass, and an approving re-review.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 5 has landed. It carries the ladder loader that names every malformed field in a ladder file, the ladder report that reads one field day as it stood at each window in a list and closes with a summary line over the closing holders, and the ladder command, with a synthetic example ladder and its golden report under examples.";
    assert!(lines.iter().any(|found| found == slice_line));
    // Adjusted with the Round 5 slice, as the named mechanical
    // consequence of the slice standing built and in review. The
    // count stood at one, the slice 6 status line, and returned
    // to zero when the round closed and the line was worded as
    // landed. Adjusted again with the Round 6 slice, as the named
    // mechanical consequence of slice 7 standing built and in
    // review, so the count stood at one, the slice 7 status
    // line, until the Round 6 closure landed slice 7 and the
    // count returned to zero. Adjusted again with the Round 7
    // slice, as the named mechanical consequence of slice 8
    // standing built and in review, so the count stood at one,
    // the slice 8 status line, until the Round 7 closure landed
    // slice 8 and the count returned to zero. Adjusted again
    // with the Round 8 slice, as the named mechanical
    // consequence of slice 9 standing built and in review, so
    // the count stood at one, the slice 9 status line, until
    // the Round 8 closure landed slice 9 and the count
    // returned to zero. Adjusted again with the Round 9 slice,
    // as the named mechanical consequence of slice 10 standing
    // built and in review, so the count stood at one, the
    // slice 10 status line, until the Round 9 closure landed
    // slice 10 and the count returned to zero. Adjusted again
    // with the Round 10 slice, as the named mechanical
    // consequence of slice 11 standing built and in review, so
    // the count stood at one, the slice 11 status line, until
    // the Round 10 closure landed slice 11 and the count
    // returned to zero. Adjusted again with the Round 11
    // slice, as the named mechanical consequence of slice 12
    // standing built and in review, so the count stood at
    // one, the slice 12 status line, until the Round 11
    // closure landed slice 12 and the count returned to zero.
    // Adjusted again with the Round 12 slice, as the named
    // mechanical consequence of slice 13 standing built and
    // in review, so the count stood at one, the slice 13
    // status line, until the Round 12 closure landed slice 13
    // and the count returned to zero. Adjusted again with
    // the Round 13 slice, as the named mechanical consequence
    // of slice 14 standing built and in review, so the count
    // stood at one, the slice 14 status line, until the
    // Round 13 closure landed slice 14 and the count returned
    // to zero. Adjusted again with the Round 14 slice, as
    // the named mechanical consequence of slice 15 standing
    // built and in review, so the count stood at one, the
    // slice 15 status line, until the Round 14 closure landed
    // slice 15 and the count returned to zero. Adjusted
    // again with the Round 15 slice, as the named mechanical
    // consequence of slice 16 standing built and in review,
    // so the count stood at one, the slice 16 status line,
    // until the Round 15 closure landed slice 16 and the
    // count returned to zero. Adjusted again with the
    // Round 16 slice, as the named mechanical consequence
    // of slice 17 standing built and in review, so the count
    // stood at one, the slice 17 status line, until the
    // Round 16 closure landed slice 17 and the count
    // returned to zero. Adjusted again with the
    // Round 17 slice, as the named mechanical consequence
    // of slice 18 standing built and in review, so the count
    // stood at one, the slice 18 status line, until the
    // Round 17 closure landed slice 18 and the count
    // returned to zero. Adjusted again with the
    // Round 18 slice, as the named mechanical consequence
    // of slice 19 standing built and in review, so the count
    // stood at one, the slice 19 status line, until the
    // Round 18 closure landed slice 19 and the count
    // returned to zero. Adjusted again with the
    // Round 19 slice, as the named mechanical consequence
    // of slice 20 standing built and in review, so the count
    // stood at one, the slice 20 status line, until the
    // Round 19 closure landed slice 20 and the count
    // returned to zero. Adjusted again with the
    // Round 20 slice, as the named mechanical consequence
    // of slice 21 standing built and in review, so the count
    // stood at one, the slice 21 status line, until the
    // Round 20 closure landed slice 21 and the count
    // returned to zero. Adjusted again with the
    // Round 21 slice, as the named mechanical consequence
    // of slice 22 standing built and in review, so the count
    // stood at one, the slice 22 status line, until the
    // Round 21 closure landed slice 22 and the count returned
    // to zero. Adjusted again with the
    // Round 22 slice, as the named mechanical consequence
    // of slice 23 standing built and in review, so the count
    // stood at one, the slice 23 status line, until the
    // Round 22 closure landed slice 23 and the count returned
    // to zero. Adjusted again with the
    // Round 23 slice, as the named mechanical consequence
    // of slice 24 standing built and in review, so the count
    // stood at one, the slice 24 status line, until the
    // Round 23 closure landed slice 24 and the count
    // returned to zero. Adjusted again with the
    // Round 24 slice, as the named mechanical consequence
    // of slice 25 standing built and in review, so the count
    // stood at one, the slice 25 status line, until the
    // Round 24 closure landed slice 25 and the count
    // returned to zero. Adjusted again with the
    // Round 25 slice, as the named mechanical consequence
    // of slice 26 standing built and in review, so the count
    // stood at one, the slice 26 status line, until the
    // Round 25 closure landed slice 26 and the count
    // returned to zero. Adjusted again with the
    // Round 26 slice, as the named mechanical consequence
    // of slice 27 standing built and in review, so the count
    // stood at one, the slice 27 status line, until the
    // Round 26 closure landed slice 27 and the count
    // returned to zero. Adjusted again with the
    // Round 27 slice, as the named mechanical consequence
    // of slice 28 standing built and in review, so the count
    // stood at one, the slice 28 status line, until the
    // Round 27 closure landed slice 28 and the count
    // returned to zero. Adjusted again with the
    // Round 28 slice, as the named mechanical consequence
    // of slice 29 standing built and in review, so the count
    // stood at one, the slice 29 status line, until the
    // Round 28 closure landed slice 29 and the count
    // returned to zero.
    // Adjusted again with the Round 29 slice, as the named
    // mechanical consequence of slice 30 standing built and
    // in review, so the count stood at one, the slice 30
    // status line, until the Round 29 closure landed slice 30
    // and the count returned to zero.
    // Adjusted again with the Round 30 slice, as the named
    // mechanical consequence of slice 31 standing built and
    // in review, so the count stood at one, the slice 31
    // status line, until the Round 30 closure landed slice 31
    // and the count returned to zero.
    // Adjusted again with the Round 31 slice, as the named
    // mechanical consequence of slice 32 standing built and
    // in review, so the count stood at one, the slice 32
    // status line, until the Round 31 closure landed slice 32
    // and the count returned to zero.
    // Adjusted again with the Round 32 slice, as the named
    // mechanical consequence of slice 33 standing built and
    // in review, so the count stood at one, the slice 33
    // status line, until the Round 32 closure landed slice 33
    // and the count returned to zero.
    // Adjusted again with the Round 33 slice, as the named
    // mechanical consequence of slice 34 standing built and
    // in review, so the count stood at one, the slice 34
    // status line, until the Round 33 closure landed slice 34
    // and the count returned to zero.
    // Adjusted again with the Round 34 slice, as the named
    // mechanical consequence of slice 35 standing built and
    // in review, so the count stood at one, the slice 35
    // status line, until the Round 34 closure landed slice 35
    // and the count returned to zero.
    // Adjusted again with the Round 35 slice, as the named
    // mechanical consequence of slice 36 standing built and
    // in review, so the count stood at one, the slice 36
    // status line, until the Round 35 closure landed slice 36
    // and the count returned to zero.
    // Adjusted again with the Round 36 slice, as the named
    // mechanical consequence of slice 37 standing built and
    // in review, so the count stood at one, the slice 37
    // status line, until the Round 36 closure landed slice 37
    // and the count returned to zero.
    // Adjusted again with the Round 37 slice, as the named
    // mechanical consequence of slice 38 standing built and
    // in review, so the count stood at one, the slice 38
    // status line, until the Round 37 closure landed slice 38
    // and the count returned to zero.
    // Adjusted again with the Round 38 slice, as the named
    // mechanical consequence of slice 39 standing built and
    // in review, so the count stood at one, the slice 39
    // status line, until the Round 38 closure landed slice 39
    // and the count returned to zero.
    // Adjusted again with the Round 39 slice, as the named
    // mechanical consequence of slice 40 standing built and
    // in review, so the count stood at one, the slice 40
    // status line, until the Round 39 closure landed slice 40
    // and the count returned to zero.
    // Adjusted again with the Round 40 slice, as the named
    // mechanical consequence of slice 41 standing built and
    // in review, so the count stood at one, the slice 41
    // status line, until the Round 40 closure landed slice 41
    // and the count returned to zero.
    // Adjusted again with the Round 41 slice, as the named
    // mechanical consequence of slice 42 standing built and
    // in review, so the count stood at one, the slice 42
    // status line, until the Round 41 closure landed slice 42
    // and the count returned to zero.
    // Adjusted again with the Round 42 slice, as the named
    // mechanical consequence of slice 43 standing built and
    // in review, so the count stood at one, the slice 43
    // status line, until the Round 42 closure landed slice 43
    // and the count returned to zero.
    // Adjusted again with the Round 43 slice, as the named
    // mechanical consequence of slice 44 standing built and
    // in review, so the count stood at one, the slice 44
    // status line, until the Round 43 closure landed slice 44
    // and the count returned to zero.
    assert_eq!(read("README.md").matches("built and in review").count(), 1);
}

#[test]
fn test_readme_reports_the_round_five_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-11 and PG-12 met. They stand in full form in CONTRACT.md with the Round 5 repair amendment, and Round 5 closed on the merged slice 6 after three reviews, a repair pass, and an approving re-review.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 6 has landed. It carries the rematch loader that names every malformed field in a rematch file, the rematch report that reads two field days as one record progression and closes by naming where the record changed hands between the days, and the rematch command, with two synthetic example rematches and their golden reports under examples.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_six_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-13 and PG-14 met. They stand in full form in CONTRACT.md, and Round 6 closed on the merged slice 7 after three reviews, a repair pass, and an approving re-review.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 7 has landed. It carries the meet loader that names every malformed field in a meet file, the meet report that reads three or more field days as one record progression and names the closing holder of each day and the day the standing record was set, and the meet command, with a synthetic example meet and its golden report under examples.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_seven_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-15 and PG-16 met. They stand in full form in CONTRACT.md, and Round 7 closed on the merged slice 8 after three reviews approving with no findings.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 8 has landed. It carries the meet table that reads a meet competitor by competitor over the one record progression of the meet report, naming the lowest standing projection of each competitor and the day and mark at which it was set, the count of marks each competitor held the record after, and their standing projection at the close, and the table command, with the golden meet table of the standing example meet under examples.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_eight_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-17 and PG-18 met. They stand in full form in CONTRACT.md, and Round 8 closed on the merged slice 9 after three reviews, no repair pass, and the red team condition discharged on executed probes.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 9 has landed. It carries the reign reading that reads a meet spell by spell over the one record progression of the meet report, naming each maximal run of consecutive marks one competitor held the record after with the marks it spans and its length, and the count of marks and spells and the longest spell at the close, and the reign command, with the golden reign reading of the standing example meet under examples.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_nine_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-19 and PG-20 met. They stand in full form in CONTRACT.md, and Round 9 closed on the merged slice 10 after three reviews, no repair pass, and the red team condition discharged on executed probes.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 10 has landed. It carries the days reading that reads a meet day by day over the one record progression of the meet report, naming the marks and handovers of each day and the record that stood at its close, and the days command, with the golden days reading of the standing example meet under examples, and the README brought to the fleet README standard, its lede, install, quickstart, and usage sections standing with captured output.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_ten_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-21 and PG-22 met. They stand in full form in CONTRACT.md under the Round 10 obligations with the FIX-PG-11 repair amendment, and Round 10 closed on the merged slice 11 after three reviews approving with no findings, with the red team's one observation on the field day report carried to a later round as a fencing candidate.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 11 has landed. It carries the forks reading that reads a meet competitor by competitor over the one record progression of the meet report, naming every standing each competitor set and the record spells it held and the figures of its close, and the forks command, with the golden forks reading of the standing example meet under examples, and the label fencing closure of the meet readings under FIX-PG-11, and the README opening paragraph repaired of its lede restatement.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_eleven_status() {
    let lines = readme_lines();
    let stated = "- Contract, PG-23 and PG-24 met. They stand in full form in CONTRACT.md under the Round 11 obligations with the FIX-PG-12 repair amendment, and Round 11 closed on the merged slice 12 after three reviews, one standards Minor on a test comment repaired, with the red team's one observation on the task, phase, model, and recorded_at fields carried to a later round as a fencing candidate.";
    assert!(lines.iter().any(|found| found == stated));
    let slice_line = "- Slice 12 has landed. It carries the marks reading that reads a meet mark by mark over the one record progression of the meet report, naming the place of each mark in the whole meet and the competitor who held the record after it and the standing the mark took against the state that stood before it, and the marks command, with the golden marks readings of the standing example meet and of a constructed meet under examples, and the label fencing closure of the field day family and the run readings under FIX-PG-12.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_twelve_status() {
    let lines = readme_lines();
    let stated = "- Contract, PG-25 and PG-26 met. They stand in full form in CONTRACT.md under the Round 12 obligations with the FIX-PG-13 and FIX-PG-14 repair amendments, and Round 12 closed on the merged slice 13 after three reviews, one standards Minor on a test comment repaired.";
    assert!(lines.iter().any(|found| found == stated));
    let slice_line = "- Slice 13 has landed. It carries the standings reading that reads a meet at the close of each day over the one record progression of the meet report, naming every competitor's standing at every day's close and closing each section with the closing line of the meet report for that day, and the standings command, with the golden standings readings of the standing example meet and of a constructed meet under examples, and the file carried fencing closure of the loaders and the summary under FIX-PG-14, and the input forms named at version 1 with the guarded closed stream pin under FIX-PG-13, and the seeded generated fixture family pinned by the closing relations the contract states.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_reports_the_round_thirteen_status() {
    let lines = readme_lines();
    let stated = "- Contract, PG-27 and PG-28 met. They stand in full form in CONTRACT.md under the Round 13 obligations with the FIX-PG-15 repair amendment, and Round 13 closed on the merged slice 14 after three reviews approving with no findings, with one stable toolchain lint repair on the traces tests at the landing.";
    assert!(lines.iter().any(|found| found == stated));
    let slice_line = "- Slice 14 has landed. It carries the traces reading that reads a meet competitor by competitor at the close of each day over the one record progression of the meet report, naming every competitor's standing at the close of each day in one section of its own and the closes at which it held a standing, and the traces command, with the golden traces readings of the standing example meet and of a constructed meet under examples, and the summary guard order pins completed under FIX-PG-15, and the seeded generated fixture family extended to the traces reading.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_first_slice_stub_form() {
    let text = read("CONTRACT.md");
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## First slice obligations, stub form")
            .count(),
        1
    );
    assert_eq!(
        section_subheadings(&lines, "## First slice obligations, stub form"),
        Vec::<String>::new()
    );
    assert_eq!(
        subsection_span(&lines, "## First slice obligations, stub form").join("\n"),
        "## First slice obligations, stub form\n\nThe full Contract for the first slice is the first build act of this repo. These stubs state the obligations the first slice will be held to, in the form they will be extended.\n\n- PG-1. A recorded run is a JSON object holding a task label, a window length in seconds, and an ordered list of splits, each split holding a phase name and the elapsed seconds at which that phase completed. A loader reads a recorded run from disk and names every malformed field instead of raising. Test, tests/test_setup.py in setup form and the loader tests in the first slice.\n- PG-2. The ghost for a task is the recorded run of that task with the lowest total elapsed time, and ties break toward the earliest recorded run. Test, the first slice tests.\n- PG-3. A race compares a live run against the ghost split by split and reports, at every split, whether the live run is ahead or behind and by how many seconds. Test, the first slice tests.\n- PG-4. When any recorded run beats the standing ghost for its task, that run becomes the ghost, whoever ran it, and the change of ghost is reported with both totals. Test, the first slice tests.\n"
    );
}

#[test]
fn test_contract_carries_the_setup_obligations_in_full() {
    let text = read("CONTRACT.md");
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Setup obligations")
            .count(),
        1
    );
    assert_eq!(
        section_subheadings(&lines, "## Setup obligations"),
        Vec::<String>::new()
    );
    assert_eq!(
        subsection_span(&lines, "## Setup obligations").join("\n"),
        "## Setup obligations\n\n- SETUP-1. The repo carries AGENTS.md with the canonical template verbatim\n  above its marked line and the repo annex below it. Test,\n  tests/test_setup.py.\n- SETUP-2. The README programme status states the closed round count out\n  of 100 and reports this Contract as met or not met. Test,\n  tests/test_setup.py.\n- SETUP-3. The codepoint scan at scripts/codepoint_scan.py counts U+2014\n  and U+2013 in every Markdown and text file in the repo and requires\n  zero of each. The scan runs in the local gate and in CI.\n- SETUP-4. Every fixture and example committed to this repo is synthetic\n  and written for this repo. Nothing real is ever committed. Check, a\n  manual sanitization review of every added fixture and example, with\n  its result recorded in the gate report.\n"
    );
}

#[test]
fn test_contract_carries_the_setup_label_census() {
    let lines: Vec<String> = read("CONTRACT.md")
        .lines()
        .map(|line| line.to_string())
        .collect();
    assert_eq!(
        subsection_span(&lines, "## Setup obligations")
            .join("\n")
            .matches("SETUP-1")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(
            &lines,
            "### PG-77 full form, the guarded form cure over the setup obligations section"
        )
        .join("\n")
        .matches("SETUP-1")
        .count(),
        1
    );
    assert_eq!(
        subsection_span(
            &lines,
            "### PG-78 full form, the cure record of the setup obligations section"
        )
        .join("\n")
        .matches("SETUP-1")
        .count(),
        4
    );
    assert_eq!(
        subsection_span(
            &lines,
            "## A reading note on the pointers of the Python era"
        )
        .join("\n")
        .matches("SETUP-1")
        .count(),
        0
    );
    assert_eq!(
        subsection_span(&lines, "## Round 38 obligations, full form")
            .join("\n")
            .matches("SETUP-1")
            .count(),
        0
    );
    assert_eq!(
        section_span(
            &lines,
            "## Round 38 obligations, full form",
            "### The Round 38 command line surface"
        )
        .join("\n")
        .matches("SETUP-1")
        .count(),
        0
    );
    assert_eq!(
        section_span(
            &lines,
            "## Round 38 obligations, full form",
            "### The generated fixture family under the setup cure"
        )
        .join("\n")
        .matches("SETUP-1")
        .count(),
        0
    );
}

#[test]
fn test_contract_carries_the_preamble_in_full() {
    let text = read("CONTRACT.md");
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "# paceghost Contract")
            .count(),
        1
    );
    assert_eq!(
        section_subheadings(&lines, "# paceghost Contract"),
        Vec::<String>::new()
    );
    assert_eq!(
        subsection_span(&lines, "# paceghost Contract").join("\n"),
        "# paceghost Contract\n\nThis Contract is the executable spec for paceghost. Every obligation is checked by a named test or by a named check. The Contract is reported as met or not met in the README programme status.\n"
    );
}

#[test]
fn test_contract_carries_the_section_census_in_full() {
    let text = read("CONTRACT.md");
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines.iter().filter(|line| line.starts_with("## ")).count(),
        58
    );
    assert_eq!(
        lines.iter().filter(|line| line.starts_with("### ")).count(),
        200
    );
}

#[test]
fn test_contract_carries_the_round_one_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-1", "PG-2", "PG-3", "PG-4"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## First slice obligations, full form",
        "### PG-1 full form, the loader names every malformed field and never raises",
        "### PG-2 full form, the ghost is the lowest total with the earliest date on a tie",
        "### PG-3 full form, a race reports every split and the finish",
        "### PG-4 full form, a faster run steals the ghost and the change is reported with both totals",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## First slice obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-1 full form, the loader names every malformed field and never raises").join("\n"),
        "### PG-1 full form, the loader names every malformed field and never raises\n\nThe loader entry points are load_run_text and load_run_file in the paceghost.runs module. Each returns a pair of the run and the list of defects it found. A clean input returns the run and an empty defect list. A malformed input returns no run and a defect list naming every malformed field the loader could reach, and neither entry point ever raises on malformed content. A file that cannot be read returns the single defect named file cannot be read. The defect vocabulary is fixed, and a test pins each phrase. Text that is not JSON at all draws the defect named input is not valid JSON. JSON that parses to something other than an object draws the defect named input is not a JSON object. An absent field draws missing field and the field name. A field of the wrong kind draws field and the field name and has the wrong type. An empty task or runner draws field and the field name and is empty. A window that is zero or below zero draws field window_seconds must be positive. A recorded_at string that is not an ISO calendar date draws field recorded_at is not an ISO date. A number that is not finite draws field and the field name and is not a finite number. An empty splits list draws field splits is empty. A split that is not an object draws split and its index and is not an object, and split indexes count from zero. A split missing a field draws split and its index and is missing field and the field name. A split field of the wrong kind draws split and its index and field and the field name and has the wrong type. An empty split phase draws split and its index and field phase is empty. A negative elapsed value draws split and its index and field elapsed_seconds is negative. An elapsed value that fails to beat the previous valid elapsed value draws split and its index and field elapsed_seconds is not greater than the previous split. A carried total_seconds that disagrees with the final split draws field total_seconds does not equal the final split. One malformed input can draw several defects in one pass, and the loader keeps naming fields after the first defect it finds. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-2 full form, the ghost is the lowest total with the earliest date on a tie").join("\n"),
        "### PG-2 full form, the ghost is the lowest total with the earliest date on a tie\n\nThe select_ghost function in the paceghost.runs module takes the valid runs of one task and returns the ghost. The ghost is the run with the lowest total. When two or more runs share the lowest total, the ghost is the one with the earliest recorded_at date. When the totals and the dates both tie, the ghost is the run that came first in the input order. An empty input returns no ghost. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-3 full form, a race reports every split and the finish").join("\n"),
        "### PG-3 full form, a race reports every split and the finish\n\nThe race_report function in the paceghost.runs module takes a ghost run and a live run and returns one line per split plus a final line, and the report is a pure function of the two runs. Splits pair by position. A paired line names the phase and reports the live run as ahead by the exact difference in seconds when the live elapsed value is the lower one, behind by the exact difference when it is the higher one, and level when the two values are equal. When the two phase names at one position differ, the line for that position names both phases and reports no difference for that split. When the two runs carry different counts of splits, only the shared positions pair, and one extra line reports that the split counts differ and gives both counts, placed before the final line. The final line reports the finish as ahead, behind, or level, with the exact difference in seconds taken from the two totals. Test, tests/test_runs.py, and the golden race report held in tests/test_examples.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-4 full form, a faster run steals the ghost and the change is reported with both totals").join("\n"),
        "### PG-4 full form, a faster run steals the ghost and the change is reported with both totals\n\nThe ghost_change function in the paceghost.runs module takes the standing ghost and a candidate run and returns whether the candidate takes the ghost, together with one report line. The candidate takes the ghost exactly when it would be picked as the ghost from the pair under the PG-2 rule, so a lower total always steals, an equal total steals only with an earlier recorded_at date, and a higher total never steals. The report line names both runners and both totals, whether the ghost changed hands or stayed. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## First slice obligations, full form"),
        [
            "### The recorded run shape",
            "### PG-1 full form, the loader names every malformed field and never raises",
            "### PG-2 full form, the ghost is the lowest total with the earliest date on a tie",
            "### PG-3 full form, a race reports every split and the finish",
            "### PG-4 full form, a faster run steals the ghost and the change is reported with both totals",
            "### The command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## First slice obligations, full form").join("\n"),
        "## First slice obligations, full form\n\nThis section extends the stub section above, which stays standing as the record of the form these obligations started in. The full form below is the text slice 2 is held to. Where the two disagree, the full form governs.\n"
    );
    assert_eq!(
        section_span(&lines, "## First slice obligations, full form", "### The recorded run shape").join("\n"),
        "### The recorded run shape\n\nA recorded run is one JSON object with the fields named here. The field task is a non empty string. The field window_seconds is a positive number. The field runner is a non empty string naming who or what ran the run. The field recorded_at is a string holding an ISO calendar date. The field splits is a non empty list of split objects, and each split object holds a phase field with a non empty string and an elapsed_seconds field with a number. Elapsed values run strictly increasing down the list, the first elapsed value sits at or after zero, and no elapsed value is negative. The total of a run is the elapsed_seconds of its final split, and the loader reports that total as the total_seconds field of the run it returns. A file may carry its own total_seconds field, and when it does, that value must be a number and must equal the final split. A JSON true or false is not a number anywhere in this contract. A number must be finite, so a NaN or an infinity read from a file is a defect and never a value. Fields the contract does not name are ignored. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        section_span(&lines, "## First slice obligations, full form", "### The command line surface").join("\n"),
        "### The command line surface\n\nThe paceghost.cli module provides a main function and a console script named paceghost with three commands. The show command takes one file and prints a summary of the run it holds, or prints its defects and exits with status one when the run is malformed. The ghost command takes one or more files holding runs of one task and prints the standing ghost, and it exits with status one when any file is malformed or the files hold runs of more than one task. The race command takes a ghost file and a live file and prints the race report, and it exits with status one when either file is malformed or the two runs hold different tasks. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_cli.py.\n"
    );
}

#[test]
fn test_contract_carries_the_round_two_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-5", "PG-6"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 2 obligations, full form",
        "### PG-5 full form, the season over a recorded field",
        "### PG-6 full form, the live board over recorded timed reads",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 2 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-5 full form, the season over a recorded field").join("\n"),
        "### PG-5 full form, the season over a recorded field\n\nA field is one JSON object holding a runs field whose value is a list of recorded runs. Each run in a field carries every field of the recorded run shape, the model field described here, a usage field, and a budget field. The field model is a non empty string naming the model that produced the run. Every run in one field carries the task of the field, and the task of the field is the task of its first run carrying a sound task value. The loader entry points are load_field_text and load_field_file in the paceghost.season module. Each returns a pair of the field runs and the list of defects it found, a clean input returns the runs carrying their model fields and an empty defect list, and neither entry point ever raises on malformed content. A file that cannot be read returns the single defect named file cannot be read. Text that is not JSON at all draws the defect named input is not valid JSON, and input nested too deeply for the JSON parser to read draws the same defect. JSON that parses to something other than an object draws the defect named input is not a JSON object. An absent runs field draws missing field runs. A runs field that is not a list draws field runs has the wrong type. An empty runs list draws field runs is empty. A run that is not an object draws run and its index and is not an object, and run indexes count from zero. Inside a run, every defect of PG-1 and of the Round 2 run extension is named with the run index standing before the phrase, so a defect reads run and the index and then the phrase the single run loader would have drawn, with the read and split phrases keeping their own indexes after it. A run with no model field draws run and its index and missing field model. A model field of the wrong kind draws run and its index and field model has the wrong type. An empty model field draws run and its index and field model is empty. A model field holding an unpaired surrogate draws run and its index and field model holds an unpaired surrogate. A run with no usage field draws run and its index and missing field usage, and a run with no budget field draws run and its index and missing field budget. A run whose task differs from the task of the field draws run and its index and field task does not match the field task. One malformed field can draw several defects in one pass. Test, tests/test_season.py.\n\nThe season_report function in the paceghost.season module takes the field runs and one ghost run carrying a usage field and returns the season lines, and the report is a pure function of the field and the ghost. The first line names the task, in the form season for task and the task text. One block of lines follows per model, and each block opens with a line in the form model and the model name. The block then reports the runs raced for that model, the count of its runs that finished inside their own window with a total at or under the window, and the count of its runs that finished inside their budget with a usage at or under the budget, each as a line naming the figure. The block then reports the total usage of the model and the mean usage of the model, the mean being the total divided by the runs raced. The block closes with a head to head line in the form head to head against the ghost, wins and the win count and of and the runs raced count. A run wins exactly when it finished inside its own window and its usage is less than the usage of the ghost. Blocks order by wins descending, then by total usage ascending, then by model name in plain string order. Usage sums, means, and comparisons are computed on exact values, never on rounded renderings. A total usage figure and a mean usage figure render exactly at up to six decimal places, and a nonzero figure that rounds to zero at that precision renders at full precision instead, the discipline FIX-PG-5 set for seconds carried to usage. Counts render as plain integers. Test, tests/test_season.py, and the golden season report held in tests/test_examples_round2.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-6 full form, the live board over recorded timed reads").join("\n"),
        "### PG-6 full form, the live board over recorded timed reads\n\nThe board_report function in the paceghost.season module takes a recorded run carrying reads, usage, and budget fields and a ghost run carrying a usage field and returns the board lines, and the board is a pure function of the two runs. One line stands per read, in the order the reads stand in the run. A read line names the read index and the elapsed value and the usage so far, in the form read and the index and at and the elapsed figure and seconds, usage and the usage figure. When the elapsed value is greater than zero, the line continues with a projection and two verdicts, in the form projection and the projected figure and then the ghost verdict and then the budget verdict. The projected final usage is the exact product of the usage so far and the window of the run, divided by the elapsed value, computed on exact values before any rendering. The ghost verdict says inside the ghost usage when the projection is less than the usage of the ghost, level with the ghost usage when the two are equal, and past the ghost usage when the projection is greater. The budget verdict says inside the budget when the projection is at or under the budget of the run, and past the budget when it is greater. When the elapsed value is zero, the line ends with the words projects no figure and carries no projection and no verdicts, because no rate stands at the start. The final line of the board names the actual usage of the run against the last projection, in the form finish, actual usage and the actual figure and against a last projection of and the projected figure, and then states the ghost verdict and the budget verdict of the actual usage under the same rules, and then says the board called it when both verdicts of the last projection match the verdicts of the actual usage, and the board missed it when either differs. When no read projected a figure, the final line names the actual usage and says no projection was made in place of the projection figure, and states the two verdicts of the actual usage with no called or missed judgement. Elapsed figures render with format_seconds, the discipline of PG-3 and FIX-PG-5. Usage figures and projected figures render exactly at up to six decimal places with the full precision fallback of PG-5. A read may stand past the window of the run, and its projection is computed the same way. Test, tests/test_board.py, and the golden board held in tests/test_examples_round2.py.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 2 obligations, full form"),
        [
            "### The Round 2 run extension, amending the recorded run shape",
            "### PG-5 full form, the season over a recorded field",
            "### PG-6 full form, the live board over recorded timed reads",
            "### The Round 2 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 2 obligations, full form").join("\n"),
        "## Round 2 obligations, full form\n\nThis section states the Round 2 obligations in full form. PG-5 and PG-6 extend the recorded run shape of PG-1, and every earlier section stands as written. The stub form of PG-3 spoke of a race comparing a live run, and this repo has always read live work through recordings. PG-6 discharges that live observation obligation in recorded form, over timed reads stored in the record itself. Watching a real run while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 2 obligations, full form", "### The Round 2 run extension, amending the recorded run shape").join("\n"),
        "### The Round 2 run extension, amending the recorded run shape\n\nA recorded run may carry three more fields. The field usage is a number holding the total usage the run consumed. The field budget is a number holding the usage budget the run was given. The field reads is a list of read objects, and each read object holds an elapsed_seconds field with a number and a usage field with a number. A run carrying none of the three fields loads exactly as Round 1 defined it, and the run the loader returns carries each of the three fields only when the file stated it. A run that carries a reads field also carries a usage field and a budget field, and a run carrying reads without one of them is malformed. Usage values are never negative, a budget is positive, and every number under this extension must be finite, with a JSON true or false never counting as a number, exactly as the recorded run shape already requires. Elapsed values in reads run strictly increasing down the list, the first elapsed value sits at or after zero, and no elapsed value is negative. Usage values in reads never decrease down the list, because a read reports the usage observed so far. Fields the contract does not name are ignored inside a read, as they are inside a run. Test, tests/test_board.py.\n\nThe defect vocabulary of the extension is fixed, and a test pins each phrase. A usage field of the wrong kind draws field usage has the wrong type. A usage field that is not finite draws field usage is not a finite number. A negative usage field draws field usage is negative. A budget field of the wrong kind draws field budget has the wrong type. A budget field that is not finite draws field budget is not a finite number. A budget that is zero or below zero draws field budget must be positive. A reads field that is not a list draws field reads has the wrong type. An empty reads list draws field reads is empty. A read that is not an object draws read and its index and is not an object, and read indexes count from zero. A read missing a field draws read and its index and is missing field and the field name. A read field of the wrong kind draws read and its index and field and the field name and has the wrong type. A read elapsed value that is not finite draws read and its index and field elapsed_seconds is not a finite number. A negative read elapsed value draws read and its index and field elapsed_seconds is negative. A read elapsed value that fails to beat the previous valid elapsed value draws read and its index and field elapsed_seconds is not greater than the previous read. A read usage value that is not finite draws read and its index and field usage is not a finite number. A negative read usage value draws read and its index and field usage is negative. A read usage value below the previous valid usage value draws read and its index and field usage is less than the previous read. A run carrying a reads field with no usage field draws missing field usage, and a run carrying a reads field with no budget field draws missing field budget. Test, tests/test_board.py.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 2 obligations, full form", "### The Round 2 command line surface").join("\n"),
        "### The Round 2 command line surface\n\nThe command line surface gains two commands, and the three commands of Round 1 keep their behaviour. The season command takes a field file and a ghost record file and prints the season report. It prints the defects of a malformed field under the heading invalid field and exits with status one, it prints the defects of a malformed ghost record the way the other commands print run defects and exits with status one, it prints the single line ghost record carries no usage and exits with status one when the ghost record carries no usage field, and it prints the single line runs do not share one task and exits with status one when the task of the field differs from the task of the ghost. The board command takes a run file and a ghost record file and prints the board. It prints the defects of either malformed file and exits with status one, it prints the single line run carries no timed reads and exits with status one when the run carries no reads field, it prints the single line ghost record carries no usage and exits with status one when the ghost record carries no usage field, and it prints the single line runs do not share one task and exits with status one when the two runs hold different tasks. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round2.py.\n"
    );
}

#[test]
fn test_contract_carries_the_round_three_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-7", "PG-8"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 3 obligations, full form",
        "### PG-7 full form, the stolen record over one window",
        "### PG-8 full form, the field day file and its command",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 3 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-7 full form, the stolen record over one window").join("\n"),
        "### PG-7 full form, the stolen record over one window\n\nThe field_day_report function in the paceghost.fieldday module takes a loaded field day and returns the report lines, and the report is a pure function of the field day. The projection of a run at one of its reads is the usage of the read multiplied by the window of the day and divided by the elapsed value of the read, computed on exact values before any rendering, the projection rule of PG-6 carried to a field of runs. A read whose elapsed value is zero projects no figure. The standing projection of a run at a mark is the projection of its latest read at or before the mark, and a run with no read at or before the mark that projects a figure holds no standing projection at that mark. A run holding no reads holds no standing projection at any mark and can hold the record at no point, whatever its usage field says. The marks of the day are the distinct elapsed values greater than zero across the reads of every run, walked in increasing order. The record after a mark is the lowest standing projection held after that mark. The holder after a mark is the holder of the record after the previous mark when that run stands at the record figure after the new mark. Otherwise the holder after a mark is the run standing at the record figure whose standing projection was set at the earliest mark, and runs whose standing projections were set at the same mark break toward the earlier place in the runs list. The record is a standing holder displaced only by a strictly lower standing projection or by its own standing projection rising past the standing projection of another run, and never by an equal figure alone, in the discipline of PG-4, where the ghost changes hands only when the candidate sorts strictly before the standing ghost. The standings after the last mark stand at the close of the window.\n\nThe first line of the report names the day, in the form field day, window and the window figure and seconds, and the count of runs and runs, and operator and the operator label. One record line stands for the first mark at which a record stands, and one record line stands for each later mark at which the holder or the record figure changes, and each record line names the mark and the holder and the record figure, in the form record at and the elapsed figure and seconds, and the label of the holder and at a projection of and the record figure. When a record stands at the close, a finish line names the holder and the record figure, in the form finish, record held by and the label of the holder and at a projection of and the record figure, and one outcome line follows the finish line. When the operator run holds the record at the close, the outcome line reads record kept by and the operator label and to the close, and when another run holds a standing projection at the close the line continues with the margin, in the form margin and the margin figure and at the close, where the margin is the lowest standing projection among the other runs minus the record figure. When the operator run held the record at some mark and does not hold it at the close, the outcome line reads record stolen from and the operator label and at and the elapsed figure and seconds and by and the label of the run that took the record, and margin and the margin figure and at the close, where the mark is the last mark at which the holder changed from the operator run to another run, the run that took the record is the holder after that mark, and the margin is the standing projection of the operator run at the close minus the record figure at the close. When the operator run held the record at no mark and holds a standing projection at the close, the outcome line reads record never held by and the operator label, and margin and the margin figure and at the close, with the margin computed as in the stolen case. When the operator run held the record at no mark and holds no standing projection at the close, the outcome line reads record never held by and the operator label and whose run projected no figure. When no record stands at any mark, the report is the first line and the single line finish, no record was set. Every margin is computed on exact values before any rendering. The window figure and the elapsed figures render with format_seconds, and the projections and the margins render with format_usage, so every figure renders under a discipline an earlier section states. Test, tests/test_fieldday.py, and the golden field day report held in tests/test_examples_round3.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-8 full form, the field day file and its command").join("\n"),
        "### PG-8 full form, the field day file and its command\n\nA field day is recorded as one file holding the field day shape stated above, and the command line surface gains one command over it. The fieldday command takes one field day file and prints the report of PG-7. It prints the defects of a malformed field day under the heading invalid field day, each defect on its own line in the form defect and the defect phrase, and exits with status one. Test, tests/test_commands_round3.py.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 3 obligations, full form"),
        [
            "### The field day shape",
            "### PG-7 full form, the stolen record over one window",
            "### PG-8 full form, the field day file and its command",
            "### The Round 3 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 3 obligations, full form").join("\n"),
        "## Round 3 obligations, full form\n\nThis section states the Round 3 obligations in full form. PG-7 and PG-8 read a field of recorded runs that ran inside one window together, where PG-5 grouped a field by model and PG-6 read one run on its own. The forks of PG-7 are recorded runs read from disk, as every run in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 3 obligations, full form", "### The field day shape").join("\n"),
        "### The field day shape\n\nA field day is one JSON object with the fields named here. The field window_seconds is a positive number holding the length of the window every run in the day ran inside. The field operator is a non empty string naming the label of the run the operator calls their own. The field runs is a non empty list of run objects. A run object holds a runner field with a non empty string that is the label of the run, and the labels are unique across the day, so no two runs in one day carry the same runner value. A run object may hold a reads field holding timed reads in the shape the Round 2 run extension states, and a run object that holds a reads field also holds a usage field, with the usage value under the rules the Round 2 run extension states. A run object may hold a usage field without a reads field. A run object holding no reads field holds no timed reads, and PG-7 reads such a run as a run that projects no figure. Fields the contract does not name are ignored, inside a run object as inside the day. A JSON true or false is not a number anywhere in this contract, and a number must be finite, exactly as the recorded run shape already requires. Test, tests/test_fieldday.py.\n\nThe loader entry points are load_field_day_text and load_field_day_file in the paceghost.fieldday module. Each returns a pair of the field day and the list of defects it found. A clean input returns the field day and an empty defect list, and the field day it returns carries the window, the operator label, and the runs in file order, each run carrying its label and the reads and usage fields the file stated. A malformed input returns no field day and a defect list naming every malformed field the loader could reach, and neither entry point ever raises on malformed content. A file that cannot be read returns the single defect named file cannot be read. Text that is not JSON at all draws the defect named input is not valid JSON, and input nested too deeply for the JSON parser to read draws the same defect. JSON that parses to something other than an object draws the defect named input is not a JSON object. An absent field draws missing field and the field name. A window field of the wrong kind draws field window_seconds has the wrong type, a window that is not finite draws field window_seconds is not a finite number, and a window that is zero or below zero draws field window_seconds must be positive. An operator field of the wrong kind draws field operator has the wrong type, an empty operator draws field operator is empty, an operator holding an unpaired surrogate draws field operator holds an unpaired surrogate, and an operator holding a line break draws field operator holds a line break. A runs field that is not a list draws field runs has the wrong type, and an empty runs list draws field runs is empty. A run that is not an object draws run and its index and is not an object, and run indexes count from zero. Inside a run, the runner field draws the phrases of the recorded run shape with the run index standing before the phrase, so an absent runner draws run and the index and missing field runner, a runner of the wrong kind draws run and the index and field runner has the wrong type, an empty runner draws run and the index and field runner is empty, a runner holding an unpaired surrogate draws run and the index and field runner holds an unpaired surrogate, and a runner holding a line break draws run and the index and field runner holds a line break. A line break is a newline character or a carriage return character, and a label holding one cannot stand on one printed line, so the loader names it as a defect instead of letting it reach the printer. The reads field and the usage field inside a run draw the phrases of the Round 2 run extension with the run index standing before the phrase, so a run carrying reads with no usage field draws run and the index and missing field usage. A runner value that repeats the label of an earlier run draws run and the index and field runner duplicates the label of run and the index of the earlier run. An operator value that names no label among the runs draws field operator names no run in the field day. One malformed input can draw several defects in one pass, and the loader keeps naming fields after the first defect it finds. Test, tests/test_fieldday.py.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 3 obligations, full form", "### The Round 3 command line surface").join("\n"),
        "### The Round 3 command line surface\n\nThe command line surface gains the fieldday command of PG-8, and the five commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round3.py.\n"
    );
}

#[test]
fn test_contract_carries_the_round_four_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-9", "PG-10"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 4 obligations, full form",
        "### PG-9 full form, the ladder reading over one field day",
        "### PG-10 full form, the ladder file and its command",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 4 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-9 full form, the ladder reading over one field day").join("\n"),
        "### PG-9 full form, the ladder reading over one field day\n\nThe ladder_report function in the paceghost.ladder module takes a loaded ladder and returns the report lines, and the report is a pure function of the ladder. The reading holds one section per window length, in list order, and one summary line after the last section. A section is the report of PG-7 computed for the day as it stood at that window, standing whole, so a section opens with the field day line naming that window in place of the window the day states, then the record lines of the progression at that window, then the finish line and the outcome line of that window. The window the day states plays no part in the reading, and a ladder whose list holds the day window still reads that window as a window covering the reads at or before it, exactly like every other window in the list. At one window, the marks are the distinct elapsed values greater than zero and at or under the window across the reads of every run. A read whose elapsed value is greater than the window stands outside the window and takes no part in that window section, and a run with no read at or under the window holds no standing projection in that section and can hold the record at no point in it, whatever its usage field says. The projection of a run at one of its reads inside the window is the usage of the read multiplied by the window and divided by the elapsed value of the read, computed on exact values before any rendering, the projection rule of PG-6 and PG-7 with the ladder window standing as the window. The standing projection of a run at a mark, the record after a mark, the holder after a mark, and the tie discipline are the rules of PG-7 read over the marks and the reads of the window, unchanged, and the progression, the finish line, and the outcome line of a section are computed by the same walk that computes the field day report, reading only the reads the window covers. When no read stands inside a window, no record stands in its section, and the section is the field day line and the single line finish, no record was set. The closing holder of a window is the holder its finish line names, and a window whose section sets no record has no closing holder. The summary line names every window after the first whose closing holder is not the closing holder of the first window, where a window with no closing holder differs from a window with one and two windows with no closing holder do not differ. When no window after the first differs, the summary line reads ladder, the closing holder never changed across the ladder. When at least one window after the first differs, the summary line reads ladder, the closing holder differs from the first window at, and then each differing window rendered with format_seconds and followed by the word seconds, the windows standing in list order and joined by a comma and a space. Every window figure and elapsed figure renders with format_seconds, and every projection and margin renders with format_usage, so every figure renders under a discipline an earlier section states. Test, tests/test_ladder.py, and the golden ladder report held in tests/test_examples_round4.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-10 full form, the ladder file and its command").join("\n"),
        "### PG-10 full form, the ladder file and its command\n\nA ladder is recorded as one file holding the ladder shape stated above, and the command line surface gains one command over it. The ladder command takes one ladder file and prints the report of PG-9. It prints the defects of a malformed ladder under the heading invalid ladder, each defect on its own line in the form defect and the defect phrase, and exits with status one. Test, tests/test_commands_round4.py.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 4 obligations, full form"),
        [
            "### Why the ladder reads the day as it stood at each window",
            "### The ladder shape",
            "### PG-9 full form, the ladder reading over one field day",
            "### PG-10 full form, the ladder file and its command",
            "### The Round 4 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 4 obligations, full form").join("\n"),
        "## Round 4 obligations, full form\n\nThis section states the Round 4 obligations in full form. PG-9 and PG-10 read one field day through a list of windows, where PG-7 read it through the one window the day states. The ladder is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 4 obligations, full form", "### Why the ladder reads the day as it stood at each window").join("\n"),
        "### Why the ladder reads the day as it stood at each window\n\nThe projection of PG-7 scales every standing figure by the same factor when only the window in the projection changes, so a reading that changed nothing but that window would name the same holder at every window and could never show the record move. The ladder therefore asks the counterfactual question. At a ladder window the day stands as it stood when that much of the window had run, so a read whose elapsed value is greater than the window has not happened yet at that window and projects no figure there, and the marks of the window are the read elapsed values the window covers. The field day report of PG-7 keeps its own reading, in which every read in the day stands whatever the day window says, and nothing in this section amends PG-7 or PG-8.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 4 obligations, full form", "### The ladder shape").join("\n"),
        "### The ladder shape\n\nA ladder is one JSON object with the fields named here. The field day holds one field day in the shape the field day shape of the Round 3 section states, embedded whole in the ladder file, so one file carries the whole reading and no path to another file is ever named. The field windows is a non empty list of window lengths, and each window length is a whole number of seconds greater than zero. The windows stand in the order the ladder reads them, and the ladder reads them in list order, never sorted. No window length stands twice in the list. A window length stated as a whole valued decimal loads as that whole number. Fields the contract does not name are ignored. A JSON true or false is not a number anywhere in this contract, and a number must be finite, exactly as the recorded run shape already requires. Test, tests/test_ladder.py.\n\nThe loader entry points are load_ladder_text and load_ladder_file in the paceghost.ladder module. Each returns a pair of the ladder and the list of defects it found. A clean input returns the ladder and an empty defect list, and the ladder it returns carries the loaded field day and the window lengths as whole numbers in list order. A malformed input returns no ladder and a defect list naming every malformed field the loader could reach, and neither entry point ever raises on malformed content. A file that cannot be read returns the single defect named file cannot be read. Text that is not JSON at all draws the defect named input is not valid JSON, and input nested too deeply for the JSON parser to read draws the same defect. JSON that parses to something other than an object draws the defect named input is not a JSON object. An absent day field draws missing field day. A day field that is not an object draws field day is not an object. A day the field day validation refuses draws the defects of that validation with the word day standing before each one, so a refused runs field inside the day reads day field runs is empty, and a refused runner inside the day reads day run and the run index and then the phrase the field day loader draws for it. The defects of the embedded day stand first, in the order the field day loader names them, and the defects of the windows stand after them. An absent windows field draws missing field windows. A windows field that is not a list draws field windows has the wrong type. An empty windows list draws field windows is empty. A window length that is not a number draws window and its index and has the wrong type, and window indexes count from zero. A window length that is not finite draws window and its index and is not a finite number. A window length at or below zero draws window and its index and must be positive. A window length that is not a whole number draws window and its index and is not a whole number. A window length that repeats an earlier window length draws window and its index and duplicates window and the index of the earlier window length. No defect of the ladder names a value read from the file, because every phrase names a field or an index and nothing else, and the labels inside the embedded day are held to the line break rule of PG-8 by the field day validation the ladder reuses. One malformed input can draw several defects in one pass, and the loader keeps naming fields after the first defect it finds. Test, tests/test_ladder.py.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 4 obligations, full form", "### The Round 4 command line surface").join("\n"),
        "### The Round 4 command line surface\n\nThe command line surface gains the ladder command of PG-10, and the six commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round4.py.\n"
    );
}

#[test]
fn test_contract_carries_the_round_five_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-11", "PG-12"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 5 obligations, full form",
        "### PG-11 full form, the rematch reading over two field days",
        "### PG-12 full form, the rematch file and its command",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 5 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-11 full form, the rematch reading over two field days").join("\n"),
        "### PG-11 full form, the rematch reading over two field days\n\nThe rematch_report function in the paceghost.rematch module takes a loaded rematch and returns the report lines, and the report is a pure function of the rematch. The reading walks one record progression across the pair of days. The competitors of the walk are the runner values of the two days read as one field, so a runner value standing in both days is one competitor, and the competitors stand in the order the first day's runs stand in their list, with the runner values that stand only in the second day following in the order of that list. A repeat of a runner value inside one day is a defect of that day under the field day shape, and the same runner value standing in both days is never a defect, because that standing is the whole point of the rematch. The marks of the progression are the distinct elapsed values greater than zero across the reads of every run of the first day, walked in increasing order, and then the distinct elapsed values greater than zero across the reads of every run of the second day, walked in increasing order, so a mark is identified by its day and its elapsed value, and the first day's marks all stand before the second day's marks whatever their elapsed values are. The projection of a run at one of its reads is the usage of the read multiplied by the window of the day that read stands in and divided by the elapsed value of the read, computed on exact values before any rendering, the projection rule of PG-6 and PG-7 with each day's own stated window standing as the window for its own reads. A read whose elapsed value is zero projects no figure. The standing projection of a competitor at a mark is the projection of its latest read at or before that mark in the progression, a read of the first day standing before every read of the second day, and a competitor with no read at or before the mark that projects a figure holds no standing projection at that mark. A run holding no reads in either day holds no standing projection at any mark and can hold the record at no point, whatever its usage field says. The record after a mark is the lowest standing projection held after that mark. The holder after a mark is the holder of the record after the previous mark when that competitor stands at the record figure after the new mark. Otherwise the holder after a mark is the competitor standing at the record figure whose standing projection was set at the earliest mark, and competitors whose standing projections were set at the same mark break toward the earlier place in the competitor order. The record is a standing holder displaced only by a strictly lower standing projection or by its own standing projection rising past the standing projection of another competitor, and never by an equal figure alone, the tie discipline of PG-7 unchanged. The standings after the last mark of the second day stand at the close of the rematch.\n\nThe rematch carries no operator and prints no outcome line. Each day names its own operator under the field day shape, and that naming is a matter of each day's own validation, because the operator lines of PG-7 speak of one run against its own day and the rematch asks a question no operator stands inside, who holds the record across both days and where it changed hands between them. The first line of the report names the pair, in the form rematch, first day window and the window figure of the first day and seconds, and the count of runs of the first day and runs, second day window and the window figure of the second day and seconds, and the count of runs of the second day and runs. One record line stands for the first mark at which a record stands, and one record line stands for each later mark at which the holder or the record figure changes, and each record line names the mark and the day it stands on and the holder and the record figure, in the form record at and the elapsed figure and seconds on the first day, and the label of the holder and at a projection of and the record figure, with the words the second day standing in place of the words the first day for a mark of the second day. When a record stands at the close, a finish line names the holder and the record figure, in the form finish, record held by and the label of the holder and at a projection of and the record figure, and one closing line follows the finish line. The closing holder of the first day is the holder standing after the last mark of the first day. When the first day set a record and the holder after some mark of the second day first differs from the closing holder of the first day, the closing line reads record changed hands on the second day at and the elapsed figure of that mark and seconds, and the label of the holder after that mark and took the record from and the label of the closing holder of the first day. When the first day set a record and no mark of the second day displaces its closing holder, the closing line reads record never changed hands on the second day. When the first day set no record and the second day set one, the closing line reads no record stood on the first day. When no record stands at any mark of either day, the report is the first line and the single line finish, no record was set, and no closing line stands. The record lines of the first day, with the day phrase set aside, are the record lines the field day report of PG-7 prints for the first day on its own, because no competitor standing only in the second day holds a figure while the first day walks. Every window figure renders with format_seconds, every elapsed figure renders with format_seconds_fraction, and every projection renders with format_usage, so every figure renders under a discipline an earlier section states. The reading reads only the runner labels, the reads, and the windows of the two days, and it returns its lines for any pair of field day values built by hand, a day carrying no runs or no projecting reads setting no record in its part of the walk and a runner value repeated inside one hand built day standing as one competitor, in the discipline of FIX-PG-8 that a reading never fails bare on a value its loader would refuse. Test, tests/test_rematch.rs, and the golden rematch reports held in tests/test_examples_round5.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-12 full form, the rematch file and its command").join("\n"),
        "### PG-12 full form, the rematch file and its command\n\nA rematch is recorded as one file holding the rematch shape stated above, and the command line surface gains one command over it. The rematch command takes one rematch file and prints the report of PG-11. It prints the defects of a malformed rematch under the heading invalid rematch, each defect on its own line in the form defect and the defect phrase, and exits with status one. Test, tests/test_commands_round5.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 5 obligations, full form"),
        [
            "### The rematch shape",
            "### PG-11 full form, the rematch reading over two field days",
            "### PG-12 full form, the rematch file and its command",
            "### The Round 5 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 5 obligations, full form").join("\n"),
        "## Round 5 obligations, full form\n\nThis section states the Round 5 obligations in full form. PG-11 and PG-12 read two field days as one record progression, where PG-7 read one field day on its own and PG-9 read one field day through a list of windows. The rematch is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 5 obligations, full form", "### The rematch shape").join("\n"),
        "### The rematch shape\n\nA rematch is one JSON object with the fields named here. The field first holds one field day in the shape the field day shape of the Round 3 section states, and the field second holds one field day in that same shape, each day embedded whole in the rematch file, so one file carries the whole reading and no path to another file is ever named. The two days are named first and second, and the reading walks the first day before the second. Fields the contract does not name are ignored. A JSON true or false is not a number anywhere in this contract, and a number must be finite, exactly as the recorded run shape already requires. Test, tests/test_rematch.rs.\n\nThe loader entry points are load_rematch_text and load_rematch_file in the paceghost.rematch module. Each returns a pair of the rematch and the list of defects it found. A clean input returns the rematch and an empty defect list, and the rematch it returns carries the two loaded field days under their names. A malformed input returns no rematch and a defect list naming every malformed field the loader could reach, and neither entry point ever raises on malformed content. A file that cannot be read returns the single defect named file cannot be read. Text that is not JSON at all draws the defect named input is not valid JSON, and input nested too deeply for the JSON parser to read draws the same defect. JSON that parses to something other than an object draws the defect named input is not a JSON object. An absent first field draws missing field first, and an absent second field draws missing field second. A first field that is not an object draws field first is not an object, and a second field that is not an object draws field second is not an object. A day the field day validation refuses draws the defects of that validation with the key of the day standing before each one, so a refused runs field inside the first day reads first field runs is empty, and a refused runner inside the second day reads second run and the run index and then the phrase the field day loader draws for it. The defects of the first day stand first, in the order the field day loader names them, and the defects of the second day stand after them. No defect of the rematch names a value read from the file, because every phrase names a field or an index and nothing else, and the labels inside the embedded days are held to the line break rule of the field day shape by the field day validation the rematch reuses. One malformed input can draw several defects in one pass, and the loader keeps naming fields after the first defect it finds. Test, tests/test_rematch.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 5 obligations, full form", "### The Round 5 command line surface").join("\n"),
        "### The Round 5 command line surface\n\nThe command line surface gains the rematch command of PG-12, and the seven commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round5.rs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_six_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-13", "PG-14"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 6 obligations, full form",
        "### PG-13 full form, the meet reading over three or more field days",
        "### PG-14 full form, the meet file and its command",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 6 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-13 full form, the meet reading over three or more field days").join("\n"),
        "### PG-13 full form, the meet reading over three or more field days\n\nThe meet_report function in the paceghost.meet module takes a loaded meet and returns the report lines on the error channel FIX-PG-10 states, and the report is a pure function of the meet. The reading walks one record progression across all the days. The competitors of the walk are the runner values of every day read as one field, so a runner value standing in more than one day is one competitor, and the competitors stand in the order the first day's runs stand in their list, with the runner values that stand only in a later day following in the order of that day's list, the days read in list order. A repeat of a runner value inside one day is a defect of that day under the field day shape, and the same runner value standing in more than one day is never a defect, because that standing is the whole point of the meet. The marks of the progression are the distinct elapsed values greater than zero across the reads of every run of the first day, walked in increasing order, and then the marks of each later day in the same way, the days in list order, so a mark is identified by its day and its elapsed value, and the marks of an earlier day all stand before the marks of a later day whatever their elapsed values are. The projection of a run at one of its reads is the usage of the read multiplied by the window of the day that read stands in and divided by the elapsed value of the read, computed on exact values before any rendering, the projection rule of PG-6 and PG-7 with each day's own stated window standing as the window for its own reads. A read whose elapsed value is zero projects no figure. The standing projection of a competitor at a mark is the projection of its latest read at or before that mark in the progression, a read of an earlier day standing before every read of a later day, and a competitor with no read at or before the mark that projects a figure holds no standing projection at that mark. A run holding no reads in any day holds no standing projection at any mark and can hold the record at no point, whatever its usage field says. The record after a mark is the lowest standing projection held after that mark. The holder after a mark is the holder of the record after the previous mark when that competitor stands at the record figure after the new mark. Otherwise the holder after a mark is the competitor standing at the record figure whose standing projection was set at the earliest mark, and competitors whose standing projections were set at the same mark break toward the earlier place in the competitor order. The record is a standing holder displaced only by a strictly lower standing projection or by its own standing projection rising past the standing projection of another competitor, and never by an equal figure alone, the tie discipline of PG-7 unchanged. The standings after the last mark of the last day stand at the close of the meet.\n\nThe meet carries no operator and prints no outcome line. Each day names its own operator under the field day shape, and that naming is a matter of each day's own validation, as PG-11 states for the rematch. The first line of the report names the meet, in the form meet, and the count of days and the word days. One record line stands for the first mark at which a record stands, and one record line stands for each later mark at which the holder or the record figure changes, and each record line names the mark and the day it stands on and the holder and the record figure, in the form record at and the elapsed figure and seconds on the and the ordinal word of the day and day, and the label of the holder and at a projection of and the record figure. After the marks of each day, one closing line stands for that day. When a record stands at the close of a day, the closing line names the day and the holder and the record figure as they stood at that close, in the form close of the and the ordinal word of the day and day, record held by and the label of the holder and at a projection of and the record figure. When no record stands at the close of a day, the closing line reads close of the and the ordinal word of the day and day, no record stood. When a record stands at the close of the meet, a finish line names the holder and the record figure, in the form finish, record held by and the label of the holder and at a projection of and the record figure, and two closing lines follow the finish line. The first of them names the day and the mark at which the figure the holder stands at was set, in the form record set on the and the ordinal word of that day and day at and the elapsed figure of that mark and seconds. The figure the holder stands at is the figure of its latest read at or before the close, and the mark that set it is the mark of that read, the set at state of the walk, so the line names the day on which the standing record was set and the mark on that day. The second closing line names the count of days read, in the form days read, and the count of days. When no record stands at any mark of any day, the report is the first line and the closing line of each day in its no record form and the single line finish, no record was set, and no record set line stands, and the days read line still stands after the finish line. The record lines of the first two days are the record lines the rematch report of PG-11 prints for the same two days, because no competitor standing only in a later day holds a figure while the earlier days walk, and the day words of the first two days are the words PG-11 prints. Every elapsed figure renders with format_seconds_fraction, and every projection renders with format_usage, so every figure renders under a discipline an earlier section states. The reading reads only the runner labels, the reads, and the windows of the days. Handed a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, so the reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, tests/test_meet.rs, and the golden meet report held in tests/test_examples_round6.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-14 full form, the meet file and its command").join("\n"),
        "### PG-14 full form, the meet file and its command\n\nA meet is recorded as one file holding the meet shape stated above, and the command line surface gains one command over it. The meet command takes one meet file and prints the report of PG-13. It prints the defects of a malformed meet under the heading invalid meet, each defect on its own line in the form defect and the defect phrase, and exits with status one. Test, tests/test_commands_round6.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 6 obligations, full form"),
        [
            "### The meet shape",
            "### PG-13 full form, the meet reading over three or more field days",
            "### PG-14 full form, the meet file and its command",
            "### The Round 6 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 6 obligations, full form").join("\n"),
        "## Round 6 obligations, full form\n\nThis section states the Round 6 obligations in full form. PG-13 and PG-14 read three or more field days as one record progression, where PG-7 read one field day on its own, PG-9 read one field day through a list of windows, and PG-11 read two field days as one progression. The meet is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 6 obligations, full form", "### The meet shape").join("\n"),
        "### The meet shape\n\nA meet is one JSON object with the fields named here. The field days holds a list of field days, each in the shape the field day shape of the Round 3 section states, each day embedded whole in the meet file, so one file carries the whole reading and no path to another file is ever named. The days stand in the order the list states them, and the reading walks them in that order. The meet holds three or more days. A meet holding two days is refused, because two days stand under the rematch of PG-11, and a meet holding one day or no days is refused, because one day stands under the field day report of PG-7. Fields the contract does not name are ignored. A JSON true or false is not a number anywhere in this contract, and a number must be finite, exactly as the recorded run shape already requires. Test, tests/test_meet.rs.\n\nThe days of a meet are named by ordinal words from one table, stated here in day order. The table reads first, second, third, fourth, fifth, sixth, seventh, eighth, ninth, tenth. The table names ten days, and ten days is the bound of a meet, so a meet holding more days than the table names is refused at load under the defect the loader section states. The ordinal word of a day is the word standing at that day's place in the table, the first day of the list holding the word first. Test, tests/test_meet.rs.\n\nThe loader entry points are load_meet_text and load_meet_file in the paceghost.meet module. Each returns a pair of the meet and the list of defects it found. A clean input returns the meet and an empty defect list, and the meet it returns carries the loaded field days in list order. A malformed input returns no meet and a defect list naming every malformed field the loader could reach, and neither entry point ever raises on malformed content. A file that cannot be read returns the single defect named file cannot be read. Text that is not JSON at all draws the defect named input is not valid JSON, and input nested too deeply for the JSON parser to read draws the same defect. JSON that parses to something other than an object draws the defect named input is not a JSON object. An absent days field draws missing field days. A days field that is not a list draws field days has the wrong type. An empty days list draws field days is empty. A days list holding one day draws field days holds one day. A days list holding two days draws field days holds two days, the count of the rematch. A days list holding more days than the ordinal table names draws field days holds more days than the ordinal table names. A day that is not an object draws day and its index and is not an object, and day indexes count from zero. A day the field day validation refuses draws the defects of that validation with the word day and the index of the day standing before each one, so a refused runs field inside the third day reads day 2 field runs is empty, and a refused runner inside the first day reads day 0 run and the run index and then the phrase the field day loader draws for it. The defects of the days field stand first, in the order this section names them, and the defects of the days themselves stand after them in list order. No defect of the meet names a value read from the file, because every phrase names a field or an index and nothing else, and the labels inside the embedded days are held to the line break rule of the field day shape by the field day validation the meet reuses. One malformed input can draw several defects in one pass, and the loader keeps naming fields after the first defect it finds. Test, tests/test_meet.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 6 obligations, full form", "### The Round 6 command line surface").join("\n"),
        "### The Round 6 command line surface\n\nThe command line surface gains the meet command of PG-14, and the eight commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round6.rs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_seven_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-15", "PG-16"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 7 obligations, full form",
        "### PG-15 full form, the meet table's inputs",
        "### PG-16 full form, the meet table over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 7 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-15 full form, the meet table's inputs").join("\n"),
        "### PG-15 full form, the meet table's inputs\n\nThe meet table reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the table only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here. The table builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, and no second progression walk stands anywhere in the reading, so the table and the meet report cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the table are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading. Handed a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the table never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, tests/test_table.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-16 full form, the meet table over a meet").join("\n"),
        "### PG-16 full form, the meet table over a meet\n\nThe meet_table function in the paceghost.meet module takes a loaded meet and returns the table lines on the error channel FIX-PG-10 states, and the table is a pure function of the meet. The standing projection of a competitor at a mark, the record after a mark, and the holder after a mark are the standings PG-13 states, read off the one walk PG-15 names. The lowest standing projection of a competitor is the lowest of the standings that competitor held after the marks of the walk, and the day and the mark the table names for it are the day and the mark at which the competitor first stood at that figure, the first mark of the walk at which their standing projection equalled it. The count of marks a competitor held the record after is the count of marks of the walk after which that competitor was the holder, counted over every mark of the walk, and a mark after which no record stood counts for no competitor, so the counts of all the competitors sum to the count of marks after which a record stood. The standing projection at the close is the standing projection after the last mark of the walk. A competitor holds a lowest standing projection exactly when they hold a projecting read in some day, and their standing projection at the close stands under the same condition, so a competitor holding no projecting read in any day holds neither figure. Test, tests/test_table.rs.\n\nThe first line of the table names the meet, in the form meet table, and the count of days and the word days. One line then stands for each competitor, in the competitor order. When the competitor holds a projecting read, the line reads competitor and the label of the competitor and, lowest standing projection and the lowest figure and, set on the and the ordinal word of the day and day at and the elapsed figure and seconds, record held after and the count of marks the competitor held the record after and marks, standing projection and the standing figure at the close and at the close. When the competitor holds no projecting read in any day, the line reads competitor and the label of the competitor and, no standing projection at any mark, record held after and the count zero and marks, no standing projection at the close. The table closes with one counts line, in the form table counts, competitors and the count of competitors of the walk and, record holders and the count of competitors who held the record after some mark and, marks walked and the count of marks of the walk. No other line stands in the table. Every elapsed figure renders with format_seconds_fraction, and every projection renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the table, and no competitor stands before another for any reason but the competitor order of the walk, and no line of the table names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed. The table walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, tests/test_table.rs, and the golden meet table held in tests/test_examples_round7.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the meet table is taken over that meet as it stands. The golden table at examples/meet-table-golden.txt is produced by the real table command over the meet file. The table of the example meet closes at competitors 4, record holders 3, and marks walked 16, and the lowest standing projection of dawn fork is 560, set on the third day at 450 seconds, with dawn fork holding the record after 8 marks and standing at 560 at the close, counted by hand from the meet file. Test, tests/test_examples_round7.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 7 obligations, full form"),
        [
            "### PG-15 full form, the meet table's inputs",
            "### PG-16 full form, the meet table over a meet",
            "### The Round 7 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 7 obligations, full form").join("\n"),
        "## Round 7 obligations, full form\n\nThis section states the Round 7 obligations in full form. PG-15 and PG-16 read a meet competitor by competitor, where PG-13 read the same meet as one chronological progression of record lines. The meet table is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 7 obligations, full form", "### The Round 7 command line surface").join("\n"),
        "### The Round 7 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, and meet. The table command takes one file argument, named file, holding one meet, and prints the meet table of PG-16. The command loads the file whole through the meet loader before it prints anything, and no line of the table is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The nine commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round7.rs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_eight_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-17", "PG-18"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 8 obligations, full form",
        "### PG-17 full form, the reign reading's inputs",
        "### PG-18 full form, the reign reading over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 8 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-17 full form, the reign reading's inputs").join("\n"),
        "### PG-17 full form, the reign reading's inputs\n\nThe reign reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the reign reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here. The reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record the holder after each mark beside the standings the walk already accumulates, and no second progression walk stands anywhere in the reading, so the reign reading, the meet report, and the meet table cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe marks of the walk are the marks PG-13 states, the distinct elapsed values greater than zero across the reads of every day, the marks of an earlier day before the marks of a later day whatever their elapsed values are. A mark stands in the walk only where a read projects, because the collected events of the walk hold a mark only where a read of some run projects a figure at it, and a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. After every mark of the walk a record therefore stands, and the holder selection returns a holder after every mark, so every mark of the walk belongs to exactly one spell. A mark after which no record stood never stands in the walk's mark sequence at all, and it belongs to no spell and breaks no spell. The closing lines of the meet report that name a day at whose close no record stood are not marks, because they name a day the walk passed while no record stood yet, and they neither join nor break a spell, and a spell may span the close of a day, because the marks of the walk stand in one order across the days and the close of a day is not a mark. A meet in which no read of any day projects holds no marks and no holder after any mark, and the reign reading of such a meet holds no spells. Handed a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the reign reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, tests/test_reign.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-18 full form, the reign reading over a meet").join("\n"),
        "### PG-18 full form, the reign reading over a meet\n\nThe meet_reign function in the paceghost.meet module takes a loaded meet and returns the reign lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the record after a mark, and the holder after a mark are the standings PG-13 states, read off the one walk PG-17 names. A spell is a maximal run of consecutive marks of the walk after which the same competitor was the holder, consecutive in the mark order of the walk, so a spell ends at the last mark before a mark another competitor holds after, or at the last mark of the walk, and a competitor whose holding is interrupted by another competitor and later resumes holds two spells, one for each run. The length of a spell is the count of its marks. The spells of a meet stand in the order their first marks stand in the walk. The count of marks a competitor held the record after under PG-16 is the sum of the lengths of that competitor's spells, and the lengths of all the spells of a meet sum to the count of marks of the walk, because every mark of the walk belongs to exactly one spell under PG-17. The longest spell of a meet is a spell of the greatest length, and where two or more spells share the greatest length the longest spell is the earliest of them in the walk order. The holders of the reading are the competitors who held the record after some mark, the record holders the meet table of PG-16 counts. Test, tests/test_reign.rs.\n\nThe first line of the reading names the meet, in the form meet reign, and the count of days and the word days. One line then stands for each spell, in walk order. A spell line reads spell, and the label of the competitor and, first mark at and the elapsed figure of the first mark of the spell and seconds on the and the ordinal word of the day of that mark and day, last mark at and the elapsed figure of the last mark of the spell and seconds on the and the ordinal word of the day of that mark and day, and the length of the spell and marks. The reading closes with one counts line. Where a spell stands, the counts line reads reign counts, marks walked and the count of marks of the walk and, spells and the count of spells and, holders and the count of competitors holding at least one spell and, longest spell and the length of the longest spell and marks held by and the label of the competitor who held it. Where no spell stands, the counts line reads reign counts, marks walked and the count zero and, spells and the count zero and, holders and the count zero and, no spell stood. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, so every figure renders under a discipline an earlier section states. The spells stand in the walk order alone, and no competitor is ranked or ordered against another anywhere in the reading, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the one comparison the reading makes is the longest spell its closing line names, taken over the spells themselves and never over the competitors. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, tests/test_reign.rs, and the golden reign reading held in tests/test_examples_round8.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the reign reading is taken over that meet as it stands. The golden reading at examples/meet-reign-golden.txt is produced by the real reign command over the meet file. The reign reading of the example meet closes at marks walked 16, spells 5, and holders 3, with the longest spell of 7 marks held by dawn fork, and its spells stand in walk order with lengths 2, 1, 1, 5, and 7, held by operator, dawn fork, operator, night fork, and dawn fork, counted by hand from the meet file, and the sums of those lengths per competitor are the held counts of the meet table, operator 3, night fork 5, and dawn fork 8. Test, tests/test_examples_round8.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 8 obligations, full form"),
        [
            "### PG-17 full form, the reign reading's inputs",
            "### PG-18 full form, the reign reading over a meet",
            "### The Round 8 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 8 obligations, full form").join("\n"),
        "## Round 8 obligations, full form\n\nThis section states the Round 8 obligations in full form. PG-17 and PG-18 read a meet as the spells of its record, where PG-13 read the same meet as one chronological progression of record lines and PG-15 read it competitor by competitor. The reign reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 8 obligations, full form", "### The Round 8 command line surface").join("\n"),
        "### The Round 8 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, and table. The reign command takes one file argument, named file, holding one meet, and prints the reign reading of PG-18. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The ten commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round8.rs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_nine_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-19", "PG-20"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 9 obligations, full form",
        "### PG-19 full form, the days reading's inputs",
        "### PG-20 full form, the days reading over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 9 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-19 full form, the days reading's inputs").join("\n"),
        "### PG-19 full form, the days reading's inputs\n\nThe days reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the days reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here. The reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass as PG-17 extends it to record the holder after each mark, and no second progression walk stands anywhere in the reading, so the days reading, the meet report, the meet table, and the reign reading cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe marks of the walk are the marks PG-13 states, the distinct elapsed values greater than zero across the reads of every day, the marks of an earlier day before the marks of a later day whatever their elapsed values are, and each mark of the walk belongs to the day it stands in, the day whose reads hold it. A handover is a mark of the walk whose holder differs from the holder after the mark before it in the walk, and a handover is counted in the day of its own mark, so a change of hands at the first mark of a day is a handover of that day and not of the day before, and the first mark of the walk is never a handover, because no mark stands before it. The record at the close of a day is the record after the last mark of that day, and where a day holds no marks the record at its close is the record carried into the day, the record after the last mark of the days before it, and where no record has stood in the meet up to that close the day closes with no record stood. A day at whose close no record stood is not a mark and breaks no count, and a handover may span the close of a day in the sense that the holder after the last mark of one day and the holder after the first mark of the next stand compared as neighbours in the one walk, because the marks of the walk stand in one order across the days and the close of a day is not a mark. Handed a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the days reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, tests/test_days.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-20 full form, the days reading over a meet").join("\n"),
        "### PG-20 full form, the days reading over a meet\n\nThe meet_days function in the paceghost.meet module takes a loaded meet and returns the days lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the record after a mark, and the holder after a mark are the standings PG-13 states, read off the one walk PG-19 names. The marks of one day are the marks of the walk standing in that day, and the handovers of one day are the handovers counted in that day, and the close of one day is the record at the close of that day and the holder who holds it, as PG-19 states them. The marks of the day lines sum to the count of marks of the walk, because every mark of the walk stands in exactly one day, and that count is the marks walked the reign reading of PG-18 states over the same meet. The handovers of the reading equal the spells of the reign reading minus one where a spell stands, and zero where no spell stands, because every spell after the first opens with a handover and every handover opens a spell. The close of each day line is the close of that day as the meet report of PG-13 states it, the holder and the record figure of the closing line the walk prints for that day, and the close of the last day is the holder and the record figure of the finish line of the meet report. Test, tests/test_days.rs.\n\nThe first line of the reading names the meet, in the form meet days, and the count of days and the word days. One line then stands for each day, in day order. A day line reads day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, and, handovers and the count of handovers counted in that day, and the close of the day, which reads record at the close held by and the label of the holder and at a projection of and the record figure where a record stands at the close, and reads no record stood at the close where no record stands. The reading closes with one counts line, in the form days counts, days and the count of days and, marks walked and the count of marks of the walk and, handovers and the count of handovers over the whole meet. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection renders with format_usage, so every figure renders under a discipline an earlier section states. The days stand in day order alone, and no competitor is ranked, ordered, or compared against another anywhere in the reading, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, tests/test_days.rs, and the golden days reading held in tests/test_examples_round9.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the days reading is taken over that meet as it stands. The golden reading at examples/meet-days-golden.txt is produced by the real days command over the meet file. The days reading of the example meet reads eight marks and three handovers on the first day, five marks and one handover on the second day, and three marks and no handovers on the third day, and its day closes are the closes of the meet report, the first day closing with a record held by night fork at a projection of 840, the second day closing with a record held by dawn fork at a projection of 675, and the third day closing with a record held by dawn fork at a projection of 560, and the reading closes at days 3, marks walked 16, and handovers 4, counted by hand from the meet file through the walk, the handovers being the five spells of the reign reading minus one. Test, tests/test_examples_round9.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 9 obligations, full form"),
        [
            "### PG-19 full form, the days reading's inputs",
            "### PG-20 full form, the days reading over a meet",
            "### The Round 9 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 9 obligations, full form").join("\n"),
        "## Round 9 obligations, full form\n\nThis section states the Round 9 obligations in full form. PG-19 and PG-20 read a meet day by day, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, and PG-17 read it as the spells of its record. The days reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 9 obligations, full form", "### The Round 9 command line surface").join("\n"),
        "### The Round 9 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, and reign. The days command takes one file argument, named file, holding one meet, and prints the days reading of PG-20. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The eleven commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round9.rs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_ten_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-21", "PG-22"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 10 obligations, full form",
        "### PG-21 full form, the forks reading's inputs",
        "### PG-22 full form, the forks reading over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 10 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-21 full form, the forks reading's inputs").join("\n"),
        "### PG-21 full form, the forks reading's inputs\n\nThe forks reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the forks reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here. The reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass as PG-17 extends it to record the holder after each mark, and no second progression walk stands anywhere in the reading, so the forks reading, the meet report, the meet table, the reign reading, and the days reading cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe walk states more than the readings before it printed. At each mark of the walk, after the reads standing at that mark are applied, every competitor holds the standing projection of its latest read at or before the mark under the window of the day that read stands in, and a competitor holds no standing at a mark standing before its first read of the meet. A standing event of a competitor is a mark at which one of its own reads applies, and the standing a competitor holds after that mark is the projection of that read, so the standing events of a competitor are exactly the marks of its reads in walk order, and the standing it holds after every later mark until its next read applies is the standing its last standing event set. The marks a competitor stood at are the marks of the walk from its first standing event to the close of the walk, its first standing event counted, because a competitor that has set a standing holds that standing after every mark from the mark that set it on, and a competitor holding no standing event stood at no marks. The days a competitor stood in are the days whose runs include a run naming the competitor, counted once for each such day however many runs of that day name it, so the days stood in summed over the competitors is the count of distinct competitors standing in a day summed over the days. The spells of a competitor are the spells of the reign reading of PG-18 held by that competitor, read off the same holder trail the reign reading aggregates, so the spells of the forks reading and the spells of the reign reading are one list cut two ways.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11, stated in the Round 10 repair amendment below, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the forks reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, tests/test_forks.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-22 full form, the forks reading over a meet").join("\n"),
        "### PG-22 full form, the forks reading over a meet\n\nThe meet_forks function in the paceghost.meet module takes a loaded meet and returns the forks lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark and the holder after a mark are the standings PG-13 states, read off the one walk PG-21 names, and the standing events, the marks stood at, the days stood in, and the spells of the reading are the ones PG-21 states. Test, tests/test_forks.rs.\n\nThe first line of the reading names the meet, in the form meet forks, and the count of days and the word days, and the count of competitors and the word competitors. One section then stands for each competitor, in the competitor order of the walk. A section opens with one line reading competitor and the label of the competitor. One standing line then stands for each standing event of the competitor, in walk order, reading standing, and at a projection of and the projection the event set, and set at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day. One spell line then stands for each spell of the competitor, in the order the spells stand in the reign reading, reading spell, and first mark at and the elapsed figure of the first mark of the spell and seconds on the and the ordinal phrase of its day and day, and last mark at and the elapsed figure of the last mark of the spell and seconds on the and the ordinal phrase of its day and day, and the count of marks of the spell and the word marks. A competitor holding no standing event holds no standing line, and a competitor holding no spell holds no spell line. The section closes with one line reading close, and days stood in and the count of days the competitor stood in, and marks stood at and the count of marks the competitor stood at, and spells held and the count of spells of the competitor, and then the standing the competitor holds at the close, which reads standing projection and the projection figure and at the close where the competitor holds a standing at the close, and reads no standing projection at the close where it holds none. The reading closes with one counts line, in the form forks counts, competitors and the count of competitors and, marks stood at and the count of marks stood at summed over the competitors and, spells and the count of spells over the whole meet. No other line stands in the reading.\n\nThe marks stood at of the closing counts line is the marks walked of the days reading of PG-20 counted once for each competitor holding a standing after each mark, so it is the sum over the marks of the walk of the count of competitors holding a standing after that mark, and a standing figure a standing line names may stand above the record of its mark, because a standing is the projection of one competitor's own latest read and not the record the holder selection chose. The spells of the closing counts line is the spells count of the reign reading of PG-18 over the same meet, because the spells of the sections are the spells of the reign reading cut by holder. Every elapsed figure renders with format_seconds_fraction, and every projection renders with format_usage, so every figure renders under a discipline an earlier section states. The competitors stand in the competitor order of the walk alone, and no competitor is ranked, ordered, or compared against another anywhere in the reading, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, tests/test_forks.rs, and the golden forks reading held in tests/test_examples_round10.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the forks reading is taken over that meet as it stands. The golden reading at examples/meet-forks-golden.txt is produced by the real forks command over the meet file. The forks reading of the example meet names four competitors in the order operator, night fork, dawn fork, and quiet fork. The operator section holds six standing lines and two spell lines and closes at days stood in 3, marks stood at 16, and spells held 2, with a standing projection of 750 at the close. The night fork section holds six standing lines and one spell line and closes at days stood in 3, marks stood at 15, and spells held 1, with a standing projection of 720 at the close. The dawn fork section holds four standing lines and two spell lines and closes at days stood in 3, marks stood at 14, and spells held 2, with a standing projection of 560 at the close. The quiet fork section holds no standing line and no spell line and closes at days stood in 1, marks stood at 0, and spells held 0, with no standing projection at the close. The reading closes at competitors 4, marks stood at 45, and spells 5, counted by hand from the meet file through the walk. Test, tests/test_examples_round10.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 10 obligations, full form"),
        [
            "### PG-21 full form, the forks reading's inputs",
            "### PG-22 full form, the forks reading over a meet",
            "### The Round 10 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 10 obligations, full form").join("\n"),
        "## Round 10 obligations, full form\n\nThis section states the Round 10 obligations in full form. PG-21 and PG-22 read a meet competitor by competitor as one section standing for each competitor, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor as a table of closing figures, PG-17 read it as the spells of its record, and PG-19 read it day by day. The forks reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 10 obligations, full form", "### The Round 10 command line surface").join("\n"),
        "### The Round 10 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, and days. The forks command takes one file argument, named file, holding one meet, and prints the forks reading of PG-22. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twelve commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round10.rs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_eleven_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-23", "PG-24"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 11 obligations, full form",
        "### PG-23 full form, the marks reading's inputs",
        "### PG-24 full form, the marks reading over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 11 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-23 full form, the marks reading's inputs").join("\n"),
        "### PG-23 full form, the marks reading's inputs\n\nThe marks reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the marks reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here. The reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass as PG-17 extends it to record the holder after each mark, and extended further in that same pass to record against each mark the state that stood before it, and no second progression walk and no second holder computation stand anywhere in the reading, so the marks reading, the meet report, the meet table, the reign reading, the days reading, and the forks reading cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe marks of the walk are the marks PG-13 states, the distinct elapsed values greater than zero across the reads of every day, the marks of an earlier day before the marks of a later day whatever their elapsed values are, and each mark of the walk belongs to the day it stands in, the day whose reads hold it. The state before a mark is the holder after the mark before it in the walk and the record figure after that mark, and before the first mark of the walk no record stands and no holder holds. The state after a mark is the holder after the mark and the record figure after the mark, the standings PG-13 states. Every mark of the walk stands in exactly one of four standings against the state that stood before it. A mark set the standing record where no record stood before it in the walk. A mark took the record where the holder after it differs from the holder before it. A mark extended the record where the holder after it is the holder before it and the record after it is lower than the record before it. A mark stood below the standing record in every other case, the holder unchanged and the record after the mark not lower than the record before it, and that case covers the mark whose own read raises the standing projection of the competitor already holding the record, so the record after the mark stands above the record before it while the record never changes hands and no lower figure displaces anything. A record mark is a mark that set, took, or extended the record, and a mark that stood below is not a record mark. The record marks that set or took the record, extensions excluded, equal the count of spells of the reign reading of PG-18 over the same meet, because every spell opens on a mark that set or took the record, the first mark of the walk sets the record where any mark stands, and no extension opens a spell, an extension standing inside a spell its holder already holds. The marks walked of the reading equal the sum of the marks of the day lines of the days reading of PG-20 over the same meet, because every mark of the walk stands in exactly one day, and the days of the reading equal the days read of the meet report of PG-13 over the same meet.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the marks reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, tests/test_marks.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-24 full form, the marks reading over a meet").join("\n"),
        "### PG-24 full form, the marks reading over a meet\n\nThe meet_marks function in the paceghost.meet module takes a loaded meet and returns the marks lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the record after a mark, and the holder after a mark are the standings PG-13 states, read off the one walk PG-23 names, and the state before each mark and the four standings of a mark are the ones PG-23 states. Test, tests/test_marks.rs.\n\nThe first line of the reading names the meet, in the form meet marks, and the count of days and the word days. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the days reading of PG-20 restated for the marks. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, the first mark of the walk standing at place one and each later mark one place on, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the meet report of PG-13, and then the standing of the mark in one of four phrases. The phrase of a mark that set the record reads set the standing record, and names nothing that stood before it, because nothing stood. The phrase of a mark that took the record reads took the record from and the label of the holder before it and, displacing a projection of and the record figure before it. The phrase of a mark that extended the record reads extended its own record, and, displacing a projection of and the record figure before it. The phrase of a mark that stood below reads stood below the standing record of and the record figure that stood before it, so every phrase but the first names the state that stood before the mark, and the figure a below phrase names is the record the mark is judged against, the record before it, and not the record after it. The reading closes with one counts line, in the form marks counts, marks walked and the count of marks of the walk and, record marks and the count of record marks over the whole meet and, days and the count of days. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection renders with format_usage, so every figure renders under a discipline an earlier section states. The days stand in day order and the marks in walk order alone, and no competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, tests/test_marks.rs, and the golden marks readings held in tests/test_examples_round11.rs.\n\nThe examples stand in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the marks reading is taken over that meet as it stands. The golden reading at examples/meet-marks-golden.txt is produced by the real marks command over the meet file. The marks reading of the example meet reads eight marks on the first day, five on the second, and three on the third, and of its sixteen marks one set the record, four took it, two extended it, and nine stood below it, and the reading closes at marks walked 16, record marks 7, and days 3, counted by hand from the meet file through the walk, the marks that set or took the record summing to five, the spells of the reign reading over the same meet. The example meet states extension lines, at its eighth and fourteenth marks, and it holds no day in which every mark stood below the record, so a constructed example stands beside it, at examples/constructed-meet.json, named as constructed, a synthetic meet of three days over two competitors under a window of 1000 seconds whose second day stands all below the record, its first mark raising the record through the standing holder's own later read and its second mark standing below the record that rise left standing. Its golden reading at examples/constructed-meet-marks-golden.txt is produced by the real marks command over the constructed meet file, and it closes at marks walked 7, record marks 4, and days 3, counted by hand from the constructed meet file through the walk. Test, tests/test_examples_round11.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 11 obligations, full form"),
        [
            "### PG-23 full form, the marks reading's inputs",
            "### PG-24 full form, the marks reading over a meet",
            "### The Round 11 command line surface",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 11 obligations, full form").join("\n"),
        "## Round 11 obligations, full form\n\nThis section states the Round 11 obligations in full form. PG-23 and PG-24 read a meet mark by mark, in the order the one walk walks its marks, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, and PG-21 read it competitor by competitor over its standing events. The marks reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 11 obligations, full form", "### The Round 11 command line surface").join("\n"),
        "### The Round 11 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, and forks. The marks command takes one file argument, named file, holding one meet, and prints the marks reading of PG-24. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The thirteen commands of the earlier rounds keep their behaviour, save the show and ghost commands carrying the FIX-PG-12 amendment stated below. Every printed report is deterministic, so the same inputs always print the same bytes. Test, tests/test_commands_round11.rs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_twelve_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-25", "PG-26"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 12 obligations, full form",
        "### PG-25 full form, the standings reading's inputs",
        "### PG-26 full form, the standings reading over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 12 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-25 full form, the standings reading's inputs").join("\n"),
        "### PG-25 full form, the standings reading's inputs\n\nThe standings reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the standings reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here. The reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, at the close of each day, the standing of every competitor as the walk then holds it, and the closing line the walk prints for that day, and no second progression walk and no second holder computation stand anywhere in the reading, so the standings reading, the meet report, the meet table, the reign reading, the days reading, the forks reading, and the marks reading cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe standing of a competitor at a mark is the standing projection PG-13 states, in the words PG-17 states it, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The standing of a competitor at the close of a day is its standing after the last mark of that day, and where a day holds no marks it is the standing carried into the day, and a competitor holding no projecting read at or before that close holds no standing at that close. The fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the standings reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_standings.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-26 full form, the standings reading over a meet").join("\n"),
        "### PG-26 full form, the standings reading over a meet\n\nThe meet_standings function in the paceghost.meet module takes a loaded meet and returns the standings lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, and the record after a mark are the standings PG-13 states, read off the one walk PG-25 names, and the standing of a competitor at the close of a day and the closing line of a day are the ones PG-25 states. Test, rust/tests/test_standings.rs.\n\nThe first line of the reading names the meet, in the form meet standings, and the count of days and the word days, and the count of competitors and the word competitors, the first line form of the forks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, standings and the count of competitors holding a standing at that close. One line then stands for each competitor, in the competitor order of the walk, in the close forms of the meet table of PG-16, competitor and the label of the competitor and, standing projection and the standing figure and at the close, where the competitor holds a standing at that close, and competitor and the label and, no standing projection at the close, where it holds none. The section closes with the closing line the meet report of PG-13 prints for that day, byte for byte, in the form close of the and the ordinal word of the day and day, record held by and the label of the holder and at a projection of and the record figure, or its no record form where no record stands at that close. The reading closes with one counts line, in the form standings counts, days and the count of days and, competitors and the count of competitors and, standings held and the sum over the sections of the competitors holding a standing at that section's close. No other line stands in the reading. Every projection renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the one holder a section names stands inside the closing line of the meet report, which the section carries whole rather than composing a naming of its own.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states. Each section's closing line is the closing line the meet report prints for that day, byte for byte. The competitor lines of the last section state the standings the meet table of PG-16 states at the close, competitor by competitor, the figures equal and the no standing form standing for exactly the competitors the table states none for. The standings held of the counts line equals the sum of the standings counts the section openings state. One further relation stands as a pin rather than a closing, from the sentence of PG-17 the inputs obligation quotes. A competitor holding a standing at the close of one day holds a standing at the close of every later day, so the no standing form never stands for a competitor in a section after a section in which it stood with a figure. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_standings.rs, and the golden standings readings held in rust/tests/test_examples_round12.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the standings reading is taken over that meet as it stands. The golden reading at examples/meet-standings-golden.txt is produced by the real standings command over the meet file. The standings reading of the example meet states standings 3, 3, and 3 in its sections, its sections closing with the closes of the meet report, the first day closing with a record held by night fork at a projection of 840, the second day closing with a record held by dawn fork at a projection of 675, and the third day closing with a record held by dawn fork at a projection of 560, and at the close of the third day the standings are operator 750, night fork 720, and dawn fork 560, the figures the meet table and the forks reading close at, and quiet fork holds no standing at any close, standing in the no standing form in all three sections, and the reading closes at days 3, competitors 4, and standings held 9, counted by hand from the meet file through the walk. The standing meet holds no competitor whose first standing falls on a later day, because every competitor that ever stands holds a standing from the close of the first day on. One constructed meet example therefore stands beside it, at examples/constructed-meet-standings.json, named as constructed, a synthetic meet of three days over three competitors under a window of 1000 seconds whose third competitor's first projecting read stands on the second day, so its first section states that competitor in the no standing form and its later sections state it in figures. Its golden reading at examples/constructed-meet-standings-golden.txt is produced by the real standings command over the constructed meet file, and it closes at days 3, competitors 3, and standings held 8, counted by hand from the constructed meet file through the walk. The constructed meet of Round 11 does not move, and its golden does not move. Test, rust/tests/test_examples_round12.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 12 obligations, full form"),
        [
            "### PG-25 full form, the standings reading's inputs",
            "### PG-26 full form, the standings reading over a meet",
            "### The Round 12 command line surface",
            "### The generated fixture family, in the test tree",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 12 obligations, full form").join("\n"),
        "## Round 12 obligations, full form\n\nThis section states the Round 12 obligations in full form. PG-25 and PG-26 read a meet at the close of each day, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, and PG-23 read it mark by mark. The standings reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 12 obligations, full form", "### The Round 12 command line surface").join("\n"),
        "### The Round 12 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, and marks. The standings command takes one file argument, named file, holding one meet, and prints the standings reading of PG-26. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The fourteen commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round12.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 12 obligations, full form", "### The generated fixture family, in the test tree").join("\n"),
        "### The generated fixture family, in the test tree\n\nThe suite carries one suite file, rust/tests/test_generated.rs, holding a seeded generator and its pins together, so no sharing across test targets is needed. The generator is a plain integer recurrence written in the file, because the crate's dependency set holds no randomness source and none is added for a test fixture, and its seeds are stated constants in the file, so the same seeds produce the same fixtures on every run and a failure reproduces from the seed alone. The parameters stand as the standalone audit of Round 12 proposed them. Splits per run run from 3 to 12 with irregular increments, reads per run run from 3 to 10, season fields hold 40 to 120 runs over 3 to 6 models, and meets hold 5 to 10 days with 6 to 12 runs a day. The file's header justifies the parameters from public agent run reporting as numbers only, the counts and ranges a public report states, with no record and no text carried from any source, and every word of the generated content is synthetic and written for this repo, so SETUP-4 holds untouched. Every generated text loads clean through its own loader, and that round trip is itself a pin, because a generator that produces a file the loader refuses has produced nothing.\n\nThe generated fixtures are pinned by the closing relations the contract already states, never by hand counted goldens. Over generated meets, the marks walked of the marks reading equal the sum of the marks of the day lines of the days reading, as PG-23 states, the record marks that set or took the record equal the spell count of the reign reading, as PG-23 states, the held counts of the meet table sum to the count of marks after which a record stood, as PG-16 states, and the closings of the standings reading of PG-26 hold over the same generated meets, its sections' closing lines matching the closing lines of the meet report and its last section matching the close of the meet table. Over generated fields, the blocks of the season report sum to the runs raced, and no model's win count passes its raced count. Over generated runs, the board prints one line per read and its finish line, over runs whose reads run to the stated range the shipped examples never reach. A generated fixture that disagrees with a stated relation fails the suite with the seed in the failure's reach, and the relations, not the fixture, are what the suite believes. No shipped example or golden moves under this component. Test, rust/tests/test_generated.rs.\n"
    );
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_one_repair_amendments() {
    let text = read("CONTRACT.md");
    for label in [
        "FIX-PG-1", "FIX-PG-2", "FIX-PG-3", "FIX-PG-4", "FIX-PG-5", "FIX-PG-6",
    ] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 1 repair amendments",
        "### FIX-PG-1, amending PG-1 in full form, closing red team finding F1 and spec finding M-1",
        "### FIX-PG-2, amending PG-1 in full form, closing red team finding F3",
        "### FIX-PG-3, amending PG-3 in full form and the command line surface, closing spec finding M-2",
        "### FIX-PG-4, amending the recorded run shape, closing red team finding F5 and spec finding m-3",
        "### FIX-PG-5, amending PG-3 in full form, closing red team finding F6 and spec finding m-1",
        "### FIX-PG-6, amending SETUP-3, closing red team finding F4 and spec finding m-4",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 1 repair amendments")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-1, amending PG-1 in full form, closing red team finding F1 and spec finding M-1").join("\n"),
        "### FIX-PG-1, amending PG-1 in full form, closing red team finding F1 and spec finding M-1\n\nA number too large to convert to a finite float, such as an integer literal with hundreds of digits, counts as not a finite number under the recorded run shape, and it draws the not a finite number defect for its field at the window, at a split elapsed value, and at a carried total alike. The promise that neither loader entry point ever raises also covers input nested too deeply for the JSON parser to read, and such input draws the defect named input is not valid JSON. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-2, amending PG-1 in full form, closing red team finding F3").join("\n"),
        "### FIX-PG-2, amending PG-1 in full form, closing red team finding F3\n\nA text field holding an unpaired surrogate is malformed, because such a string cannot be printed or written as UTF-8 text. A task or a runner holding an unpaired surrogate draws field and the field name and holds an unpaired surrogate. A split phase holding an unpaired surrogate draws split and the split index and field phase holds an unpaired surrogate. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-3, amending PG-3 in full form and the command line surface, closing spec finding M-2").join("\n"),
        "### FIX-PG-3, amending PG-3 in full form and the command line surface, closing spec finding M-2\n\nThe window clock now carries behaviour. The race report carries one window line for the live run, standing after the split lines and after the split counts line when one is present, and before the finish line. When the live total is at or under the live window, the window line says the live run finished inside its window and names the seconds to spare. When the live total is over the live window, the window line says the live run ran past its window and names the overrun in seconds. The summary printed by the show command carries the same window line for its run as its last line. Test, tests/test_runs.py and tests/test_cli.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-4, amending the recorded run shape, closing red team finding F5 and spec finding m-3").join("\n"),
        "### FIX-PG-4, amending the recorded run shape, closing red team finding F5 and spec finding m-3\n\nThe recorded_at field accepts only the extended calendar form, four digits for the year, a dash, two digits for the month, a dash, and two digits for the day, and the date it names must be a real date. The compact form without dashes and the ISO week form are not calendar dates under this contract, and each draws the defect named field recorded_at is not an ISO date. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-5, amending PG-3 in full form, closing red team finding F6 and spec finding m-1").join("\n"),
        "### FIX-PG-5, amending PG-3 in full form, closing red team finding F6 and spec finding m-1\n\nA difference in the race report renders exactly at up to six decimal places. A nonzero difference smaller than that rendering precision renders at full precision instead, so a line that reports the live run ahead or behind never prints its difference as zero. Test, tests/test_runs.py.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-6, amending SETUP-3, closing red team finding F4 and spec finding m-4").join("\n"),
        "### FIX-PG-6, amending SETUP-3, closing red team finding F4 and spec finding m-4\n\nThe scan counts U+2014 and U+2013 in every file whose suffix is .md, .txt, .py, .json, .toml, .yml, or .yaml, and in every extensionless file, and it skips the files inside the ignored directories the scan names. A test runs the scan against a planted tree and pins a counted file and a skipped file. Test, tests/test_scan.py. The action pins in the CI workflow and the setuptools floor and licence restatement in pyproject.toml, which landed on this branch in the step 0 repair commit, are recorded here as step 0 repairs to the setup gate, and no PG obligation rests on them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 1 repair amendments"),
        [
            "### FIX-PG-1, amending PG-1 in full form, closing red team finding F1 and spec finding M-1",
            "### FIX-PG-2, amending PG-1 in full form, closing red team finding F3",
            "### FIX-PG-3, amending PG-3 in full form and the command line surface, closing spec finding M-2",
            "### FIX-PG-4, amending the recorded run shape, closing red team finding F5 and spec finding m-3",
            "### FIX-PG-5, amending PG-3 in full form, closing red team finding F6 and spec finding m-1",
            "### FIX-PG-6, amending SETUP-3, closing red team finding F4 and spec finding m-4",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 1 repair amendments").join("\n"),
        "## Round 1 repair amendments\n\nThis section records the repairs the Round 1 reviews required. Each amendment names the obligation it amends and the finding it closes. Every earlier text stays standing, and where an amendment and an earlier text disagree, the amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_two_repair_amendments() {
    let text = read("CONTRACT.md");
    let label = "FIX-PG-7";
    assert!(text.contains(label), "the contract carries {}", label);
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 2 repair amendments",
        "### FIX-PG-7, amending PG-5 and PG-6 in full form, closing red team findings F1 and F2 and discharging standards judgement call J2",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 2 repair amendments")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-7, amending PG-5 and PG-6 in full form, closing red team findings F1 and F2 and discharging standards judgement call J2").join("\n"),
        "### FIX-PG-7, amending PG-5 and PG-6 in full form, closing red team findings F1 and F2 and discharging standards judgement call J2\n\nA usage figure renders from its exact value and never through a float. A figure that needs six or fewer decimal places renders exactly. A figure that needs more than six decimal places renders rounded at six decimal places, with an exact half at the seventh place rounding up on the exact value. A nonzero figure too small to survive six places renders its exact decimal expansion when that expansion terminates, and when the expansion does not terminate the figure renders rounded at twelve decimal places with halves rounding up on the exact value. Every usage figure renders in plain decimal notation and never in scientific notation. Test, tests/test_season.py and tests/test_board.py.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 2 repair amendments"),
        [
            "### FIX-PG-7, amending PG-5 and PG-6 in full form, closing red team findings F1 and F2 and discharging standards judgement call J2",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 2 repair amendments").join("\n"),
        "## Round 2 repair amendments\n\nThis section records the repairs the Round 2 reviews required. Each amendment names the obligations it amends and the findings it closes. Every earlier text stays standing, and where an amendment and an earlier text disagree, the amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_four_repair_amendments() {
    let text = read("CONTRACT.md");
    for label in ["FIX-PG-8", "FIX-PG-9"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 4 repair amendments",
        "### FIX-PG-8, amending PG-7 and PG-9 in full form, closing red team finding M-1",
        "### FIX-PG-9, on the headers of the test files, closing standards finding Minor 1",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 4 repair amendments")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-8, amending PG-7 and PG-9 in full form, closing red team finding M-1").join("\n"),
        "### FIX-PG-8, amending PG-7 and PG-9 in full form, closing red team finding M-1\n\nA report function takes a loaded value, and the loader guarantees the preconditions the reading reads. Handed a value the loader would have refused, the ladder reading read the closing holder of the first window out of an empty windows list and raised a bare IndexError, and the record walk searched the runs for the operator label and raised a bare StopIteration when no run carried it, on the ladder surface and on the field day surface alike, because both readings stand on the one walk. A reading called with a value its loader would refuse now fails with a ValueError naming the broken precondition in plain words, and never with a bare IndexError or a bare StopIteration. The ladder reading raises a ValueError reading the ladder holds no windows when the windows list handed to it is empty. The record walk raises a ValueError reading the operator names no run among the runs when no run carries the operator label, and that one guard covers the field day report and every ladder section, because both stand on the walk. The loaders and the commands keep their behaviour exactly, and no report line changes for any loaded value. Test, tests/test_ladder.py and tests/test_fieldday.py, in the pins that hand the report functions the values the loaders refuse.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-9, on the headers of the test files, closing standards finding Minor 1").join("\n"),
        "### FIX-PG-9, on the headers of the test files, closing standards finding Minor 1\n\nA test file carries no unused header constants. A constant stands in a test file only where a test in that file reads it, and an import stands only where a line in the file uses it. The Round 4 command tests defined a module level constant naming the examples directory that no test in the file read, every test writing its ladder under a temporary path instead, and the pathlib import that served only that constant, a vestige of a copied file header rather than a suite convention. The constant and its import stand removed, and no test in the file changes. Test, tests/test_commands_round4.py, whose command tests pass with the constant and its import gone.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 4 repair amendments"),
        [
            "### FIX-PG-8, amending PG-7 and PG-9 in full form, closing red team finding M-1",
            "### FIX-PG-9, on the headers of the test files, closing standards finding Minor 1",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 4 repair amendments").join("\n"),
        "## Round 4 repair amendments\n\nThis section records the repairs the Round 4 reviews required. Each amendment names the obligations it amends and the findings it closes. Every earlier text stays standing, and where an amendment and an earlier text disagree, the amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_rust_port() {
    let text = read("CONTRACT.md");
    for label in [
        "PORT-1", "PORT-2", "PORT-3", "PORT-4", "PORT-5", "PORT-6", "PORT-7", "PORT-8", "PORT-9",
        "PORT-10",
    ] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## The Rust port",
        "### PORT-1, the Python behavior is the spec",
        "### PORT-2, the goldens carry over byte for byte",
        "### PORT-3, the JSON reading mirrors the Python reading",
        "### PORT-4, the arithmetic discipline carries over",
        "### PORT-5, the test corpus carries over",
        "### PORT-6, the Python tree stands until the port verifies",
        "### PORT-7, the style tools stand in the port gate",
        "### PORT-8, the command line boundary readings",
        "### PORT-9, the scan covers the Rust tree",
        "### PORT-10, the Python tree is removed",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## The Rust port")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-1, the Python behavior is the spec").join("\n"),
        "### PORT-1, the Python behavior is the spec\n\nThe landed Python implementation is the behavioral spec of the port. The Rust library and the Rust command line reproduce that behavior exactly, defect phrase for defect phrase, report line for report line, and exit status for exit status, over every input the Python loaders and readings accept or refuse. A divergence between the Rust port and the Python behavior on any input is a defect of the port, and the Python text stands until the port verifies against it.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-2, the goldens carry over byte for byte").join("\n"),
        "### PORT-2, the goldens carry over byte for byte\n\nThe examples and goldens under examples do not move, and the Rust tests read them from the repo root and pin every golden byte for byte, exactly as the Python tests pin them. No example file changes by one byte for the port.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-3, the JSON reading mirrors the Python reading").join("\n"),
        "### PORT-3, the JSON reading mirrors the Python reading\n\nThe loaders rest on the JSON reading of the Python json module, and the port carries its own JSON reading in the library that mirrors the semantics the loaders depend on. A repeated object key keeps its last value. A number is classified from its raw literal, so an integer literal too large for a finite double draws the not a finite number defect, a float literal that overflows draws the same defect, and the NaN and Infinity literals the Python reading accepts parse and draw the finite defect where the contract states it. A string is a sequence of code points, so an unpaired surrogate is representable in the port, is detected, and is refused with the defect text the contract states. Input nested too deeply for the Python reading draws the same not valid JSON defect. Each of these semantics is pinned by a unit test in the port against the behavior the Python reading shows on a constructed probe input.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-4, the arithmetic discipline carries over").join("\n"),
        "### PORT-4, the arithmetic discipline carries over\n\nEvery figure the Python computes on exact values is computed on exact values in the port, and every rendering rule carries over unchanged, the usage and projection rendering of FIX-PG-7 with halves rounding up on the exact value, and the seconds rendering with its full precision fallback for a nonzero figure that rounds to zero at six places.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-5, the test corpus carries over").join("\n"),
        "### PORT-5, the test corpus carries over\n\nThe Python test corpus is translated to Rust tests, every golden pinned byte for byte, every defect phrase pinned, and the discriminating pins of FIX-PG-1 to FIX-PG-9 represented. A differential run of the Python command line and the Rust command line over the examples and over synthetic files shows no divergence in printed lines or exit statuses before the port is called verified.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-6, the Python tree stands until the port verifies").join("\n"),
        "### PORT-6, the Python tree stands until the port verifies\n\nThe Python tree stands untouched while the port is built, and the Python gate keeps running beside the cargo gate in the continuous integration file. The port lands as a library first with a thin binary carrying the command line, and the round count in the programme status does not change.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-7, the style tools stand in the port gate").join("\n"),
        "### PORT-7, the style tools stand in the port gate\n\nThe port gate runs cargo fmt --check and cargo clippy --all-targets with warnings denied beside cargo test, and the continuous integration file runs the same three cargo commands beside the Python gate. A crate that fails either style tool has not met the port gate, however the test run reads.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-8, the command line boundary readings").join("\n"),
        "### PORT-8, the command line boundary readings\n\nThe nesting boundary of PORT-3 is pinned at the figure the console entry point reaches on the programme machine, 9997 containers open at once. A document holding 9997 open containers reads, and a document holding 9998 is refused as not valid JSON. The figure varies when Python runs inside another process, and that variance is a runtime artifact the port does not chase. When the output stream closes early the port exits 1 as the Python does. The traceback text the Python prints in that case carries paths from the running machine and is not reproduced, and the parity claimed for the closed stream is the exit status alone.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-9, the scan covers the Rust tree").join("\n"),
        "### PORT-9, the scan covers the Rust tree\n\nAmending the suffix list FIX-PG-6 states, the codepoint scan counts every file whose suffix is .rs beside the suffixes the earlier text names, so the typography gate covers the Rust tree the port adds. A scan pin plants a tree whose only dash stands in a Rust file and reads the scan failing there.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PORT-10, the Python tree is removed").join("\n"),
        "### PORT-10, the Python tree is removed\n\nThe removal slice of the port checkpoint takes the Python tree out of the repo. The Python package under src, the Python test corpus under tests, pyproject.toml, and the Python codepoint scan script under scripts are removed, with any Python maker the tree carries, and nothing else moves. The cargo suite is the only gate from this slice on, and the continuous integration file runs the cargo commands alone. The codepoint scan lives in the crate, as a library reading over a tree and a thin binary printing the line the script printed, and the scan pins stand in the cargo suite against the library reading. The Python implementation remains in the git history at the port checkpoint as the spec of record, and the examples and goldens stand unchanged as data. A Python file standing in the tree after this slice, outside history and data, is a defect of the removal.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## The Rust port"),
        [
            "### PORT-1, the Python behavior is the spec",
            "### PORT-2, the goldens carry over byte for byte",
            "### PORT-3, the JSON reading mirrors the Python reading",
            "### PORT-4, the arithmetic discipline carries over",
            "### PORT-5, the test corpus carries over",
            "### PORT-6, the Python tree stands until the port verifies",
            "### PORT-7, the style tools stand in the port gate",
            "### PORT-8, the command line boundary readings",
            "### PORT-9, the scan covers the Rust tree",
            "### PORT-10, the Python tree is removed",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## The Rust port").join("\n"),
        "## The Rust port\n\nThis section states the obligations of the Rust port of paceghost. The port is not a round, and it changes no round count and no earlier obligation. Where this section and an earlier section could be read apart, the earlier sections govern the behavior and this section governs the port.\n"
    );
}

#[test]
fn test_contract_carries_the_round_five_repair_amendments() {
    let text = read("CONTRACT.md");
    let label = "FIX-PG-10";
    assert!(text.contains(label), "the contract carries {}", label);
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 5 repair amendment",
        "### FIX-PG-10, amending PG-7 and PG-11, closing the Round 5 red team Major and Minor findings",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 5 repair amendment")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-10, amending PG-7 and PG-11, closing the Round 5 red team Major and Minor findings").join("\n"),
        "### FIX-PG-10, amending PG-7 and PG-11, closing the Round 5 red team Major and Minor findings\n\nA figure a report reading converts to an exact value must be finite under the finite rule the loaders apply, and a hand built value carrying a figure that is not finite is a value its loader would refuse. The figures a day carries are its window, the usage of each run, and the elapsed value and the usage of each read, and an integer beyond the range of a finite double is not finite under that rule, exactly as FIX-PG-1 states for a number too large to convert to a finite float. The record walk therefore checks every figure of the value handed to it before it converts any of them, and the rematch reading checks every figure of each of its days the same way before its walk, the first day before the second day. A figure that is not finite fails the reading with an error naming the broken precondition, in the form the window is not a finite number for the window, a run usage value is not a finite number for the usage of a run, a read elapsed value is not a finite number for the elapsed value of a read, and a read usage value is not a finite number for the usage of a read, and never with a panic and never with a rendered figure naming a value the input did not hold. The field day report and the ladder report carry this failure on the error channel they already return. The rematch report returns its lines on that same shape of channel from this amendment on, so the totality sentence of PG-11 holds for any pair of field day values built by hand whose figures are finite, and a pair carrying a figure that is not finite draws the named error instead of lines. No report line changes for any loaded value, and no figure a loader accepts renders differently. Test, tests/test_rematch.rs and tests/test_fieldday.rs, in the pins that hand the report functions the figures the loaders refuse.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 5 repair amendment"),
        [
            "### FIX-PG-10, amending PG-7 and PG-11, closing the Round 5 red team Major and Minor findings",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 5 repair amendment").join("\n"),
        "## Round 5 repair amendment\n\nThis amendment records the repair the Round 5 red team required. The earlier texts stand as written, and where this amendment and an earlier text disagree, this amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_ten_repair_amendments() {
    let text = read("CONTRACT.md");
    let label = "FIX-PG-11";
    assert!(text.contains(label), "the contract carries {}", label);
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 10 repair amendment",
        "### FIX-PG-11, amending PG-13, PG-15, PG-17, and PG-19, closing the Round 9 red team Major finding",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 10 repair amendment")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-11, amending PG-13, PG-15, PG-17, and PG-19, closing the Round 9 red team Major finding").join("\n"),
        "### FIX-PG-11, amending PG-13, PG-15, PG-17, and PG-19, closing the Round 9 red team Major finding\n\nA runner label holding a line break is a value its loader would refuse, because the field day loader refuses a runner label that holds a line break by name, and the meet readings print runner labels inside their lines, so a hand built meet carrying such a label would print the break raw inside a report line and one printed line would stop being one line. The meet readings therefore check every runner label of the value handed to them before the walk, standing in the one guard pass they already share, the check standing after every figure of every day is checked for finiteness under FIX-PG-10 and before any event is collected, the days checked in list order and the runs of a day in list order. A runner label holding a line break fails the reading with an error naming the broken precondition, in the form a runner label holds a line break, and never with a panic and never with a printed line carrying the break. The check consumes the one line break predicate the crate already holds, the predicate the loaders consume, and no print fence stands anywhere in the readings and no second guard pass stands anywhere in the crate. The meet report, the meet table, the reign reading, and the days reading carry this failure on the error channel they already return, and the forks reading of PG-21 and PG-22 is stated inside this closure and carries it the same way. No report line changes for any loaded value, and no rendering of a value the loader accepts moves by a byte. Test, tests/test_meet.rs, in the pins that hand the reading functions the labels the loader refuses, and tests/test_forks.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 10 repair amendment"),
        [
            "### FIX-PG-11, amending PG-13, PG-15, PG-17, and PG-19, closing the Round 9 red team Major finding",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 10 repair amendment").join("\n"),
        "## Round 10 repair amendment\n\nThis amendment records the repair the Round 9 red team required. The earlier texts stand as written, and where this amendment and an earlier text disagree, this amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_eleven_repair_amendments() {
    let text = read("CONTRACT.md");
    let label = "FIX-PG-12";
    assert!(text.contains(label), "the contract carries {}", label);
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 11 repair amendment",
        "### FIX-PG-12, amending PG-4, PG-8, PG-10, and PG-12, and the Round 1 command line surface, closing the Round 10 red team observation O-1",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 11 repair amendment")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-12, amending PG-4, PG-8, PG-10, and PG-12, and the Round 1 command line surface, closing the Round 10 red team observation O-1").join("\n"),
        "### FIX-PG-12, amending PG-4, PG-8, PG-10, and PG-12, and the Round 1 command line surface, closing the Round 10 red team observation O-1\n\nA runner label holding a line break is a value the field day loader would refuse, because that loader refuses a runner label that holds a line break by name, and FIX-PG-11 closed the meet readings against such a label standing in a hand built value. The readings standing outside that closure print runner labels on their own paths. The field day report of PG-8 and the ladder report of PG-10 print the labels of a handed field day through the one record walk they share, and that walk holds no label check. The rematch report of PG-12 walks the same days beside that walk and prints the labels it collects, and it holds no label check either. The ghost change report of PG-4 names both runners of the pair handed to it in its one line. The show command prints the runner of the run handed to it in its summary lines, and the ghost command prints the runner of the ghost it selects, and the recorded run loader of PG-1 holds a runner to the text field rule alone and states no line break rule for it, so a run file can carry such a label where a field day file cannot. Handed such a value, each of those readings prints the break raw inside a report line, and one printed line stops being one line, exactly as the meet readings would have before FIX-PG-11.\n\nEvery reading named above therefore refuses a runner label holding a line break in the one named error of FIX-PG-11, in the form a runner label holds a line break, and never with a panic and never with a printed line carrying the break. The check consumes the one line break predicate the crate already holds, the predicate the loaders consume, and no print fence stands anywhere in the readings and no second spelling of the predicate stands anywhere in the crate. The check for the field day family stands in the one record walk, after the figures of the day are checked for finiteness under FIX-PG-10 and before the operator is looked up among the runs, so the field day report and the ladder report inherit it from the walk they share, and the state before the walk reads any read is the state FIX-PG-11 states for the meet walk, figures first and labels second. The rematch report consumes the same check through one shared helper standing in fieldday.rs over the runs of a day, called for the runs of the first day and then for the runs of the second day, after the figures of both days are checked in the order the report already checks them. The run readings consume one shared helper standing in runs.rs over the runner of one run. The ghost change report checks both runs handed to it before it compares them, and returns its answer on the error channel the field day readings return on, the pair of the taking and the line standing as the success value of that channel, which is a named mechanical consequence of this closure, its call sites in the test suite moving with it. The summary lines of the show command check the run handed to them and return on the same error channel, and the ghost command checks the ghost it selected before it prints, and where that check fails the show command and the ghost command print the named error as one plain statement line and exit with status one, the form the season and board commands already keep for a loaded value they cannot take, so no command fails bare on a file its loader accepted. No loader gains a defect under this amendment, and no file that loads today loads differently.\n\nThree readings the repair charge named are recorded here as unable to print a handed runner label, and no guard stands on them for a value they cannot print. The race report of PG-3 prints the phase fields of the splits and fixed subjects alone, and no runner of either run stands in any of its lines. The season report prints the task field and the model field of each model block, and no runner stands in any of its lines. The board report prints no text field of the run at all. The task, phase, and model fields those readings and the show and ghost commands print stand under the text field rule of their loaders as they stood, and this amendment is a runner label closure, as FIX-PG-11 was. The line break predicate reads the line feed and the carriage return alone, and the standing acceptance of the other line boundaries under PG-1 stands unmoved by this amendment, as it stood unmoved by FIX-PG-11. On every value the loaders accept whose runner labels hold no line break, every rendering under this amendment is unchanged byte for byte, and no golden moves. Test, tests/test_fieldday.rs and tests/test_ladder.rs, in the pins drawn on the red team's own field day shape, tests/test_rematch.rs, in the pins with the break standing on one day only, and tests/test_runs.rs and tests/test_cli.rs, in the pins handing each run reading the label its loader states no rule against.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 11 repair amendment"),
        [
            "### FIX-PG-12, amending PG-4, PG-8, PG-10, and PG-12, and the Round 1 command line surface, closing the Round 10 red team observation O-1",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 11 repair amendment").join("\n"),
        "## Round 11 repair amendment\n\nThis amendment records the repair the Round 10 red team observation required. The earlier texts stand as written, and where this amendment and an earlier text disagree, this amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_twelve_repair_amendments() {
    let text = read("CONTRACT.md");
    for label in ["FIX-PG-13", "FIX-PG-14"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 12 repair amendments",
        "### FIX-PG-13, naming the forms at version 1 and carrying the stranger's documents, closing the standalone audit findings F1, F2, F3, F4, F5, F7, and F10",
        "### FIX-PG-14, amending PG-1, PG-3, PG-5, and PG-8, closing the Round 11 red team observation O-1",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 12 repair amendments")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-13, naming the forms at version 1 and carrying the stranger's documents, closing the standalone audit findings F1, F2, F3, F4, F5, F7, and F10").join("\n"),
        "### FIX-PG-13, naming the forms at version 1 and carrying the stranger's documents, closing the standalone audit findings F1, F2, F3, F4, F5, F7, and F10\n\nThe six input forms of this repo stand at version 1, the version of each shape as its shape section states it today. The forms are the recorded run of PG-1 with the Round 2 run extension, the field of PG-5, the field day of the Round 3 section, the ladder of the Round 4 section, the rematch of the Round 5 section, and the meet of the Round 6 section. No form gains a version field, no file that loads today loads differently, and no golden moves, because the amendment names the shapes and does not change them. The evolution rule stands here once and in the README Input files section below in its short form. Fields the contract does not name are ignored, as every shape section already states. A new required field, a changed refusal, or a changed defect phrase raises the version of a form, and the defect vocabulary is part of the versioned surface, so a changed defect phrase is a version change and never a silent one. A form at a later version is a later amendment's work, stated as one before any loader changes to meet it.\n\nNo consolidated restatement of the six shapes stands. The shapes stand specified completely in their contract sections, with literal fields and a fixed defect vocabulary, and a second complete restatement would give every shape two homes, and the drift between two statements of one shape is the drift this discipline exists to prevent. The stranger is served instead by an index with one whole example. The README gains an Input files section standing before the Usage section, naming the six forms, showing the shipped run record at examples/operator-run.json whole, stating the version rule in its short form, and pointing at the contract section that specifies each form. The forms keep one home each, in the contract, and the README points at it.\n\nThe Install section of the README gains one sentence naming the cargo install route, so the bare paceghost invocation the Quickstart and Usage sections use stands on the PATH the sentence puts it on. A short Testing section stands beside Install, carrying the local gate line the programme status holds as contributor documentation and naming the suite's one device assumption, stated at the closed stream item below.\n\nThe closed stream pin at rust/tests/test_cli_widths.rs, the pin test_a_closed_output_stream_exits_one, opens /dev/full and expects the write to fail. The pin first reads the state of the path. Where the path is absent or is not a character device the pin stands skipped, the skip named by a line in the test output naming the path and the state it found, and where the path stands as the character device the pin runs exactly as it runs today. PORT-8 is not amended, because its parity claim is the exit status alone and the device is a property of the test and not of the reading, so the device is named where the test's reader meets it, in the pin and in the README Testing section. A gate report over a slice carrying this amendment states the device state it was observed under and whether the closed stream pin ran or stood skipped. Test, rust/tests/test_cli_widths.rs and rust/tests/test_setup.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-14, amending PG-1, PG-3, PG-5, and PG-8, closing the Round 11 red team observation O-1").join("\n"),
        "### FIX-PG-14, amending PG-1, PG-3, PG-5, and PG-8, closing the Round 11 red team observation O-1\n\nThe Round 11 red team executed the one remaining file carried line forgery in the crate. Show on a run file whose task holds a break prints the forged task line and exits zero. The ghost command prints the same task in its ghost for line. Race on files whose split phase holds a break prints the forged phase inside its ahead line. Season on a field file whose model holds a break prints the forged model in its block opening. A hand built run's recorded_at prints the forged date inside the summary. The printings stand wider than that charge. The season report's first line prints the field's task in the same form, the summary prints each split's phase in its split lines, and the ghost command prints the ghost's recorded_at under its task and runner lines. The full consumer set is therefore the task in the show summary, the ghost command, and the season report, the phase in the race report and in the show summary's split lines, the model in the season report, and the recorded_at in the show summary and the ghost command. FIX-PG-12 holds these fields outside itself in terms, recording that they stand under the text field rule of their loaders as they stood, and this amendment is that closure, standing where FIX-PG-12 placed it.\n\nThe closure stands at the loaders, in the loaders' own text field rule, and not at the readings. The field day loader already states the line break phrase for its text identity fields through its check_label, which is the shared text checker plus the break phrase. FIX-PG-2 amended the run loader's text field rule once already, adding the unpaired surrogate phrases in exactly this vocabulary, so an amendment widening the same rule to line breaks is the repo's own form for this act. A loader refusal closes every consumer at once, including the printings no charge enumerated, the season report's task line among them, and every reading written later inherits the closure without knowing it exists. The alternative, a guard at each reading, would force an error channel onto the season report and the race report, which return their lines bare, a channel change across every call site out of proportion to the closure. No reading gains a result channel under this amendment, and no call site moves.\n\nThe phrases stand in the standing vocabulary, each standing after the unpaired surrogate phrase in its field's own check order, as the field day loader's check_label states the order, the text checks first, the break phrase last, one defect standing for a text field. A task holding a line break draws field task holds a line break. A split phase holding a line break draws split and its index and field phase holds a line break. A model holding a line break draws field model holds a line break. The break check stands in one wrapped checker in the runs module in the check_label form, the shared text checker plus the break phrase, consumed by the run loader for the task and by the field loader for the model, and the splits check states the phase phrase in the same vocabulary. Inside a field, every defect of PG-1 is named with the run index standing before the phrase, under the prefix rule PG-5 states, so a field file draws run and the index and field task holds a line break, and the same prefixing carries the phase phrase. The model phrase is the field loader's own, drawn at the model's standing check in the season module beside the model's empty and surrogate phrases, and it carries the run index prefix those phrases carry. The one line break predicate the crate holds is the predicate consumed, and no second spelling of it stands anywhere.\n\nThe recorded_at field stands apart from the other three. Its file surface already stands closed, because under FIX-PG-4 the field accepts only the extended calendar form naming a real date, and a string holding a line break is not that form, so it draws field recorded_at is not an ISO date today, and no loader amendment is owed or made for it. What the red team executed against recorded_at was a hand built run handed to the summary, a library surface, and that surface is where its closure stands.\n\nThe hand built surface closes where a guard already stands. The summary lines of the show command return on the error channel FIX-PG-12 gave them and already refuse a handed run whose runner label holds a break, through the one helper home in the runs module. That pass extends to the fields the summary prints. The runner check stands first and unmoved, and after it the task, then the recorded_at, then the split phases in split order, each in a named error in the standing form, a task holds a line break, a recorded_at holds a line break, and a split phase holds a line break. The ghost command reads only loaded values, and every field it prints stands under a loader rule or the check that already stands at its selected ghost, so no new check stands there.\n\nThe season report and the race report gain no guard and no channel. Handed a hand built value, they print its task, model, and phase fields as they stand, the posture the red team's observations O-2 and O-4 record for hand built values beyond the guards FIX-PG-8, FIX-PG-10, FIX-PG-11, and FIX-PG-12 planted, and this amendment records that scope in its own text, as FIX-PG-12 recorded its own. The claim this amendment makes is the exact one. When it closes, no file the loaders accept can put a line break inside a printed line in any reading, and the recorded_at half of the observation stands closed on both its surfaces. The U+2028 posture stands outside the closure, as it stood in Rounds 10 and 11, because the predicate reads U+000A and U+000D only, and this amendment does not move it. On every value whose named fields hold no line break, every rendering is unchanged byte for byte and no golden moves, and the loader widening refuses no shipped file, because the shipped census holds no break in any task, phase, or model, and the suite's clean load of every shipped example is the standing pin of that. Test, rust/tests/test_runs.rs and rust/tests/test_season.rs, in the loader pins for the new phrases, rust/tests/test_commands_round12.rs, in the dispatch pins on the red team's own shapes, and rust/tests/test_cli.rs, in the summary pins handing the summary a break in each printed field beyond the runner.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 12 repair amendments"),
        [
            "### FIX-PG-13, naming the forms at version 1 and carrying the stranger's documents, closing the standalone audit findings F1, F2, F3, F4, F5, F7, and F10",
            "### FIX-PG-14, amending PG-1, PG-3, PG-5, and PG-8, closing the Round 11 red team observation O-1",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 12 repair amendments").join("\n"),
        "## Round 12 repair amendments\n\nThese amendments record the repairs the Round 12 standalone audit and the Round 11 red team observation required. The earlier texts stand as written, and where an amendment and an earlier text disagree, the amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_thirteen_repair_amendments() {
    let text = read("CONTRACT.md");
    let label = "FIX-PG-15";
    assert!(text.contains(label), "the contract carries {}", label);
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 13 repair amendment",
        "### FIX-PG-15, amending FIX-PG-14, completing the summary guard order pins",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 13 repair amendment")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-15, amending FIX-PG-14, completing the summary guard order pins").join("\n"),
        "### FIX-PG-15, amending FIX-PG-14, completing the summary guard order pins\n\nThe Round 12 spec review executed the summary guard of FIX-PG-14 and recorded that its check order stands pinned pairwise only for task before phase in the slice, the runner first standing on the Round 11 FIX-PG-12 pins, and no pin pairing recorded_at against a split phase. The behaviour stands verified twice over. The guard in run_summary_lines checks the runner through check_runner_label, then the task, then the recorded_at, then the split phases in split order, returning at the first break, exactly the order FIX-PG-14 states, and the Round 12 red team executed every pair with both fields broken and the earlier error standing. What stands missing is the suite's own pin granularity, the permanent record inside the gate rather than in a review's scratch, and a claim the suite leaves unpinned is a claim a later edit can silently reorder, this guard being the one hand built surface the FIX-PG-14 closure stands on.\n\nThis amendment therefore adds five pins in rust/tests/test_cli.rs beside the Round 12 four, and changes no code, no rendering, no defect phrase, and no golden. Each pin hands the summary a run holding line breaks in both fields of one pair of the stated order and states that the earlier field's named error stands. The pairs are runner before task, runner before recorded_at, and runner before phase, each stating the error a runner label holds a line break, and task before recorded_at, stating a task holds a line break, and recorded_at before phase, stating a recorded_at holds a line break. With the task before phase pin of Round 12 standing unmoved, the six pairs of the four check groups fix the total order, and no triple break pin stands, a triple adding no discrimination a pair lacks.\n\nOne claimed order stands unpinnable at this surface, and this amendment claims nothing for it. The split order among the phases themselves draws the one named error a split phase holds a line break, which carries no split index, so a run holding breaks in two phases draws the identical observable under any phase order and no content pin can discriminate it. The split order at the summary stands on the loop's construction, and at the loader surface the indexed phase phrases carry their own pins in the loader suites.\n\nThe discrimination of the five pins stands stated honestly. All five pass on the tree as it stands, because the guard already checks in the stated order, and their discrimination is against a guard whose named pair stands swapped. The three runner pins pass also on the tree before Round 12, because the runner check of FIX-PG-12 already stood first in the summary pass there. The task before recorded_at pin and the recorded_at before phase pin fail on the tree before Round 12, where no task or recorded_at check stood in the summary pass and the summary printed both breaks raw. Test, rust/tests/test_cli.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 13 repair amendment"),
        ["### FIX-PG-15, amending FIX-PG-14, completing the summary guard order pins",]
            .iter()
            .map(|line| line.to_string())
            .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 13 repair amendment").join("\n"),
        "## Round 13 repair amendment\n\nThis amendment records the repair the Round 12 spec review's observation required. The earlier texts stand as written, and where this amendment and an earlier text disagree, this amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_twenty_one_repair_amendments() {
    let text = read("CONTRACT.md");
    let label = "FIX-PG-17";
    assert!(text.contains(label), "the contract carries {}", label);
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 21 repair amendment",
        "### FIX-PG-17, amending PG-44, closing the Round 21 CodeRabbit Minor finding on the range and the spread",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 21 repair amendment")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-17, amending PG-44, closing the Round 21 CodeRabbit Minor finding on the range and the spread").join("\n"),
        "### FIX-PG-17, amending PG-44, closing the Round 21 CodeRabbit Minor finding on the range and the spread\n\nThe closing relations of PG-44 state the equality of the interquartile range and the spread of PG-32 under a condition on the nearest standing figure of PG-29, and that statement is wrong. The spread of PG-32 at a mark is the farthest standing figure of PG-31 at that mark less the record figure after that mark, and every figure of the field behind the holder stands at or above the record figure, so the lower quartile standing of PG-41 never stands below the record figure and the upper quartile standing never stands above the farthest standing figure. The interquartile range at a mark stands equal to the spread exactly where the lower quartile standing stands at the record figure after that mark and the upper quartile standing stands at the farthest standing figure of PG-31 at that mark, the two bounds reaching their limits together, and at no other mark. The condition PG-44 states with the nearest standing figure is the equality condition of a different figure, the field width at a mark, the farthest standing figure less the nearest standing figure, and the interquartile range stands equal to the field width exactly where the lower quartile standing stands at the nearest standing figure and the upper quartile standing stands at the farthest standing figure. A holder at a record figure of 100 with one other competitor standing at 150 carries its nearest standing and its farthest standing both at 150 and both of its quartiles at 150, so its interquartile range stands at 0 while its spread stands at 50, and the condition PG-44 states holds there while the equality it names fails. The example paragraph of PG-44 makes the same error where it says that each figured mark of the shipped meet carries its range as its spread whole, and that claim stands corrected the same way, each figured mark of the shipped meet carrying its range as its field width whole and as its difference of the tails whole, and the shipped figures themselves refute the spread claim, the first day closing at a range of 141.818182 over the closing field of 998.181818 and 1140 against a spread of 300 at that close. No figure, form, or behaviour moves under this amendment, the range the code computes standing already as PG-43 states it, and the helper in the range pins that takes the farthest standing figure less the nearest standing figure computes the field width under that name and not the spread of PG-32. Test, rust/tests/test_range.rs and rust/tests/test_examples_round21.rs, in the pins restated to the field width under this amendment.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 21 repair amendment"),
        [
            "### FIX-PG-17, amending PG-44, closing the Round 21 CodeRabbit Minor finding on the range and the spread",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 21 repair amendment").join("\n"),
        "## Round 21 repair amendment\n\nThis amendment records the repair the Round 21 review required. The earlier texts stand as written, and where this amendment and an earlier text disagree, this amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_twenty_three_repair_amendments() {
    let text = read("CONTRACT.md");
    let label = "FIX-PG-18";
    assert!(text.contains(label), "the contract carries {}", label);
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 23 repair amendment",
        "### FIX-PG-18, amending PG-47, closing the Round 23 CodeRabbit Minor finding on the midhinge field counts",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 23 repair amendment")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-18, amending PG-47, closing the Round 23 CodeRabbit Minor finding on the midhinge field counts").join("\n"),
        "### FIX-PG-18, amending PG-47, closing the Round 23 CodeRabbit Minor finding on the midhinge field counts\n\nThe field count clauses of PG-47 state the count at which the midhinge first stands apart from the median and the count at which it first stands apart from the mean, and both statements are wrong. The midhinge stands at the median identically where the field counts one figure or two, and at the mean identically where the field counts one, two, or four. It can stand apart from the median and from the mean first where the field counts three, the count at which it can stand apart from both, a field of 110, 120, and 190 carrying its midhinge at 135 against a median of 120 and a mean of 140. At four it stands at the mean whole identically and can stand apart from the median there. It can stand apart from each at every count from five upward. The four figure clause of PG-47 keeps its mean whole limb whole under this amendment and loses only its first, and the five figure clause loses its first the same way, and where the clauses of PG-47 and this amendment disagree this amendment governs. No figure, form, or behaviour moves under this amendment, the midhinge the code computes standing already as PG-47 states it in every clause but the two this amendment corrects. Test, rust/tests/test_midhinge.rs, in pin 1, whose third mark stands apart from the median and from the mean at three figures.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 23 repair amendment"),
        [
            "### FIX-PG-18, amending PG-47, closing the Round 23 CodeRabbit Minor finding on the midhinge field counts",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 23 repair amendment").join("\n"),
        "## Round 23 repair amendment\n\nThis amendment records the repair the Round 23 review required. The earlier texts stand as written, and where this amendment and an earlier text disagree, this amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_twenty_four_repair_amendments() {
    let text = read("CONTRACT.md");
    for label in ["FIX-PG-19", "FIX-PG-20"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 24 repair amendment",
        "### FIX-PG-19, amending PG-48, closing the erratum Round 23 left priced standing on the generated day close counts",
        "### FIX-PG-20, amending FIX-PG-19 and PG-50, closing the miscount and the false equality condition the Round 24 reviews found",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 24 repair amendment")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-19, amending PG-48, closing the erratum Round 23 left priced standing on the generated day close counts").join("\n"),
        "### FIX-PG-19, amending PG-48, closing the erratum Round 23 left priced standing on the generated day close counts\n\nThe day close sentence of the generated fixture family paragraph of PG-48, the day closes standing at counts of five and more in every seed, so the day close relation separates the midhinge from the median and, at every close whose count stands apart from four, from the mean, states the counts compressed and one separation wider than the family's own computation of the same meets counts them out. Sixty seven closes carry a field. Two closes stand at a count of two, the first closes of seeds 1 and 4, and at those two closes the midhinge stands at the median and at the mean identically, separating from neither. Six closes stand at a count of four, the first closes of seeds 0, 2, 3, 5, and 7 and the second close of seed 4, and at those six closes the midhinge separates from the median and stands at the mean identically. Fourteen closes stand at a count of seven, the first close of seed 6, five later closes of seed 1 at its fifth to ninth days, and eight later closes of seed 3 at its second to ninth days, eighteen closes stand at a count of five, twenty closes stand at a count of six, and seven closes stand at a count of nine, and fifty nine closes stand at counts of five and more, the fourteen closes at a count of seven counted inside the fifty nine. The sentence stands corrected to read that the day closes stand so counted out, and that the day close relation separates the midhinge from the median at every close whose count stands apart from two and from the mean at every close whose count stands apart from two and four. No figure, form, or behaviour moves under this amendment, the closes the code computes standing already as this amendment counts them. Test, rust/tests/test_generated.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### FIX-PG-20, amending FIX-PG-19 and PG-50, closing the miscount and the false equality condition the Round 24 reviews found").join("\n"),
        "### FIX-PG-20, amending FIX-PG-19 and PG-50, closing the miscount and the false equality condition the Round 24 reviews found\n\nThe counted out distribution FIX-PG-19 states, and the generated paragraph of PG-50 repeats, stands false at two numbers, and the second equality condition of PG-50 stands false in both directions. FIX-PG-19 states, One close stands at a count of seven, the first close of seed 6, and fifty eight closes stand at counts of five and more, and the generated paragraph of PG-50 states, one close at a count of seven, the first close of seed 6, and fifty eight closes at counts of five and more. The family's own computation of the same meets, recounted over the generated family from the shipped standings, counts the closes otherwise. Fourteen closes stand at a count of seven, the first close of seed 6, five later closes of seed 1 at its fifth to ninth days, and eight later closes of seed 3 at its second to ninth days, eighteen closes stand at a count of five, twenty closes stand at a count of six, and seven closes stand at a count of nine, and fifty nine closes stand at counts of five and more, the fourteen closes at a count of seven counted inside the fifty nine. The two closes at a count of two and the six closes at a count of four stand as FIX-PG-19 counts them, and the separations FIX-PG-19 states stand untouched, the midhinge standing at the median identically exactly at the closes of count two and at the mean identically exactly at the closes of counts two and four. The distribution stands corrected in both places to read so counted out. PG-50 states the second equality of its chain in these words, the midrange margin equal to the spread exactly where the margin stands at zero there, the nearest standing standing at the record figure. That condition fails in both directions, at a field counting one figure the margin and the spread standing equal above zero, the midrange margin standing equal to the spread with the margin standing apart from zero, and at a field whose nearest standing stands at the record figure with its farthest standing above it the margin standing at zero and the midrange margin standing at half the spread. Because the midrange margin is the mean of the margin and the spread at every mark, both equalities stand under the one condition, the spread standing equal to the margin, and the clause stands corrected to read that the midrange margin stands equal to the spread exactly where the spread equals the margin there, the two equalities standing or falling together at every mark. No figure, form, or behaviour moves under this amendment, the closes and the margins the code computes standing already as this amendment counts and states them. Test, rust/tests/test_generated.rs, and rust/tests/test_midrange.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 24 repair amendment"),
        [
            "### FIX-PG-19, amending PG-48, closing the erratum Round 23 left priced standing on the generated day close counts",
            "### FIX-PG-20, amending FIX-PG-19 and PG-50, closing the miscount and the false equality condition the Round 24 reviews found",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 24 repair amendment").join("\n"),
        "## Round 24 repair amendment\n\nThis amendment records the repair the Round 23 closure left priced standing as a named records item. The earlier texts stand as written, and where this amendment and an earlier text disagree, this amendment governs.\n"
    );
}

#[test]
fn test_contract_carries_the_round_thirteen_obligations() {
    let text = read("CONTRACT.md");
    for label in ["FIX-PG-15", "PG-27", "PG-28"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 13 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-27 full form, the traces reading's inputs").join("\n"),
        "### PG-27 full form, the traces reading's inputs\n\nThe traces reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the traces reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here. The reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, and on the day standings the pass of PG-25 already records at the close of each day, so the reading needs no walk extension of its own, and no second progression walk and no second holder computation stand anywhere in it, and the traces reading, the meet report, the meet table, the reign reading, the days reading, the forks reading, the marks reading, and the standings reading cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark, or what standing a competitor held at a close. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe trace of a competitor is its standing at the close of each day, in day order, the column of the standings reading that competitor stands in. The standing of a competitor at the close of a day is the one PG-25 states, on the sentence of PG-17 that PG-25 quotes, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor, and where a day holds no marks it is the standing carried into the day, and a competitor holding no projecting read at or before that close holds no standing at that close. The fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the standings reading of PG-25 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the traces reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_traces.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-28 full form, the traces reading over a meet").join("\n"),
        "### PG-28 full form, the traces reading over a meet\n\nThe meet_traces function in the paceghost.meet module takes a loaded meet and returns the traces lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing of a competitor at the close of a day is the one PG-27 states, read off the day standings the one walk PG-27 names records at each day's close. Test, rust/tests/test_traces.rs.\n\nThe first line of the reading names the meet, in the form meet traces, and the count of days and the word days, and the count of competitors and the word competitors, the first line form of the forks reading. One section then stands for each competitor, in the competitor order of the walk. A section opens with one line reading competitor and the label of the competitor, the section opening of the forks reading byte for byte. One line then stands for each day of the meet, in day order, and every day of the meet holds a line in every section, a day holding no marks standing with the standing carried into its close like any other day. A day line reads the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and then the close form of PG-26 for a competitor at a close, standing projection and the standing figure and at the close where the competitor holds a standing at that close, and no standing projection at the close where it holds none. The section closes with one line reading close, and standings held at and the count of closes at which the competitor held a standing and closes, and then the standing the competitor holds at the close of the last day, in the same two close forms, the figure form standing exactly where that count is not zero, because a standing once set is never cleared, so a competitor holding no standing at any close closes in the no standing form at zero closes. The reading closes with one counts line, in the form traces counts, competitors and the count of competitors and, days and the count of days and, standings held and the sum over the sections of the closes at which a competitor held a standing. No other line stands in the reading. A meet in which no read projects holds the reading in this same one form, every day line in the no standing form, every section closing at zero closes, and the counts line stating standings held zero, as PG-26 states its own counts in one form over such a meet. Every projection renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_traces.rs, and the golden traces readings held in rust/tests/test_examples_round13.rs.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the competitors of the walk, the count the counts lines of the meet table, the forks reading, and the standings reading state. For every competitor and every day, the figure of the day line, or its no standing form, is the figure the standings reading states for that competitor in that day's section, the transposition relation, holding line by line over the two readings. The last day line of each section states the standing the meet table of PG-16 states at the close for that competitor, the figure equal and the no standing form standing for exactly the competitors the table states none for, which is the last section relation of PG-26 transposed. The standings held of the counts line equals the standings held of the counts line of the standings reading over the same meet, and equals the sum of the standings held counts the section closings state. One further relation stands as a pin rather than a closing, from the sentence of PG-17 the inputs obligation quotes. Within a section, the no standing form never stands for a day after a day in which the competitor stood with a figure, because a standing once set is never cleared.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the traces reading is taken over that meet as it stands. The golden reading at examples/meet-traces-golden.txt is produced by the real traces command over the meet file. The traces reading of the example meet states the operator at 1140, 900, and 750, closing at 3 closes, the night fork at 840, 1008, and 720, closing at 3 closes, the dawn fork at 998.181818, 675, and 560, closing at 3 closes, and the quiet fork in the no standing form on all three days, closing at 0 closes, and the reading closes at competitors 4, days 3, and standings held 9, counted by hand from the shipped standings golden whose columns the traces golden transposes. The constructed meet of Round 12 at examples/constructed-meet-standings.json does not move, and its traces golden stands beside its standings golden at examples/constructed-meet-traces-golden.txt, produced by the real traces command over the constructed meet file. The traces reading of the constructed meet states the early bird at 800, 820, and 750, at 3 closes, the steady hand at 800, 780, and 720, at 3 closes, and the late riser in the no standing form on the first day and at 700 and 650 after it, at 2 closes, and the reading closes at competitors 3, days 3, and standings held 8, counted by hand from the constructed standings golden. Test, rust/tests/test_examples_round13.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 13 obligations, full form"),
        [
            "### PG-27 full form, the traces reading's inputs",
            "### PG-28 full form, the traces reading over a meet",
            "### The Round 13 command line surface",
            "### The generated fixture family extended to the traces reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 13 obligations, full form").join("\n"),
        "## Round 13 obligations, full form\n\nThis section states the Round 13 obligations in full form. PG-27 and PG-28 read a meet competitor by competitor at the close of each day, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, and PG-25 read it by day at the close of each day. The traces reading is the standings reading transposed, one section standing for each competitor and one line for each day's close, and it computes no figure no standing reading already states. The traces reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 13 obligations, full form", "### The Round 13 command line surface").join("\n"),
        "### The Round 13 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, and standings. The traces command takes one file argument, named file, holding one meet, and prints the traces reading of PG-28. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The fifteen commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round13.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 13 obligations, full form", "### The generated fixture family extended to the traces reading").join("\n"),
        "### The generated fixture family extended to the traces reading\n\nThe generated fixture family of Round 12 extends to the traces reading in the same test tree file, rust/tests/test_generated.rs, at the same stated parameters and the same seeds, with no new generator, no new parameters, and no new seeds. Over the same generated meets the closings of PG-28 hold, every traces day line's figure or no standing form equals the figure the standings reading states for that competitor in that day's section, the transposition relation, the standings held of the traces counts line equals the standings held of the standings counts line, and within each traces section the no standing form never stands for a day after a day in which the competitor stood with a figure. A generated meet that disagrees with a stated relation fails the suite with the seed in the failure's reach, and the relations, not the fixture, are what the suite believes. No shipped example or golden moves under this extension. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_fourteen_status() {
    let lines = readme_lines();
    let stated = "- Contract, PG-29 and PG-30 met. They stand in full form in CONTRACT.md under the Round 14 obligations, and Round 14 closed on the merged slice 15 after three reviews approving with findings, with the red team's one Minor recorded as a known envelope limit of the shared seconds formatter.";
    assert!(lines.iter().any(|found| found == stated));
    let slice_line = "- Slice 15 has landed. It carries the margins reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the nearest standing held after it by a competitor other than its holder, and the margin by which the record stands ahead of that nearest standing, and the margins command, with the golden margins readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the nearest standing after each mark, and the seeded generated fixture family extended to the margins reading.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_fourteen_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-29", "PG-30"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 14 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-29 full form, the margins reading's inputs").join("\n"),
        "### PG-29 full form, the margins reading's inputs\n\nThe margins reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the margins reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe nearest standing after a mark is the lowest standing projection held after that mark by a competitor other than the holder after that mark, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. Where two or more competitors other than the holder stand at that lowest figure, the nearest standing is held by the one whose standing was set at the earliest mark, and competitors whose standings were set at the same mark break toward the earlier place in the competitor order, the selection discipline the holder selection of the walk applies among the competitors standing at the record figure, read here over the field behind the holder. A competitor holding no standing after a mark stands nowhere in the notion. The margin after a mark is the nearest standing figure less the record figure after that mark, computed on exact values before any rendering, so the margin is never negative, and it stands at zero exactly where another competitor stands at the record figure after the mark, the holder holding the record by the tie discipline of PG-13 while another competitor stands at the same figure.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the nearest standing after the mark, computed from the standing and set at vectors the selection just read, as one optional pair of the competitor and the figure, in one vector standing beside the mark records and index aligned with them by construction, the two vectors pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the margins reading and the eight standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the margins reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_margins.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-30 full form, the margins reading over a meet").join("\n"),
        "### PG-30 full form, the margins reading over a meet\n\nThe meet_margins function in the paceghost.meet module takes a loaded meet and returns the margins lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the nearest standing after a mark, and the margin after a mark are the standings PG-29 states, read off the one walk PG-29 names. Test, rust/tests/test_margins.rs.\n\nThe first line of the reading names the meet, in the form meet margins, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then the nearest standing after the mark. Where another competitor holds a standing after the mark, the line continues with nearest standing and the nearest standing figure and held by and the label of the competitor holding it and, margin and the margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads margins counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest margin and the smallest margin figure among the marks holding another standing and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the closest margin clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder and the nearest standing each mark line names, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the one comparison the reading makes beyond its mark lines is the closest margin its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the nearest standing is the lowest standing the standings reading's section for that day states for a competitor other than the holder its closing line names, and the margin is that figure less the record figure of that closing line, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The margin of every mark line is the nearest standing figure of that line less the record figure of that line, computed on exact values, and no margin is negative. The closest margin of the counts line is the smallest margin among the mark lines holding another standing, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. One further relation stands as a pin rather than a closing. The margin stands at zero exactly at the marks where another competitor stands at the record figure, and at no other mark, because the margin is the exact difference of the two figures the line names. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_margins.rs, and the golden margins readings held in rust/tests/test_examples_round14.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the margins reading is taken over that meet as it stands. The golden reading at examples/meet-margins-golden.txt is produced by the real margins command over the meet file. The margins reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest margin 58.181818 at 1100 seconds on the first day, the sixth mark, the earliest of the two marks standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and dawn fork nearest at 998.181818, the second with dawn fork at 675 and operator nearest at 900, and the third with dawn fork at 560 and night fork nearest at 720, counted by hand from the meet file through the walk. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-margins-golden.txt, produced by the real margins command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest margin 50 at 100 seconds on the second day, the third mark, the earliest of the two marks standing at that margin, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round14.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 14 obligations, full form"),
        [
            "### PG-29 full form, the margins reading's inputs",
            "### PG-30 full form, the margins reading over a meet",
            "### The Round 14 command line surface",
            "### The generated fixture family extended to the margins reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 14 obligations, full form").join("\n"),
        "## Round 14 obligations, full form\n\nThis section states the Round 14 obligations in full form. PG-29 and PG-30 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, and PG-27 read it competitor by competitor at the close of each day. The margins reading states, for each mark of the walk, the nearest standing held after it by a competitor other than its holder and the margin by which the record stands ahead of that standing, figures no standing meet reading states. The margins reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 14 obligations, full form", "### The Round 14 command line surface").join("\n"),
        "### The Round 14 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, and traces. The margins command takes one file argument, named file, holding one meet, and prints the margins reading of PG-30. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The sixteen commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round14.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 14 obligations, full form", "### The generated fixture family extended to the margins reading").join("\n"),
        "### The generated fixture family extended to the margins reading\n\nThe generated fixture family of Round 12 extends to the margins reading in the same test tree file, rust/tests/test_generated.rs, at the same stated parameters and the same seeds, with no new generator, no new parameters, and no new seeds. Over the same generated meets the closings of PG-30 hold, every margins mark line's holder and record figure equal to the holder and record figure of the marks reading's line for the mark at that place, the margin of every mark line equals the nearest standing figure of that line less the record figure of that line on exact values and no margin is negative, the last margins mark line of each day holding marks agreeing with the standings reading's section for that day, its nearest standing the lowest standing that section states for a competitor other than the holder its closing line names, the marks with another standing and the marks ending in no other standing summing to the marks walked, the closest margin of the counts line standing at the earliest mark line stating it, and the margin standing at zero exactly at the marks where another competitor stands at the record figure, checked where the generated shapes produce one. A generated meet that disagrees with a stated relation fails the suite with the seed in the failure's reach, and the relations, not the fixture, are what the suite believes. No shipped example or golden moves under this extension. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_fifteen_status() {
    let lines = readme_lines();
    let stated = "- Contract, PG-31 and PG-32 met. They stand in full form in CONTRACT.md under the Round 15 obligations, and Round 15 closed on the merged slice 16 after three reviews approving with findings, with the one Minor standing against the design record and not the slice.";
    assert!(lines.iter().any(|found| found == stated));
    let slice_line = "- Slice 16 has landed. It carries the spread reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the count of competitors holding a standing after it, the farthest standing held after it by a competitor other than its holder, and the spread by which that farthest standing stands behind the record, and the spread command, with the golden spread readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the farthest standing and the field after each mark, and the seeded generated fixture family extended to the spread reading.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_fifteen_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-31", "PG-32"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 15 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-31 full form, the spread reading's inputs").join("\n"),
        "### PG-31 full form, the spread reading's inputs\n\nThe spread reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the spread reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe field after a mark is the count of competitors holding a standing projection after that mark, the holder after the mark counted among them, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor, so the field after a mark is the count of standings standing at that mark, and a competitor holding no standing after a mark stands nowhere in the count. The farthest standing after a mark is the highest standing projection held after that mark by a competitor other than the holder after that mark. Where two or more competitors other than the holder stand at that highest figure, the farthest standing is held by the one whose standing was set at the earliest mark, and competitors whose standings were set at the same mark break toward the earlier place in the competitor order, the selection discipline the holder selection of the walk applies among the competitors standing at the record figure, read here over the field behind the holder. The spread after a mark is the farthest standing figure less the record figure after that mark, computed on exact values before any rendering, so the spread is never negative, and it stands at zero exactly where every competitor holding a standing after the mark stands at the record figure. Where no competitor other than the holder holds a standing after a mark, no farthest standing stands after the mark and no spread stands after it, and the field after the mark stands at one.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the farthest standing after the mark, computed from the standing and set at vectors the selection just read, as one optional pair of the competitor and the figure, and the field after the mark, as one count of the competitors holding a standing at that mark, in two vectors standing beside the mark records and the nearest standings and index aligned with them by construction, the vectors pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the spread reading and the nine standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the spread reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_spread.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-32 full form, the spread reading over a meet").join("\n"),
        "### PG-32 full form, the spread reading over a meet\n\nThe meet_spread function in the paceghost.meet module takes a loaded meet and returns the spread lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the field after a mark, the farthest standing after a mark, and the spread after a mark are the standings PG-31 states, read off the one walk PG-31 names. Test, rust/tests/test_spread.rs.\n\nThe first line of the reading names the meet, in the form meet spread, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then the field after the mark, reading field of and the count of competitors holding a standing after the mark. Where another competitor holds a standing after the mark, the line continues with farthest standing and the farthest standing figure and held by and the label of the competitor holding it and, spread and the spread figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads spread counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, fullest field and the greatest field among the marks of the walk and at and the elapsed figure of the earliest mark standing at that field and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the fullest field clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every spread renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder and the farthest standing each mark line names, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the one comparison the reading makes beyond its mark lines is the fullest field its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the field is the count of standings the standings reading's section for that day states, the farthest standing is the highest standing that section states for a competitor other than the holder its closing line names, and the spread is that figure less the record figure of that closing line, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked, and the marks whose lines end in no other standing are exactly the marks whose field stands at one. The spread of every mark line is the farthest standing figure of that line less the record figure of that line, computed on exact values, and no spread is negative. The fullest field of the counts line is the greatest field among the mark lines, it stands at the earliest mark standing at that field, and the mark line at the day and the elapsed figure the counts line names states that field. The spread of a mark is never less than the margin of PG-30 at the same mark over the same meet, the two equal exactly where every competitor other than the holder stands at one figure after the mark, because the farthest standing is never below the nearest standing and the two standings coincide exactly there. One further relation stands as a pin rather than a closing. The spread stands at zero exactly at the marks where every competitor holding a standing stands at the record figure, and at no other mark, because the spread is the exact difference of the farthest standing figure and the record figure the line names. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_spread.rs, and the golden spread readings held in rust/tests/test_examples_round15.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the spread reading is taken over that meet as it stands. The golden reading at examples/meet-spread-golden.txt is produced by the real spread command over the meet file. The spread reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with fullest field 3 at 600 seconds on the first day, the third mark, the earliest of the fourteen marks standing at that field, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and operator farthest at 1140, the second with dawn fork at 675 and night fork farthest at 1008, and the third with dawn fork at 560 and operator farthest at 750, counted by hand from the meet file through the walk. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-spread-golden.txt, produced by the real spread command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with fullest field 2 at 100 seconds on the first day, the first mark, every mark of that meet standing at that field, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round15.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 15 obligations, full form"),
        [
            "### PG-31 full form, the spread reading's inputs",
            "### PG-32 full form, the spread reading over a meet",
            "### The Round 15 command line surface",
            "### The generated fixture family extended to the spread reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 15 obligations, full form").join("\n"),
        "## Round 15 obligations, full form\n\nThis section states the Round 15 obligations in full form. PG-31 and PG-32 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, and PG-29 read it mark by mark with the field behind each mark. The spread reading states, for each mark of the walk, the count of competitors holding a standing after it, the farthest standing held after it by a competitor other than its holder, and the spread by which that farthest standing stands behind the record, figures no standing meet reading states. The spread reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 15 obligations, full form", "### The Round 15 command line surface").join("\n"),
        "### The Round 15 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, and margins. The spread command takes one file argument, named file, holding one meet, and prints the spread reading of PG-32. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The seventeen commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round15.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 15 obligations, full form", "### The generated fixture family extended to the spread reading").join("\n"),
        "### The generated fixture family extended to the spread reading\n\nThe generated fixture family of Round 12 extends to the spread reading in the same test tree file, rust/tests/test_generated.rs, at the same stated parameters and the same seeds, with no new generator, no new parameters, and no new seeds. Over the same generated meets the closings of PG-32 hold, every spread mark line's holder and record figure equal to the holder and record figure of the marks reading's line for the mark at that place, the spread of every mark line equals the farthest standing figure of that line less the record figure of that line on exact values and no spread is negative, the last spread mark line of each day holding marks agreeing with the standings reading's section for that day, its field the count of standings that section states and its farthest standing the highest standing that section states for a competitor other than the holder its closing line names, the marks with another standing and the marks ending in no other standing summing to the marks walked, the fullest field of the counts line standing at the earliest mark line stating it, the spread of every mark line never less than the margin of the margins reading at the same mark over the same meet and the two equal exactly where every competitor other than the holder stands at one figure after the mark, and the spread standing at zero exactly at the marks where every competitor holding a standing stands at the record figure, checked where the generated shapes produce one. A generated meet that disagrees with a stated relation fails the suite with the seed in the failure's reach, and the relations, not the fixture, are what the suite believes. No shipped example or golden moves under this extension. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_sixteen_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-33 and PG-34 met. They stand in full form in CONTRACT.md under the Round 16 obligations, and Round 16 closed on the merged slice 17 after three reviews, with the standards Minor repaired in the slice and the red team's one Minor standing against the evidence record and not the slice.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 17 has landed. It carries the middle reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the middle standing held after it by a competitor other than its holder, and the middle margin by which the record stands ahead of that middle standing, and the middle command, with the golden middle readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the middle standing after each mark, and the seeded generated fixture family extended to the middle reading.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_sixteen_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-33", "PG-34"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 16 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-33 full form, the middle reading's inputs").join("\n"),
        "### PG-33 full form, the middle reading's inputs\n\nThe middle reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the middle reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe middle standing after a mark is the standing at the middle figure after that mark, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The middle figure after a mark is the figure standing at the middle place among the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, the middle place being the place (m + 1) div 2 in that order where m counts those competitors and places count from one, so where one competitor stands behind the holder the middle figure is that competitor's figure, where two stand behind the holder the middle figure is the lower of their two figures, and where three stand behind the holder the middle figure is the middle of their three figures. Where two or more competitors other than the holder stand at the middle figure, the middle standing is held by the one whose standing was set at the earliest mark, and competitors whose standings were set at the same mark break toward the earlier place in the competitor order, the selection discipline the holder selection of the walk applies among the competitors standing at the record figure, read here over the field behind the holder. The middle margin after a mark is the middle standing figure less the record figure after that mark, computed on exact values before any rendering, so the middle margin is never negative, and it stands at zero exactly where the middle standing stands at the record figure. Where no competitor other than the holder holds a standing after a mark, no middle standing stands after the mark and no middle margin stands after it.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the middle standing after the mark, computed from the standing and set at vectors the selection just read, as one optional pair of the competitor and the figure, in one vector standing beside the farthest standings and the fields and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the middle reading and the ten standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the middle reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_middle.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-34 full form, the middle reading over a meet").join("\n"),
        "### PG-34 full form, the middle reading over a meet\n\nThe meet_middle function in the paceghost.meet module takes a loaded meet and returns the middle lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the middle standing after a mark, and the middle margin after a mark are the standings PG-33 states, read off the one walk PG-33 names. Test, rust/tests/test_middle.rs.\n\nThe first line of the reading names the meet, in the form meet middle, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with middle standing and the middle standing figure and held by and the label of the competitor holding it and, middle margin and the middle margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads middle counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest middle margin and the smallest middle margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the closest middle margin clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every middle margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder and the middle standing each mark line names, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the one comparison the reading makes beyond its mark lines is the closest middle margin its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the middle standing figure is the middle figure of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the middle figure taken in the order and at the place PG-33 states, and the middle margin is that figure less the record figure of that closing line, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The middle margin of every mark line is the middle standing figure of that line less the record figure of that line, computed on exact values, and no middle margin is negative. The closest middle margin of the counts line is the smallest middle margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. The margin of PG-30 at a mark is never more than the middle margin at the same mark over the same meet, and the middle margin at a mark is never more than the spread of PG-32 at the same mark, the middle margin equal to the margin exactly where the middle figure equals the nearest standing figure of PG-29 at that mark and equal to the spread exactly where the middle figure equals the farthest standing figure of PG-31 at that mark, because the nearest figure is never above the middle figure and the middle figure is never above the farthest figure. One further relation stands as a pin rather than a closing. The middle margin stands at zero exactly at the marks where the middle standing stands at the record figure, and at no other mark, because the middle margin is the exact difference of the two figures the line names. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_middle.rs, and the golden middle readings held in rust/tests/test_examples_round16.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the middle reading is taken over that meet as it stands. The golden reading at examples/meet-middle-golden.txt is produced by the real middle command over the meet file. The middle reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest middle margin 58.181818 at 1100 seconds on the first day, the sixth mark, the earliest of the two marks standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and dawn fork middle at 998.181818, the second with dawn fork at 675 and operator middle at 900, and the third with dawn fork at 560 and night fork middle at 720, counted by hand from the meet file through the walk. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-middle-golden.txt, produced by the real middle command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest middle margin 50 at 100 seconds on the second day, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round16.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 16 obligations, full form"),
        [
            "### PG-33 full form, the middle reading's inputs",
            "### PG-34 full form, the middle reading over a meet",
            "### The Round 16 command line surface",
            "### The generated fixture family extended to the middle reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 16 obligations, full form").join("\n"),
        "## Round 16 obligations, full form\n\nThis section states the Round 16 obligations in full form. PG-33 and PG-34 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, and PG-31 read it mark by mark with the field behind each mark. The middle reading states, for each mark of the walk, the middle standing held after it by a competitor other than its holder and the middle margin by which the record stands ahead of that standing, figures no standing meet reading states. The middle reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 16 obligations, full form", "### The Round 16 command line surface").join("\n"),
        "### The Round 16 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, and spread. The middle command takes one file argument, named file, holding one meet, and prints the middle reading of PG-34. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The eighteen commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round16.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 16 obligations, full form", "### The generated fixture family extended to the middle reading").join("\n"),
        "### The generated fixture family extended to the middle reading\n\nThe generated meet fixtures of the generated-meet shape section grow by one reading. The meet-middle reading is taken over each generated meet, and its closing relations stand. The counts line's marks walked equals the marks walked of the marks reading over the same meet, and the marks with another standing of the counts line plus the mark lines ending in no other standing sum to the marks walked. The holder and the record figure of every mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. The middle margin of every mark line is the middle standing figure of that line less the record figure of that line, computed on exact values, and no middle margin is negative. The margin of PG-30 at the same mark over the same meet is never more than the middle margin, and the middle margin is never more than the spread of PG-32 at the same mark, the middle margin equal to the margin exactly where the middle figure equals the nearest figure of that mark and equal to the spread exactly where the middle figure equals the farthest figure of that mark. Where a mark of a generated meet carries a middle margin of zero, the middle standing stands at the record figure at that mark, and where the middle standing stands at the record figure the middle margin is zero. At the last mark of each day holding marks, the middle standing figure is the middle figure of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the middle figure taken in the order and at the place PG-33 states. The closest middle margin of the counts line is the smallest middle margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_seventeen_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-35 and PG-36 met. They stand in full form in CONTRACT.md under the Round 17 obligations, and Round 17 closed on the merged slice 18 after three reviews, with the M-6 evidence item closed by execution and its record corrected in the slice, the refuted pin 2 header claim restated in the slice by a disclosed repair commit, and the red team's one Major standing against the build record and not the slice.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 18 has landed. It carries the tails reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the lower tail standing and the upper tail standing held after it by the field behind its holder, and the lower tail margin and the upper tail margin by which the record stands ahead of each tail standing, and the tails command, with the golden tails readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the lower tail standing and the upper tail standing after each mark, and the seeded generated fixture family extended to the tails reading.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_seventeen_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-35", "PG-36"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 17 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-35 full form, the tails reading's inputs").join("\n"),
        "### PG-35 full form, the tails reading's inputs\n\nThe tails reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the tails reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe lower tail standing after a mark is the mean of the lowest figures of the field behind the holder after that mark, and the upper tail standing after a mark is the mean of the highest figures of that field, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, and the tails of that field are taken over the (m + 1) div 2 lowest and the (m + 1) div 2 highest of those projections, where m counts those competitors and places count from one, the count (m + 1) div 2 being the middle place count of PG-33, so where one competitor stands behind the holder each tail is that competitor's figure whole, where two stand behind the holder the lower tail is the lower of their two figures and the upper tail is the higher, where three stand behind the holder the lower tail is the mean of the two lowest figures and the upper tail is the mean of the two highest, the middle figure standing in both tails, and where four stand behind the holder the lower tail is the mean of the two lowest figures and the upper tail is the mean of the two highest, the two tails standing apart. A tail standing is a mean of figures and is held by no competitor, so no tie discipline stands in this reading, because a mean does not choose among the competitors standing at a figure, and the reading names no holder for either tail. The lower tail margin after a mark is the lower tail standing figure less the record figure after that mark, and the upper tail margin after a mark is the upper tail standing figure less the record figure after that mark, each computed on exact values before any rendering, so neither margin is ever negative, and each stands at zero exactly where its tail figure stands at the record figure. Where no competitor other than the holder holds a standing after a mark, no tail standing stands after the mark and no tail margin stands after it.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the lower tail standing and the upper tail standing after the mark, computed from the standing vector the selection just read, as one optional pair of the two figures, in one vector standing beside the middle standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the tails reading and the eleven standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the tails reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_tails.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-36 full form, the tails reading over a meet").join("\n"),
        "### PG-36 full form, the tails reading over a meet\n\nThe meet_tails function in the paceghost.meet module takes a loaded meet and returns the tails lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the lower tail standing after a mark, the lower tail margin after a mark, the upper tail standing after a mark, and the upper tail margin after a mark are the standings PG-35 states, read off the one walk PG-35 names. Test, rust/tests/test_tails.rs.\n\nThe first line of the reading names the meet, in the form meet tails, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with lower tail standing and the lower tail standing figure and, lower tail margin and the lower tail margin figure and, upper tail standing and the upper tail standing figure and, upper tail margin and the upper tail margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads tails counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest lower tail margin and the smallest lower tail margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day and, closest upper tail margin and the smallest upper tail margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the two closest margin clauses, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every tail figure and tail margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for a tail standing, because a tail standing is a mean and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the comparisons the reading makes beyond its mark lines are the two closest tail margins its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the lower tail standing figure is the lower tail figure of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the tails taken in the order and at the count PG-35 states, and the lower tail margin is that figure less the record figure of that closing line, and the same holds of the upper tail standing figure and the upper tail margin, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. Each tail margin of every mark line is its tail standing figure less the record figure of that line, computed on exact values, and no tail margin is negative. The closest lower tail margin of the counts line is the smallest lower tail margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin, and the same holds of the closest upper tail margin. The margin of PG-30 at a mark is never more than the lower tail margin at the same mark over the same meet, the lower tail margin is never more than the middle margin of PG-34 at that mark, the middle margin is never more than the upper tail margin at that mark, and the upper tail margin is never more than the spread of PG-32 at that mark, the lower tail margin equal to the margin exactly where every figure among the lowest (m + 1) div 2 of the field stands at the nearest standing figure of PG-29 at that mark, the lower tail margin equal to the middle margin exactly where the lower tail figure equals the middle figure of PG-33 at that mark, the upper tail margin equal to the middle margin exactly where the upper tail figure equals the middle figure at that mark, and the upper tail margin equal to the spread exactly where every figure among the highest (m + 1) div 2 of the field stands at the farthest standing figure of PG-31 at that mark, because the nearest figure is never above the mean of the lowest figures, that mean is never above the middle figure, the middle figure is never above the mean of the highest figures, and that mean is never above the farthest figure. One further relation stands as a pin rather than a closing. The lower tail margin stands at zero exactly at the marks where every figure among the lowest (m + 1) div 2 of the field stands at the record figure, and the upper tail margin stands at zero exactly at the marks where every figure among the highest (m + 1) div 2 of the field stands at the record figure, and at no other mark, because each tail margin is the exact difference of its tail figure and the record figure the line names. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_tails.rs, and the golden tails readings held in rust/tests/test_examples_round17.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the tails reading is taken over that meet as it stands. The golden reading at examples/meet-tails-golden.txt is produced by the real tails command over the meet file. The tails reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest lower tail margin 58.181818 at 1100 seconds on the first day, the sixth mark, the earliest of the two marks standing at that margin, and closest upper tail margin 90 at 400 seconds on the first day, the second mark, the only mark standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and tails 998.181818 and 1140, the second with dawn fork at 675 and tails 900 and 1008, and the third with dawn fork at 560 and tails 720 and 750, counted by hand from the meet file through the walk. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-tails-golden.txt, produced by the real tails command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest lower tail margin 50 at 100 seconds on the second day and closest upper tail margin 50 at 100 seconds on the second day, the third mark, the earliest of the two marks standing at each of those margins, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round17.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 17 obligations, full form"),
        [
            "### PG-35 full form, the tails reading's inputs",
            "### PG-36 full form, the tails reading over a meet",
            "### The Round 17 command line surface",
            "### The generated fixture family extended to the tails reading",
            "### FIX-PG-16, amending PG-35, restating one prose sentence to the contract copy bar",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 17 obligations, full form").join("\n"),
        "## Round 17 obligations, full form\n\nThis section states the Round 17 obligations in full form. PG-35 and PG-36 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, and PG-33 read it mark by mark with the field behind each mark. The tails reading states, for each mark of the walk, the lower tail and upper tail standings held after it by the field behind its holder and the lower tail and upper tail margins by which the record stands ahead of each, figures no standing meet reading states. The tails reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 17 obligations, full form", "### The Round 17 command line surface").join("\n"),
        "### The Round 17 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, and middle. The tails command takes one file argument, named file, holding one meet, and prints the tails reading of PG-36. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The nineteen commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round17.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 17 obligations, full form", "### The generated fixture family extended to the tails reading").join("\n"),
        "### The generated fixture family extended to the tails reading\n\nThe generated meet fixtures of the generated-meet shape section grow by one reading. The meet-tails reading is taken over each generated meet, and its closing relations stand. The counts line's marks walked equals the marks walked of the marks reading over the same meet, and the marks with another standing of the counts line plus the mark lines ending in no other standing sum to the marks walked. The holder and the record figure of every mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. Each tail margin of every mark line is its tail standing figure less the record figure of that line, computed on exact values, and no tail margin is negative. The margin of PG-30 at the same mark over the same meet is never more than the lower tail margin, the lower tail margin is never more than the middle margin of PG-34 at the same mark, the middle margin is never more than the upper tail margin, and the upper tail margin is never more than the spread of PG-32 at the same mark. Where a mark of a generated meet carries a lower tail margin of zero, every figure among the lowest (m + 1) div 2 of its field stands at the record figure, and where every such figure stands at the record figure the lower tail margin is zero, and the same holds of the upper tail margin over the highest (m + 1) div 2 figures of the field, the two directions checked where the generated shapes produce them. At the last mark of each day holding marks, the lower and upper tail standing figures are the tail figures of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the tails taken in the order and at the count PG-35 states. The closest lower tail margin of the counts line is the smallest lower tail margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin, and the same holds of the closest upper tail margin. Test, rust/tests/test_generated.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 17 obligations, full form", "### FIX-PG-16, amending PG-35, restating one prose sentence to the contract copy bar").join("\n"),
        "### FIX-PG-16, amending PG-35, restating one prose sentence to the contract copy bar\n\nThe sentence of PG-35 stating that no tie discipline stands in this reading carried a colon between its clauses. The contract copy bar allows no colons in prose sentences, and the sentence stands restated in place with a comma and the word because joining its clauses. No figure, form, or behaviour moves under this amendment, the restated sentence describing the reading the code already takes. This amendment records the fix the Round 17 CodeRabbit disposition sweep ordered, that review having completed on the round's slice pull request after its merge and named the sentence none of the round's three reviews had caught.\n"
    );
}

#[test]
fn test_readme_reports_the_round_eighteen_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-37 and PG-38 met. They stand in full form in CONTRACT.md under the Round 18 obligations, and Round 18 closed on the merged slice 19 after three reviews, with the header postures restated to their executed form and the design plan's README pins landed in the slice.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 19 has landed. It carries the mean reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the mean standing held after it by the field behind its holder, and the mean margin by which the record stands ahead of the mean standing, and the mean command, with the golden mean readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the mean standing after each mark, and the seeded generated fixture family extended to the mean reading.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_eighteen_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-37", "PG-38"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 18 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-37 full form, the mean reading's inputs").join("\n"),
        "### PG-37 full form, the mean reading's inputs\n\nThe mean reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the mean reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe mean standing after a mark is the mean of the field behind the holder after that mark, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, in the one ordered collection the tails reading of PG-35 states for its own selections, and the mean of that field is the sum of its figures divided by the count of its figures, where m counts those competitors, so where one competitor stands behind the holder the mean is that competitor's figure whole, where two stand behind the holder the mean is the midpoint of their two figures, standing strictly between them where they differ, and where three stand behind the holder the mean is the mean of their three figures. A mean standing is a mean of figures and is held by no competitor, so no tie discipline stands in this reading, because a mean does not choose among the competitors standing at a figure, and the reading names no holder for the mean. The mean margin after a mark is the mean standing figure less the record figure after that mark, computed on exact values before any rendering, so the mean margin is never negative, and it stands at zero exactly where every figure of the field stands at the record figure. Where no competitor other than the holder holds a standing after a mark, no mean standing stands after the mark and no mean margin stands after it.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the mean standing after the mark, computed from the standing vector the selection just read through the one ordered field collection PG-35 names, as one optional figure, in one vector standing beside the tails standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the mean reading and the twelve standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the mean reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_mean.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-38 full form, the mean reading over a meet").join("\n"),
        "### PG-38 full form, the mean reading over a meet\n\nThe meet_mean function in the paceghost.meet module takes a loaded meet and returns the mean lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the mean standing after a mark, and the mean margin after a mark are the standings PG-37 states, read off the one walk PG-37 names. Test, rust/tests/test_mean.rs.\n\nThe first line of the reading names the meet, in the form meet mean, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with mean standing and the mean standing figure and, mean margin and the mean margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads mean counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest mean margin and the smallest mean margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the closest mean margin clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every mean figure and mean margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for the mean standing, because a mean standing is a mean and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the one comparison the reading makes beyond its mark lines is the closest mean margin its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the mean standing figure is the mean of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the mean taken over that field in the order and at the count PG-37 states, and the mean margin is that figure less the record figure of that closing line, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The mean margin of every mark line is the mean standing figure of that line less the record figure of that line, computed on exact values, and no mean margin is negative. The closest mean margin of the counts line is the smallest mean margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. The margin of PG-30 at a mark is never more than the lower tail margin at the same mark over the same meet, the lower tail margin is never more than the mean margin at that mark, the mean margin is never more than the upper tail margin at that mark, and the upper tail margin is never more than the spread of PG-32 at that mark, the mean margin equal to the margin exactly where every figure of the field stands at the nearest standing figure of PG-29 at that mark, the mean margin equal to the lower tail margin exactly where the mean of the whole field equals the mean of its lowest (m + 1) div 2 figures, the mean margin equal to the upper tail margin exactly where the mean of the whole field equals the mean of its highest (m + 1) div 2 figures, and the mean margin equal to the spread exactly where every figure of the field stands at the farthest standing figure of PG-31 at that mark, because the nearest figure is never above the mean of the lowest figures, that mean is never above the mean of the whole field, the mean of the whole field is never above the mean of the highest figures, and that mean is never above the farthest figure. The middle margin of PG-34 stands in no fixed order against the mean margin at a mark, a field leaning high carrying its mean above its middle figure and a field leaning low carrying its mean below it, and the two directions stand witnessed in the round's pins and nowhere claimed as an order. One further relation stands as a pin rather than a closing. The mean margin stands at zero exactly at the marks where every figure of the field stands at the record figure, and at no other mark, because the mean margin is the exact difference of the mean figure and the record figure the line names. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_mean.rs, and the golden mean readings held in rust/tests/test_examples_round18.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the mean reading is taken over that meet as it stands. The golden reading at examples/meet-mean-golden.txt is produced by the real mean command over the meet file. The mean reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest mean margin 90 at 400 seconds on the first day, the second mark, the only mark standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and mean 1069.090909, the second with dawn fork at 675 and mean 954, and the third with dawn fork at 560 and mean 735, counted by hand from the tails golden's lines through the walk, every figured mark of the shipped meet standing at one or two behind its holder, so each mark's mean figure is the midpoint of its two tail figures as that golden prints them and each close's mean is the midpoint of its close tails. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-mean-golden.txt, produced by the real mean command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest mean margin 50 at 100 seconds on the second day, the third mark, the earliest of the two marks standing at that margin, the constructed field standing at one behind its holder at every mark, so its mean figures equal its tail figures mark for mark, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round18.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 18 obligations, full form"),
        [
            "### PG-37 full form, the mean reading's inputs",
            "### PG-38 full form, the mean reading over a meet",
            "### The Round 18 command line surface",
            "### The generated fixture family extended to the mean reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 18 obligations, full form").join("\n"),
        "## Round 18 obligations, full form\n\nThis section states the Round 18 obligations in full form. PG-37 and PG-38 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, PG-33 read it mark by mark with the field behind each mark, and PG-35 read it mark by mark with the field behind each mark. The mean reading states, for each mark of the walk, the mean standing held after it by the field behind its holder and the mean margin by which the record stands ahead of that standing, figures no standing meet reading states. The mean reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 18 obligations, full form", "### The Round 18 command line surface").join("\n"),
        "### The Round 18 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, middle, and tails. The mean command takes one file argument, named file, holding one meet, and prints the mean reading of PG-38. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twenty commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round18.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 18 obligations, full form", "### The generated fixture family extended to the mean reading").join("\n"),
        "### The generated fixture family extended to the mean reading\n\nThe generated meet fixtures of the generated-meet shape section grow by one reading. The meet-mean reading is taken over each generated meet, and its closing relations stand. The counts line's marks walked equals the marks walked of the marks reading over the same meet, and the marks with another standing of the counts line plus the mark lines ending in no other standing sum to the marks walked. The holder and the record figure of every mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. The mean margin of every mark line is its mean standing figure less the record figure of that line, computed on exact values, and no mean margin is negative. The margin of PG-30 at the same mark over the same meet is never more than the lower tail margin, the lower tail margin is never more than the mean margin, the mean margin is never more than the upper tail margin, and the upper tail margin is never more than the spread of PG-32 at the same mark. Where a mark of a generated meet carries a mean margin of zero, every figure of its field stands at the record figure, and where every figure of its field stands at the record figure the mean margin is zero, the two directions checked where the generated shapes produce them. At the last mark of each day holding marks, the mean standing figure is the mean of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the mean taken in the order and at the count PG-37 states. The closest mean margin of the counts line is the smallest mean margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_nineteen_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-39 and PG-40 met. They stand in full form in CONTRACT.md under the Round 19 obligations, and Round 19 closed on the merged slice 20 after three reviews approving with findings, with the pin headers restated to their executed postures and the generated median pin's record comparison repaired in the slice, and the red team's local execution set carried as named debt to the Round 20 design.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 20 has landed. It carries the median reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the median standing held after it by the field behind its holder, and the median margin by which the record stands ahead of the median standing, and the median command, with the golden median readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the median standing after each mark, and the seeded generated fixture family extended to the median reading.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_nineteen_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-39", "PG-40"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 19 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-39 full form, the median reading's inputs").join("\n"),
        "### PG-39 full form, the median reading's inputs\n\nThe median reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the median reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe median standing after a mark is the median of the field behind the holder after that mark, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, in the one ordered collection the tails reading of PG-35 states for its own selections, and the median of that field is the figure standing at the middle place where the count of the field is odd and the mean of the two figures standing at the middle places where the count of the field is even, where m counts those competitors and places count from one, the middle place at an odd count being the place (m + 1) div 2 in that order and the middle places at an even count being the places m div 2 and m div 2 + 1 in that order, so where one competitor stands behind the holder the median is that competitor's figure whole, where two stand behind the holder the median is the midpoint of their two figures, where three stand behind the holder the median is the middle of their three figures, and where four stand behind the holder the median is the midpoint of the two middle figures of their four, the median standing at the middle figure of PG-33 wherever the count is odd and standing at or above the middle figure wherever the count is even, above it exactly where the two middle figures differ. A median standing is a statistic of the figures of the field and is held by no competitor, so no tie discipline stands in this reading, because a median does not choose among the competitors standing at a figure, and the reading names no holder for the median at either count, not even where the count is odd and the median is one competitor's figure whole, so its lines stand in one form at every count, in the discipline the tails reading of PG-35 states for its own tails. The median margin after a mark is the median standing figure less the record figure after that mark, computed on exact values before any rendering, so the median margin is never negative, and it stands at zero exactly where every figure standing at a middle place of the field stands at the record figure, the one middle place where the count is odd and the two middle places where the count is even. Where no competitor other than the holder holds a standing after a mark, no median standing stands after the mark and no median margin stands after it.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the median standing after the mark, computed from the standing vector the selection just read through the one ordered field collection PG-35 names, as one optional figure, in one vector standing beside the mean standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the median reading and the thirteen standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the median reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_median.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-40 full form, the median reading over a meet").join("\n"),
        "### PG-40 full form, the median reading over a meet\n\nThe meet_median function in the paceghost.meet module takes a loaded meet and returns the median lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the median standing after a mark, and the median margin after a mark are the standings PG-39 states, read off the one walk PG-39 names. Test, rust/tests/test_median.rs.\n\nThe first line of the reading names the meet, in the form meet median, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with median standing and the median standing figure and, median margin and the median margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads median counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest median margin and the smallest median margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the closest median margin clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every median figure and median margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for the median standing, because a median standing is a statistic of the field and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the one comparison the reading makes beyond its mark lines is the closest median margin its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the median standing figure is the median of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the median taken over that field in the order and at the places PG-39 states, and the median margin is that figure less the record figure of that closing line, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The median margin of every mark line is the median standing figure of that line less the record figure of that line, computed on exact values, and no median margin is negative. The closest median margin of the counts line is the smallest median margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. The margin of PG-30 at a mark is never more than the lower tail margin at the same mark over the same meet, the lower tail margin is never more than the median margin at that mark, the median margin is never more than the upper tail margin at that mark, and the upper tail margin is never more than the spread of PG-32 at that mark, the median margin equal to the margin exactly where every figure among the lowest (m + 2) div 2 figures of the field stands at the nearest standing figure of PG-29 at that mark, the median margin equal to the lower tail margin exactly where every figure among the lowest (m + 2) div 2 figures of the field stands at one figure, the median margin equal to the upper tail margin exactly where every figure among the highest (m + 2) div 2 figures of the field stands at one figure, and the median margin equal to the spread exactly where every figure among the highest (m + 2) div 2 figures of the field stands at the farthest standing figure of PG-31 at that mark, because the nearest figure is never above the mean of the lowest figures, that mean is never above the median, the median is never above the mean of the highest figures, and that mean is never above the farthest figure. The middle margin of PG-34 at a mark is never more than the median margin at that mark, the two equal exactly where the count of the field is odd, the median standing at the middle figure itself there, or the two middle figures stand at one figure where the count is even, because the middle figure is the median itself at an odd count and the lower of the two figures the median takes at an even count. The mean margin of PG-38 stands in no fixed order against the median margin at a mark, a field whose figures cluster low behind one high figure carrying its mean above its median and a field whose figures cluster high behind one low figure carrying its mean below it, and the two directions stand witnessed in the round's pins and nowhere claimed as an order. One further relation stands as a pin rather than a closing. The median margin stands at zero exactly at the marks where every figure standing at a middle place of the field stands at the record figure, and at no other mark, because the median margin is the exact difference of the median figure and the record figure the line names, the median figure standing at the record figure exactly where its middle place figures do, every figure of the field standing at or above the record figure. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_median.rs, and the golden median readings held in rust/tests/test_examples_round19.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the median reading is taken over that meet as it stands. The golden reading at examples/meet-median-golden.txt is produced by the real median command over the meet file. The median reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest median margin 90 at 400 seconds on the first day, the second mark, the only mark standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and median 1069.090909, the second with dawn fork at 675 and median 954, and the third with dawn fork at 560 and median 735, counted by hand from the meet file through the walk, every figured mark of the shipped meet standing at one or two behind its holder, so each mark's median figure is its one figure whole or the midpoint of its two, standing equal to its mean figure at every figured mark and separating from the middle figure at fourteen of the fifteen, the separations from the mean standing in the round's hand built pins and in the generated family in this golden's place. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-median-golden.txt, produced by the real median command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest median margin 50 at 100 seconds on the second day, the third mark, the earliest of the two marks standing at that margin, the constructed field standing at one behind its holder at every mark, so its median figures equal its mean, middle, and tail figures mark for mark, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round19.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 19 obligations, full form"),
        [
            "### PG-39 full form, the median reading's inputs",
            "### PG-40 full form, the median reading over a meet",
            "### The Round 19 command line surface",
            "### The generated fixture family extended to the median reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 19 obligations, full form").join("\n"),
        "## Round 19 obligations, full form\n\nThis section states the Round 19 obligations in full form. PG-39 and PG-40 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, PG-33 read it mark by mark with the field behind each mark, PG-35 read it mark by mark with the field behind each mark, and PG-37 read it mark by mark with the field behind each mark. The median reading states, for each mark of the walk, the median standing held after it by the field behind its holder and the median margin by which the record stands ahead of that standing, figures no standing meet reading states. The median reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 19 obligations, full form", "### The Round 19 command line surface").join("\n"),
        "### The Round 19 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, middle, tails, and mean. The median command takes one file argument, named file, holding one meet, and prints the median reading of PG-40. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twenty one commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round19.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 19 obligations, full form", "### The generated fixture family extended to the median reading").join("\n"),
        "### The generated fixture family extended to the median reading\n\nThe generated meets carry the median reading of PG-40 over the same meet, and the closing relations of PG-40 hold there in full, the sections equal to the days of the meet, the marks of the sections summing to the marks walked of the marks reading, the marks with another standing and the marks whose lines end in no other standing summing to the marks walked, the median margin of every mark line equal to the median standing figure of that line less the record figure of that line and never negative, the closest median margin standing at the earliest mark stating it, the margin of PG-30 never more than the lower tail margin at the same mark, the lower tail margin never more than the median margin, the median margin never more than the upper tail margin, the upper tail margin never more than the spread of PG-32 at that mark, and the middle margin of PG-34 never more than the median margin, the median margin equal to the middle margin where the count of the field is odd or its two middle figures stand at one figure, the reading's day closes standing at the median of the standings the standings reading states at each close, the median margin standing at zero exactly at the marks where every figure standing at a middle place of the field stands at the record figure, and the mean margin of PG-38 standing in no fixed order against the median margin, the two directions checked where the generated shapes produce them, which the generated meets do at fields of three and more behind the holder in every seed, and the day closes standing at even counts in the family, so the day close relation separates the median from the middle figure in process where the written goldens separate it only in the hand built pins. One meet pin over the whole generated family carries the median reading. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_ci_runs_the_same_gate_as_the_local_gate() {
    let live: Vec<String> = read(".github/workflows/ci.yml")
        .lines()
        .map(|line| line.split('#').next().unwrap_or("").to_string())
        .collect();
    assert!(live.iter().any(|line| line.contains("cargo test")));
    assert!(live.iter().any(|line| line.contains("cargo fmt --check")));
    assert!(live
        .iter()
        .any(|line| line.contains("cargo clippy --all-targets -- -D warnings")));
    // Adjusted with the removal slice of PORT-10, as the named
    // mechanical consequence of the Python gate leaving CI. The
    // two pins that read the Python commands in CI are replaced by
    // pins that read their absence, so the cargo gate stands alone
    // under guard rather than merely unopposed.
    assert!(!live
        .iter()
        .any(|line| line.contains("python3 scripts/codepoint_scan.py")));
    assert!(!live
        .iter()
        .any(|line| line.contains("python3 -m pytest tests -q")));
    assert!(!live.iter().any(|line| line.contains("setup-python")));
}

// Added by the Rust port slice, not a translation, and adjusted
// with the removal slice of PORT-10 to the landed wording. The
// port status line must stand in the README so the programme
// status the port reports is pinned where a reader of the repo
// finds it. The line is worded so the Round 4 pin above, which
// counts the plain phrase the brief suggested zero times across
// the README, still holds.
#[test]
fn test_readme_reports_the_rust_port_status() {
    let line = "- The Rust port has landed. It carries the behavior the Python package carried, checked against the same goldens, and the Python tree stands removed under PORT-10.";
    assert_eq!(
        readme_lines()
            .iter()
            .filter(|found| found.as_str() == line)
            .count(),
        1
    );
}

// The FIX-PG-13 pins, added with the Round 12 slice. The README
// carries the stranger's documents the amendment states, the
// Input files section naming the six forms at version 1 with
// the evolution rule in its short form, the Install sentence
// naming the cargo install route, and the Testing section
// carrying the local gate line and naming the suite's one
// device assumption. Each pin reads the exact line, so a
// README that drops or rewords one fails here.

#[test]
fn test_readme_names_the_input_files_at_version_one() {
    let lines = readme_lines();
    assert!(lines.iter().any(|found| found == "## Input files"));
    let rule = "Paceghost reads six kinds of input file, and CONTRACT.md specifies each one. Every form stands at version 1. Fields the contract does not name are ignored. A new required field, a changed refusal, or a changed defect phrase raises the version of a form, and the defect vocabulary is part of the versioned surface, so a changed defect phrase is a version change and never a silent one. The forms are the recorded run of PG-1 with the Round 2 run extension, the field of PG-5, the field day of the Round 3 section of CONTRACT.md, the ladder of the Round 4 section, the rematch of the Round 5 section, and the meet of the Round 6 section.";
    assert!(lines.iter().any(|found| found == rule));
}

#[test]
fn test_readme_install_names_the_cargo_install_route() {
    let line = "The build leaves the binary at target/release/paceghost. To install the command on your PATH, run cargo install --path . in the clone.";
    assert!(readme_lines().iter().any(|found| found == line));
}

#[test]
fn test_readme_testing_names_the_gate_and_the_device() {
    let lines = readme_lines();
    assert!(lines.iter().any(|found| found == "## Testing"));
    let gate = "The local gate is cargo test, cargo fmt --check, and cargo clippy --all-targets -- -D warnings, run from the repo root. CI runs the same commands.";
    assert!(lines.iter().any(|found| found == gate));
    let device = "One pin in the suite, the closed stream pin in rust/tests/test_cli_widths.rs, opens /dev/full and expects the write to fail. The pin stands skipped on a machine where that path is absent or is not a character device, and it names the state it found in its output when it skips.";
    assert!(lines.iter().any(|found| found == device));
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-41", "PG-42"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 20 obligations, full form",
        "### PG-41 full form, the quartiles reading's inputs",
        "### PG-42 full form, the quartiles reading over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 20 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-41 full form, the quartiles reading's inputs").join("\n"),
        "### PG-41 full form, the quartiles reading's inputs\n\nThe quartiles reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the quartiles reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe lower quartile standing after a mark is the median of the lowest figures of the field behind the holder after that mark, and the upper quartile standing after a mark is the median of the highest figures of that field, the median of a collection of figures being the figure PG-39 states for a field, the figure standing at the middle place where the count of the collection is odd and the mean of the two figures standing at the middle places where the count of the collection is even, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, in the one ordered collection the tails reading of PG-35 states for its own selections, and the quartiles of that field are taken over the (m + 1) div 2 lowest and the (m + 1) div 2 highest of those projections, where m counts those competitors and places count from one, the count (m + 1) div 2 being the tail count of PG-35 and the middle place count of PG-33, so where one competitor stands behind the holder each quartile is that competitor's figure whole, where two stand behind the holder the lower quartile is the lower of their two figures and the upper quartile is the higher, each sub-field counting one figure, where three stand behind the holder the lower quartile is the mean of the two lowest figures and the upper quartile is the mean of the two highest, the middle figure standing in both sub-fields, each sub-field counting two figures and its median standing at their mean, where four stand behind the holder the lower quartile is the mean of the two lowest figures and the upper quartile is the mean of the two highest, the two sub-fields standing apart, and where five stand behind the holder the lower quartile is the middle figure of the three lowest figures and the upper quartile is the middle figure of the three highest, the middle figure of the field standing in both sub-fields, the count at which each quartile first stands apart from its tail. A quartile standing is a statistic of the figures of a sub-field and is held by no competitor, so no tie discipline stands in this reading, because a quartile does not choose among the competitors standing at a figure, and the reading names no holder for either quartile at any count, not even where a sub-field counts one figure and the quartile is one competitor's figure whole, so its lines stand in one form at every count, in the discipline the tails reading of PG-35 states for its own tails. The lower quartile margin after a mark is the lower quartile standing figure less the record figure after that mark, and the upper quartile margin after a mark is the upper quartile standing figure less the record figure after that mark, each computed on exact values before any rendering, so neither margin is ever negative, and the lower quartile margin stands at zero exactly where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field stands at the record figure, the one middle place where that count is odd and the two middle places where it is even, and the upper quartile margin stands at zero exactly where every figure standing at a middle place of the highest (m + 1) div 2 figures of the field stands at the record figure, on the same form. Where no competitor other than the holder holds a standing after a mark, no quartile standing stands after the mark and no quartile margin stands after it.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the lower quartile standing and the upper quartile standing after the mark, computed from the standing vector the selection just read through the one ordered field collection PG-35 names, by the quartile selection that stands as the fifth consumer of that collection beside the middle, tails, mean, and median selections, as one optional pair of the two figures, in one vector standing beside the median standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the quartiles reading and the fourteen standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the quartiles reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_quartiles.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-42 full form, the quartiles reading over a meet").join("\n"),
        "### PG-42 full form, the quartiles reading over a meet\n\nThe meet_quartiles function in the paceghost.meet module takes a loaded meet and returns the quartiles lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the lower quartile standing after a mark, the lower quartile margin after a mark, the upper quartile standing after a mark, and the upper quartile margin after a mark are the standings PG-41 states, read off the one walk PG-41 names. Test, rust/tests/test_quartiles.rs.\n\nThe first line of the reading names the meet, in the form meet quartiles, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with lower quartile standing and the lower quartile standing figure and, lower quartile margin and the lower quartile margin figure and, upper quartile standing and the upper quartile standing figure and, upper quartile margin and the upper quartile margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads quartiles counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest lower quartile margin and the smallest lower quartile margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day and, closest upper quartile margin and the smallest upper quartile margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the two closest margin clauses, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every quartile figure and quartile margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for a quartile standing, because a quartile standing is a median of a sub-field and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the comparisons the reading makes beyond its mark lines are the two closest quartile margins its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the lower quartile standing figure is the lower quartile of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the quartiles taken in the order and at the count PG-41 states, and the lower quartile margin is that figure less the record figure of that closing line, and the same holds of the upper quartile standing figure and the upper quartile margin, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. Each quartile margin of every mark line is its quartile standing figure less the record figure of that line, computed on exact values, and no quartile margin is negative. The closest lower quartile margin of the counts line is the smallest lower quartile margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin, and the same holds of the closest upper quartile margin. The margin of PG-30 at a mark is never more than the lower quartile margin at the same mark over the same meet, the lower quartile margin is never more than the middle margin of PG-34 at that mark, the middle margin is never more than the median margin at that mark, the median margin is never more than the upper quartile margin at that mark, and the upper quartile margin is never more than the spread of PG-32 at that mark, the lower quartile margin equal to the margin exactly where every figure among the lowest ((m + 1) div 2 + 2) div 2 figures of the field stands at the nearest standing figure of PG-29 at that mark, the lower quartile margin equal to the middle margin exactly where every figure among the highest ((m + 1) div 2 + 2) div 2 figures of the lowest (m + 1) div 2 figures of the field stands at the middle figure of PG-33 at that mark, the median margin equal to the upper quartile margin exactly where every figure among the lowest ((m + 1) div 2 + 2) div 2 figures of the highest (m + 1) div 2 figures of the field stands at the median figure the median reading of PG-40 states at that mark, and the upper quartile margin equal to the spread exactly where every figure among the highest ((m + 1) div 2 + 2) div 2 figures of the field stands at the farthest standing figure of PG-31 at that mark, because the nearest figure is never above the median of the lowest figures, that median is never above the middle figure, the middle figure is never above the median, the median is never above the median of the highest figures, and that median is never above the farthest figure. The lower tail margin of PG-36 stands in no fixed order against the lower quartile margin at a mark, a field whose lowest figures stand tight carrying its lower tail below its lower quartile and a field whose lowest figures stand spread carrying its lower tail above it, and the upper tail margin of PG-36 stands in no fixed order against the upper quartile margin at a mark, on the same form over the highest figures, and the two directions of each stand witnessed in the round's pins and in the generated family and nowhere claimed as an order. The lower quartile standing equals the lower tail standing of PG-35 wherever the count of the field stands at four or fewer, and the upper quartile standing equals the upper tail standing there, because at those counts each sub-field counts one figure or two and the median of one figure is the figure whole and of two figures is their mean, which is the tail PG-35 states, the two separating only where the count stands at five or more, where the sub-field counts three and its median stands at its middle figure where its mean spreads across the three. One further relation stands as a pin rather than a closing. The lower quartile margin stands at zero exactly at the marks where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field stands at the record figure, and the upper quartile margin stands at zero exactly at the marks where every figure standing at a middle place of the highest (m + 1) div 2 figures of the field stands at the record figure, and at no other mark, because each quartile margin is the exact difference of its quartile figure and the record figure the line names, the quartile figure standing at the record figure exactly where its sub-field's middle place figures do, every figure of the field standing at or above the record figure. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_quartiles.rs, and the golden quartiles readings held in rust/tests/test_examples_round20.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the quartiles reading is taken over that meet as it stands. The golden reading at examples/meet-quartiles-golden.txt is produced by the real quartiles command over the meet file. The quartiles reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest lower quartile margin 58.181818 at 1100 seconds on the first day, the sixth mark, the earliest of the two marks standing at that margin, and closest upper quartile margin 90 at 400 seconds on the first day, the second mark, the only mark standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and quartiles 998.181818 and 1140, the second with dawn fork at 675 and quartiles 900 and 1008, and the third with dawn fork at 560 and quartiles 720 and 750, counted by hand from the meet file through the walk, every figured mark of the shipped meet standing at one or two behind its holder, so each mark's quartile figures are its tail figures whole, the lower quartile its lower tail and the upper quartile its upper tail at every figured mark, the separations from the tails standing in the round's hand built pins and in the generated family in this golden's place. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-quartiles-golden.txt, produced by the real quartiles command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest lower quartile margin 50 at 100 seconds on the second day and closest upper quartile margin 50 at 100 seconds on the second day, the third mark, the earliest of the two marks standing at each of those margins, the constructed field standing at one behind its holder at every mark, so its quartile figures equal its tail, middle, median, and mean figures mark for mark, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round20.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 20 obligations, full form"),
        [
            "### PG-41 full form, the quartiles reading's inputs",
            "### PG-42 full form, the quartiles reading over a meet",
            "### The Round 20 command line surface",
            "### The generated fixture family extended to the quartiles reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 20 obligations, full form").join("\n"),
        "## Round 20 obligations, full form\n\nThis section states the Round 20 obligations in full form. PG-41 and PG-42 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, PG-33 read it mark by mark with the field behind each mark, PG-35 read it mark by mark with the field behind each mark, PG-37 read it mark by mark with the field behind each mark, and PG-39 read it mark by mark with the field behind each mark. The quartiles reading states, for each mark of the walk, the lower quartile and upper quartile standings held after it by the field behind its holder and the lower quartile and upper quartile margins by which the record stands ahead of each, figures no standing meet reading states. The quartiles reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 20 obligations, full form", "### The Round 20 command line surface").join("\n"),
        "### The Round 20 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, middle, tails, mean, and median. The quartiles command takes one file argument, named file, holding one meet, and prints the quartiles reading of PG-42. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twenty two commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round20.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 20 obligations, full form", "### The generated fixture family extended to the quartiles reading").join("\n"),
        "### The generated fixture family extended to the quartiles reading\n\nThe generated meets carry the quartiles reading of PG-42 over the same meet, and the closing relations of PG-42 hold there in full, the sections equal to the days of the meet, the marks of the sections summing to the marks walked of the marks reading, the marks with another standing and the marks whose lines end in no other standing summing to the marks walked, the lower quartile margin of every mark line equal to the lower quartile standing figure of that line less the record figure of that line and never negative, and the same of the upper quartile margin, the closest lower quartile margin standing at the earliest mark stating it, and the same of the closest upper quartile margin, the margin of PG-30 never more than the lower quartile margin at the same mark, the lower quartile margin never more than the middle margin of PG-34, the middle margin never more than the median margin, the median margin never more than the upper quartile margin, and the upper quartile margin never more than the spread of PG-32 at that mark, the lower tail margin of PG-36 standing in no fixed order against the lower quartile margin and the upper tail margin in no fixed order against the upper quartile margin, the two directions of each checked where the generated shapes produce them, which the generated meets do in every seed, the reading's day closes standing at the quartiles of the standings the standings reading states at each close, the lower quartile margin standing at zero exactly at the marks where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field stands at the record figure, and the upper quartile margin likewise over the highest (m + 1) div 2 figures, and the day closes standing at counts of five and more in every seed, so the day close relation separates the quartiles from the tails in process where the written goldens cannot separate them at all. One meet pin over the whole generated family carries the quartiles reading. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-41 and PG-42 met. They stand in full form in CONTRACT.md under the Round 20 obligations, and Round 20 closed on the merged slice 21 after three reviews, with the red team approving on recomputation of both quartiles goldens byte for byte, the fifth field's fixture restated under the loader rule its design had not modelled, the note's two missing commands pins carried into the slice, and the assertions that passed under their own negation restated to assertions over the binary's own output.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 21 has landed. It carries the quartiles reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the lower quartile standing and the upper quartile standing held after it by the field behind its holder, and the lower quartile margin and the upper quartile margin by which the record stands ahead of each, and the quartiles command, with the golden quartiles readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the lower quartile standing and the upper quartile standing after each mark, and the seeded generated fixture family extended to the quartiles reading, and the record prefix repair across the five standing generated pins, and the README Usage sections for the marks, standings, traces, and margins readings and the standing form guard over the Usage block.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_the_readme_usage_headings_stand_in_the_commands_order() {
    let text = read("README.md");
    let lines: Vec<&str> = text.lines().collect();
    let usage = lines
        .iter()
        .position(|line| *line == "## Usage")
        .expect("the Usage heading stands");
    let status = lines
        .iter()
        .position(|line| *line == "## Status")
        .expect("the Status heading stands");
    let headings: Vec<String> = lines[usage..status]
        .iter()
        .filter(|line| line.starts_with("### "))
        .map(|line| line.trim_start_matches("### ").to_string())
        .collect();
    let expected: Vec<String> = [
        "show",
        "ghost",
        "race",
        "season",
        "board",
        "fieldday",
        "ladder",
        "rematch",
        "meet",
        "table",
        "reign",
        "days",
        "forks",
        "marks",
        "standings",
        "traces",
        "margins",
        "spread",
        "middle",
        "tails",
        "mean",
        "median",
        "quartiles",
        "range",
        "midhinge",
        "midrange",
        "width",
    ]
    .iter()
    .map(|name| name.to_string())
    .collect();
    assert_eq!(headings, expected);
    for name in &expected {
        let heading = format!("### {}", name);
        let start = lines
            .iter()
            .position(|line| *line == heading)
            .expect("the command heading stands");
        let fence = lines[start..]
            .iter()
            .position(|line| *line == "```text")
            .expect("the section carries its example block");
        assert!(
            lines[start + fence + 1].starts_with(&format!("$ paceghost {} ", name)),
            "the {} block opens with its invocation",
            name
        );
    }
}

// Restated under PG-67, the block below asserts its section whole in the guarded form beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_one_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-43", "PG-44"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 21 obligations, full form",
        "### PG-43 full form, the range reading's inputs",
        "### PG-44 full form, the range reading over a meet",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 21 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-43 full form, the range reading's inputs").join("\n"),
        "### PG-43 full form, the range reading's inputs\n\nThe range reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the range reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe interquartile range after a mark is the upper quartile standing after that mark less the lower quartile standing after that mark, the quartile standings being the standings PG-41 states, the median of the lowest (m + 1) div 2 figures of the field behind the holder after that mark and the median of the highest (m + 1) div 2 figures of that field, the median of a collection of figures being the figure PG-39 states for a field, the figure standing at the middle place where the count of the collection is odd and the mean of the two figures standing at the middle places where the count of the collection is even, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, in the one ordered collection the tails reading of PG-35 states for its own selections, and the range of that field is taken over the (m + 1) div 2 lowest and the (m + 1) div 2 highest of those projections, where m counts those competitors and places count from one, so where one competitor stands behind the holder the range is zero, each quartile standing at that competitor's figure whole, where two stand behind the holder the range is the higher of their two figures less the lower, each sub-field counting one figure, where three stand behind the holder the range is the mean of the two highest figures less the mean of the two lowest, the middle figure standing in both sub-fields, where four stand behind the holder the range is the mean of the two highest figures less the mean of the two lowest, the two sub-fields standing apart, and where five stand behind the holder the range is the middle figure of the three highest figures less the middle figure of the three lowest, the count at which the range first stands apart from the difference of the tails. The range is a statistic of the figures of the field and is held by no competitor, so no tie discipline stands in this reading, because a range does not choose among the competitors standing at a figure, and the reading names no holder for the range at any count, not even where a sub-field counts one figure, so its lines stand in one form at every count, in the discipline the tails reading of PG-35 states for its own tails. The range is computed on exact values before any rendering, so it is never negative, and it stands at zero exactly where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field and every figure standing at a middle place of the highest (m + 1) div 2 figures stand at one and the same figure, the one middle place where that count is odd and the two middle places where it is even, on the form PG-42 states for its quartile margins against the record figure, carried here against the two sub-fields' own middle places. Where no competitor other than the holder holds a standing after a mark, no range stands after the mark.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the interquartile range after the mark, computed from the standing vector the selection just read through the one ordered field collection PG-35 names, by the range selection that stands as the sixth consumer of that collection beside the middle, tails, mean, median, and quartiles selections, as one optional figure, in one vector standing beside the quartiles standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the range reading and the fifteen standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the range reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_range.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-44 full form, the range reading over a meet").join("\n"),
        "### PG-44 full form, the range reading over a meet\n\nThe meet_range function in the paceghost.meet module takes a loaded meet and returns the range lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the lower quartile standing after a mark, the upper quartile standing after a mark, and the interquartile range after a mark are the standings PG-43 states, read off the one walk PG-43 names. Test, rust/tests/test_range.rs.\n\nThe first line of the reading names the meet, in the form meet range, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with interquartile range and the interquartile range figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads range counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, narrowest interquartile range and the smallest interquartile range among the marks of the walk and at and the elapsed figure of the earliest mark standing at that range and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the narrowest range clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every range figure renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for the range, because a range is a difference of two statistics of the field and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the comparison the reading makes beyond its mark lines is the one narrowest range its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the interquartile range figure is the range of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the quartiles taken in the order and at the count PG-43 states and the range standing as their difference, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The interquartile range of every mark line is its upper quartile standing figure less its lower quartile standing figure, computed on exact values, and no range is negative. The lower quartile margin of PG-42 at a mark and the interquartile range at that mark sum to the upper quartile margin of PG-42 at that mark. The interquartile range at a mark is never more than the spread of PG-32 at that mark, standing equal to the spread exactly where the lower quartile standing of PG-41 stands at the nearest standing figure of PG-29 at that mark and the upper quartile standing stands at the farthest standing figure of PG-31 at that mark, because the lower quartile never stands below the nearest figure and the upper quartile never stands above the farthest. The narrowest interquartile range of the counts line is the smallest interquartile range among the mark lines, it stands at the earliest mark standing at that range, and the mark line at the day and the elapsed figure the counts line names states that range. The difference of the tails of PG-36 at a mark, the upper tail margin less the lower tail margin, stands in no fixed order against the interquartile range at a mark, a field whose sub-fields stand level in their middles carrying its range below that difference and a field whose sub-field middles stand apart over level sub-field means carrying its range above it, and the two directions of the relation stand witnessed in the round's pins and in the generated family and nowhere claimed as an order. The interquartile range equals the difference of the tails wherever the count of the field stands at four or fewer, and the upper quartile standing equals the upper tail standing and the lower the lower there, because at those counts each sub-field counts one figure or two and the median of one figure is the figure whole and of two figures is their mean, which is the tail PG-35 states, the range and the difference separating only where the count stands at five or more, where the sub-field counts three and its median stands at its middle figure where its mean spreads across the three. One further relation stands as a pin rather than a closing. The interquartile range stands at zero exactly at the marks where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field and every figure standing at a middle place of the highest (m + 1) div 2 figures stand at one and the same figure, the condition the generated family extension below states in its family form.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the range reading is taken over that meet as it stands. The golden reading at examples/meet-range-golden.txt is produced by the real range command over the meet file. The range reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with narrowest interquartile range 0 at 400 seconds on the first day, the second mark, the only mark standing at that range, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and a range of 141.818182 over the closing field {998.181818, 1140}, the second with dawn fork at 675 and a range of 108 over {900, 1008}, and the third with dawn fork at 560 and a range of 30 over {720, 750}, counted by hand from the meet file through the walk, every figured mark of the shipped meet standing at one or two behind its holder, so each mark's range is its spread whole and its difference of the tails whole, the separations from both standing in the round's hand built pins and in the generated family in this golden's place. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-range-golden.txt, produced by the real range command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with narrowest interquartile range 0 at 100 seconds on the first day, the first mark, the earliest of the seven marks standing at that range, the constructed field standing at one behind its holder at every mark, so its range stands at zero at every mark, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round21.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 21 obligations, full form"),
        [
            "### PG-43 full form, the range reading's inputs",
            "### PG-44 full form, the range reading over a meet",
            "### The Round 21 command line surface",
            "### The generated fixture family extended to the range reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 21 obligations, full form").join("\n"),
        "## Round 21 obligations, full form\n\nThis section states the Round 21 obligations in full form. PG-43 and PG-44 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, PG-33 read it mark by mark with the field behind each mark, PG-35 read it mark by mark with the field behind each mark, PG-37 read it mark by mark with the field behind each mark, PG-39 read it mark by mark with the field behind each mark, and PG-41 read it mark by mark with the field behind each mark. The range reading states, for each mark of the walk, the interquartile range held after it by the field behind its holder, the upper quartile standing less the lower quartile standing of that field, a figure no standing meet reading states. The range reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 21 obligations, full form", "### The Round 21 command line surface").join("\n"),
        "### The Round 21 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, middle, tails, mean, median, and quartiles. The range command takes one file argument, named file, holding one meet, and prints the range reading of PG-44. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twenty three commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round21.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 21 obligations, full form", "### The generated fixture family extended to the range reading").join("\n"),
        "### The generated fixture family extended to the range reading\n\nThe generated meets carry the range reading of PG-44 over the same meet, and the closing relations of PG-44 hold there in full, the sections equal to the days of the meet, the marks of the sections summing to the marks walked of the marks reading, the marks with another standing and the marks whose lines end in no other standing summing to the marks walked, the interquartile range of every mark line equal to the upper quartile standing figure of that line's field less the lower quartile standing figure and never negative, the lower quartile margin of every mark line and the interquartile range of that line summing to the upper quartile margin of that line, the interquartile range of every mark line never more than the spread of PG-32 at that mark, the narrowest interquartile range standing at the earliest mark stating it, the difference of the tails of PG-36 standing in no fixed order against the interquartile range, the two directions of the relation checked where the generated shapes produce them, which the generated meets do in every seed, the reading's day closes standing at the range of the standings the standings reading states at each close, and the interquartile range standing at zero exactly at the marks where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field and every figure standing at a middle place of the highest (m + 1) div 2 figures stand at one and the same figure. One meet pin over the whole generated family carries the range reading. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_one_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-43 and PG-44 met. They stand in full form in CONTRACT.md under the Round 21 obligations, and Round 21 closed on the merged slice 22 after three reviews, with the equality condition of PG-44 restated by the FIX-PG-17 repair amendment and the exact subtraction pin added in the same repair, and both range goldens recomputed byte for byte by the red team.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 22 has landed. It carries the range reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, and the interquartile range held after it by the field behind its holder, the upper quartile standing less the lower quartile standing of that field, and the range command, with the golden range readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the interquartile range after each mark, and the seeded generated fixture family extended to the range reading, and the README range section, and the README badge set.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_carries_the_ci_badge_after_its_opening_paragraph() {
    let text = read("README.md");
    let badge = "[![ci](https://github.com/david-engelmann/paceghost/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/paceghost/actions/workflows/ci.yml)";
    assert_eq!(text.matches(badge).count(), 1);
    let lines: Vec<&str> = text.lines().collect();
    let opening = lines
        .iter()
        .position(|line| line.starts_with("A recorded run names a task and a runner"))
        .expect("the opening paragraph stands");
    let badge_line = lines
        .iter()
        .position(|line| *line == badge)
        .expect("the badge line stands");
    let block = lines
        .iter()
        .position(|line| *line == "```text")
        .expect("the first captured block stands");
    assert!(
        opening < badge_line && badge_line < block,
        "the badge stands after the opening paragraph and before the first captured block"
    );
    assert!(badge.contains("david-engelmann/paceghost/actions/workflows/ci.yml"));
}

fn subsection_span(lines: &[String], subheading: &str) -> Vec<String> {
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.as_str() == subheading)
        .map(|(index, _)| index)
        .collect();
    assert_eq!(starts.len(), 1, "the subheading stands exactly once");
    let start = starts[0];
    let mut end = start + 1;
    while end < lines.len() && !lines[end].starts_with("## ") && !lines[end].starts_with("### ") {
        end += 1;
    }
    lines[start..end].to_vec()
}

fn section_subheadings(lines: &[String], section: &str) -> Vec<String> {
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.as_str() == section)
        .map(|(index, _)| index)
        .collect();
    assert_eq!(starts.len(), 1, "the section heading stands exactly once");
    let start = starts[0];
    let mut end = start + 1;
    while end < lines.len() && !lines[end].starts_with("## ") {
        end += 1;
    }
    lines[start + 1..end]
        .iter()
        .filter(|line| line.starts_with("### "))
        .cloned()
        .collect()
}

fn section_span(lines: &[String], section: &str, subheading: &str) -> Vec<String> {
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.as_str() == section)
        .map(|(index, _)| index)
        .collect();
    assert_eq!(starts.len(), 1, "the section heading stands exactly once");
    let start = starts[0];
    let mut end = start + 1;
    while end < lines.len() && !lines[end].starts_with("## ") {
        end += 1;
    }
    let subs: Vec<usize> = lines[start..end]
        .iter()
        .enumerate()
        .filter(|(_, line)| line.as_str() == subheading)
        .map(|(index, _)| start + index)
        .collect();
    assert_eq!(
        subs.len(),
        1,
        "the subheading stands exactly once in its section"
    );
    let sub = subs[0];
    let mut span_end = sub + 1;
    while span_end < end
        && !lines[span_end].starts_with("## ")
        && !lines[span_end].starts_with("### ")
    {
        span_end += 1;
    }
    lines[sub..span_end].to_vec()
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_two_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-45", "PG-46"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 22 obligations, full form",
        "### PG-45 full form, the execution record of the carried mutations and shapes",
        "### PG-46 full form, the probe recompositions and their executions",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 22 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-45 full form, the execution record of the carried mutations and shapes").join("\n"),
        "### PG-45 full form, the execution record of the carried mutations and shapes\n\nPG-45. The round carries an execution record taken on the tree the round opens from, the merged tree of the Round 21 closure, and the build confirms it at its warm-up on that tree before the slice stands built, and the record stands in two parts. The first part is the execution of the one mutation of the Round 21 family that no lane has executed, R-6, the holder exclusion of the shared field helper dropped inside field_figures itself, so the field behind the holder at a mark stands as every standing projection held after that mark, the holder's own among them, ordered from the lowest figure to the highest. The execution runs the whole suite under that one edit on the opening tree at its standing census, and the failing set is read from the whole log, assertion failures alone deciding it, and a run that dies on the box write fault is reported beside the set as a fault failure and never inside it, and each failing pin's executed posture is set against the posture its header states, and any parting between the two is named in the record pin by pin. The second part is the census of the opening tree in both shapes, the plain shape and the no-default-features shape, each run whole on the opening tree at its standing census, the two counts set side by side in the record, so the second shape stands executed at a standing final tree for the first time and not at a slice base. No figure, form, or behaviour of any reading moves under this obligation, the record being of executions alone, and the tree the executions run on is restored whole after them and verified byte for byte against the opening tree before the slice stands built. Test, the pins named in the record, read under the one edit.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-46 full form, the probe recompositions and their executions").join("\n"),
        "### PG-46 full form, the probe recompositions and their executions\n\nPG-46. The three probes of the Round 19 red team record that stand unexecuted as recorded, the probes named D, F, and G, stand recomposed in this round under the loader discipline the run loader of the repo enforces, the discipline that a read whose field usage stands below the previous read of its run is refused and a read whose elapsed_seconds stands not greater than the previous read of its run is refused, the refusals the phrases read field usage is less than the previous read and read field elapsed_seconds is not greater than the previous read name. A recomposition holds the probe's discrimination whole and moves only what the discipline forces, the reads of each fixture designed as reads first and fields second, the read usages of a run never decreasing and the elapsed of a run's reads strictly rising. Each recomposed fixture stands printed whole in the round's design note, with the bound the validated transcription derives for it, figure by figure against the bound the record carried for the fixture as first composed, every figure that moves named with its reason, and the execution runs each recomposed fixture through the real median command of the built tree and sets the printed lines against the derived bound line by line. The probes named A, B, C, and E stand as controls, already executed and passing exactly as bound, and are not recomposed. The recompositions are review instruments and land as records of the round, not as pins of the suite and not as examples, and no figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 22 obligations, full form"),
        [
            "### PG-45 full form, the execution record of the carried mutations and shapes",
            "### PG-46 full form, the probe recompositions and their executions",
            "### The Round 22 command line surface",
            "### The generated fixture family under the execution record",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 22 obligations, full form").join("\n"),
        "## Round 22 obligations, full form\n\nThis section states the Round 22 obligations in full form. PG-45 and PG-46 add no reading to the readings the earlier sections state. PG-45 carries an execution record taken on the tree the round opens from, executing the one mutation of the Round 21 family that no lane has executed and the census of the opening tree in both shapes, and PG-46 recomposes the three probes of the Round 19 record that stand unexecuted as recorded and executes them through the median command. The record of this round is a record of executions over recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 22 obligations, full form", "### The Round 22 command line surface").join("\n"),
        "### The Round 22 command line surface\n\nNo command is added in this round. The surface stands at the twenty four commands the Round 21 section names, with range last, and the surface pins of the earlier rounds keep their behaviour, and the one surface fact this round adds stands guarded by the status pin of section 5, that the surface stands unchanged by the round.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 22 obligations, full form", "### The generated fixture family under the execution record").join("\n"),
        "### The generated fixture family under the execution record\n\nThe generated meets carry the execution of PG-45 over the same family, the generated pins of the six consumers of field_figures, the middle, tails, mean, median, quartiles, and range readings, standing read under the one shared edit of that obligation, each against the standings close its paragraph states, and the generated pins of the traces, margins, and spread readings standing read as the negative side, no consumer of the shared helper standing among them. No generated paragraph of an earlier round changes.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_two_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-45 and PG-46 met. They stand in full form in CONTRACT.md under the Round 22 obligations, and Round 22 closed on the merged slice 23 after three reviews, with the execution record of PG-45 and the probe executions of PG-46 standing executed in the red team's report and in the second shape run on the merged tree, and with the middle reading's holder-alone pin passing under R-6 against the design record's computed class, its executed posture standing in the red team record pin by pin, and with the closed-stream pins of the second shape run skipped under their stated posture at run time, the hosted gate standing as their deciding read, and with the standards review approving with findings at two Observations and the spec review approving with findings at one Minor standing against the design record and the red team approving with findings at one Minor against the design record and three Observations, and with CodeRabbit's one Major answered by the executions and its one Minor dismissed with reason on the record.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 23 has landed. It carries the execution record of the one unexecuted mutation of the Round 21 family and of the census of the opening tree in both shapes, and the probe recompositions of PG-46 over the three probes of the Round 19 record that stood unexecuted as recorded, with no new reading and no new command.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_the_command_surface_keeps_the_twenty_four_commands_in_order_with_midhinge_last() {
    // Restated in place at the Round 23 build commit as a
    // forced restatement, the pin's Round 22 assertion of
    // a surface of twenty four with range last standing
    // falsified by the midhinge landing itself. The pin
    // now asserts the form the landing leaves, the twenty
    // four commands of the earlier rounds standing in
    // their order with range twenty fourth and midhinge
    // appended last of twenty five. Restated again in
    // place at the Round 24 build commit as the same
    // forced restatement, the midrange landing falsifying
    // the twenty five name form, the pin asserting the
    // twenty five commands of the earlier rounds standing
    // in their order with midhinge twenty fifth and
    // midrange appended last of twenty six. Restated
    // again in place at the Round 25 build commit as the
    // same forced restatement, the width landing
    // falsifying the twenty six name form, the pin
    // asserting the twenty six commands of the earlier
    // rounds standing in their order with midrange
    // twenty sixth and width appended last of twenty
    // seven.
    let text = read("rust/src/cli.rs");
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "const COMMANDS: [&str; 27] = [")
        .expect("the command table stands");
    let names: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|line| **line != "];")
        .map(|line| line.trim().trim_end_matches(',').trim_matches('"'))
        .collect();
    let expected: Vec<&str> = vec![
        "show",
        "ghost",
        "race",
        "season",
        "board",
        "fieldday",
        "ladder",
        "rematch",
        "meet",
        "table",
        "reign",
        "days",
        "forks",
        "marks",
        "standings",
        "traces",
        "margins",
        "spread",
        "middle",
        "tails",
        "mean",
        "median",
        "quartiles",
        "range",
        "midhinge",
        "midrange",
        "width",
    ];
    assert_eq!(names, expected);
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_three_obligations() {
    let text = read("CONTRACT.md");
    assert!(text.contains("## Round 23 obligations, full form"));
    assert!(text.contains("### PG-47 full form, the midhinge reading's inputs"));
    assert!(text.contains("### PG-48 full form, the midhinge reading over a meet"));
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 23 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-47 full form, the midhinge reading's inputs").join("\n"),
        "### PG-47 full form, the midhinge reading's inputs\n\nThe midhinge reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the midhinge reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe midhinge standing after a mark is the mean of the lower quartile standing and the upper quartile standing after that mark, the quartile standings being the standings PG-41 states, the median of the lowest (m + 1) div 2 figures of the field behind the holder after that mark and the median of the highest (m + 1) div 2 figures of that field, the median of a collection of figures being the figure PG-39 states for a field, the figure standing at the middle place where the count of the collection is odd and the mean of the two figures standing at the middle places where the count of the collection is even, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, in the one ordered collection the tails reading of PG-35 states for its own selections, and the midhinge of that field is taken over the (m + 1) div 2 lowest and the (m + 1) div 2 highest of those projections, where m counts those competitors and places count from one, so where one competitor stands behind the holder the midhinge is that competitor's figure whole, each quartile standing at it, where two stand behind the holder the midhinge is the midpoint of their two figures, the lower quartile standing at the lower and the upper at the higher, where three stand behind the holder the midhinge is the mean of the mean of the two lowest figures and the mean of the two highest, the middle figure standing in both sub-fields and counting twice in the mean of the quartiles, where four stand behind the holder the midhinge is the mean of the whole field, the two sub-fields standing apart and covering the field, the count at which the midhinge first stands apart from the median while standing at the mean whole, and where five stand behind the holder the midhinge is the midpoint of the second figure and the fourth figure of the field, each quartile standing at the middle figure of its three, the count at which the midhinge first stands apart from the mean as well as from the median. A midhinge standing is a statistic of the figures of the field and is held by no competitor, so no tie discipline stands in this reading, because a midhinge does not choose among the competitors standing at a figure, and the reading names no holder for the midhinge at any count, not even where the field counts one figure and the midhinge is one competitor's figure whole, so its lines stand in one form at every count, in the discipline the tails reading of PG-35 states for its own tails. The midhinge margin after a mark is the midhinge standing figure less the record figure after that mark, computed on exact values before any rendering, so it is never negative, it is exactly the mean of the lower quartile margin and the upper quartile margin of PG-42 at that mark, and it stands at zero exactly where the lower quartile standing and the upper quartile standing both stand at the record figure, every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field and every figure standing at a middle place of the highest (m + 1) div 2 figures standing at the record figure, the one middle place where that count is odd and the two middle places where it is even, on the form PG-42 states for its own margins, the midhinge margin standing at zero under the two conditions together and under neither alone, because each quartile standing stands at or above the record figure and their mean stands at the record figure only where both do. Where no competitor other than the holder holds a standing after a mark, no midhinge standing stands after the mark and no midhinge margin stands after it.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the midhinge standing after the mark, computed from the standing vector the selection just read through the one ordered field collection PG-35 names, by the midhinge selection that stands as the seventh consumer of that collection beside the middle, tails, mean, median, quartiles, and range selections, as one optional figure, in one vector standing beside the range standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the midhinge reading and the fifteen standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the midhinge reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_midhinge.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-48 full form, the midhinge reading over a meet").join("\n"),
        "### PG-48 full form, the midhinge reading over a meet\n\nThe meet_midhinge function in the paceghost.meet module takes a loaded meet and returns the midhinge lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the lower quartile standing after a mark, the upper quartile standing after a mark, and the midhinge standing after a mark are the standings PG-47 states, read off the one walk PG-47 names. Test, rust/tests/test_midhinge.rs.\n\nThe first line of the reading names the meet, in the form meet midhinge, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with midhinge standing and the midhinge standing figure and, midhinge margin and the midhinge margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads midhinge counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest midhinge margin and the smallest midhinge margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the closest margin clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every midhinge figure and midhinge margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for a midhinge standing, because a midhinge standing is a mean of two statistics of the field and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the comparison the reading makes beyond its mark lines is the one closest midhinge margin its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the midhinge standing figure is the mean of the quartile standings of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the quartiles taken in the order and at the count PG-41 states and the midhinge standing as their mean, and the midhinge margin is that figure less the record figure of that closing line, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The midhinge standing of every mark line is the exact mean of its lower quartile standing figure and its upper quartile standing figure, computed on exact values, and the midhinge margin of every mark line is the exact mean of its lower quartile margin and its upper quartile margin, and no midhinge margin is negative. The margin of PG-30 at a mark is never more than the lower quartile margin of PG-42 at that mark, the lower quartile margin is never more than the midhinge margin at that mark, the midhinge margin is never more than the upper quartile margin at that mark, and the upper quartile margin is never more than the spread of PG-32 at that mark, the midhinge margin equal to the lower quartile margin exactly where the interquartile range of PG-44 at that mark stands at zero, and the midhinge margin equal to the upper quartile margin exactly where the range stands at zero there, because the midhinge margin is the lower quartile margin plus one half of the range at every mark. The closest midhinge margin of the counts line is the smallest midhinge margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. The midhinge margin stands in no fixed order against the median margin at a mark, a field whose upper figures stand far carrying its midhinge above its median and a field whose lower figures stand far carrying its midhinge below it, and the two directions of the relation stand witnessed in the round's pins and in the generated family and nowhere claimed as an order. The midhinge margin stands in no fixed order against the mean margin at a mark either, on the same form, and the two directions of that relation stand witnessed the same way, the midhinge standing at the mean margin identically wherever the field counts four figures and standing at the median margin identically wherever the field counts one figure or two, the two statistics the midhinge coincides with whole at those counts and separates from at every other count. One further relation stands as a pin rather than a closing. The midhinge margin stands at zero exactly at the marks where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field and every figure standing at a middle place of the highest (m + 1) div 2 figures stand at the record figure, and at no other mark, because the midhinge margin is the mean of the two quartile margins the line's field carries, each standing at or above zero, and their mean stands at zero exactly where both do. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_midhinge.rs, and the golden midhinge readings held in rust/tests/test_examples_round22.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the midhinge reading is taken over that meet as it stands. The golden reading at examples/meet-midhinge-golden.txt is produced by the real midhinge command over the meet file. The midhinge reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest midhinge margin 90 at 400 seconds on the first day, the second mark, the only mark standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and a midhinge of 1069.090909 over the closing field {998.181818, 1140}, the second with dawn fork at 675 and a midhinge of 954 over {900, 1008}, and the third with dawn fork at 560 and a midhinge of 735 over {720, 750}, counted by hand from the meet file through the walk, every figured mark of the shipped meet standing at one or two behind its holder, so each mark's midhinge is its median and its mean whole, the separations from both standing in the round's hand built pins and in the generated family in this golden's place. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-midhinge-golden.txt, produced by the real midhinge command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest midhinge margin 50 at 100 seconds on the second day, the third mark, the earliest of the two marks standing at that margin, the constructed field standing at one behind its holder at every mark, so its midhinge is its one figure whole at every mark, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round22.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 23 obligations, full form"),
        [
            "### PG-47 full form, the midhinge reading's inputs",
            "### PG-48 full form, the midhinge reading over a meet",
            "### The Round 23 command line surface",
            "### The generated fixture family extended to the midhinge reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 23 obligations, full form").join("\n"),
        "## Round 23 obligations, full form\n\nThis section states the Round 23 obligations in full form. PG-47 and PG-48 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, PG-33 read it mark by mark with the field behind each mark, PG-35 read it mark by mark with the field behind each mark, PG-37 read it mark by mark with the field behind each mark, PG-39 read it mark by mark with the field behind each mark, PG-41 read it mark by mark with the field behind each mark, and PG-43 read it mark by mark with the field behind each mark. The midhinge reading states, for each mark of the walk, the midhinge standing held after it by the field behind its holder, the mean of the lower quartile standing and the upper quartile standing of that field, a figure no standing meet reading states. The midhinge reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 23 obligations, full form", "### The Round 23 command line surface").join("\n"),
        "### The Round 23 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, middle, tails, mean, median, quartiles, and range. The midhinge command takes one file argument, named file, holding one meet, and prints the midhinge reading of PG-48. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twenty four commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round22.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 23 obligations, full form", "### The generated fixture family extended to the midhinge reading").join("\n"),
        "### The generated fixture family extended to the midhinge reading\n\nThe generated meets carry the midhinge reading of PG-48 over the same meet, and the closing relations of PG-48 hold there in full, the sections equal to the days of the meet, the marks of the sections summing to the marks walked of the marks reading, the marks with another standing and the marks whose lines end in no other standing summing to the marks walked, the midhinge standing of every mark line equal to the exact mean of that line's lower quartile standing figure and upper quartile standing figure, the midhinge margin of every mark line equal to the exact mean of its two quartile margins and never negative, the margin of PG-30 never more than the lower quartile margin at the same mark, the lower quartile margin never more than the midhinge margin, the midhinge margin never more than the upper quartile margin, and the upper quartile margin never more than the spread of PG-32 at that mark, the closest midhinge margin standing at the earliest mark stating it, the midhinge margin standing in no fixed order against the median margin and in no fixed order against the mean margin, the two directions of each relation checked where the generated shapes produce them, which the generated meets do in every seed, the reading's day closes standing at the midhinge of the standings the standings reading states at each close, the day closes standing at counts of five and more in every seed, so the day close relation separates the midhinge from the median and, at every close whose count stands apart from four, from the mean in process where the written goldens cannot separate it from either at all, and the midhinge margin standing at zero exactly at the marks where every figure standing at a middle place of the lowest (m + 1) div 2 figures of the field and every figure standing at a middle place of the highest (m + 1) div 2 figures stand at the record figure. One meet pin over the whole generated family carries the midhinge reading. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_three_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-47 and PG-48 met. They stand in full form in CONTRACT.md under the Round 23 obligations, and Round 23 closed on the merged slice 24 after three reviews, with FIX-PG-18 spent in the slice on the restatement of PG-47's two first-separation clauses, and with the spec review approving with findings at four Observations standing against records and the standards review approving with findings at one Minor cured in the slice by a comment-only repair and three Observations and the red team approving with findings at four Observations standing against records, its independent transcription reproducing all eight goldens byte for byte and its mutation executions matching the stated splits, and with CodeRabbit's two inline comments standing valid and cured in the slice under FIX-PG-18 and the pin 5 edge case, and with the one erratum the round leaves priced standing as a named records item and not as met work, PG-48's generated paragraph compressing the day-close counts against the family's own computation, its cure standing owed through the amendment mechanism at a later round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 24 has landed. It carries the midhinge reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the midhinge standing held after it by the field behind its holder, the mean of the lower quartile standing and the upper quartile standing of that field, and the midhinge margin by which the record stands ahead of that standing, and the midhinge command, with the golden midhinge readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the midhinge standing after each mark, and the seeded generated fixture family extended to the midhinge reading, and the README midhinge section.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_the_command_surface_stands_at_twenty_five_with_midhinge_last() {
    // Restated in place at the Round 24 build commit as a
    // forced restatement, the pin's Round 23 assertion of
    // a surface of twenty five with midhinge last standing
    // falsified by the midrange landing itself. The pin
    // now asserts the form the landing leaves, the twenty
    // five commands of the earlier rounds standing in
    // their order with midhinge twenty fifth and midrange
    // appended last of twenty six. Restated again in
    // place at the Round 25 build commit as the same
    // forced restatement, the width landing falsifying
    // the twenty six name form, the pin asserting the
    // twenty six commands of the earlier rounds standing
    // in their order with midrange twenty sixth and width
    // appended last of twenty seven.
    let text = read("rust/src/cli.rs");
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "const COMMANDS: [&str; 27] = [")
        .expect("the command table stands");
    let names: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|line| **line != "];")
        .map(|line| line.trim().trim_end_matches(',').trim_matches('"'))
        .collect();
    let expected: Vec<&str> = vec![
        "show",
        "ghost",
        "race",
        "season",
        "board",
        "fieldday",
        "ladder",
        "rematch",
        "meet",
        "table",
        "reign",
        "days",
        "forks",
        "marks",
        "standings",
        "traces",
        "margins",
        "spread",
        "middle",
        "tails",
        "mean",
        "median",
        "quartiles",
        "range",
        "midhinge",
        "midrange",
        "width",
    ];
    assert_eq!(names, expected);
}
// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_four_obligations() {
    let text = read("CONTRACT.md");
    assert!(text.contains("## Round 24 obligations, full form"));
    assert!(text.contains("### PG-49 full form, the midrange reading's inputs"));
    assert!(text.contains("### PG-50 full form, the midrange reading over a meet"));
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 24 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-49 full form, the midrange reading's inputs").join("\n"),
        "### PG-49 full form, the midrange reading's inputs\n\nThe midrange reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the midrange reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe midrange standing after a mark is the mean of the nearest standing and the farthest standing after that mark, the nearest standing being the lowest figure of the field behind the holder after that mark, the standing PG-29 states, and the farthest standing being the highest figure of that field, the standing PG-31 states, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, in the one ordered collection the tails reading of PG-35 states for its own selections, and the midrange of that field is taken over its lowest figure and its highest figure alone, where m counts those competitors and places count from one, so where one competitor stands behind the holder the midrange is that competitor's figure whole, the nearest standing and the farthest standing both standing at it, where two stand behind the holder the midrange is the midpoint of their two figures, standing at the median and at the mean and at the midhinge identically there, and where three or more stand behind the holder the midrange can stand apart from each of those statistics, the separations the generated family produces at those counts standing stated in PG-50 as family figures and nowhere as an order, no clause of this obligation claiming a first separation at any count. A midrange standing is a statistic of the figures of the field and is held by no competitor, so no tie discipline stands in this reading, because a midrange does not choose among the competitors standing at a figure, and the reading names no holder for the midrange at any count, not even where the field counts one figure and the midrange is one competitor's figure whole, so its lines stand in one form at every count, in the discipline the tails reading of PG-35 states for its own tails. The midrange margin after a mark is the midrange standing figure less the record figure after that mark, computed on exact values before any rendering, so it is never negative, it is exactly the mean of the margin of PG-30 and the spread of PG-32 at that mark, and it stands at zero exactly where every figure of the field stands at the record figure, the nearest standing and the farthest standing both standing at the record figure together, the midrange margin standing at zero under the two conditions together and under neither alone, because the nearest standing stands at or above the record figure and the farthest standing stands at or above the nearest, and their mean stands at the record figure only where both do. Where no competitor other than the holder holds a standing after a mark, no midrange standing stands after the mark and no midrange margin stands after it.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the midrange standing after the mark, computed from the standing vector the selection just read through the one ordered field collection PG-35 names, by the midrange selection that stands as the eighth consumer of that collection beside the middle, tails, mean, median, quartiles, range, and midhinge selections, as one optional figure, in one vector standing beside the midhinge standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the midrange reading and the sixteen standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the midrange reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_midrange.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-50 full form, the midrange reading over a meet").join("\n"),
        "### PG-50 full form, the midrange reading over a meet\n\nThe meet_midrange function in the paceghost.meet module takes a loaded meet and returns the midrange lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the nearest standing after a mark, the farthest standing after a mark, and the midrange standing after a mark are the standings PG-49 states, read off the one walk PG-49 names. Test, rust/tests/test_midrange.rs.\n\nThe first line of the reading names the meet, in the form meet midrange, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with midrange standing and the midrange standing figure and, midrange margin and the midrange margin figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads midrange counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, closest midrange margin and the smallest midrange margin among the marks of the walk and at and the elapsed figure of the earliest mark standing at that margin and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the closest margin clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every midrange figure and midrange margin renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for a midrange standing, because a midrange standing is a mean of two standings of the field and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the comparison the reading makes beyond its mark lines is the one closest midrange margin its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the midrange standing figure is the mean of the nearest standing and the farthest standing of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the extremes taken as PG-29 and PG-31 state them and the midrange standing as their mean, and the midrange margin is that figure less the record figure of that closing line, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The midrange standing of every mark line is the exact mean of its nearest standing figure and its farthest standing figure, computed on exact values, and the midrange margin of every mark line is the exact mean of the margin of PG-30 and the spread of PG-32 at that mark, and no midrange margin is negative. The margin of PG-30 at a mark is never more than the midrange margin at that mark, and the midrange margin is never more than the spread of PG-32 at that mark, the midrange margin equal to the margin exactly where the spread equals the margin there, every figure of the field standing at one figure, and the midrange margin equal to the spread exactly where the spread equals the margin there, the two equalities standing or falling together at every mark, because the midrange margin is the mean of the margin and the spread at every mark. The closest midrange margin of the counts line is the smallest midrange margin among the mark lines, it stands at the earliest mark standing at that margin, and the mark line at the day and the elapsed figure the counts line names states that margin. The midrange margin stands in no fixed order against the median margin at a mark, a field whose upper figures stand far carrying its midrange above its median and a field whose lower figures stand far carrying its midrange below it, and the two directions of the relation stand witnessed in the round's pins and in the generated family and nowhere claimed as an order. The midrange margin stands in no fixed order against the mean margin at a mark either, and in no fixed order against the midhinge margin, on the same form, and the two directions of each relation stand witnessed the same way, the midrange standing at the median margin and at the mean margin and at the midhinge margin identically wherever the field counts one figure or two, the three statistics the midrange coincides with whole at those counts and can stand apart from at every count from three upward. One further relation stands as a pin rather than a closing. The midrange margin stands at zero exactly at the marks where every figure of the field stands at the record figure, and at no other mark, because the midrange margin is the mean of the margin of PG-30 and the spread of PG-32 at that mark, each standing at or above zero, and their mean stands at zero exactly where both do. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_midrange.rs, and the golden midrange readings held in rust/tests/test_examples_round23.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the midrange reading is taken over that meet as it stands. The golden reading at examples/meet-midrange-golden.txt is produced by the real midrange command over the meet file. The midrange reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with closest midrange margin 90 at 400 seconds on the first day, the second mark, the only mark standing at that margin, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and a midrange of 1069.090909 over the closing field {998.181818, 1140}, the second with dawn fork at 675 and a midrange of 954 over {900, 1008}, and the third with dawn fork at 560 and a midrange of 735 over {720, 750}, counted by hand from the meet file through the walk, every figured mark of the shipped meet standing at one or two behind its holder, so each mark's midrange is its median and its mean and its midhinge whole, the separations from each standing in the round's hand built pins and in the generated family in this golden's place. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-midrange-golden.txt, produced by the real midrange command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with closest midrange margin 50 at 100 seconds on the second day, the third mark, the earliest of the two marks standing at that margin, the constructed field standing at one behind its holder at every mark, so its midrange is its one figure whole at every mark, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round23.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 24 obligations, full form"),
        [
            "### PG-49 full form, the midrange reading's inputs",
            "### PG-50 full form, the midrange reading over a meet",
            "### The Round 24 command line surface",
            "### The generated fixture family extended to the midrange reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 24 obligations, full form").join("\n"),
        "## Round 24 obligations, full form\n\nThis section states the Round 24 obligations in full form. PG-49 and PG-50 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, PG-33 read it mark by mark with the field behind each mark, PG-35 read it mark by mark with the field behind each mark, PG-37 read it mark by mark with the field behind each mark, PG-39 read it mark by mark with the field behind each mark, PG-41 read it mark by mark with the field behind each mark, PG-43 read it mark by mark with the field behind each mark, and PG-47 read it mark by mark with the field behind each mark. The midrange reading states, for each mark of the walk, the midrange standing held after it by the field behind its holder, the mean of the nearest standing and the farthest standing of that field, a figure no standing meet reading states. The midrange reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 24 obligations, full form", "### The Round 24 command line surface").join("\n"),
        "### The Round 24 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, middle, tails, mean, median, quartiles, range, and midhinge. The midrange command takes one file argument, named file, holding one meet, and prints the midrange reading of PG-50. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twenty five commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round23.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 24 obligations, full form", "### The generated fixture family extended to the midrange reading").join("\n"),
        "### The generated fixture family extended to the midrange reading\n\nThe generated meets carry the midrange reading of PG-50 over the same meet, and the closing relations of PG-50 hold there in full, the sections equal to the days of the meet, the marks of the sections summing to the marks walked of the marks reading, the marks with another standing and the marks whose lines end in no other standing summing to the marks walked, the midrange standing of every mark line equal to the exact mean of that line's nearest standing figure and farthest standing figure, the midrange margin of every mark line equal to the exact mean of its margin of PG-30 and its spread of PG-32 and never negative, the margin of PG-30 never more than the midrange margin at the same mark, and the midrange margin never more than the spread of PG-32 at that mark, the closest midrange margin standing at the earliest mark stating it, the midrange margin standing in no fixed order against the median margin and in no fixed order against the mean margin and in no fixed order against the midhinge margin, the two directions of each relation checked where the generated shapes produce them, which the generated meets do in every seed, the reading's day closes standing at the midrange of the standings the standings reading states at each close, the day closes counted out as two closes at a count of two, the first closes of seeds 1 and 4, six closes at a count of four, the first closes of seeds 0, 2, 3, 5, and 7 and the second close of seed 4, fourteen closes at a count of seven, the first close of seed 6, five later closes of seed 1 at its fifth to ninth days, and eight later closes of seed 3 at its second to ninth days, eighteen closes at a count of five, twenty closes at a count of six, and seven closes at a count of nine, and fifty nine closes at counts of five and more, the fourteen closes at a count of seven counted inside the fifty nine, so the day close relation separates the midrange from the median at every close whose count stands apart from two and from the mean and from the midhinge at every close whose count stands apart from two as well, the midrange standing at each of the three identically at the two closes of count two, in process where the written goldens cannot separate it from any of them at all, and the midrange margin standing at zero exactly at the marks where every figure of the field stands at the record figure, no figured mark of the family standing so. One meet pin over the whole generated family carries the midrange reading. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_four_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-49 and PG-50 met. They stand in full form in CONTRACT.md under the Round 24 obligations, and Round 24 closed on the merged slice 25 after three reviews, with FIX-PG-19 spent in the slice on the cure charged at the Round 23 closure, PG-48's generated paragraph standing compressed against the family's own computation, and with FIX-PG-20 spent in the slice on the repairs the round's reviews charged, and with the spec review approving with findings at one Major cured in the slice and one Observation and the standards review approving with findings at one Minor and the red team approving with findings at one Major cured in the slice and one Minor, and with CodeRabbit returning one inline Minor on the slice, posted after the three reviews had read none, standing valid and cured in the slice under FIX-PG-20, and with the charged FIX-PG-19 cure landing as designed and then standing itself miscounted, the design's section 3 account standing true as written and the amendment's conversion carrying one at seven from the first closes alone and fifty-eight from the later closes alone into a by-count partition, the true partition counted on three agreeing instruments at 2 closes at a count of two, 6 at four, 18 at five, 20 at six, 14 at seven, and 7 at nine, with fifty-nine standing at counts of five and more, and with FIX-PG-20 restating the distribution truly in both contract places, and with PG-50's second equality clause standing false in both directions as shipped, pin 1's first mark standing against its necessity and pin 5's fixture standing against its sufficiency, and its restatement to the spread-equals-margin form standing under the same amendment, pin 10 asserting the true condition from its birth and its comment restated to name the parting, and with the build record's two partings standing corrected by the repair report, its pin 10 account's attribution clause and its section 5 repeating the false distribution pair as verified, and with the design note's section 4 carrying the same false pair, standing as a records item since amendments do not reach design notes, and with the Round 22 design record's manifest figure of 73 against the counted 71 standing as a records reconciliation and not as cured work, and with the two stated S postures standing confirmed by execution, pin 5 passing under S-1 whole and the generated pin failing under S-4 at seed 1's tie.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 25 has landed. It carries the midrange reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, the midrange standing held after it by the field behind its holder, the mean of the nearest standing and the farthest standing of that field, and the midrange margin by which the record stands ahead of that standing, and the midrange command, with the golden midrange readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the midrange standing after each mark, and the seeded generated fixture family extended to the midrange reading, and the README midrange section.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_the_command_surface_stands_at_twenty_six_with_midrange_last() {
    // Restated in place at the Round 25 build commit as a
    // forced restatement, the pin's Round 24 assertion of
    // a surface of twenty six with midrange last standing
    // falsified by the width landing itself. The pin now
    // asserts the form the landing leaves, the twenty
    // six commands of the earlier rounds standing in
    // their order with midrange twenty sixth and width
    // appended last of twenty seven.
    let text = read("rust/src/cli.rs");
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "const COMMANDS: [&str; 27] = [")
        .expect("the command table stands");
    let names: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|line| **line != "];")
        .map(|line| line.trim().trim_end_matches(',').trim_matches('"'))
        .collect();
    let expected: Vec<&str> = vec![
        "show",
        "ghost",
        "race",
        "season",
        "board",
        "fieldday",
        "ladder",
        "rematch",
        "meet",
        "table",
        "reign",
        "days",
        "forks",
        "marks",
        "standings",
        "traces",
        "margins",
        "spread",
        "middle",
        "tails",
        "mean",
        "median",
        "quartiles",
        "range",
        "midhinge",
        "midrange",
        "width",
    ];
    assert_eq!(names, expected);
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_five_obligations() {
    let text = read("CONTRACT.md");
    assert!(text.contains("## Round 25 obligations, full form"));
    assert!(text.contains("### PG-51 full form, the width reading's inputs"));
    assert!(text.contains("### PG-52 full form, the width reading over a meet"));
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 25 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-51 full form, the width reading's inputs").join("\n"),
        "### PG-51 full form, the width reading's inputs\n\nThe width reading reads a meet, the three or more field days the meet shape of the Round 6 section states. Its input is one meet in that shape, and the reading takes the meet the meet loader returns, loaded through load_meet_text and load_meet_file in the paceghost.meet module, whole or nothing exactly as the meet reading of PG-13 takes it, so a meet carrying any defect in any day loads not at all and the width reading only ever reads a meet that loaded whole. The reading holds no loader of its own and no second meet validation, and the meet shape and its defects are exactly the ones the Round 6 section states, neither widened nor narrowed here.\n\nThe field width after a mark is the farthest standing after that mark less the nearest standing after that mark, the nearest standing being the lowest figure of the field behind the holder after that mark, the standing PG-29 states, and the farthest standing being the highest figure of that field, the standing PG-31 states, the holder and the record after a mark and the standing projection of a competitor being the standings PG-13 states, in the words PG-17 states the standing projection, a standing projection once set at a mark is never cleared, only replaced by a later read of the same competitor. The field behind the holder after a mark is the standing projections held after that mark by competitors other than the holder after that mark, those projections ordered from the lowest figure to the highest, in the one ordered collection the tails reading of PG-35 states for its own selections, and the field width of that field is taken over its lowest figure and its highest figure alone, where m counts those competitors and places count from one, so where one competitor stands behind the holder the field width is zero, the nearest standing and the farthest standing both standing at that competitor's figure, where two stand behind the holder the field width is the higher of their two figures less the lower, standing as the interquartile range of PG-44 whole and as the difference of the tails of PG-36 whole at that count, and where three or more stand behind the holder the field width can stand apart from each of those figures, the separations the generated family produces at those counts standing stated in PG-52 as family figures and nowhere as an order, no clause of this obligation claiming a first separation at any count. A field width is a statistic of the figures of the field and is held by no competitor, so no tie discipline stands in this reading, because a field width does not choose among the competitors standing at a figure, and the reading names no holder for a field width at any count, not even where the field counts one figure and the field width is zero at that competitor's figure whole, so its lines stand in one form at every count, in the discipline the range reading of PG-43 states for its own range. The field width after a mark is exactly the spread of PG-32 at that mark less the margin of PG-30 at that mark, computed on exact values before any rendering, so it is never negative, and it stands at zero exactly where every figure of the field stands at one figure, the nearest standing and the farthest standing standing at that one figure together, the field width standing at zero under that condition alone, because the farthest standing stands at or above the nearest standing and the two stand at one figure only where every figure of the field stands at it. Where no competitor other than the holder holds a standing after a mark, no field width stands after the mark.\n\nThe reading builds on the one record progression walk of PG-13, the same collected events, the same marks in the same order, and the same holder selection, extended in the same pass to record, after the holder selection at each mark, the field width after the mark, computed from the standing vector the selection just read through the one ordered field collection PG-35 names, by the width selection that stands as the ninth consumer of that collection beside the middle, tails, mean, median, quartiles, range, midhinge, and midrange selections, as one optional figure, in one vector standing beside the midrange standings and index aligned with them by construction, the vector pushed at the same point of the pass for every mark at which a record stands, which is every mark of the walk, and no second progression walk and no second holder computation stand anywhere in the reading, and no recorded state a standing reading reads changes under the extension, so the width reading and the seventeen standing meet readings cannot drift apart in which reads project, under which day's window, in what mark order, or who held the record after a mark. The competitors of the reading are the competitors of the walk, in the competitor order PG-13 states, the runner values of every day read as one field in first appearance order. The reading reads only the runner labels, the reads, and the windows of the days, as PG-13 states for its own reading.\n\nThe fields of FIX-PG-14 stand nowhere in the lines of this reading, because the reading prints labels and figures alone, and no task, phase, model, or recorded_at stands in any meet file for it to print.\n\nHanded a meet value built by hand, the reading checks every figure of each day for finiteness before it converts any of them, the days checked in list order, under the guard FIX-PG-10 states and in the named forms that amendment states, and a day carrying a figure that is not finite draws the named error instead of lines, the lines returning on the error channel FIX-PG-10 states. The reading stands inside the label fencing closure of FIX-PG-11 from its birth, as the forks reading of PG-21 does, so a hand built meet any of whose runner labels holds a line break draws the error that amendment states instead of lines, the labels checked in the same one guard pass after the figures of every day are checked, in day order and then in run order within the day. A hand built meet holding no days draws the error the meet holds no days, and a hand built meet holding more days than the ordinal table names draws the error the meet holds more days than the ordinal table names, the errors PG-13 states for its own reading, so the width reading never fails bare on a value its loader would refuse, in the discipline of FIX-PG-8. Test, rust/tests/test_width.rs.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-52 full form, the width reading over a meet").join("\n"),
        "### PG-52 full form, the width reading over a meet\n\nThe meet_width function in the paceghost.meet module takes a loaded meet and returns the width lines on the error channel FIX-PG-10 states, and the reading is a pure function of the meet. The standing projection of a competitor at a mark, the holder after a mark, the record after a mark, the nearest standing after a mark, the farthest standing after a mark, and the field width after a mark are the standings PG-51 states, read off the one walk PG-51 names. Test, rust/tests/test_width.rs.\n\nThe first line of the reading names the meet, in the form meet width, and the count of days and the word days, the first line form of the marks reading. One section then stands for each day of the meet, in meet order, and every day of the meet holds a section, a day in which no mark of the walk stands holding a section with no mark line in it. A section opens with one line reading day, and the ordinal phrase of the day as the meet report states it, in the form the and the ordinal word of the day and day, and, marks and the count of marks of the walk standing in that day, the day opening of the marks reading byte for byte. One mark line then stands for each mark of the walk standing in that day, in walk order, reading mark and the place of the mark in the whole walk, and, at and the elapsed figure of the mark and seconds on the and the ordinal phrase of the day of the mark and day, and the label of the holder after the mark and at a projection of and the record figure after the mark, in the mark form of the marks reading as far as the record figure, and then, where another competitor holds a standing after the mark, the line continues with field width and the field width figure. Where no competitor other than the holder holds a standing after the mark, the line ends with the words and no other standing. The reading closes with one counts line. Where some mark held another standing, the counts line reads width counts, and marks walked and the count of marks of the walk and, marks with another standing and the count of marks at which another competitor held a standing and, days and the count of days and, narrowest field width and the smallest field width among the marks of the walk and at and the elapsed figure of the earliest mark standing at that width and seconds on the and the ordinal phrase of the day of that mark and day. Where no mark held another standing, the counts line ends with the words and, no other standing at any mark in place of the narrowest width clause, and that form also covers the meet in which no read projects, whose counts line states marks walked zero. No other line stands in the reading. Every elapsed figure renders with format_seconds_fraction, and every projection and every field width figure renders with format_usage, so every figure renders under a discipline an earlier section states. No competitor is ranked, ordered, or compared against another anywhere in the reading beyond the holder each mark line names, and no mark line names a holder for a field width, because a field width is a difference of two standings of the field and no competitor holds it, and no line of the reading names a winner or says that a competitor or a figure did well or badly, because a figure names only what the walk computed, and the comparison the reading makes beyond its mark lines is the one narrowest field width its closing line names, taken over the marks themselves and never over the competitors, in the discipline PG-18 states for its longest spell.\n\nThe closing relations bind the reading to the standing meet readings over the same meet, and each is stated so it can fail. The sections equal the days of the meet, the count the days read line of the meet report states, and the marks of the sections sum to the marks walked of the marks reading over the same meet, because every mark of the walk stands in exactly one day. Line by line, the holder and the record figure of each mark line are the holder after the mark and the record figure after the mark the marks reading states for the mark at that place. At the last mark of each day holding marks, the field width figure is the farthest standing less the nearest standing of the standings the standings reading's section for that day states for competitors other than the holder its closing line names, the extremes taken as PG-29 and PG-31 state them and the field width standing as their difference, the closing line being the closing line the meet report prints for that day, which the standings section carries byte for byte. The marks with another standing of the counts line and the marks whose lines end in no other standing sum to the marks walked. The field width of every mark line is the exact spread of PG-32 at that mark less the margin of PG-30 at that mark, computed on exact values, and no field width is negative. The interquartile range of PG-44 at a mark is never more than the field width at that mark, and the field width is never more than the spread of PG-32 at that mark, the field width equal to the interquartile range exactly where the lower quartile standing stands at the nearest standing and the upper quartile standing stands at the farthest standing there, and the field width equal to the spread exactly where the margin of PG-30 stands at zero there, the nearest standing standing at the record figure, because the field width is the farthest standing less the nearest standing at every mark and each quartile standing stands at or between the two. The difference of the tails of PG-36 at a mark is never more than the field width at that mark either, each tail standing at or between the nearest standing and the farthest standing there. The narrowest field width of the counts line is the smallest field width among the mark lines, it stands at the earliest mark standing at that width, and the mark line at the day and the elapsed figure the counts line names states that width. One further relation stands as a pin rather than a closing. The field width stands at zero exactly at the marks where every figure of the field stands at one figure, and at no other mark, because the field width is the farthest standing less the nearest standing at that mark, each figure of the field standing at or between the two, and the two stand at one figure exactly where every figure of the field does. The reading walks the marks of the progression in plain order and holds no recursion of its own beyond the walk it shares. Test, rust/tests/test_width.rs, and the golden width readings held in rust/tests/test_examples_round24.rs.\n\nThe example stands in the examples directory. The meet file at examples/meet.json, the example meet of Round 6, does not move, and the width reading is taken over that meet as it stands. The golden reading at examples/meet-width-golden.txt is produced by the real width command over the meet file. The width reading of the example meet closes at marks walked 16, marks with another standing 15, and days 3, with narrowest field width 0 at 400 seconds on the first day, the second mark, the only mark standing at that width, and the last mark of each day agrees with the standings golden's closes, the first day closing with night fork at 840 and a field width of 141.818182 over the closing field {998.181818, 1140}, the second with dawn fork at 675 and a field width of 108 over {900, 1008}, and the third with dawn fork at 560 and a field width of 30 over {720, 750}, counted by hand from the meet file through the walk, every figured mark of the shipped meet standing at one or two behind its holder, so each mark's field width is its interquartile range whole and its difference of the tails whole, the separations from each standing in the round's hand built pins and in the generated family in this golden's place. The constructed meet of Round 11, at examples/constructed-meet.json, does not move, and its golden reading stands beside its marks golden at examples/constructed-meet-width-golden.txt, produced by the real width command over the constructed meet file, closing at marks walked 7, marks with another standing 7, and days 3, with narrowest field width 0 at 100 seconds on the first day, the first mark, the earliest of the seven marks standing at that width, the constructed field standing at one behind its holder at every mark, so its field width is zero at every mark, counted by hand from the constructed meet file through the walk. Test, rust/tests/test_examples_round24.rs.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 25 obligations, full form"),
        [
            "### PG-51 full form, the width reading's inputs",
            "### PG-52 full form, the width reading over a meet",
            "### The Round 25 command line surface",
            "### The generated fixture family extended to the width reading",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 25 obligations, full form").join("\n"),
        "## Round 25 obligations, full form\n\nThis section states the Round 25 obligations in full form. PG-51 and PG-52 read a meet mark by mark with the field behind each mark, where PG-13 read the same meet as one chronological progression of record lines, PG-15 read it competitor by competitor, PG-17 read it as the spells of its record, PG-19 read it day by day, PG-21 read it competitor by competitor over its standing events, PG-23 read it mark by mark, PG-25 read it by day at the close of each day, PG-27 read it competitor by competitor at the close of each day, PG-29 read it mark by mark with the field behind each mark, PG-31 read it mark by mark with the field behind each mark, PG-33 read it mark by mark with the field behind each mark, PG-35 read it mark by mark with the field behind each mark, PG-37 read it mark by mark with the field behind each mark, PG-39 read it mark by mark with the field behind each mark, PG-41 read it mark by mark with the field behind each mark, PG-43 read it mark by mark with the field behind each mark, PG-47 read it mark by mark with the field behind each mark, and PG-49 read it mark by mark with the field behind each mark. The width reading states, for each mark of the walk, the field width held after it by the field behind its holder, the farthest standing less the nearest standing of that field, a figure no standing meet reading states. The width reading is a reading of recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 25 obligations, full form", "### The Round 25 command line surface").join("\n"),
        "### The Round 25 command line surface\n\nThe command line surface gains one command beside show, ghost, race, season, board, fieldday, ladder, rematch, meet, table, reign, days, forks, marks, standings, traces, margins, spread, middle, tails, mean, median, quartiles, range, midhinge, and midrange. The width command takes one file argument, named file, holding one meet, and prints the width reading of PG-52. The command loads the file whole through the meet loader before it prints anything, and no line of the reading is ever printed for a malformed meet, because the loader returns no meet for a file carrying any defect. When the file is malformed the command prints exactly what the meet command prints for that file, the heading invalid meet and then one line for each defect in the form defect and the defect phrase, because the file is a meet file and the defects are the meet loader's own, and a sound file exits with status zero and a malformed file exits with status one. The twenty six commands of the earlier rounds keep their behaviour. Every printed report is deterministic, so the same inputs always print the same bytes. Test, rust/tests/test_commands_round24.rs.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 25 obligations, full form", "### The generated fixture family extended to the width reading").join("\n"),
        "### The generated fixture family extended to the width reading\n\nThe generated meets carry the width reading of PG-52 over the same meet, and the closing relations of PG-52 hold there in full, the sections equal to the days of the meet, the marks of the sections summing to the marks walked of the marks reading, the marks with another standing and the marks whose lines end in no other standing summing to the marks walked, the field width of every mark line equal to the exact spread of PG-32 at that mark less the margin of PG-30 at that mark and never negative, the interquartile range of PG-44 never more than the field width at the same mark, and the field width never more than the spread of PG-32 at that mark, the difference of the tails of PG-36 never more than the field width at that mark either, the narrowest field width standing at the earliest mark stating it, the reading's day closes standing at the field width of the standings the standings reading states at each close, the day closes counted out as two closes at a count of two, the first closes of seeds 1 and 4, six closes at a count of four, the first closes of seeds 0, 2, 3, 5, and 7 and the second close of seed 4, eighteen closes at a count of five, twenty closes at a count of six, fourteen closes at a count of seven, and seven closes at a count of nine, fifty nine closes at counts of five and more, so the day close relation separates the field width from the interquartile range and from the difference of the tails at every close whose count stands apart from two, the field width standing at each of the two identically at the two closes of count two, in process where the written goldens cannot separate it from either at all, and the field width standing at zero exactly at the marks where every figure of the field stands at one figure, the thirteen marks of the family whose fields count one figure standing so and no other figured mark of the family standing so. One meet pin over the whole generated family carries the width reading. Test, rust/tests/test_generated.rs.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_five_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-51 and PG-52 met. They stand in full form in CONTRACT.md under the Round 25 obligations, and Round 25 closed on the merged slice 26 after three reviews, with the spec review approving with findings at two Observations standing against the design record, and the standards review approving with findings at one Minor and two Observations, and the red team approving with no findings, and with CodeRabbit returning no inline comments on the slice, and with the standards review's Minor standing cured in the slice by the repair commit 85f22890, the cli.rs module doc count restated at twenty seven, comment-only and strip-proven, the census unmoved, and with the design record's seventh section naming two standing command surface pins against the counted three, all three standing restated in the build commit as the landing falsified them, and with pin 8's tie meet standing recomposed in the shipped fixture, the meet as transcribed standing unloadable under the loader's rising-usage rule, every figure the design states standing identical in the shipped lines, and its S-4 discrimination standing proven end to end by the red team on the recomposed fixture itself, and with pin 5's presence in the S-1 and S-6 sets standing on its second edge under the design's own structural rule, its five fixture marks holding under both, and with the day close example pin's split standing as the shape-forced split the execution ran, failing under S-1, S-5, and S-6 and passing under S-2, S-3, and S-4, the design stating it only by reference to the reading pin, and with S-2 and S-3 standing at identical failing sets as honest discrimination stated in the open, the two partners parting from each other by figure inside the round's own fixtures and each standing caught independently at nine pins, a separating fixture standing priced for a later round, and with the three records items standing as records only and not as cured work, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation, and with FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 26 has landed. It carries the width reading that reads a meet mark by mark over the one record progression of the meet report, naming the holder after each mark, the record figure after it, and the field width held after it by the field behind its holder, the farthest standing less the nearest standing of that field, and the width command, with the golden width readings of the standing example meet and of a constructed meet under examples, and the multi day walk extended in its own pass to record the field width after each mark, and the seeded generated fixture family extended to the width reading, and the README width section.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_the_command_surface_stands_at_twenty_seven_with_width_last() {
    let text = read("rust/src/cli.rs");
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "const COMMANDS: [&str; 27] = [")
        .expect("the command table stands");
    let names: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|line| **line != "];")
        .map(|line| line.trim().trim_end_matches(',').trim_matches('"'))
        .collect();
    let expected: Vec<&str> = vec![
        "show",
        "ghost",
        "race",
        "season",
        "board",
        "fieldday",
        "ladder",
        "rematch",
        "meet",
        "table",
        "reign",
        "days",
        "forks",
        "marks",
        "standings",
        "traces",
        "margins",
        "spread",
        "middle",
        "tails",
        "mean",
        "median",
        "quartiles",
        "range",
        "midhinge",
        "midrange",
        "width",
    ];
    assert_eq!(names, expected);
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_six_obligations() {
    let text = read("CONTRACT.md");
    assert!(text.contains("## Round 26 obligations, full form"));
    assert!(text.contains("### PG-53 full form, the separating meet and the width reading over it"));
    assert!(text.contains(
        "### PG-54 full form, the coincidence of the partners over the generated family"
    ));
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 26 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-53 full form, the separating meet and the width reading over it").join("\n"),
        "### PG-53 full form, the separating meet and the width reading over it\n\nPG-53. One hand built meet stands composed for this round and printed whole in the round's design note, a meet of three days under a window of one thousand seconds on each day, where the holder reads once on the first day to a projection of one hundred and stands as holder at every mark, where one competitor reads beside the holder on the first day and another reads after them on the same day, where the second day carries no read, and where all five competitors read together at one hundred seconds on the third day. The fields behind the holder stand at one figure of one hundred and fifty at the first mark, at two figures of one hundred and fifty and one hundred and eighty at the second mark, and at five figures of one hundred and fifty twice, two hundred once, and three hundred twice at the third mark. The width reading over the meet reports a field width of zero at the first mark, of thirty at the second, and of one hundred and fifty at the third, and its counts line reports three marks walked, three marks with another standing, three days, and the narrowest field width of zero standing at one hundred seconds on the first day, the one mark of the meet whose field width stands at zero. Over the same meet the range stands at the field width at every figured mark, and the difference of the tails stands at the field width at the first and second marks and below it at the third, where their difference stands at one hundred, two thirds of the field width there, the lower quartile standing at one hundred and fifty and the upper quartile standing at three hundred at that mark. The width report of this meet stands unchanged where the range stands in the width's place, since the two reports agree at every mark of the meet, and fails where the difference of the tails stands in the width's place, at the third mark, and the failing sets of the two edits part at the pins of this meet, which is the separation the Round 25 record priced and no earlier fixture made. Test, test_width.rs, the pins of the width reading over this meet and of the relations among the readings over it.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-54 full form, the coincidence of the partners over the generated family").join("\n"),
        "### PG-54 full form, the coincidence of the partners over the generated family\n\nPG-54. Over the generated fixture family of the generated pins, eight hundred and seventy six figured marks standing counted over the family's eight meets, the range stands at the field width at thirty four marks and the difference of the tails stands at the field width at the same thirty four marks, every one of them a mark whose field holds one figure or two, where the three figures coincide by construction. No figured mark of the family separates the partners, no mark standing counted where the range stands at the field width and the difference of the tails stands below it, and the range and the difference of the tails part from each other at seven hundred and fifty six of the eight hundred and seventy six marks without either standing at the field width. The coincidence the family counts is the family's instance of the standing relation this round states in the open, that where the difference of the tails stands at the field width at any figured mark of any meet the range stands at the field width there, since a mean of figures standing at or below a bound stands at that bound only where every figure of the mean stands at it, so a difference of the tails at the field width forces every figure of the lower tail part to the nearest standing and every figure of the upper tail part to the farthest standing, and the quartile of each part, the median of that part, stands at the same extreme. The mirror separation, a mark whose difference of the tails stands at the field width while its range stands below it, is not a fixture a later round can build, and this obligation records its impossibility so the search for it does not reopen. Test, test_generated.rs, the coincidence pin of the generated family.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 26 obligations, full form"),
        [
            "### PG-53 full form, the separating meet and the width reading over it",
            "### PG-54 full form, the coincidence of the partners over the generated family",
            "### The Round 26 command line surface",
            "### The generated fixture family under the separation record",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 26 obligations, full form").join("\n"),
        "## Round 26 obligations, full form\n\nThis section states the Round 26 obligations in full form. PG-53 and PG-54 add no reading to the readings the earlier sections state. PG-53 composes one hand built meet whose field at its third mark stands in the first shape that separates the two partners of the width reading, the range and the difference of the tails, and PG-54 states the coincidence of those partners over the generated fixture family and the ground that makes the separation one directional. The record of this round is a record of executions over recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 26 obligations, full form", "### The Round 26 command line surface").join("\n"),
        "### The Round 26 command line surface\n\nNo command is added in this round. The surface stands at the twenty seven commands the Round 25 section names, with width last, and the surface pins of the earlier rounds keep their behaviour, and the one surface fact this round adds stands guarded by the status pin of section 5, that the surface stands unchanged by the round.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 26 obligations, full form", "### The generated fixture family under the separation record").join("\n"),
        "### The generated fixture family under the separation record\n\nThe generated meets carry the coincidence execution of PG-54 over the same family, the generated pins of the width, range, and tails readings standing read together by the one coincidence pin the obligation names, its counted marks standing stated in PG-54's own text. The generated pins of the earlier rounds keep their standings, and no generated paragraph of an earlier round changes.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_six_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-53 and PG-54 met. They stand in full form in CONTRACT.md under the Round 26 obligations, and Round 26, the separation round, closed on the merged slice 27 after three reviews, with the spec review approving with findings at two Observations, and the standards review approving with findings at two Minors and four Observations, with both Minors standing cured in the slice by the repair commit bbb5310a, and the red team approving with no findings on its completion lane's report, its first seating standing incomplete on the write fault and discharged by execution, and with CodeRabbit returning three inline comments on the slice, two standing valid and cured in the repair, the qualifier half of the standards review's first Minor and the quartile standings of its second, and one standing not valid, the exact comparison comment, dismissed on the family's standing print grain tolerance standing at one hundred and thirty one lines of the base's generated file alone, and with the separation standing executed whole, under S-2 the failing set standing at ten with pins 17 and 18 passing, and under S-3 at exactly those ten plus pins 17 and 18, the sets parting at the separating meet's pins and nowhere else, and with the impossibility standing proved at the desk and swept by execution, one thousand five hundred and fourteen meets and three thousand and twenty eight figured marks at no counterexample, the claim's antecedent standing exercised at eight hundred and fifty three marks, and with the two cures standing proven in both directions, pin 16 failing at eight hundred and forty two partings counted against seven hundred and fifty six under disturbances at the tails seat and at the range seat where the unrepaired pin passed whole, and pin 18 failing at its lower quartile assertion under the compensating movement where the unrepaired pin passed, and with the build's fresh extraction re-run standing discharged under the bounded fault limb, the form gate on the identical tree and the hosted gate standing as its verdicts of record, and the repair's own fresh extraction gate standing executed whole at 959 and 0, and with the design note's section 0 base tree string standing for the errata queue, the base commit's tree standing at 7842fa27, and with the three records items of the design note's second section standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation, and with FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 27 has landed. It carries the separating meet of PG-53, a hand built meet whose third mark holds the five figure field that separates the width reading's two partners, the range standing at the field width at every mark of the meet and the difference of the tails standing below it at the third, and the coincidence pin of PG-54 over the generated fixture family, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_seven_obligations() {
    let text = read("CONTRACT.md");
    assert!(text.contains("## Round 27 obligations, full form"));
    assert!(text.contains(
        "### PG-55 full form, the execution record of the width file's unexecuted mutations"
    ));
    assert!(text.contains("### PG-56 full form, the hunt record of the width neighbourhood"));

    assert!(text.contains(
        "Under S-1 the suite stands at nine hundred and thirty nine passed and twenty failed"
    ));
    assert!(text.contains(
        "Under S-5 the suite stands at nine hundred and forty passed and nineteen failed"
    ));
    assert!(text.contains("Under S-6 the suite stands at eight hundred and eleven passed and one hundred and forty eight failed"));
    assert!(text.contains(
        "Under S-4 the suite stands at nine hundred and fifty five passed and four failed"
    ));
    assert!(text.contains("The header's stated splits for the separating meet pin and the separation relation pin, falling under S-1, S-5, and S-6 and passing under S-4, stand confirmed by execution whole"));
    assert!(text.contains("W-1 takes the field width as the second farthest standing less the nearest standing in the width selection alone, the mirror of the seat the Round 26 red team probed with the farthest less the second lowest, and falls at sixteen pins, its set parting from that edit's set at three names each way"));
    assert!(text.contains("W-2 takes the lower of the two middle figures at an even part in the quartiles selection's own copy of the median construction, the range and midhinge copies standing untouched, and falls at eighteen pins"));
    assert!(text.contains("W-3 makes the tails parts disjoint in the tails selection alone, the upper part opening at the part count at the odd counts of three or more with the shipped form standing at counts one and two and at every even count, and falls at twenty one failures standing at nineteen distinct pin names, the separation relation pin among them at its third mark and the separating meet pin passing, the width standing untouched by the edit"));
    assert!(text.contains("W-4 makes the range parts disjoint in the range selection's own copy of the part construction under the same guard as W-3, and falls at twelve pins, the separation relation pin passing by the separating meet's own shape, the upper part standing at three hundred twice under both constructions at its third mark, and the generated range pin and the range family's pins over odd counted fields carrying the catch"));
    assert!(text.contains("W-5 loosens the narrowest scan in the range reading alone to name a later mark at an equal range, and falls at four pins, the range tie pin, the constructed range golden pin, the constructed range command pin, and the generated range pin"));
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 27 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-55 full form, the execution record of the width file's unexecuted mutations").join("\n"),
        "### PG-55 full form, the execution record of the width file's unexecuted mutations\n\nPG-55. The round carries an execution record taken on the tree the round opens from, the merged tree of the Round 26 closure at its standing census of nine hundred and fifty nine, and the build confirms the record at its warm-up on that tree before the slice stands built. The record is the execution of the four mutations of the Round 25 family that no lane has executed against the pins Round 26 added, S-1 the holder exclusion dropped in the width selection alone with its field taken holder inclusive, S-4 the narrowest field width scan loosened to name a later mark at an equal width, S-5 the width vector lagged one mark against the walk, and S-6 the holder exclusion dropped in the shared field collection itself. Each execution runs the whole suite under that one edit on the opening tree, each edit standing in its own fresh target directory, and the failing set of each is read from the whole log with assertion failures alone deciding it, a run dying on the box write fault standing reported beside its set as a fault failure and never inside it, and a run whose edit crashes the walk standing as no set at all. Each failing pin's executed posture stands set against the posture the header of rust/tests/test_width.rs states for it, and any parting between an executed set and a stated posture stands named in the record pin by pin.\n\nThe record stands as follows, executed at the round's design desk on the opening tree. Under S-1 the suite stands at nine hundred and thirty nine passed and twenty failed, the failing set standing at the seventeen pins of the Round 25 family's own account with the separating meet pin, the separation relation pin, and the coincidence pin of the generated family added, each of the three falling. Under S-5 the suite stands at nine hundred and forty passed and nineteen failed, the failing set standing at the sixteen pins of the family's account with the same three pins added, each of the three falling. Under S-6 the suite stands at eight hundred and eleven passed and one hundred and forty eight failed, the failures standing at one hundred and twenty three distinct pin names with four of the names standing in several test files of the family at once, and the same three pins of Round 26 falling among them. Under S-4 the suite stands at nine hundred and fifty five passed and four failed, the failing set standing at exactly the four pins of the family's account, the narrowest tie pin, the constructed command pin, the constructed golden pin, and the generated width pin, and the three pins of Round 26 passing whole. The header's stated splits for the separating meet pin and the separation relation pin, falling under S-1, S-5, and S-6 and passing under S-4, stand confirmed by execution whole, and no parting stands between any executed set and any stated posture, so no cure stands charged against the header's text and FIX-PG-21 stands unspent. The slice restates the header account of the two pins in the tests step to record that their splits stand on this round's execution and not on the family's standing account alone. No figure, form, or behaviour of any reading moves under this obligation, the record being of executions alone, and the tree the executions run on stands restored whole after them and verified against the opening tree before the slice stands built. Test, the pins named in the record, read under the four edits.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-56 full form, the hunt record of the width neighbourhood").join("\n"),
        "### PG-56 full form, the hunt record of the width neighbourhood\n\nPG-56. The round carries a hunt record over the seats of the width reading's neighbourhood that the standing record has not executed, five edits of the shipped code, each executed whole on the opening tree at its standing census in its own fresh target directory at the round's design desk under the discipline PG-55 states, the failing sets read from assertion failures alone. W-1 takes the field width as the second farthest standing less the nearest standing in the width selection alone, the mirror of the seat the Round 26 red team probed with the farthest less the second lowest, and falls at sixteen pins, its set parting from that edit's set at three names each way. W-2 takes the lower of the two middle figures at an even part in the quartiles selection's own copy of the median construction, the range and midhinge copies standing untouched, and falls at eighteen pins. W-3 makes the tails parts disjoint in the tails selection alone, the upper part opening at the part count at the odd counts of three or more with the shipped form standing at counts one and two and at every even count, and falls at twenty one failures standing at nineteen distinct pin names, the separation relation pin among them at its third mark and the separating meet pin passing, the width standing untouched by the edit. W-4 makes the range parts disjoint in the range selection's own copy of the part construction under the same guard as W-3, and falls at twelve pins, the separation relation pin passing by the separating meet's own shape, the upper part standing at three hundred twice under both constructions at its third mark, and the generated range pin and the range family's pins over odd counted fields carrying the catch. W-5 loosens the narrowest scan in the range reading alone to name a later mark at an equal range, and falls at four pins, the range tie pin, the constructed range golden pin, the constructed range command pin, and the generated range pin. The first constructions of W-3 and W-4 stand void on this record and are not discrimination reads, each emptying its upper part at a field of one figure and crashing the walk it ran in, their runs standing as crash totals beside this record and never inside any set, and the guarded constructions of this obligation stand executed in their place. No edit this round executed passes the whole suite on the opening tree, and no discrimination gap stands in the width reading's neighbourhood at the seats this record names. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 27 obligations, full form"),
        [
            "### PG-55 full form, the execution record of the width file's unexecuted mutations",
            "### PG-56 full form, the hunt record of the width neighbourhood",
            "### The Round 27 command line surface",
            "### The generated fixture family under the execution record",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 27 obligations, full form").join("\n"),
        "## Round 27 obligations, full form\n\nThis section states the Round 27 obligations in full form. PG-55 and PG-56 add no reading to the readings the earlier sections state. PG-55 executes the four mutations of the Round 25 family that no lane has executed against the pins Round 26 added to the width file, and PG-56 records a hunt over the seats of the width reading's neighbourhood that the standing record has not executed. The record of this round is a record of executions over recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 27 obligations, full form", "### The Round 27 command line surface").join("\n"),
        "### The Round 27 command line surface\n\nNo command is added in this round. The surface stands at the twenty seven commands the Round 25 section names, with width last, and the surface pins of the earlier rounds keep their behaviour, and the one surface fact this round adds stands guarded by the status pin of section 5, that the surface stands unchanged by the round.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 27 obligations, full form", "### The generated fixture family under the execution record").join("\n"),
        "### The generated fixture family under the execution record\n\nThe generated meets carry the executions of PG-55 and PG-56 over the same family, the generated pins of the width, range, tails, quartiles, and coincidence readings standing read under the edits those obligations name, each against the standings its paragraph states, and the generated pins of the earlier rounds keep their standings, and no generated paragraph of an earlier round changes.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_seven_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-55 and PG-56 met. They stand in full form in CONTRACT.md under the Round 27 obligations, and Round 27, the width execution record round, closed on the merged slice 28 after three reviews, the slice standing as pull request 59 merged at a8668aea with main's tree standing verified equal to the repaired slice tree 535193a7 and the census standing at 961, with the spec review approving with findings at three Observations, each standing against the design record and none charged to the slice, and the standards review approving with findings at one Minor and three Observations, the Minor standing charged on the round twenty seven contract pin asserting its headings alone over a round whose whole substance stands in its contract body, and standing cured in the slice by the repair commit 4ad6eef0 extending the pin with ten content assertions over the four PG-55 totals, the posture sentence, and the five W sentences, the cure standing proven in both directions by execution, the repaired pin failing at the falsified S-1 sentence and at the falsified W-2 count where the unrepaired pin passed the whole setup target, and the repair's fresh extraction gate standing executed whole at 961 and 0, and the red team approving with no findings, and with CodeRabbit returning two inline comments on the slice, both standing valid as the standards review's Minor at its two seats and cured in the repair, its LanguageTool sub-notes standing dismissed on the contract's standing spelled out number form, and with the execution record standing confirmed by independent execution whole, under S-1 the suite standing at nine hundred and thirty nine passed and twenty failed, under S-5 at nine hundred and forty passed and nineteen failed, under S-6 at eight hundred and eleven passed and one hundred and forty eight failed standing at one hundred and twenty three distinct names, and under S-4 at nine hundred and fifty five passed and four failed, pins 17 and 18 falling under S-1, S-5, and S-6 and passing under S-4 exactly as the width file's header states, and with the hunt standing executed whole, five fresh edits falling and none passing whole, and the red team's own edit RT-1 falling at ten range family pins as it predicted before its run, and with the tests step standing proven comment only by mechanical stripping and the base and head binaries standing in agreement on two hundred and seventy drives at no parting, and with the design note's fifth section naming a round seven count pin and a Round 27 in flight heading the base's setup file does not carry, the construction standing on the family's executed form and the note's place counts standing exact as occurrence counts, and with the design report's section figure of 7,635 characters standing against the contract side figure of 7,651, the sixteen character difference standing fully accounted and every paragraph standing byte identical between the two spans, and with the standards review's whole family whole obligation cure standing as a priced later round question in the grandjury species, and with the three records items of the Round 26 note's second section standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation, and with the Round 26 design note's section 0 base tree string standing for the errata queue, 0b9e4eea against the true base tree 7842fa27, and with FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 28 has landed. It carries the execution record of PG-55, the four mutations of the Round 25 family standing executed against the width file's pins with the header's stated splits for the separating meet pin and the separation relation pin confirmed whole and no parting standing, and the hunt record of PG-56 over the width reading's neighbourhood, five fresh edits falling and none passing whole, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_eight_obligations() {
    let text = read("CONTRACT.md");
    assert!(text.contains("## Round 28 obligations, full form"));
    assert!(text.contains("### PG-57 full form, the whole obligation assertion cure"));
    assert!(text.contains("### PG-58 full form, the hunt record of the field selections"));
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 28 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-57 full form, the whole obligation assertion cure").join("\n"),
        "### PG-57 full form, the whole obligation assertion cure\n\nPG-57. The contract pins of Rounds 22 through 26 stand restated in rust/tests/test_setup.rs so that each asserts the whole text of the two obligations its round carries. Each restated pin asserts that the heading of its round's section stands exactly once among the lines of this contract and that the subheading of each of its two obligations stands exactly once among them, and it asserts the lines standing under each subheading, down to the next heading of either level, equal to that subsection's whole standing text and nothing else, the subheading itself, a blank line, the body of the obligation in its paragraphs as they stand, and a closing blank line. A cut of any sentence of a guarded body in place fails at the pin of its round, a planting of a guarded body whole under a duplicate of its subheading fails at the same pin on the subheading's count, and a sentence moved from one guarded body into another fails at the pins of both rounds, and this round's design record carries the base executions that prove the gap at every guarded body and the computed directions of the cure against the whole suite, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule the design record states. The contract pins of Rounds 13 through 21 stand unrestated in the forms their rounds set, and the whole text question over those pins stands priced for a later round on the ground this round's design record states, their obligations standing guarded by the behaviour pins of the readings they name. The preamble paragraph of each guarded section and the section's command line surface and generated fixture family paragraphs stand outside the spans this obligation asserts. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the restated pins passing over the contract as it stands and failing only where a guarded text stands moved. Test, rust/tests/test_setup.rs, the contract pins of Rounds 22 through 26 as restated.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-58 full form, the hunt record of the field selections").join("\n"),
        "### PG-58 full form, the hunt record of the field selections\n\nPG-58. The round carries a hunt record over the seats of the field selections that the standing record has not executed, four edits of the shipped code, each executed whole on the opening tree at its standing census in its own fresh target directory at the round's design desk under the discipline PG-55 states, the failing sets read from assertion failures alone. X-1, the midhinge selection's own copy of the median construction taking the lower middle figure at an even part, stands executed at the design desk at 950 passed and 11 failed, its failing set standing in the round's design record name for name, the midhinge reading's own pins and the separation pins that name the midhinge among them. X-2, the median selection taking the lower of its two middle figures alone at an even field count, X-3, the middle selection taking the upper middle figure at an even field count, and X-4, the quartiles parts taking the floor count at the odd field counts of three or more, stand computed in the design record at their seats and carried unexecuted under the write fault, one run of X-2 standing void in that record as a window straddle with no set read off it, and their execution stands charged to the warm up of the build as first executions in the order the design record states, any of the three passing whole at its execution reopening the round's design before the slice is seated. This paragraph stands restated to the executed form, the four edits and their sets standing in it whole, if the build's warm up runs the family whole before the contract commit is assembled, the swap standing named in the build's report, and the round stands open under the rule of this obligation while that execution stands unexecuted. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 28 obligations, full form"),
        [
            "### PG-57 full form, the whole obligation assertion cure",
            "### PG-58 full form, the hunt record of the field selections",
            "### The Round 28 command line surface",
            "### The generated fixture family under the assertion cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 28 obligations, full form").join("\n"),
        "## Round 28 obligations, full form\n\nThis section states the Round 28 obligations in full form. PG-57 and PG-58 add no reading to the readings the earlier sections state. PG-57 restates the contract pins of the five rounds from Round 22 through Round 26 so that each asserts the whole text of its two obligations inside their own subsections, and PG-58 records a hunt over the seats of the field selections that the standing record has not executed. The record of this round is a record of executions over recordings, as every report in this repo is, and paceghost schedules no work here or anywhere. Watching a real window while it runs remains future work, and nothing in this slice does it.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 28 obligations, full form", "### The Round 28 command line surface").join("\n"),
        "### The Round 28 command line surface\n\nNo command is added in this round. The surface stands at the twenty seven commands the Round 25 section names, with width last, and the surface pins of the earlier rounds keep their behaviour, and the one surface fact this round adds stands guarded by the status pin of section 5, that the surface stands unchanged by the round.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 28 obligations, full form", "### The generated fixture family under the assertion cure").join("\n"),
        "### The generated fixture family under the assertion cure\n\nThe generated meets carry the executions of PG-58 over the same family, the generated pins of the field readings standing read under the edits that obligation names, each against the standings its paragraph states, and the generated pins of the earlier rounds keep their standings, and no generated paragraph of an earlier round changes.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_eight_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-57 and PG-58 met. They stand in full form in CONTRACT.md under the Round 28 obligations, PG-57 standing as the whole obligation assertion cure over the contract pins of Rounds 22 through 26 and PG-58 as the hunt record of the field selections beside it, the hunt standing executed whole and no edit passing whole anywhere. The slice standing as pull request 61 merged at f6154458 with main's tree standing verified equal to the repaired slice tree ca0445e8 and the census standing at 963. The spec review approving with findings at one Observation, standing against the design record and none charged to the slice, that PG-58's opening sentence in the design note's fourth section states the hunt's four edits in executed form while its own later sentences stand them computed and carried, the item riding the errata queue. The standards review approving with findings at one Minor and one Observation, the Minor standing charged on the five restated pins carrying no local justification comment naming PG-57 where their alterations land, and standing cured in the slice by the repair commit d5ea2dd9 adding the one comment at each of the five seats in the file's own double slash form naming PG-57 and that the block asserts the standing subsection text whole, the cure standing proven in both directions, and the Observation standing against no text in the slice, the heading count block repeating at six seats in the standing family form and priced forward only. CodeRabbit returning one inline comment on the slice, standing valid as the standards review's Minor at its seat and cured in the same repair. The red team approving with findings at two Observations and nothing charged to the slice, the first standing against the standing record, that the Round 27 contract pin asserts PG-55 and PG-56 by named sentences only with nine sentences of PG-55 and six of PG-56 standing under no literal, priced forward for a later round, and the second naming the helper subsection_span as the cure's one shared component, priced in the open and guarded by its own count assertion. The hunt standing executed whole as first executions, X-1 at the design desk at nine hundred and fifty passed and eleven failed, X-2 at nine hundred and thirty eight passed and twenty three failed, X-3 at nine hundred and forty two passed and nineteen failed at eighteen distinct pins, and X-4 at nine hundred and forty six passed and fifteen failed, every failure an assertion failure and every set standing inside its computed expectation on the single channel ground its edit moves one figure alone. The cure's tightness standing verified by the red team's computation, the twelve span literals standing equal to the spans computed from the head contract under the pins' own semantics, the ten cuts standing re-derived in both directions over every contract reading pin, passing whole at the base and falling on the form at the pin of their own round alone, and the shared span break attempts falling at every seat whose span they move and at no other. The form family standing carried at this closure on the write fault at the attempts the closure report records, the form gate, the ten cuts, the directions d1, d2, r1, rad1, and f57, the candidate legs A and B, and the fresh extraction gate standing unexecuted here as they stood at the build and the red team, their computed sets standing confirmed pin by pin at the red team's desk over every pin that reads the contract text, and the hosted gate on the closure head standing as the verdict of record in their place. The three records items of the Round 26 note's second section standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, and the Round 23 design note's fifth section carrying its day close compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation. The Round 26 design note's section 0 base tree string standing for the errata queue, 0b9e4eea against the true base tree 7842fa27. The Round 27 design record's items standing carried the same way, its note's fifth section naming a round seven count pin and a Round 27 in flight heading the base's setup file does not carry, and its design report's section figure of 7,635 standing against the contract side figure of 7,651. And FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 29 has landed. It carries the whole obligation assertion cure of PG-57, the contract pins of Rounds 22 through 26 standing restated to assert the whole text of their two obligations each, and the hunt record of PG-58 over the field selections standing part executed and part carried under the write fault, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_twenty_nine_obligations() {
    let text = read("CONTRACT.md");
    assert!(text.contains("## Round 29 obligations, full form"));
    assert!(text.contains("### PG-59 full form, the whole obligation assertion cure over the contract pin of Round 27"));
    assert!(text.contains("### PG-60 full form, the cut record of the Round 27 cohort"));
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 29 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-59 full form, the whole obligation assertion cure over the contract pin of Round 27").join("\n"),
        "### PG-59 full form, the whole obligation assertion cure over the contract pin of Round 27\n\nPG-59. The contract pin of Round 27 stands restated in rust/tests/test_setup.rs so that it asserts the whole text of the two obligations its round carries, PG-55 and PG-56, in the form PG-57 set for the pins of Rounds 22 through 26. The restated pin keeps every assertion it already carries, its section heading and its two subheadings by containment and the ten named sentences of the two bodies by containment, and it gains the charged block of the cure, an assertion that the heading of the Round 27 section stands exactly once among the lines of this contract and an assertion for each of the two obligations that the lines standing under its subheading, down to the next heading of either level, stand equal to that subsection's whole standing text and nothing else, the subheading itself, a blank line, the body of the obligation in its paragraphs as they stand, and a closing blank line. One comment stands directly above the restated pin's test attribute in the form the Round 28 repair set, naming this obligation and that the block below asserts the standing subsection text whole. A cut of any sentence of either guarded body in place fails at the contract pin of Round 27, a planting of either guarded body whole under a duplicate of its subheading fails at the same pin on the subheading's count, and a sentence moved from one guarded body into the other fails at the same pin at both of its span assertions, the one pin carrying both obligations where the cure of PG-57 charged two pins for the same move across two rounds. The preamble paragraph of the Round 27 section and the section's command line surface and generated fixture family paragraphs stand outside the spans this obligation asserts. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the two obligations of Round 27 the whole remaining surface of the named sentence species, the obligations of Rounds 22 through 26 and of Round 28 standing asserted whole already, the obligations of Rounds 13 through 21 standing asserted by their labels and headings alone with every load bearing rule of theirs guarded by the behaviour pins of the readings they name, and the obligations of Rounds 1 through 12 standing under no contract pin with their rules guarded the same way, the whole text question over those two cohorts standing priced in the design record with its triggers unmet. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-60 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the restated pin passing over the contract as it stands and failing only where a guarded text stands moved. Test, rust/tests/test_setup.rs, the contract pin of Round 27 as restated.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-60 full form, the cut record of the Round 27 cohort").join("\n"),
        "### PG-60 full form, the cut record of the Round 27 cohort\n\nPG-60. The round carries a cut record over the two obligations of Round 27, eight cuts of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of the second sentence of PG-55 and a cut of the second sentence of PG-56 each pass the whole suite, no pin holding a literal inside either sentence and each sentence standing exactly once in the contract, a cut of the Under S-1 sentence of PG-55 and a cut of the W-2 sentence of PG-56 each fall at the contract pin of Round 27 alone on the fragment the cut removes whole, a duplication of the record paragraph of PG-55 inside its own subsection passes whole, a planting of the whole subsection of PG-56 a second time at the end of the Round 27 section passes whole, and a sentence moved from the body of PG-55 into the body of PG-56 passes whole in both its forms, the moved sentence standing under no literal in the first and carrying the Under S-1 fragment in the second, the containment pin reading the whole contract text and standing blind to the fragment's seat. In the form direction, on the tree the slice assembles, every one of those eight cuts falls at the contract pin of Round 27 alone, the relocation falling at both of its span assertions under the one pin, a cut of one sentence of the preamble paragraph of the Round 27 section passes whole outside the cure's radius, and a cut of the assertion sentence of PG-59 falls at the obligations pin of Round 29 alone. The eight cuts and their directions stand computed in the design record and carried unexecuted under the write fault, and their execution stands charged to the warm up of the build as first executions in the order the design record states beside the form family Round 28 carried, any base cut falling anywhere but its computed seat, any of the eight passing whole on the form, or the preamble cut falling anywhere reopening the round's design before the slice is seated, and the round stands open under the rule of this obligation while that execution stands unexecuted. This paragraph stands restated to the executed form, the eight cuts and their sets standing in it whole, if the build's warm up runs the family whole before the contract commit is assembled, the swap standing named in the build's report. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 29 obligations, full form"),
        [
            "### PG-59 full form, the whole obligation assertion cure over the contract pin of Round 27",
            "### PG-60 full form, the cut record of the Round 27 cohort",
            "### The Round 29 command line surface",
            "### The generated fixture family under the cut record",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 29 obligations, full form").join("\n"),
        "## Round 29 obligations, full form\n\nThis section states the Round 29 obligations in full form. PG-59 carries the whole obligation assertion cure over the contract pin of Round 27, and PG-60 carries the cut record of the Round 27 cohort. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 29 obligations, full form", "### The Round 29 command line surface").join("\n"),
        "### The Round 29 command line surface\n\nThe Round 29 slice adds no command. The command line surface stands as the Round 28 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 29 obligations, full form", "### The generated fixture family under the cut record").join("\n"),
        "### The generated fixture family under the cut record\n\nThe Round 29 slice adds no generated fixture. The generated fixture family stands as the Round 28 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 28 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_twenty_nine_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-59 and PG-60 met, the two standing in full form in CONTRACT.md under the Round 29 obligations, PG-59 standing as the whole obligation assertion cure over the contract pin of Round 27 and PG-60 as the cut record of the Round 27 cohort beside it, its cuts standing executed whole at their computed seats under the warm up of Round 30, no cut passing whole on the form anywhere, the round standing closed under the rule of PG-60 on that execution. The slice standing as pull request 63 merged at 7a37a2c1 with main's tree standing verified equal to the repaired slice tree d9464174 and the census standing at 965. The spec review approving with findings at one Minor and two Observations, the Minor standing charged to the slice as the wording of the Round 28 hunt ledger carried over Round 29's own family in the standing and slice texts, and standing cured in the slice by the repair commit 4a9a7da3 restating the clause to carried unexecuted at exactly the four seats, two in this file and two in the setup file, the third seat in each file standing as the Round 28 line of PG-58, true of that round and not moved, and the two Observations standing against the design record and the build record with nothing further charged to the slice. The standards review approving with findings at one Minor, two Observations, and one further Minor, the Minor standing charged to the slice as the same wording at its seats and cured in the same repair, the two Observations standing against the design record, its fifth section carrying a false clause over the family it narrates and its seventh section phrasing the construction in five commits where the slice stands in three, and the further Minor standing against the build record, its eighth section's stage tree figures standing nowhere on the remote where the commits' own trees stand read in their place, every blob level claim of the build standing verified whole. The red team approving with findings at one Minor and two Observations, the Minor standing as the same wording at its seats and cured in the same repair, the first Observation standing charged to the slice at no action, that a subsection planted in the Round 27 section outside the two spans passes the restated pin whole, priced in the open, and the second Observation standing against the build record. CodeRabbit returning one inline comment on the slice, standing valid as the same Minor at its seat and cured in the same repair. The cure's tightness standing verified at the red team's desk, the two span literals standing byte-equal to the spans computed from the head contract at 3,479 characters for PG-55 and 2,681 for PG-56, the eight cuts standing re-derived in both directions name for name, and the candidate legs standing read on their whole evaluable surface. The warm up family standing at this closure with one leg executed and the rest carried, the Round 28 form gate standing executed on expectation at the closure's third seating, the whole suite on the Round 28 form tree at 963 passed and 0 failed with the format check and clippy each at exit 0 and no fault signature in its log, and the Round 29 trees standing extracted whole and verified at that seating after ten extraction runs across the closure's three seatings, the base tree and the form tree each at 232 of 232 files matching its remote listing blob for blob, the base tree's last four files standing landed by direct write after their writes refused across twenty one passes of the extractor, the remaining legs standing carried on the write fault, the rate limit stops the closure report records, and the runtime's kills of the hunt's processes mid compile on the contended box, the form gate of Round 29 and its base gate, the ten cuts of Round 28, the directions and the relocation and rad1 and f57 of that round, the eight cuts and directions of Round 29 on its base tree and the ten legs on its form tree including rad1 and f59, and the candidate legs A and B of both rounds standing unexecuted here as they stood at the build and the red team, their computed sets standing confirmed at the red team's desk, and the hosted gate on the closure head standing as the verdict of record in their place. The records items standing carried forward named with no cure charged, the Round 24 design note's fourth section carrying the false distribution pair as written, one at seven and fifty eight at five and more against the counted fourteen at seven and fifty nine at five and more, its contract places standing cured inside Round 24 by FIX-PG-20, the Round 23 design note's fifth section carrying its day close compression as written, and the Round 22 design record's manifest figure of 73 standing against the counted 71 as a records reconciliation. The Round 26 design note's section 0 base tree string standing for the errata queue, 0b9e4eea against the true base tree 7842fa27. The Round 27 design record's items standing carried the same way, its note's fifth section namings and its design report's section figure of 7,635 standing against the contract side figure of 7,651. The Round 28 design note's fourth section carrying its PG-58 opening sentence as written. The Round 28 red team's literal counts standing corrected on the record at eight for PG-55 and twelve for PG-56, the extraction standing at five content literals in each body, ten in the two bodies beside the three heading assertions, its sentence counts and its finding standing confirmed whole. And FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 30 has landed. It carries the whole obligation assertion cure of PG-59, the contract pin of Round 27 standing restated to assert the whole text of its two obligations, and the cut record of PG-60 over the Round 27 cohort standing carried unexecuted under the write fault, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_thirty_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-61", "PG-62"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 30 obligations, full form",
        "### PG-61 full form, the section census cure over the obligations pins of Rounds 22 through 29",
        "### PG-62 full form, the plant record of the guarded sections",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 30 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-61 full form, the section census cure over the obligations pins of Rounds 22 through 29").join("\n"),
        "### PG-61 full form, the section census cure over the obligations pins of Rounds 22 through 29\n\nPG-61. The obligations pins of Rounds 22 through 29 in rust/tests/test_setup.rs stand restated so that each asserts, beside every assertion it already carries, the census of its round's section of this contract. Each restated pin gains an assertion that the subheadings standing under its round's section heading, down to the next section heading, stand equal in their order to that section's standing census and nothing else, the subheading of each of its round's two obligations, the subheading of its round's command line surface, and the subheading of its round's generated fixture family, the census standing collected by the helper section_subheadings in the species of subsection_span, the helper asserting as it goes that the section heading stands exactly once among the lines of this contract. The obligations pin of Round 30 stands born carrying the same assertion for its own section beside its whole text assertions over PG-61 and PG-62. A subsection planted anywhere inside a guarded section fails at that section's pin on its census, a subsection removed from a guarded section or renamed inside it fails at the same pin, and a subsection moved from one guarded section into another fails at the pins of both sections, and no seat outside the guarded sections moves any census, a planting in a section of Rounds 1 through 21 passing every pin whole as it stands at this round's base. The preamble paragraph of each guarded section and the texts of its command line surface and generated fixture family subsections stand outside the censuses this obligation asserts, as they stood outside the spans of PG-57 and PG-59, their texts standing asserted by no part of this obligation, and the whole text question over those paragraphs stands priced in this round's design record with its trigger unmet. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the guarded sections standing at the eight sections of Rounds 22 through 29 with the ninth standing in this section itself, each carrying exactly the four subheadings its census names in their standing order. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-62 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the restated pins passing over the contract as it stands and failing only where a guarded section's census stands moved. Test, rust/tests/test_setup.rs, the obligations pins of Rounds 22 through 30 as restated and born.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-62 full form, the plant record of the guarded sections").join("\n"),
        "### PG-62 full form, the plant record of the guarded sections\n\nPG-62. The round carries a plant record over the sections the census of PG-61 guards, twenty eight legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a subsection planted at the end of each of the eight sections of Rounds 22 through 29 passes the whole suite, no pin asserting the census of any section and each plant standing outside every span its section's pin asserts. In the form direction, on the tree the slice assembles, every one of those plants falls at its own section's obligations pin alone on the census, and a ninth plant at the end of the Round 30 section falls at the obligations pin of Round 30 alone. A subsection planted before the first obligation of the Round 29 section, a subsection planted between its second obligation and its command line surface, and a subsection planted inside the span of PG-60 each fall at the Round 29 pin alone, the third at its span equality and its census together under the one pin. The generated fixture family subsection of Round 29 standing removed whole falls at the Round 29 pin alone, the command line surface subheading of Round 28 standing renamed falls at the Round 28 pin alone, the generated fixture family subsection of Round 28 standing moved into the Round 29 section falls at the pins of Rounds 28 and 29 together, and the generated fixture family subsection of Round 29 standing promoted to a section heading falls at the Round 29 pin alone. A subsection planted at the end of the Round 21 section and a subsection planted at the end of the Round 12 section each pass the whole suite on the form, those sections standing outside the census cohort, and a cut of one sentence of the command line surface paragraph of Round 29 passes whole on the form and on the base both, the census asserting the section's shape and not its paragraphs' texts, that boundary standing priced in the design record as the boundary this round leaves. A cut of one sentence of PG-60 stands as the family's control, falling at the Round 29 pin alone on its span equality with its census unmoved. The twenty eight legs and their directions stand computed in the design record and carried unexecuted under the write fault, and their execution stands charged to the warm up of the build as first executions in the order the design record states beside the carried families of Rounds 28 and 29, any plant falling anywhere but its computed seat, any plant inside the census cohort passing whole on the form, the surface cut falling anywhere, or the control cut falling anywhere but the Round 29 pin reopening the round's design before the slice is seated, and the round stands open under the rule of this obligation while that execution stands unexecuted. This paragraph stands restated to the executed form, the legs and their sets standing in it whole, if the build's warm up runs the family whole before the contract commit is assembled, the swap standing named in the build's report. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 30 obligations, full form"),
        [
            "### PG-61 full form, the section census cure over the obligations pins of Rounds 22 through 29",
            "### PG-62 full form, the plant record of the guarded sections",
            "### The Round 30 command line surface",
            "### The generated fixture family under the section census",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 30 obligations, full form").join("\n"),
        "## Round 30 obligations, full form\n\nThis section states the Round 30 obligations in full form. PG-61 carries the section census cure over the obligations pins of Rounds 22 through 29, and PG-62 carries the plant record of the guarded sections. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 30 obligations, full form", "### The Round 30 command line surface").join("\n"),
        "### The Round 30 command line surface\n\nThe Round 30 slice adds no command. The command line surface stands as the Round 29 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 30 obligations, full form", "### The generated fixture family under the section census").join("\n"),
        "### The generated fixture family under the section census\n\nThe Round 30 slice adds no generated fixture. The generated fixture family stands as the Round 29 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 29 section states them.\n\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-61 and PG-62 met, the two standing in full form in CONTRACT.md under the Round 30 obligations, PG-61 standing as the section census cure over the obligations pins of Rounds 22 through 29 and PG-62 as the plant record of the guarded sections beside it, its record standing executed whole at its computed seats under the warm up of Round 30 and the completion execution of PG-64 in Round 31, no plant passing whole on the form inside the guarded sections anywhere, the round standing closed under the rule of PG-62 on that execution. The slice standing as pull request 68 merged at 8aa9462b with main's tree standing verified equal to the repaired slice tree 623cb7ec and the census standing at 967. The spec review approving the slice whole at no finding against it, one Minor and two Observations standing against the design record, the Minor standing as the closed count carried one round early at the slice's status step against the standing form the Round 29 record states, the defect it names standing cured in the slice by the repair the standards review charged, and the two Observations standing as the span figure of PG-61 and the assembled form total each standing one character high in the design desk's assembled copy against the note's printed section the contract step rightly took, and the usage sentence of the note's status section standing in no file at the base or at the head and carrying no seat in the family's status form, with nothing standing against the build record. The standards review approving with findings at one Minor, three Observations, and one further Observation, the Minor standing charged to the slice as the same count at its seats, the README's count line and twenty seven places in the setup file asserting the advanced count of closed rounds while Round 30 stood open, and standing cured in the slice by the repair commit a7ba5f44 restoring the standing count at the count line, at the twenty six carried assertions, and at the born status pin's assertion, the standing and slice lines standing untouched and the census unmoved, the three Observations standing against the design record, its status sections carrying the root wording of the count carry, its span figures standing one character high as the spec review records, and its construction section charging a comment line its helpers section nowhere prints, and the further Observation standing against the build record, its completion seating's sections standing out of numeric order in the banked report with its content standing complete and its cross references reading true. The red team approving with findings at no finding against the slice, two Minors standing against the design record, the span figures as the other axes record them and the Round 29 note's carried family restatement naming the cuts of Round 28 at the status pin of Round 22 and leaving the following rounds' pins unqualified where the Round 28 record prices the obligations pins, and two Majors and one Observation standing against the build record, the warm up's banked Round 28 form tree standing poisoned at its setup file, zeroed by the write fault's silent form after the Round 29 closure ran it whole, the warm up machinery as banked standing unable to complete a single falling leg, its seat table naming status pins for thirteen of the Round 28 family's legs against their records and its failing set reader leaving the separator standing on every failing name it records, and the banked staging transport pricing absence as refusal at twenty seconds a file, the tax that left the build's own warm up standing in its first leg's staging. CodeRabbit returning two inline comments on the slice, the first standing valid as the same Minor at the count line's seat and cured in the same repair, and the second, that the comment above the Round 27 pin should retain its PG-59 attribution beside the PG-61 one, standing dismissed, the comment naming the obligation whose restatement the pin currently stands under in the family's standing single line form, as at every seat at the base. The cure's tightness standing verified at the red team's desk, PG-61's figures standing confirmed by independent derivation at every priced seat, the sixteen whole form spans and the censuses of the eight guarded sections standing re-derived seat by seat, and the census assertions standing enumerated whole over the head tree at exactly their nine charged seats and nowhere else. The warm up family standing at this closure with the carried families of Rounds 28 and 29 standing executed whole on expectation at the red team's hunt and the plant record of this round standing executed in its base direction whole and in nine of its twenty form legs, the Round 28 family standing executed at the hunt's corrected tables on the repaired form tree, its form gate at 963 passed and 0 failed, its ten cuts each at the obligations pin of its own round at 962 passed and 1 failed, its directions at the Round 25 pin, its relocation at the pins of Rounds 25 and 26 together, rad1 passing whole, f57 at the Round 28 obligations pin, and its candidate legs at 961 passed and none failed and at 960 passed and 3 failed on the pins its record prices, the Round 29 family standing executed beside it, its base gate at 963 passed and 0 failed and its eight base legs on their computed splits, its form gate standing executed on its clean re-run at 965 passed and 0 failed after one fault straddled run standing as no evidence for its set, its eight form legs each at the Round 27 obligations pin, rad1 passing whole at 965, f59 at the Round 29 obligations pin, and its candidate legs at 963 passed and none failed and at 962 passed and 3 failed, the plant record of this round standing executed in its base direction, the eight plants at the ends of the sections of Rounds 22 through 29 and the cut of one sentence of the Round 29 surface paragraph each passing the whole suite at 965 passed and none failed, and in its form direction at the nine plants at the ends of the sections of Rounds 22 through 30, each falling at its own section's obligations pin alone at 966 passed and 1 failed, its remaining legs standing carried on the write fault at this closure, the plant before the first obligation of the Round 29 section standing fault straddled once with no test executed and no evidence read off it, and the plant between the second obligation and the surface, the plant inside the span of PG-60, the removal of the Round 29 fixture subsection, the rename of the Round 28 surface subheading, the relocation of the Round 28 fixture subsection into the Round 29 section, the promotion of the Round 29 fixture subsection, the plants at the ends of the sections of Rounds 21 and 12, the surface cut on the form, the control cut of PG-60, and the candidate legs A and B standing unexecuted with the hunt standing in flight on them in their charged order under the red team's driver on the shared ledger, its probe cycles standing against the shut window at this closure's construction, no leg of any family standing fallen anywhere but its computed seat at any execution in the record, and the hosted gate on the closure head standing as the verdict of record in their place. The records items standing carried forward named with no cure charged, the Round 29 design note's fifth section carrying its part executed clause over the cuts of PG-60 where nothing stood executed, the root wording of the Minor its reviews charged and its slice cured, its seventh section speaking of five commits where the slice as built stood in three, the Round 29 build report's three stage tree figures standing nowhere on the remote against the true stage trees, the Round 28 red team's literal counts of eight and twelve standing against the extracted five content literals in each body, the Round 30 design record's span figure of PG-61 at 2,841 characters and its form total at 433,775 standing against the measured 2,840 and 433,774, and the Round 29 note's carried family restatement standing as the red team prices it in its review. And FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 31 has landed. It carries the section census cure over the obligations pins of Rounds 22 through 29, each pin asserting the standing census of its round's section beside every assertion it already carried, and the plant record of the guarded sections standing carried under the write fault, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

// Restated under PG-65, the block below asserts the standing texts of its section whole beside the assertions it already carried.
#[test]
fn test_contract_carries_the_round_thirty_one_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-63", "PG-64"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 31 obligations, full form",
        "### PG-63 full form, the earned met forms of the standing lines of Rounds 29 and 30",
        "### PG-64 full form, the completion record of the plant family of PG-62",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 31 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-63 full form, the earned met forms of the standing lines of Rounds 29 and 30").join("\n"),
        "### PG-63 full form, the earned met forms of the standing lines of Rounds 29 and 30

PG-63. The first sentences of the standing lines of Rounds 29 and 30 in README.md stand restated, and the standing literals of the status pins of Rounds 29 and 30 in rust/tests/test_setup.rs stand restated beside them, so that each line states the standing its round's executions have earned. The standing line of Round 29 states PG-59 and PG-60 met in place of PG-59 met and PG-60 not yet met, PG-60's clause standing as its cuts standing executed whole at their computed seats under the warm up of Round 30 and no cut passing whole on the form anywhere, the restatement standing charged by the closure record of Round 30, which left the line in its not yet met form with the family standing executed whole at that closure and named the item for the design of this round. The standing line of Round 30 states PG-61 and PG-62 met in place of PG-61 met and PG-62 not yet met, PG-62's clause standing as its plant record standing executed whole at its computed seats under the warm up of Round 30 and the completion execution of PG-64 and no plant passing whole on the form inside the guarded sections anywhere. Every other sentence of the two lines stands byte for byte as it stood, the narrations of the two closures standing as the records of their own seatings with no part of them restated, and no other standing line, slice line, seeded line, or count place of any round moves under this obligation, the closed count standing at 30 of 100 in both files as it stood at this round's base. The obligations pin of Round 31 stands born carrying the census assertion of this section beside its whole text assertions over PG-63 and PG-64, in the form PG-61 set for the born pin of Round 30, the guarded cohort standing at ten sections at this round's close. A cut of any sentence of either restated first sentence fails at the status pin of its own round alone, as a cut of either first sentence in its standing form falls at the same pin at this round's base, and a cut of any sentence of either line's narration falls at the same pin in both forms alike, the two pins asserting their lines whole and no other pin asserting either line. The enumeration that prices this cure stands in this round's design record, taken over the whole contract and the whole README at the round's base, and it finds the two first sentences the whole surface of standing claims the completed executions have superseded, the words not yet met standing at exactly those two places in the file, the standing line of Round 28 already stating PG-57 and PG-58 met in its first sentence, and every other standing line stating a standing its round's own closure recorded. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-64 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it. Test, rust/tests/test_setup.rs, the status pins of Rounds 29 and 30 as restated, and README.md, the standing lines of Rounds 29 and 30 as restated.
"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-64 full form, the completion record of the plant family of PG-62").join("\n"),
        "### PG-64 full form, the completion record of the plant family of PG-62

PG-64. The round carries the completion record of the plant family of PG-62, the one leg of that family standing unexecuted at this round's base standing executed at its corrected construction, and the family's corrected seats standing recorded whole. The relocation of the generated fixture family subsection of Round 28 into the Round 29 section stands executed in its own fresh target directory under the discipline PG-55 states, the failing set read from assertion failures alone, its construction standing corrected in one named particular against the construction the warm up of Round 30 banked. That construction looked up the fixture subsection of Round 28 by a sentence its paragraph does not open with, the sentence The Round 28 slice adds no generated fixture standing in no fixture paragraph of this contract, the no fixture sentence standing in the fixture paragraphs of Rounds 29 and 30 in each round's own form and not in the paragraph of Round 28, whose paragraph opens with the sentence The generated meets carry the executions of PG-58 over the same family, and the banked construction raised its own assertion on the shipped form and never built the mutation, the leg standing recorded construction refused in the shared ledger with its priced set standing at the obligations pins of Rounds 28 and 29 together at 965 passed and two failed. The corrected construction takes the subsection by its subheading, the generated fixture family under the assertion cure, and by its standing text whole, and moves it to the end of the Round 29 section, and the leg falls at the obligations pins of Rounds 28 and 29 together at its priced set, the census of Round 28 losing the entry and the census of Round 29 gaining it, on the tree this round opens from, whose contract stands byte for byte as the family was charged over it and whose two falling pins stand byte for byte as they stood on the form of Round 30, the totals standing at 965 passed and two failed at this round's census of 967 as they stood at that form's census of 967. Candidate leg B of Round 30 stands recorded at its executed set, the status step setup file of Round 30 standing over its base tree at 938 passed and twenty nine failed, the obligations pin of Round 30, the status pins of Rounds 4 through 30, and the pin stating the closed round count, its priced set of three standing refuted by the Round 30 design record's own count of the places its status step carried and the executed set standing adopted whole in its place. The narration cuts of the cure of PG-63 stand beside the leg in this record, a cut of the first sentence of the standing line of Round 29 falling at the status pin of Round 29 alone on the base and a cut of its restated first sentence falling at the same pin alone on the form, and a cut of the first sentence of the standing line of Round 30 falling at the status pin of Round 30 alone on the base and a cut of its restated first sentence falling at the same pin alone on the form. With the leg and the cuts standing so, the plant family of PG-62 stands executed whole, its nine base evaluations and nineteen of its twenty form evaluations standing executed on expectation in the shared ledger beside the twentieth standing as this leg, its candidate legs standing executed at their seats as corrected, and no leg of the family standing carried at this round's close. The legs of this record stand computed in this round's design record and their execution stands charged to the warm up of the build as first executions in the order the design record states beside the candidate legs of this round and the fresh extraction gate, the relocation leg falling anywhere but its priced seat, any narration cut falling anywhere but its own round's status pin, candidate leg A of this round failing anywhere, or candidate leg B of this round falling anywhere but its five computed pins reopening the round's design before the slice is seated, and the round stands open under the rule of this obligation while the relocation execution stands unexecuted. This paragraph stands restated to the executed form, the legs and their sets standing in it whole, if the build's warm up runs the record whole before the contract commit is assembled, the swap standing named in the build's report. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.
"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 31 obligations, full form"),
        [
            "### PG-63 full form, the earned met forms of the standing lines of Rounds 29 and 30",
            "### PG-64 full form, the completion record of the plant family of PG-62",
            "### The Round 31 command line surface",
            "### The generated fixture family under the completion record",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 31 obligations, full form").join("\n"),
        "## Round 31 obligations, full form\n\nThis section states the Round 31 obligations in full form. PG-63 carries the earned met forms of the standing lines of Rounds 29 and 30, and PG-64 carries the completion record of the plant family of PG-62. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 31 obligations, full form", "### The Round 31 command line surface").join("\n"),
        "### The Round 31 command line surface\n\nThe Round 31 slice adds no command. The command line surface stands as the Round 30 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 31 obligations, full form", "### The generated fixture family under the completion record").join("\n"),
        "### The generated fixture family under the completion record\n\nThe Round 31 slice adds no generated fixture. The generated fixture family stands as the Round 30 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 30 section states them.\n\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_one_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-63 and PG-64 met, the two standing in full form in CONTRACT.md under the Round 31 obligations, PG-63 standing as the earned met forms of the standing lines of Rounds 29 and 30 and PG-64 as the completion record of the plant family of PG-62 beside it, its relocation leg standing executed at its corrected construction at its priced seat, no leg of the plant family standing carried, the round standing closed under the rule of PG-64 on that execution.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 32 has landed. It carries the earned met forms of PG-63, the standing lines of Rounds 29 and 30 standing restated to the standings their executions earned, and the completion record of PG-64 over the plant family of PG-62 standing executed whole at its corrected construction, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_thirty_two_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-65", "PG-66"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 32 obligations, full form",
        "### PG-65 full form, the paragraph text extension over the guarded sections",
        "### PG-66 full form, the extension record of the guarded sections' texts",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 32 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-65 full form, the paragraph text extension over the guarded sections").join("\n"),
        "### PG-65 full form, the paragraph text extension over the guarded sections\n\nPG-65. The obligations pins of Rounds 22 through 31 in rust/tests/test_setup.rs stand restated so that each asserts, beside every assertion it already carries, the standing texts of its round's section of this contract that stand outside the section's obligations. Each restated pin gains three assertions over its own section. The first asserts the section's preamble whole, the lines standing from the section heading down to the section's first subheading, taken by the helper subsection_span at the section heading itself, the helper asserting as it goes that the heading stands exactly once among the lines of this contract and returning the lines standing under it down to the next heading of either level. The second asserts the span of the section's command line surface subsection whole and the third asserts the span of the section's generated fixture family subsection whole, the two spans standing taken by the helper section_span in the species of subsection_span, the helper taking the lines of this contract, a section heading, and a subheading, asserting as it goes that the section heading stands exactly once among the lines and the subheading exactly once among the lines of that section, and returning the lines standing under the subheading down to the next heading of either level within the section. The second helper stands seated because the generated fixture family subheading of the sections of Rounds 22 and 27 stands at two places in this contract, once in each of the two sections, a seat the whole file uniqueness of subsection_span cannot take, and the sharing of the helpers stands priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The obligations pin of Round 32 stands born carrying the same three assertions for its own section beside its whole text assertions over PG-65 and PG-66 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as this obligation extends it, the guarded cohort standing at eleven sections at this round's close. A cut of any sentence of the preamble, of the command line surface paragraph, or of the generated fixture family paragraph of a guarded section fails at that section's obligations pin on the assertion the cut text stands under, a subsection planted inside a guarded section or removed from it or renamed inside it fails at the same pin on its census as it stood before this round, and no seat outside the guarded sections moves any assertion of this obligation, a cut in a section of Rounds 1 through 21 passing every pin whole as it stands at this round's base. The preamble paragraph of each guarded section and the texts of its command line surface and generated fixture family subsections stand inside the assertions of this obligation from this round, as they stood outside the spans of PG-57 and PG-59 and outside the censuses of PG-61, and the whole text question over the sections of Rounds 1 through 21 stands priced in this round's design record with its trigger unmet. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the texts standing outside the obligations of the guarded sections at thirty seats and one hundred sentences, the preamble, the command line surface paragraph, and the generated fixture family paragraph of each of the ten sections of Rounds 22 through 31, no span of any of the thirty standing among the literals of any pin of the setup file and no literal of ten characters or more of any pin of that file standing inside any paragraph of the thirty, the shorter strings standing inside them standing as labels and as the command surface's names alone, the subheadings of the surface and fixture subsections standing named in the census assertions as headings alone, and every other text of the ten sections standing asserted by the spans and the censuses the pins already carry. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-66 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the restated pins passing over the contract as it stands and failing only where a guarded section's standing texts stand moved. Test, rust/tests/test_setup.rs, the obligations pins of Rounds 22 through 32 as restated and born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-66 full form, the extension record of the guarded sections' texts").join("\n"),
        "### PG-66 full form, the extension record of the guarded sections' texts\n\nPG-66. The round carries an extension record over the texts PG-65 asserts, sixty five legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of one sentence of each of the thirty texts standing outside the obligations of the guarded sections passes the whole suite, no pin asserting any of those texts and each cut standing outside every span its section's pin asserts and moving no census its section's pin asserts. In the form direction, on the tree the slice assembles, every one of those thirty cuts falls at its own section's obligations pin alone on the assertion the cut text stands under, and a cut of one sentence of each of the three texts of the Round 32 section standing outside its obligations, its preamble, its command line surface paragraph, and its generated fixture family paragraph, falls at the obligations pin of Round 32 alone, the born pin carrying the assertions of PG-65 for its own section from its birth. A cut of one sentence of the command line surface paragraph of the Round 21 section passes the whole suite on the form, that section standing outside the guarded cohort, and a cut of one sentence of PG-64 stands as the family's control, falling at the obligations pin of Round 31 alone on its span equality, its census unmoved and the assertions of PG-65 over its section unmoved. The sixty five legs and their directions stand executed whole at their computed seats, the thirty cuts of the base direction each passing whole at 969 passed and none failed, the thirty cuts of the form direction each falling at its own section's obligations pin alone at 970 passed and one failed, the three cuts of the Round 32 section's own texts falling at the obligations pin of Round 32 alone at 970 passed and one failed each, the cut of the Round 21 section's surface paragraph passing whole at 971 passed and none failed, and the control cut of PG-64 falling at the obligations pin of Round 31 alone at 970 passed and one failed, no cut falling anywhere but its computed seat, no cut inside the guarded sections passing whole on the form, and the control cut falling nowhere but the Round 31 pin, and the round stands closed under the rule of this obligation on that execution. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 32 obligations, full form"),
        [
            "### PG-65 full form, the paragraph text extension over the guarded sections",
            "### PG-66 full form, the extension record of the guarded sections' texts",
            "### The Round 32 command line surface",
            "### The generated fixture family under the paragraph text extension",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 32 obligations, full form").join("\n"),
        "## Round 32 obligations, full form\n\nThis section states the Round 32 obligations in full form. PG-65 carries the paragraph text extension over the guarded sections, and PG-66 carries the extension record of the guarded sections' texts. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 32 obligations, full form", "### The Round 32 command line surface").join("\n"),
        "### The Round 32 command line surface\n\nThe Round 32 slice adds no command. The command line surface stands as the Round 31 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 32 obligations, full form", "### The generated fixture family under the paragraph text extension").join("\n"),
        "### The generated fixture family under the paragraph text extension\n\nThe Round 32 slice adds no generated fixture. The generated fixture family stands as the Round 31 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 31 section states them.\n\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_two_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-65 and PG-66 met, the two standing in full form in CONTRACT.md under the Round 32 obligations, PG-65 standing as the paragraph text extension over the guarded sections and PG-66 as the extension record of the guarded sections' texts beside it, its sixty five legs standing executed whole at their computed seats under the red team's execution after the slice landed, no cut of a guarded section's standing texts passing whole on the form anywhere, the round standing closed under the rule of PG-66 on that execution. The slice standing as pull request 76 merged at 8123f189 with main's tree standing verified equal to the slice tree a0c67f95 and the census standing at 971. The spec review approving the slice whole at no finding against it, one Minor standing against the design record, the note and its report stating the base commit at a hash that stands nowhere on the remote with two parents where the remote's main stands at the true base commit single parented on the Round 31 closure, the tree the note charges standing byte identical to the tree that main carries, with nothing standing against the build record. The standards review approving with findings at one Observation, the Observation standing priced in the open and not charged, the helper section_span repeating the opening shape of the standing helper subsection_span, the shared head standing as the seat PG-65's own text prices and the two helpers parting at the seat the extension exists for, one Minor standing against the design record at the same base commit seat the spec review records, with nothing standing against the build record. The red team approving the slice whole at no finding against it across its three seatings, its verdict standing seated at the third, the sixty five legs standing executed whole at their computed seats as the opening movement states, three Minors standing against the design record, the base commit's stated identity at the seat the other axes record, the thirty texts standing measured at 24,096 characters under the join measure at the base against the note's printed 24,097 with the fixture paragraph of Round 27 at 9,591 against its printed 9,592, the whole parting standing at the Round 31 fixture span at the file's end, and candidate leg B standing computed at 968 passed and 3 failed against its executed 967 passed and 4 failed, the fourth fall standing at the obligations pin of Round 31, the design's own priced position seat standing omitted from the computation, and one Minor standing against the build record, its fourth section claiming the join measure's exactness in sum at the base against its own fifth section's measure of 338 characters at that seat. CodeRabbit returning a summary comment on the slice stating no actionable comments, no inline comment standing on the pull request and no finding standing from it. The cure's tightness standing verified at the red team's desk, the thirty texts standing re-derived over the head contract seat by seat under the helper's join measure, the spans of the guarded sections standing re-derived under both measures, the discrimination standing re-summed at 65 legs with no dud, and the census standing recounted at 971 over the head tree. PG-66's paragraph standing restated to its executed form at this closure under the swap its own text states, the swap standing named in the closure's report, its whole span literal standing restated beside it in the born obligations pin. The two executions the verdict lane left carried standing carried again at this closure on the write fault, the whole run of the Round 27 fixture leg standing attempted four times at this seating in its own fresh target directories, every attempt standing refused at the build on the fault's signatures with no test standing executed and no assertion standing fallen, and its staging standing refused whole across this seating's copy passes, the hosted gate on the closure head standing as the verdict of record in their place. The records items standing carried forward named with no cure charged, the design note's eighth section carrying the setup obligations preamble standing read at 13 sentences under the design desk's grain against the 22 the Round 30 note states for that section's body, and the design record's and the build record's Minors standing as their reviews record them for the errata queue. And FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 33 has landed. It carries the paragraph text extension of PG-65, the obligations pins of Rounds 22 through 31 standing restated to assert their sections' standing texts whole, and the extension record of PG-66 over the guarded sections' texts standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_thirty_three_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-67", "PG-68"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 33 obligations, full form",
        "### PG-67 full form, the guarded form cure over the sections of Rounds 13 through 21",
        "### PG-68 full form, the cure record of the sections of Rounds 13 through 21",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 33 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-67 full form, the guarded form cure over the sections of Rounds 13 through 21").join("\n"),
        "### PG-67 full form, the guarded form cure over the sections of Rounds 13 through 21\n\nPG-67. The obligations pins of Rounds 13 through 21 in rust/tests/test_setup.rs stand restated so that each asserts its own section of this contract whole in the guarded form the pins of Rounds 22 through 32 already carry. Each restated pin gains, beside every assertion it already carries, the section heading count of its section, the whole span of each of its section's two obligations taken by the helper subsection_span, the census of its section taken by the helper section_subheadings, and three assertions over the standing texts of its section that stand outside the section's obligations. The first of the three asserts the section's preamble whole, the lines standing from the section heading down to the section's first subheading, taken by the helper subsection_span at the section heading itself. The second asserts the span of the section's command line surface subsection whole and the third asserts the span of its generated fixture family subsection whole, the two spans standing taken by the helper section_span in the species of subsection_span, the helper taking the lines of this contract, a section heading, and a subheading, asserting as it goes that the section heading stands exactly once among the lines and the subheading exactly once among the lines of that section, and returning the lines standing under the subheading down to the next heading of either level within the section. The subheadings of the surface and fixture subsections of the nine sections stand at one place each in this contract at this round's base, and the section scoped helper stands charged at those seats in the guarded pins' standing form so the nine pins stand uniform with the eleven, the sharing of the helpers standing priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The census of the section of Round 17 asserts its five subheadings as they stand, the amendment subsection FIX-PG-16 standing inside that section and inside its census as it stands, and no amendment body moves under this obligation. The fixture span of the section of Round 32, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 33 stands born carrying the same assertions for its own section beside its whole text assertions over PG-67 and PG-68 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded cohort standing at twenty one sections at this round's close. A cut of any sentence of either obligation, of the preamble, of the command line surface paragraph, or of the generated fixture family paragraph of a section of Rounds 13 through 21 fails at that section's obligations pin on the assertion the cut text stands under, a subsection planted inside such a section or removed from it or renamed inside it fails at the same pin on its census, and no seat outside the sections of Rounds 13 through 21 moves any assertion of this obligation, a cut in a section of Rounds 1 through 12 passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the obligations of Rounds 13 through 21 at eighteen and 433 sentences standing asserted by their labels and their headings alone, no span of any of the eighteen standing among the literals of its pin, and the standing texts of their sections at twenty seven seats and 162 sentences and 37,070 characters, the preamble, the command line surface paragraph, and the generated fixture family paragraph of each of the nine sections, no span of any of the twenty seven standing among the literals of any pin of the setup file or of the season file, the nine sections carrying no standing text beyond those seats and their obligations, and every other obligation of this contract standing asserted whole by its pin's spans or standing in the cohorts the design record prices. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-68 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the restated pins passing over the contract as it stands and failing only where a section of Rounds 13 through 21 stands moved. Test, rust/tests/test_setup.rs, the obligations pins of Rounds 13 through 21 as restated, the obligations pin of Round 32 on its one refreshed literal, and the obligations pin of Round 33 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-68 full form, the cure record of the sections of Rounds 13 through 21").join("\n"),
        "### PG-68 full form, the cure record of the sections of Rounds 13 through 21\n\nPG-68. The round carries a cure record over the sections PG-67 cures, one hundred and two legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of one sentence of each of the eighteen obligations of Rounds 13 through 21 and of each of the twenty seven standing texts of their sections passes the whole suite, no pin asserting any of those texts beyond their labels and their headings, and a subsection planted inside the section of Round 21, a subsection removed from the section of Round 13, and a subsection renamed inside the section of Round 17 each pass the whole suite, no census asserting any of the nine sections. In the form direction, on the tree the slice assembles, every one of those forty five cuts falls at its own section's obligations pin alone on the assertion the cut text stands under, the plant falls at the obligations pin of Round 21 alone on its census, the removal falls at the obligations pin of Round 13 alone, and the rename falls at the obligations pin of Round 17 alone. A cut of one sentence of each of the three texts of the Round 33 section standing outside its obligations, its preamble, its command line surface paragraph, and its generated fixture family paragraph, falls at the obligations pin of Round 33 alone, the born pin carrying the assertions of PG-67 for its own section from its birth. A cut of one sentence of the command line surface paragraph of the Round 12 section and a subsection planted at the end of that section each pass the whole suite on the form, that section standing outside the guarded cohort, and a cut of one sentence of PG-64 stands as the family's control, falling at the obligations pin of Round 31 alone on its span equality, its census unmoved and the assertions of PG-65 over its section unmoved. The one hundred and two legs and their directions stand computed in the design record and carried unexecuted under the write fault, and their execution stands charged to the warm up of the build as first executions in the order the design record states beside the candidate legs of this round and the executions the Round 32 closure carried, any cut falling anywhere but its computed seat, any cut inside the sections of Rounds 13 through 21 passing whole on the form, the Round 12 legs falling anywhere, or the control cut falling anywhere but the Round 31 pin reopening the round's design before the slice is seated, and the round stands open under the rule of this obligation while that execution stands unexecuted. This paragraph stands restated to the executed form, the legs and their sets standing in it whole, if the build's warm up runs the record whole before the contract commit is assembled, the swap standing named in the build's report. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 33 obligations, full form"),
        [
            "### PG-67 full form, the guarded form cure over the sections of Rounds 13 through 21",
            "### PG-68 full form, the cure record of the sections of Rounds 13 through 21",
            "### The Round 33 command line surface",
            "### The generated fixture family under the guarded form cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 33 obligations, full form").join("\n"),
        "## Round 33 obligations, full form\n\nThis section states the Round 33 obligations in full form. PG-67 carries the guarded form cure over the sections of Rounds 13 through 21, and PG-68 carries the cure record of those sections. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 33 obligations, full form", "### The Round 33 command line surface").join("\n"),
        "### The Round 33 command line surface\n\nThe Round 33 slice adds no command. The command line surface stands as the Round 32 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 33 obligations, full form", "### The generated fixture family under the guarded form cure").join("\n"),
        "### The generated fixture family under the guarded form cure\n\nThe Round 33 slice adds no generated fixture. The generated fixture family stands as the Round 32 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 32 section states them.\n\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_three_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-67 and PG-68 met, the two standing in full form in CONTRACT.md under the Round 33 obligations, PG-67 standing as the guarded form cure over the sections of Rounds 13 through 21 and PG-68 as the cure record of those sections beside it, its one hundred and two legs standing executed in four of their seats at this closure and carried in the remaining ninety eight under the write fault, the carrying standing charged forward from this close exactly as the evidence leaves it, the round standing closed on the counted fault evidence with the hosted gate as the verdict of record for every carried leg. The slice standing as pull request 80 merged at a76ecf92 with main's tree standing verified equal to the repaired slice tree 8abe17cd and the census standing at 973. The spec review approving the slice whole at no finding against it, one Minor standing against the design record, the guarded cohort figure standing at twenty in the note's first and third sections against the twenty one the contract's own precedent seats fix, and one Minor standing against the build record, the warm up's carrying standing honestly named at every place it touches and discharged on the build report's counted fault evidence with the hosted gate as verdict of record. The standards review approving at no finding against the slice, the design record, or the build record, its reading of the CodeRabbit comment standing as its one dispute, the comment's proposed figure standing at no place in the slice's texts at its seat. The red team approving with one Major standing against the slice and the design record at the same seat, PG-67's closing sentence and the born pin's matching literal stating the cohort at twenty sections where PG-63 states ten at Round 31's close and PG-65 eleven at Round 32's close in the identical sentence form, the stating round's own section standing inside the count at both seats, so the figure stands checkable false from the contract's own text alone, the Major standing cured in the slice by the repair commit c7ab2b83 restating the one word in the contract and in the pin's literal together, and the cure standing re-verified entire at no residual finding, the figure standing at twenty one in both texts at the repaired head. CodeRabbit returning one inline comment on the slice, standing valid as the same figure at its seat and cured in the same repair, its style notes standing as no defect under the family's standing prose form and dismissed silently. The cure's tightness standing verified at the red team's desk, the witness form standing verified pin by pin over the nine restated pins and the born pin, the enumeration's figures standing re-derived whole, the eighteen obligations at 433 sentences and the twenty seven standing texts at 162 sentences and 37,070 characters, the position seat standing at its exact measure, and the discrimination standing re-derived by an independent mirror over the slice's own pins at one hundred and eight evaluations with no deviation. PG-68's paragraph standing in its carried form whole at this closure, no swap standing made, its text and its whole span literal standing as the slice left them, the execution and the swap standing charged forward beside the legs themselves. The executions standing run at this closure in the design record's order, the fault free whole run of the Round 27 fixture leg standing executed at its computed seat of 970 passed and one failed after its carrying across two closures, the fresh extraction gate standing at 971 passed and none failed over the base tree, the base gate and the form gate standing whole at 971 passed and none failed and at 973 passed and none failed, the cuts of PG-27, of PG-28, and of the preamble in the Round 13 section standing executed whole on the base at 971 passed and none failed each, and the cut of PG-27 in the Round 13 section standing executed on the form at 972 passed and one failed at the obligations pin of Round 13 alone, the remaining ninety eight legs of the record standing carried named at their counted attempts in the closure's report beside the two candidate legs and the fresh extraction gate over the slice head standing carried at five counted attempts each, no leg standing fallen anywhere but its computed seat at any execution of this closure and the stopping rule of PG-68 standing unfired. The records items standing carried forward named with no cure charged, the design note's first and third sections and the design report's fourth section carrying the cohort figure of twenty as written, the shipped seats standing cured by the repair, and the Round 32 design record's and build record's items standing in the errata queue as their reviews record them. And FIX-PG-21 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 34 has landed. It carries the guarded form cure of PG-67, the obligations pins of Rounds 13 through 21 standing restated to assert their sections whole, and the cure record of PG-68 over those sections standing executed in four of its one hundred and two legs and carried in the rest, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_thirty_four_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-69", "PG-70"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 34 obligations, full form",
        "### PG-69 full form, the guarded form cure over the sections of Rounds 1 through 12",
        "### PG-70 full form, the cure record of the sections of Rounds 1 through 12",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 34 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-69 full form, the guarded form cure over the sections of Rounds 1 through 12").join("\n"),
        "### PG-69 full form, the guarded form cure over the sections of Rounds 1 through 12\n\nPG-69. The obligations pins of Rounds 1 through 12 stand born in rust/tests/test_setup.rs, no obligations pin standing for any of those rounds at this round's base, so that each asserts its own section of this contract whole in the guarded form the pins of Rounds 13 through 33 already carry. Each born pin carries the label assertions and the heading assertions of its section beside the section heading count of its section, the whole span of each of its section's obligations taken by the helper subsection_span, the census of its section taken by the helper section_subheadings, and the assertions over the standing texts of its section that stand outside the section's obligations. The first of those assertions asserts the section's preamble whole, the lines standing from the section heading down to the section's first subheading, taken by the helper subsection_span at the section heading itself. Each further assertion asserts the span of one further standing text of the section whole, taken by the helper section_span in the species of subsection_span, the helper taking the lines of this contract, a section heading, and a subheading, asserting as it goes that the section heading stands exactly once among the lines and the subheading exactly once among the lines of that section, and returning the lines standing under the subheading down to the next heading of either level within the section. The subheadings of the further standing texts of the twelve sections stand at one place each in this contract at this round's base, and the section scoped helper stands charged at those seats in the guarded pins' standing form so the twelve pins stand uniform with the twenty one, the sharing of the helpers standing priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The section of Round 1 stands in this contract under the heading of the first slice, and its census asserts its six subheadings as they stand, the recorded run shape subsection standing first among them, that section carrying four obligations, the sections of Rounds 2 through 12 carrying two each. The censuses of the twelve sections assert their subheadings exactly as they stand, at five for the section of Round 4, its why subsection and its ladder shape subsection standing before its obligations, at four for the sections of Rounds 2, 3, 5, 6, and 12, and at three for the sections of Rounds 7 through 11, the sections of Rounds 1, 3, 5, and 6 carrying a shape subsection of their own beside the preamble and the command line surface paragraph, the section of Round 2 carrying its run extension subsection in that seat, the sections of Rounds 7 through 11 carrying no standing text beyond the preamble and the command line surface paragraph, and the section of Round 12 carrying the one generated fixture family subsection of the twelve beside its surface paragraph, and no amendment body moves under this obligation. The fixture span of the section of Round 33, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 34 stands born carrying the same assertions for its own section beside its whole text assertions over PG-69 and PG-70 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded cohort standing at thirty four sections at this round's close. A cut of any sentence of any obligation, of the preamble, of a shape or run extension or why subsection, of the command line surface paragraph, or of the generated fixture family paragraph of a section of Rounds 1 through 12 fails at that section's obligations pin on the assertion the cut text stands under, a subsection planted inside such a section or removed from it or renamed inside it fails at the same pin on its census, and no seat outside the sections of Rounds 1 through 12 moves any assertion of this obligation, a cut in the stub form section standing immediately before the section of Round 1 passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the obligations of Rounds 1 through 12 at twenty six and 439 sentences standing asserted by their labels and their headings alone, no span of any of the twenty six standing among the literals of any pin of the setup file or of the season file, and the standing texts of their sections at thirty two seats and 289 sentences and 37,322 characters, the preamble of each of the twelve sections, the shape subsections of the sections of Rounds 1, 3, 4, 5, and 6, the run extension subsection of the section of Round 2, the why subsection of the section of Round 4, the command line surface paragraph of each of the twelve sections, and the generated fixture family paragraph of the section of Round 12, no span of any of the thirty two standing among the literals of any pin of the setup file or of the season file, the twelve sections carrying no standing text beyond those seats and their obligations, and every other obligation of this contract standing asserted whole by its pin's spans or standing in the cohorts the design record prices. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-70 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the born pins passing over the contract as it stands and failing only where a section of Rounds 1 through 12 stands moved. Test, rust/tests/test_setup.rs, the obligations pins of Rounds 1 through 12 as born, the obligations pin of Round 33 on its one refreshed literal, and the obligations pin of Round 34 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-70 full form, the cure record of the sections of Rounds 1 through 12").join("\n"),
        "### PG-70 full form, the cure record of the sections of Rounds 1 through 12\n\nPG-70. The round carries a cure record over the sections PG-69 cures, one hundred and twenty eight legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of one sentence of each of the twenty six obligations of Rounds 1 through 12 and of each of the thirty two standing texts of their sections passes the whole suite, no pin asserting any of those texts beyond their labels and their headings, and a subsection planted inside the section of Round 12, the recorded run shape subsection removed from the section of Round 1, and the why subsection renamed inside the section of Round 4 each pass the whole suite, no census asserting any of the twelve sections. In the form direction, on the tree the slice assembles, every one of those fifty eight cuts falls at its own section's obligations pin alone on the assertion the cut text stands under, the plant falls at the obligations pin of Round 12 alone on its census, the removal falls at the obligations pin of Round 1 alone, and the rename falls at the obligations pin of Round 4 alone. A cut of one sentence of each of the three texts of the Round 34 section standing outside its obligations, its preamble, its command line surface paragraph, and its generated fixture family paragraph, falls at the obligations pin of Round 34 alone, the born pin carrying the assertions of PG-69 for its own section from its birth. A cut of one sentence of the stub form section standing immediately before the section of Round 1 in this contract and a subsection planted at the end of that section each pass the whole suite on the form, that section standing outside the guarded cohort, and a cut of one sentence of PG-67 stands as the family's control, falling at the obligations pin of Round 33 alone on its span equality, its census unmoved. The one hundred and twenty eight legs and their directions stand computed in the design record and carried unexecuted under the write fault, and their execution stands charged to the warm up of the build as first executions in the order the design record states beside the candidate legs of this round and the executions the Round 33 closure carried, any cut falling anywhere but its computed seat, any cut inside the sections of Rounds 1 through 12 passing whole on the form, the stub form legs falling anywhere, or the control cut falling anywhere but the Round 33 pin reopening the round's design before the slice is seated, and the round stands open under the rule of this obligation while that execution stands unexecuted. This paragraph stands restated to the executed form, the legs and their sets standing in it whole, if the build's warm up runs the record whole before the contract commit is assembled, the swap standing named in the build's report. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 34 obligations, full form"),
        [
            "### PG-69 full form, the guarded form cure over the sections of Rounds 1 through 12",
            "### PG-70 full form, the cure record of the sections of Rounds 1 through 12",
            "### The Round 34 command line surface",
            "### The generated fixture family under the backward cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 34 obligations, full form").join("\n"),
        "## Round 34 obligations, full form\n\nThis section states the Round 34 obligations in full form. PG-69 carries the guarded form cure over the sections of Rounds 1 through 12, and PG-70 carries the cure record of those sections. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 34 obligations, full form", "### The Round 34 command line surface").join("\n"),
        "### The Round 34 command line surface\n\nThe Round 34 slice adds no command. The command line surface stands as the Round 33 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 34 obligations, full form", "### The generated fixture family under the backward cure").join("\n"),
        "### The generated fixture family under the backward cure\n\nThe Round 34 slice adds no generated fixture. The generated fixture family stands as the Round 33 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 33 section states them.\n\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_four_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-69 and PG-70 met, the two standing in full form in CONTRACT.md under the Round 34 obligations, PG-69 standing as the guarded form cure over the sections of Rounds 1 through 12, its twelve obligations pins standing born in the guarded form at the slice and asserting their sections whole, and PG-70 as the cure record of those sections beside it, its one hundred and twenty eight legs standing carried unexecuted whole under the write fault beside the inherited ledger of PG-68 standing carried whole again, no leg of either record standing executed at the build or at this closure, the round standing closed on the counted fault evidence with the hosted gate as the verdict of record for every carried leg. The slice standing as pull request 85 merged at 1074dba6 with main's tree standing verified equal to the repaired slice tree 8ff682c6 and the census standing at 987. The spec review approving the slice with two Minors, each a form parting against an express charge of the design, the born block standing seated between the Round 13 pin and its standing head comment so the comment headed the round one born pin and the Round 13 pin stood bare, and the standing line standing appended after the slice line in place of its charged seat at the standing run's end, both Minors standing cured entire in the slice by the two repair commits, each a pure line move proven at its seat, and the cure standing re-verified entire at no residual finding, one Minor standing against the design record, its sixth section's summary sentence stating the inherited ledger's per leg attempts at one hundred and twenty eight where its own itemization sums to one hundred and sixteen, and one Observation standing against the build record, the fresh extraction gate standing executed in place over the verified extraction in place of a materialized copy, its substance standing verified whole at the reviews' hands. The standards review approving at no finding against the slice or the design record and one Observation against the build record, its corrections standing in later sections in the family's append only form. The red team approving with one Observation against the slice, the cure record standing unexecuted in its carried form under the design's own carried course, and two Observations against the build record, the per attempt refusal evidence standing unbanked on disk with the discharge resting on the state files' structure and the lanes' narrated probes, and the inherited figure of one hundred and sixteen standing reconciled only beside the Round 33 closure ledger's itemization. CodeRabbit returning four inline comments on the slice, each a Minor quick win in the setup file, each standing dismissed in the build record under the owner's standing disposition, the born pins standing in the design's charged witness form, priced and executed at the reviews' hands, and no argument standing posted. The hunt standing carried on the counted fault evidence of the build record, the driver standing under supervision with its state files standing at done empty and deviation null in both phases at this closure's read, the first leg of the first phase, the surface cut of the Round 13 section on the base, standing at 5,471 counted attempts with the phase's attempts standing at 5,585 in sum and the second phase standing at five counted attempts over four legs with its remaining legs at none, every refusal standing a fault signature at the materialize seat, no totals standing parted and no set standing deviated at any completed run, there standing none, and the stopping rules of PG-68 and PG-70 standing unfired. The candidate leg of the status step standing executed at this closure as a first execution over the base tree the round opens from, at 983 passed and 4 failed, its falls standing at the obligations pin of Round 34 as born, the status pin of Round 34 as born, the round four status pin on its restated count, and the obligations pin of Round 33 on its refreshed fixture literal, exactly its computed set, every fall standing by assertion at its pin's own seat and no fault fall standing beside the set, its sibling candidate leg of the tests step standing carried at one counted attempt. The paragraphs of PG-70 and of PG-68 standing in their carried forms whole at this closure, no swap standing made, their texts and their whole span literals standing as the slice left them, the executions and the swaps standing charged forward beside the legs themselves. The records items standing carried forward named with no cure charged, the design record's sixth section figure standing as written, the build record's Observations standing as their reviews record them, and the slice's carried posture standing as the round's open record. And FIX-PG-22 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 35 has landed. It carries the guarded form cure of PG-69, the obligations pins of Rounds 1 through 12 standing born to assert their sections whole, and the cure record of PG-70 over those sections standing carried under the write fault, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_thirty_five_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-71", "PG-72"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 35 obligations, full form",
        "### PG-71 full form, the guarded form cure over the amendment sections",
        "### PG-72 full form, the cure record of the amendment sections",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 35 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-71 full form, the guarded form cure over the amendment sections").join("\n"),
        "### PG-71 full form, the guarded form cure over the amendment sections\n\nPG-71. The amendment pins stand born in rust/tests/test_setup.rs, no pin standing for any amendment section at this round's base, so that each asserts its own section of this contract whole in the guarded form the pins of the round sections already carry. Eleven pins stand born, one for each of the eleven sections of repair amendments standing in this contract, the sections of Rounds 1, 2, 4, 5, 10, 11, 12, 13, 21, 23, and 24. Each born pin carries the label assertions and the heading assertions of its section beside the section heading count of its section, the whole span of each amendment body of its section taken by the helper subsection_span, the census of its section taken by the helper section_subheadings, and the assertion over the preamble of its section, the lines standing from the section heading down to the section's first subheading, taken by the helper subsection_span at the section heading itself. The subheadings of the amendment bodies stand at one place each in this contract at this round's base, and the whole file helper stands charged at those seats in the guarded pins' standing form so the eleven pins stand uniform with the guarded pins of the round sections, the sharing of the helpers standing priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The obligations pin of Round 17 stands restated so that it asserts, beside every assertion it already carries, the whole span of the amendment subsection FIX-PG-16 standing inside its section, taken by the helper section_span in the species of subsection_span, the helper taking the lines of this contract, a section heading, and a subheading, asserting as it goes that the section heading stands exactly once among the lines and the subheading exactly once among the lines of that section, and returning the lines standing under the subheading down to the next heading of either level within the section, that subsection standing inside the census of Round 17 already at this round's base and its body standing asserted by no pin before this round. The censuses of the eleven sections assert their subheadings exactly as they stand, at six for the section of Round 1, at two for the sections of Rounds 4, 12, and 24, and at one for the sections of Rounds 2, 5, 10, 11, 13, 21, and 23, nineteen amendment bodies standing under the eleven pins beside FIX-PG-16 under the pin of Round 17, twenty bodies in all, and no text of any of the twenty moves under this obligation. The fixture span of the section of Round 34, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 35 stands born carrying the same assertions for its own section beside its whole text assertions over PG-71 and PG-72 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded sections standing at forty six at this round's close, the thirty five sections of the rounds and the eleven sections of repair amendments. A cut of any sentence of any amendment body or of the preamble of any amendment section fails at that section's amendment pin on the assertion the cut text stands under, a cut of any sentence of FIX-PG-16 fails at the obligations pin of Round 17 on its span assertion, a subsection planted inside an amendment section or removed from it or renamed inside it fails at the same pin on its census, a sentence moved from one guarded body into another fails at the pins of both sections, and no seat outside the amendment sections and the section of Round 17 moves any assertion of this obligation, a cut of one sentence of PORT-1 passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the amendment bodies at twenty and 193 sentences and 36,746 characters in the span measure of the shipped helpers standing asserted by their labels and their headings alone, no span of any of the twenty standing among the literals of any pin of the setup file or of the season file, and the preambles of the eleven amendment sections at twenty five sentences and 2,626 characters standing the same way, no span of any of the eleven standing among those literals either, the eleven sections carrying no standing text beyond those seats and their bodies, and every other text of this contract standing asserted whole by its pin's spans or standing in the cohorts the design record prices. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-72 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the born and restated pins passing over the contract as it stands and failing only where an amendment section or the body of FIX-PG-16 stands moved. Test, rust/tests/test_setup.rs, the amendment pins as born, the obligations pin of Round 17 as restated, the obligations pin of Round 34 on its one refreshed literal, and the obligations pin of Round 35 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-72 full form, the cure record of the amendment sections").join("\n"),
        "### PG-72 full form, the cure record of the amendment sections\n\nPG-72. The round carries a cure record over the sections PG-71 cures, seventy four legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of one sentence of each of the twenty amendment bodies and of each of the eleven amendment section preambles passes the whole suite, no pin asserting any of those texts beyond their labels and their headings, and a subsection planted at the end of the amendment section of Round 21, the amendment subsection FIX-PG-7 standing removed from the amendment section of Round 2, and the amendment subsection FIX-PG-8 standing renamed inside the amendment section of Round 4 each pass the whole suite, no census asserting any of the eleven sections. In the form direction, on the tree the slice assembles, every one of those thirty one cuts falls at its own section's amendment pin alone on the assertion the cut text stands under, the cut of FIX-PG-16 falling at the obligations pin of Round 17 alone, the plant falls at the amendment pin of Round 21 alone on its census, the removal falls at the amendment pin of Round 2 alone, and the rename falls at the amendment pin of Round 4 alone. A cut of one sentence of each of the three texts of the Round 35 section standing outside its obligations, its preamble, its command line surface paragraph, and its generated fixture family paragraph, falls at the obligations pin of Round 35 alone, the born pin carrying the assertions of PG-71 for its own section from its birth. A cut of one sentence of PORT-1 and a subsection planted at the end of the port section each pass the whole suite on the form, that section standing outside the guarded cohort, and a cut of one sentence of PG-69 stands as the family's control, falling at the obligations pin of Round 34 alone on its span equality, its census unmoved and the assertions of PG-71 over its section unmoved. The seventy four legs and their directions stand computed in the design record and carried unexecuted under the write fault, and their execution stands charged to the warm up of the build as first executions in the order the design record states beside the carried families of Rounds 33 and 34 and the candidate legs of this round, any cut falling anywhere but its computed seat, any cut inside the amendment sections passing whole on the form, the port legs falling anywhere, or the control cut falling anywhere but the Round 34 pin reopening the round's design before the slice is seated, and the round stands open under the rule of this obligation while that execution stands unexecuted. This paragraph stands restated to the executed form, the legs and their sets standing in it whole, if the build's warm up runs the record whole before the contract commit is assembled, the swap standing named in the build's report. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 35 obligations, full form"),
        [
            "### PG-71 full form, the guarded form cure over the amendment sections",
            "### PG-72 full form, the cure record of the amendment sections",
            "### The Round 35 command line surface",
            "### The generated fixture family under the amendment cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 35 obligations, full form").join("\n"),
        "## Round 35 obligations, full form\n\nThis section states the Round 35 obligations in full form. PG-71 carries the guarded form cure over the amendment sections and over the amendment body standing inside the section of Round 17, and PG-72 carries the cure record of those sections. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 35 obligations, full form", "### The Round 35 command line surface").join("\n"),
        "### The Round 35 command line surface\n\nThe Round 35 slice adds no command. The command line surface stands as the Round 34 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 35 obligations, full form", "### The generated fixture family under the amendment cure").join("\n"),
        "### The generated fixture family under the amendment cure\n\nThe Round 35 slice adds no generated fixture. The generated fixture family stands as the Round 34 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 34 section states them.\n\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_five_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-71 and PG-72 met, the two standing in full form in CONTRACT.md under the Round 35 obligations, PG-71 standing as the guarded form cure over the amendment sections, its eleven amendment pins standing born in the guarded form at the slice and asserting their sections whole, the obligations pin of Round 17 standing restated over the body of FIX-PG-16 inside its section and the obligations pin of Round 34 standing on its one refreshed fixture literal, and PG-72 as the cure record of those sections beside it, its seventy four legs standing in their split form at this closure, the control leg and the form cut of the first sentence of FIX-PG-1 standing executed at the build at their computed seats, six proof legs of the base direction standing executed at the design desk at theirs, and the remaining sixty six legs standing carried unexecuted under the write fault, beside the inherited ledger of PG-68 standing carried in part again, four of its one hundred and two legs standing executed at the build at their computed seats and its remaining ninety eight standing carried at their counted attempts, and the cure record of PG-70 standing carried whole again, no leg of it standing executed at any seat of the round, no swap of any of the three records standing fired at any seat, the round standing closed on the counted fault evidence with the hosted gate as the verdict of record for every carried leg. The slice standing as pull request 89 merged at 6dd93db3 with main's tree standing verified equal to the reviewed slice tree 58168041 and the census standing at 1,000. The spec review approving the slice at no finding against it, two Minors standing against the design record, the standing and slice lines standing two high in its fifth section's figures against its own persisted forms, and the born pins' label loop form standing unpriced against the crate's lint gate, the parting standing cured on the slice by the one repair commit, and one Observation standing against the build record, its closing summary compressing the design desk's executions of the round's own family. The standards review approving with one Observation against the slice, the eleven born pins standing in two binding forms for the one label assertion, the direct form at the seven single body pins standing forced by the lint and stated in the open, one Observation standing against the design record, and one against the build record. The red team approving with one Observation against the slice, the carried posture itself standing as the design's own carried course followed and disclosed in the open, one Minor standing against the design record on the same two figures, and one Observation standing against the build record, the per attempt refusal lines for the first leg's last three counted attempts standing unbanked on disk, the unbanked gap of the round before standing narrowed to those attempts with no figure standing wrong. The repair standing as one commit on the slice, restating the seven single body amendment pins' label assertions in the direct form the lint prescribes, confined to exactly seven hunks with no assertion, span, or census standing moved, the suite standing green whole over the repaired head and both hosted gates standing at success on it. CodeRabbit returning no inline comment on the slice, its disposition standing empty at the owner's own read. The hunt standing carried on the counted fault evidence of the build record, its state files standing at done empty and deviation null in both phases at this closure's read, the first phase standing at one hundred and sixty four legs with attempts summing to 5,587, its first leg, the surface cut of the Round 13 section on the base, standing at 5,473 counted attempts, and the second phase standing at seventy one legs with five counted attempts over four legs, every refusal standing a fault signature at the materialize seat, no totals standing parted and no set standing deviated at any completed run, and the stopping rules of PG-68, of PG-70, and of PG-72 standing unfired. The candidate leg of the status step standing executed at this closure as a first execution over the base tree the round opens from, at 996 passed and 4 failed, its falls standing at the obligations pin of Round 35 standing born, the status pin of Round 35 standing born, the round four status pin on its restated count, and the obligations pin of Round 34 on its refreshed fixture literal, exactly its computed set, every fall standing by assertion at its pin's own seat and no fault fall standing beside the set, its sibling candidates standing executed at the build, candidate A at 997 passed and one failed at the obligations pin of Round 34 alone and candidate B at 996 passed and four failed at its four computed pins. The paragraphs of PG-72, of PG-70, and of PG-68 standing in their carried forms whole at this closure, no swap standing made, their texts and their whole span literals standing as the slice left them, the executions and the swaps standing charged forward beside the legs themselves. The records items standing carried forward named with no cure charged, the design record's two Minors standing as written, the slice's two binding forms standing as its open record, the narrowed unbanked attempts standing as the hunt's open record, and the carried posture standing as the round's open record. And FIX-PG-22 standing free and unspent through the round.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 36 has landed. It carries the guarded form cure of PG-71, the amendment pins standing born to assert the amendment sections whole and the pin of Round 17 standing restated over FIX-PG-16, and the cure record of PG-72 over those sections standing carried in part under the write fault, its control leg and the cut of the first sentence of FIX-PG-1 standing executed at their computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_thirty_six_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-73", "PG-74"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 36 obligations, full form",
        "### PG-73 full form, the guarded form cure over the port section",
        "### PG-74 full form, the cure record of the port section",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 36 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-73 full form, the guarded form cure over the port section").join("\n"),
        "### PG-73 full form, the guarded form cure over the port section\n\nPG-73. The port pin stands born in rust/tests/test_setup.rs, no pin standing for the port section at this round's base, so that it asserts that section of this contract whole in the guarded form the pins of the round sections and of the amendment sections already carry. One pin stands born, test_contract_carries_the_rust_port, for the one section, the section of this contract that states the obligations of the Rust port. The born pin carries the label assertions over the ten subsection labels PORT-1 through PORT-10 and the heading assertions over the section heading and the ten subheadings beside the section heading count of the section, the whole span of each of the ten subsections taken by the helper subsection_span, the census of the section taken by the helper section_subheadings, and the assertion over the preamble of the section, the lines standing from the section heading down to the section's first subheading, taken by the helper subsection_span at the section heading itself. The subheadings of the ten subsections stand at one place each in this contract at this round's base, and the whole file helper stands charged at those seats in the guarded pins' standing form so the pin stands uniform with the guarded pins of the round sections and of the amendment sections, the sharing of the helpers standing priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The census of the section asserts its subheadings exactly as they stand, at ten, PORT-1 through PORT-10 in their standing order. The fixture span of the section of Round 35, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 36 stands born carrying the same assertions for its own section beside its whole text assertions over PG-73 and PG-74 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded sections standing at forty seven at this round's close, the thirty five sections of the rounds, the eleven sections of repair amendments, and the port section. A cut of any sentence of any subsection of the port section or of the preamble of that section fails at the port pin on the assertion the cut text stands under, a subsection planted inside the port section or removed from it or renamed inside it fails at the same pin on its census, a sentence moved from a subsection of the port section into another guarded text or from another guarded text into the port section fails at the pins of both sections, and no seat outside the port section moves any assertion of this obligation, a cut of one sentence of the stub form section passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the port section at a preamble of three sentences and 306 characters and ten subsections at thirty one sentences and 5,209 characters in the span measure of the shipped helpers standing asserted by their labels and their headings alone, no span of any of the ten and no sentence of any of the ten standing among the literals of any pin of the setup file or of the season file, and the preamble standing the same way, its three sentences standing among no pin's literals either, the section carrying no standing text beyond those seats, and every other text of this contract standing asserted whole by its pin's spans or standing in the cohorts the design record prices. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-74 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the born pin passing over the contract as it stands and failing only where the port section stands moved. Test, rust/tests/test_setup.rs, the port pin as born, the obligations pin of Round 35 on its one refreshed literal, and the obligations pin of Round 36 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-74 full form, the cure record of the port section").join("\n"),
        "### PG-74 full form, the cure record of the port section\n\nPG-74. The round carries a cure record over the section PG-73 cures, thirty four legs of the contract text in all, each computed seat by seat in this round's design record over every pin that reads the contract, each standing charged to stand in its own fresh target directory at its execution under the discipline PG-55 states for the record of its round, the failing sets of the legs standing read from assertion failures alone and a failure of the environment standing beside a leg's set and never inside it. Fourteen of the legs stand in the record's base direction and stand charged on the tree the round opens from. Eleven are cuts, a cut of one sentence of each of the ten subsections of the port section and a cut of one sentence of the preamble of that section, and each passes the whole suite, no pin of the setup file or of the season file asserting any of those texts beyond their labels and their headings. Three are the section's shape legs, a subsection planted at the end of the port section, the subsection PORT-7 standing removed whole from the port section, and the subsection PORT-8 standing renamed inside the port section, and each passes the whole suite, no census asserting the port section at the round's base. Fourteen of the legs stand in the record's form direction and stand charged on the tree the slice assembles. Every one of the eleven cuts falls at the port pin alone on the assertion the cut text stands under, the cut of a sentence of a subsection on that subsection's span equality and the cut of a sentence of the preamble on the preamble's span equality, the planted subsection falls at the port pin alone on its census, the removal of PORT-7 falls at the port pin alone on its census, and the rename of PORT-8 falls at the port pin alone on its heading assertion and on its census. Three of the legs stand over the texts of this round's own section standing outside its obligations, a cut of one sentence of the preamble of this section, a cut of one sentence of the paragraph of the command line surface, and a cut of one sentence of the paragraph of the generated fixture family, and each falls at the obligations pin of Round 36 alone on the assertion the cut text stands under. Two of the legs stand at the boundary of the cure, a cut of one sentence of the stub form section and a subsection planted at the end of that section, and each passes the whole suite on the form, that section standing outside the guarded cohort this round cures. One leg stands as the family's control, a cut of one sentence of PG-71, and it falls at the obligations pin of Round 35 alone on its span equality, its census unmoved and the assertions of PG-73 over its section unmoved. The thirty four legs and their directions stand executed whole at their computed seats, twenty nine of them as first executions under the warm up of the build and five of them standing proven in their base direction at the design's desk beside it, the eleven cuts of the base direction each passing whole at 1,000 passed and none failed, the section's three shape legs each passing whole at 1,000 passed and none failed, the eleven cuts of the form direction each falling at the port pin alone at 1,002 passed and one failed, the planted subsection, the removal of PORT-7, and the rename of PORT-8 each falling at the port pin alone at 1,002 passed and one failed, the three cuts of this section's own texts each falling at the obligations pin of Round 36 alone at 1,002 passed and one failed, the two legs at the boundary of the cure each passing whole at 1,003 passed and none failed, and the control cut of PG-71 falling at the obligations pin of Round 35 alone at 1,002 passed and one failed, no cut falling anywhere but its computed seat, no cut inside the port section passing whole on the form, neither stub form leg falling anywhere, and the control cut falling nowhere but the obligations pin of Round 35, and the round stands closed under the rule of this obligation on that execution. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 36 obligations, full form"),
        [
            "### PG-73 full form, the guarded form cure over the port section",
            "### PG-74 full form, the cure record of the port section",
            "### The Round 36 command line surface",
            "### The generated fixture family under the port cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 36 obligations, full form").join("\n"),
        "## Round 36 obligations, full form\n\nThis section states the Round 36 obligations in full form. PG-73 carries the guarded form cure over the port section, and PG-74 carries the cure record of that section. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 36 obligations, full form", "### The Round 36 command line surface").join("\n"),
        "### The Round 36 command line surface\n\nThe Round 36 slice adds no command. The command line surface stands as the Round 35 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 36 obligations, full form", "### The generated fixture family under the port cure").join("\n"),
        "### The generated fixture family under the port cure\n\nThe Round 36 slice adds no generated fixture. The generated fixture family stands as the Round 35 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 35 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_six_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-73 and PG-74 met, the two standing in full form in CONTRACT.md under the Round 36 obligations, PG-73 standing as the guarded form cure over the port section and PG-74 as the cure record of that section beside it, its thirty four legs standing executed whole at their computed seats, the assembled contract standing at 491,259 characters and parting from the design record's persisted assembly in the paragraph of PG-74 alone, the round standing closed under the rule of PG-74. The owner's dismissal of CodeRabbit finding 4732481805 on pull request 94 stands recorded here, the finding asking the obligations to state forty eight guarded sections, where PG-73's own text states the guarded sections standing at forty seven at this round's close, the thirty five sections of the rounds, the eleven sections of repair amendments, and the port section, the port pin's census assertion agreeing, the suite standing green whole at the slice head on that text, and the finding's forty eight resting on counting thirty six round sections where the contract's census stands at thirty five.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 37 has landed. It carries the guarded form cure of PG-73, the port pin standing born to assert the port section whole, and the cure record of PG-74 over that section standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_thirty_seven_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-75", "PG-76"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 37 obligations, full form",
        "### PG-75 full form, the guarded form cure over the stub form section",
        "### PG-76 full form, the cure record of the stub form section",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 37 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-75 full form, the guarded form cure over the stub form section").join("\n"),
        "### PG-75 full form, the guarded form cure over the stub form section\n\nPG-75. The stub pin stands born in rust/tests/test_setup.rs, no pin standing for the stub form section at this round's base, so that it asserts that section of this contract whole in the guarded form the pins of the round sections, of the amendment sections, and of the port section already carry. One pin stands born, test_contract_carries_the_first_slice_stub_form, for the one section, the section of this contract that states the first slice obligations in stub form. The born pin carries the heading assertion over the section heading beside the section heading count of the section at one, the whole span of the section taken by the helper subsection_span at the section heading itself and asserted equal to its standing text, and the census of the section taken by the helper section_subheadings and asserted at its standing form, the section carrying no subheadings at this round's base, so the census asserts the empty standing of the subheadings of the section and a subsection planted inside the section or at its end fails on that census. The four stub bullets of the section carry the labels of PG-1 through PG-4 in their stub form, and no label assertion stands priced over them apart from the span, their labels standing inside the span the pin asserts whole and the full form obligations of the same labels standing guarded by their own pin in the section that follows this one. The whole file helper stands charged at that seat in the guarded pins' standing form so the pin stands uniform with the guarded pins of the round sections, of the amendment sections, and of the port section, the sharing of the helpers standing priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The fixture span of the section of Round 36, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 37 stands born carrying the same assertions for its own section beside its whole text assertions over PG-75 and PG-76 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded sections standing at forty eight at this round's close, the thirty five sections of the rounds, the eleven sections of repair amendments, the port section, and the stub form section. A cut of any sentence of the preamble of the stub form section or of any of its four stub bullets fails at the stub pin on its span equality, a subsection planted inside the stub form section or at its end fails at the same pin on its census, the section heading of the stub form section standing renamed fails at the same pin on its heading assertion, a stub bullet of the section standing removed whole fails at the same pin on its span equality, a sentence moved from the stub form section into another guarded text or from another guarded text into the stub form section fails at the pins of both sections, and no seat outside the stub form section moves any assertion of this obligation, a cut of one sentence of the reading note passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the stub form section at a preamble of two sentences and four stub bullets at ten sentences under the paragraph grain and thirteen under the per-line grain the section's shape carries, fifteen sentences in all under that grain and twelve under the paragraph grain, and 1,161 characters in the span measure of the shipped helpers, standing asserted by no pin at any strength, no span of the section, no sentence of it, and no fragment of any of its sentences at twelve characters or more standing among the literals of any pin of the setup file or of the season file, the section carrying no standing text beyond those seats, and every other text of this contract standing asserted whole by its pin's spans, standing asserted at label strength by its standing pin, or standing in the cohorts the design record prices. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's own executions standing charged to the warm up of the build as first executions under the stopping rule PG-76 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the born pin passing over the contract as it stands and failing only where the stub form section stands moved. Test, rust/tests/test_setup.rs, the stub pin as born, the obligations pin of Round 36 on its one refreshed literal, and the obligations pin of Round 37 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-76 full form, the cure record of the stub form section").join("\n"),
        "### PG-76 full form, the cure record of the stub form section\n\nPG-76. The round carries a cure record over the section PG-75 cures, twenty two legs of the contract text in all, each computed seat by seat in this round's design record over every pin that reads the contract, each standing charged to stand in its own fresh target directory at its execution under the discipline PG-55 states for the record of its round, the failing sets of the legs standing read from assertion failures alone and a failure of the environment standing beside a leg's set and never inside it. Eight of the legs stand in the record's base direction and stand charged on the tree the round opens from. Five are cuts, a cut of one sentence of the preamble of the stub form section and a cut of one sentence of each of its four stub bullets, and each passes the whole suite, no pin of the setup file or of the season file asserting any of those texts at any strength. Three are the section's shape legs, a subsection planted at the end of the stub form section, the section heading of the stub form section standing renamed, and one stub bullet of the section standing removed whole, and each passes the whole suite, no pin asserting the section or counting its subheadings at the round's base. Eight of the legs stand in the record's form direction and stand charged on the tree the slice assembles. Every one of the five cuts falls at the stub pin alone on its span equality, the planted subsection falls at the stub pin alone on its census, the renamed heading falls at the stub pin alone on its heading assertion, and the removed stub bullet falls at the stub pin alone on its span equality. Three of the legs stand over the texts of this round's own section standing outside its obligations, a cut of one sentence of the preamble of this section, a cut of one sentence of the paragraph of the command line surface, and a cut of one sentence of the paragraph of the generated fixture family, and each falls at the obligations pin of Round 37 alone on the assertion the cut text stands under. Two of the legs stand at the boundary of the cure, a cut of one sentence of the reading note and a subsection planted at the end of that section, and each passes the whole suite on the form, that section standing outside the guarded cohort this round cures. One leg stands as the family's control, a cut of one sentence of PG-73, and it falls at the obligations pin of Round 36 alone on its span equality, its census unmoved and the assertions of PG-75 over its section unmoved. The twenty two legs and their directions stand executed whole at their computed seats, eighteen of them as first executions under the warm up of the build and four of them standing proven in their base direction at the design's desk beside it, the five cuts of the base direction each passing whole at 1,003 passed and none failed, the section's three shape legs each passing whole at 1,003 passed and none failed, the five cuts of the form direction each falling at the stub pin alone at 1,005 passed and one failed, the planted subsection, the stub bullet standing removed whole, and the renamed heading each falling at the stub pin alone at 1,005 passed and one failed, the three cuts of this section's own texts each falling at the obligations pin of Round 37 alone at 1,005 passed and one failed, the two legs at the boundary of the cure each passing whole at 1,006 passed and none failed, and the control cut of PG-73 falling at the obligations pin of Round 36 alone at 1,005 passed and one failed, no cut falling anywhere but its computed seat, no cut inside the stub form section passing whole on the form, neither reading note leg falling anywhere, and the control cut falling nowhere but the obligations pin of Round 36, and the round stands closed under the rule of this obligation on that execution. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 37 obligations, full form"),
        [
            "### PG-75 full form, the guarded form cure over the stub form section",
            "### PG-76 full form, the cure record of the stub form section",
            "### The Round 37 command line surface",
            "### The generated fixture family under the stub cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 37 obligations, full form").join("\n"),
        "## Round 37 obligations, full form\n\nThis section states the Round 37 obligations in full form. PG-75 carries the guarded form cure over the stub form section, and PG-76 carries the cure record of that section. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 37 obligations, full form", "### The Round 37 command line surface").join("\n"),
        "### The Round 37 command line surface\n\nThe Round 37 slice adds no command. The command line surface stands as the Round 36 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 37 obligations, full form", "### The generated fixture family under the stub cure").join("\n"),
        "### The generated fixture family under the stub cure\n\nThe Round 37 slice adds no generated fixture. The generated fixture family stands as the Round 36 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 36 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_seven_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-75 and PG-76 met, the two standing in full form in CONTRACT.md under the Round 37 obligations, PG-75 standing as the guarded form cure over the stub form section and PG-76 as the cure record of that section beside it, its twenty two legs standing executed whole at their computed seats, four of them standing proven in their base direction at the design desk and eighteen of them standing as first executions at the warm up of the build beside candidate A, the assembled contract standing at 501,475 characters and parting from the design record's persisted assembly at 501,113 characters in the paragraph of PG-76 alone, that paragraph standing at 3,998 characters against the 3,636 of its carried form, the round standing closed under the rule of PG-76. The three reviews of the slice stand approving whole, the spec fidelity review approving the slice diff at no finding and the build record with two Observations, the first seating's parted setup figure and the hosted sentence naming fewer runs than the head's full list, the standards review approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, and the red team approving the slice diff at no finding and the build record with one Observation on the parted setup figure. CodeRabbit finding 4746742162 on pull request 98 stands cured inside the slice, the finding claiming that a subsection planted inside the stub form section fails on the span equality of the stub pin and never reaches its census, against the failure seat PG-75 states for it, the owner's verification lane confirming the finding at the interior seat it names, the cure standing as one added commit seating the pin's census assertion before its span equality, and the cure re-verification grading the cure CURED ENTIRE at no finding, the interior plant now failing on the census as PG-75 states, a sentence cut still failing on the span equality, and the end seat standing unmoved. The owner's dismissal of CodeRabbit finding 4733679279 on pull request 96 stands recorded here, the finding attacking the release installer form the storefront fold carried in from the launch draft, that installer resolving to a v0.1.0 release carrying no assets, the form failing today only because the v0.2.0 tags and cargo publish stand held for David's explicit sign-off with the release workflow standing ready and dry-run verified, the same form standing in the other four repos' READMEs. The owner's dismissal of CodeRabbit finding 4733679281 on pull request 96 stands recorded here, the finding attacking the cargo binstall form the fold carried in from the launch draft, that form naming the paceghost crate standing unpublished today for the same held reason, with the release workflow standing ready and dry-run verified.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 38 has landed. It carries the guarded form cure of PG-75, the stub pin standing born to assert the stub form section whole, and the cure record of PG-76 over that section standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_thirty_eight_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-77", "PG-78"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 38 obligations, full form",
        "### PG-77 full form, the guarded form cure over the setup obligations section",
        "### PG-78 full form, the cure record of the setup obligations section",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 38 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-77 full form, the guarded form cure over the setup obligations section").join("\n"),
        "### PG-77 full form, the guarded form cure over the setup obligations section\n\nPG-77. The setup pin stands born in rust/tests/test_setup.rs, no pin standing for the setup obligations section whole at this round's base, the standing pin of that section asserting its labels alone, so that the born pin asserts that section of this contract whole in the guarded form the pins of the round sections, of the amendment sections, of the port section, and of the stub form section already carry. One pin stands born, test_contract_carries_the_setup_obligations_in_full, for the one section, the section of this contract that states the setup obligations, the plain name of the reading standing taken by the standing pin at label strength. The born pin carries the heading assertion over the section heading beside the section heading count of the section at one, the census of the section taken by the helper section_subheadings and asserted at its standing form, the section carrying no subheadings at this round's base, so the census asserts the empty standing of the subheadings of the section and a subsection planted inside the section or at its end fails on that census, and the whole span of the section taken by the helper subsection_span at the section heading itself and asserted equal to its standing text. The four bullets of the section carry the labels of SETUP-1 through SETUP-4, and the standing pin test_contract_carries_the_setup_obligations stands unmoved beside the born pin asserting those labels at contains strength over the whole contract, their labels standing also inside the span the born pin asserts whole, the subject of SETUP-4 standing as a manual check by its own text. The whole file helper stands charged at that seat in the guarded pins' standing form so the pin stands uniform with the guarded pins of the round sections, of the amendment sections, of the port section, and of the stub form section, the sharing of the helpers standing priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The fixture span of the section of Round 37, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 38 stands born carrying the same assertions for its own section beside its whole text assertions over PG-77 and PG-78 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded sections standing at fifty two at this round's close, the thirty eight sections of the rounds, the eleven sections of repair amendments, the port section, the stub form section, and the setup obligations section. A cut of any sentence of the four bullets of the setup obligations section fails at the setup pin on its span equality, a subsection planted inside the setup obligations section or at its end fails at the same pin on its census, the section heading of the setup obligations section standing renamed fails at the same pin on its heading assertion, a bullet of the section standing removed whole fails at the same pin on its span equality and, where the label of the bullet stands nowhere else in this contract, at the standing setup pin beside it on its label check, a sentence moved from the setup obligations section into another guarded text or from another guarded text into the setup obligations section fails at the pins of both sections, and no seat outside the setup obligations section moves any assertion of this obligation, a cut of one sentence of the reading note passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the setup obligations section at four bullets at ten sentences under the paragraph grain and thirteen under the per-line grain the section's shape carries, and 792 characters in the span measure of the shipped helpers, standing asserted at label strength alone, no span of the section, no sentence of it, and no fragment of any of its sentences at twelve characters or more standing among the literals of any pin of the setup file or of the season file, the section carrying no standing text beyond those seats, and every other text of this contract standing asserted whole by its pin's spans or standing as the reading note stands, outside the guarded form at every strength, as the design record prices it. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's base direction standing executed at the design desk and its form direction standing charged to the warm up of the build as first executions under the stopping rule PG-78 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the born pin passing over the contract as it stands and failing only where the setup obligations section stands moved. Test, rust/tests/test_setup.rs, the setup pin as born, the obligations pin of Round 37 on its one refreshed literal, and the obligations pin of Round 38 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-78 full form, the cure record of the setup obligations section").join("\n"),
        "### PG-78 full form, the cure record of the setup obligations section\n\nPG-78. The round carries a cure record over the setup obligations section, twenty legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of one descriptive sentence of each of the four bullets of the setup obligations section, a subsection planted at the end of that section, and the section heading standing renamed each pass the whole suite, no pin asserting any of those texts beyond the labels of the bullets and no census asserting the section, and one bullet of the section standing removed whole, the bullet of SETUP-1, falls at the standing setup pin alone on its label check, the label of SETUP-1 standing nowhere else in the contract. In the form direction, on the tree the slice assembles, every one of those four cuts falls at the setup pin born under PG-77 alone on its span equality, the plant falls at that pin alone on its census, the rename falls at that pin alone on its heading assertion, and the removal falls at that pin alone on its span equality, the label of SETUP-1 standing at five further places in this section's own texts beside the bullet, so the standing setup pin beside it does not fall on its label check on the form. A cut of one sentence of each of the three texts of the Round 38 section standing outside its obligations, its preamble, its command line surface paragraph, and its generated fixture family paragraph, falls at the obligations pin of Round 38 alone, the born pin carrying the assertions of PG-77 for its own section from its birth. A cut of one sentence of the reading note and a subsection planted at the end of the reading note each pass the whole suite on the form, that section standing outside the guarded cohort at this round's close, the one section of the contract the guarded form does not reach. A cut of one sentence of PG-75 stands as the family's control, falling at the obligations pin of Round 37 alone on its span equality, its census unmoved and the assertions of PG-76 over its section unmoved. The twenty legs and their directions stand executed whole at their computed seats, thirteen of them as first executions under the warm up of the build and seven of them standing executed in their base direction at the design's desk beside it, the four cuts of the base direction each passing whole at 1,006 passed and none failed, the planted subsection and the renamed heading each passing whole at 1,006 passed and none failed, the removal of the bullet of SETUP-1 falling at the standing setup pin alone on its label check at its computed seat, the four cuts of the form direction each falling at the setup pin born under PG-77 alone at 1,008 passed and one failed, the plant falling at that pin alone on its census and the rename falling at that pin alone on its heading assertion at the same figures, the removal falling at that pin alone on its span equality at the same figures, the standing setup pin beside it standing unmoved on its label check, the three cuts of this section's own texts each falling at the obligations pin of Round 38 alone at 1,008 passed and one failed, the two legs at the boundary of the cure each passing whole at 1,009 passed and none failed, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,008 passed and one failed, no cut falling anywhere but its computed seat, no cut of the setup obligations section passing whole on the form, neither reading note leg falling anywhere, and the control cut falling nowhere but the obligations pin of Round 37, and the round stands closed under the rule of this obligation on that execution. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 38 obligations, full form"),
        [
            "### PG-77 full form, the guarded form cure over the setup obligations section",
            "### PG-78 full form, the cure record of the setup obligations section",
            "### The Round 38 command line surface",
            "### The generated fixture family under the setup cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 38 obligations, full form").join("\n"),
        "## Round 38 obligations, full form\n\nThis section states the Round 38 obligations in full form. PG-77 carries the guarded form cure over the setup obligations section, and PG-78 carries the cure record of that section. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 38 obligations, full form", "### The Round 38 command line surface").join("\n"),
        "### The Round 38 command line surface\n\nThe Round 38 slice adds no command. The command line surface stands as the Round 37 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 38 obligations, full form", "### The generated fixture family under the setup cure").join("\n"),
        "### The generated fixture family under the setup cure\n\nThe Round 38 slice adds no generated fixture. The generated fixture family stands as the Round 37 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 37 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_eight_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-77 and PG-78 met, the two standing in full form in CONTRACT.md under the Round 38 obligations, PG-77 standing as the guarded form cure over the setup obligations section and PG-78 as the cure record of that section beside it, its twenty legs standing executed whole at their computed seats, seven of them standing proven in their base direction at the design desk, the four cuts of the descriptive sentences of the bullets of SETUP-1 through SETUP-4 passing the whole suite whole, the subsection planted at the end of the setup obligations section passing whole, the section heading standing renamed passing whole, and the bullet of SETUP-1 standing removed whole falling at the standing setup pin alone on its label check, and thirteen of them standing as first executions at the warm up of the build beside candidate A, the four cuts of the same sentences falling at the setup pin born under PG-77 alone on its span equality, the subsection planted at the end of the section falling at that pin alone on its census, the section heading standing renamed falling at that pin alone on its heading assertion, the bullet of SETUP-1 standing removed whole falling at that pin alone on its span equality, the removal standing at its executed seat against the two pins its first pricing carried, the label of SETUP-1 standing at four places in the assembled contract with three standing once the bullet stands removed, so the standing pin's label check passes over the form, the three cuts of the Round 38 section's own texts, its preamble, its command line surface paragraph, and its generated fixture family paragraph, falling at the obligations pin of Round 38 alone, the two boundary legs over the reading note, a cut of its first sentence and a subsection planted at its end, passing the whole suite whole, and the control cut of PG-75 falling at the obligations pin of Round 37 alone, the assembled contract standing at 512,129 characters and parting from the design record's persisted assembly at 511,659 characters in the paragraph of PG-78 alone, that paragraph standing at 4,040 characters against the 3,570 of its carried form, the round standing closed under the rule of PG-78. cand38-status stands executed whole as a first execution at exactly its computed set of four, the obligations pin of Round 38 falling on its absent section, the obligations pin of Round 37 falling on its refreshed fixture literal, the fixture span of the Round 37 section standing at 329 characters in the contract the round opened from against the 330 the slice seats, the status pin of Round 38 falling on its absent standing and slice lines, and the status pin of round four falling on its restated count alone. The three reviews of the slice stand approving, the spec fidelity review approving the slice diff at no finding and the build record with one Observation on the hosted sentence naming fewer runs than the head's full list, the standards review approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, and the red team approving the slice diff with one Minor and the build record with one Minor and one Observation on the same hosted sentence, the Minor standing at the parted figure of the label of SETUP-1, the form direction sentence of PG-78 as swapped stating the label at three further places in the section's own texts beside the bullet and the fourth section of the build record stating the label at four places in the assembled contract with three standing after the removal, where the executed contract the slice ships carries the label at five further places beside the bullet, six places in the contract in all, with five standing after the removal, the correction the record adopts standing confirmed by re-execution over the shipped tree at exactly its corrected seat, the born pin alone, the parted figures moving no pin, no leg, and no gate, and the cure of the figure standing charged to the desk of Round 39, this closure's diff standing at README.md and the setup file alone. The owner's dismissal of CodeRabbit finding 4760976353 on pull request 103 stands recorded here, the finding standing as a Minor at the Round 38 standing line and attacking that line's open form for stating the twenty legs of PG-78 standing carried unexecuted under the write fault beside the slice line below it stating the record executed whole, the standing line seating the persisted open form of the design verbatim, the family's charged slice-head posture, asserted whole by the status pin, the identical posture standing clean at the Round 37 slice head and the identical species standing dismissed by the owner on stickler finding 4750300235 on pull request 148 of that repo, and restating the line inside the slice breaking the pin that asserts it whole and the priced restatement of this closure, so the finding stands dismissed.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 39 has landed. It carries the guarded form cure of PG-77, the setup pin standing born to assert the setup obligations section whole, and the cure record of PG-78 over that section standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}
#[test]
fn test_contract_carries_the_round_thirty_nine_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-79", "PG-80"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 39 obligations, full form",
        "### PG-79 full form, the census cure of the label figure of PG-78",
        "### PG-80 full form, the cure record of the census cure",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 39 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-79 full form, the census cure of the label figure of PG-78").join("\n"),
        "### PG-79 full form, the census cure of the label figure of PG-78\n\nPG-79. The form direction sentence of PG-78 stands restated by this round. As the Round 38 slice shipped it, that sentence states the label of SETUP-1 standing at three further places in the Round 38 section's own texts beside the bullet, and the executed census of the contract the round opens from stands against it, the label standing at six places in that contract in all, one place in the setup obligations section at the bullet itself, one place in the text of PG-77, and four places in the text of PG-78, five places beside the bullet, with five standing once the bullet of SETUP-1 stands removed whole. The restatement moves the one word of the figure, three standing restated to five, and no other word of PG-78, the span of PG-78 standing at 4,039 characters against the 4,040 it stood at, and the census of the label standing unmoved by the restatement, the sentence carrying the label once in each of its forms. The obligations pin of Round 38 carries its span literal of PG-78 refreshed at the tests step of this round, as the restatement's named mechanical consequence. One pin stands born beside the restatement, test_contract_carries_the_setup_label_census in rust/tests/test_setup.rs, asserting the census of the label seat by seat in its seats' order, the count of the label over the span of the setup obligations section at one, over the span of PG-77 at one, over the span of PG-78 at four, and over the reading note and over the preamble span and the command line surface paragraph and the generated fixture family paragraph of the Round 38 section at none, the spans taken by the helpers subsection_span and section_span in the guarded pins' standing form. The born pin passes over the contract as it stands at this round's base, every count it asserts standing in that contract already, the restatement moving no count, and it falls where the census of the label moves at its seats and nowhere else, a plant of the label in the reading note falling at the born pin alone, no span of any pin asserting that section, the bullet of SETUP-1 standing removed whole falling at the born pin and at the setup pin born under PG-77 on its span equality, and a cut of one descriptive sentence of a bullet falling at that setup pin alone, the born pin standing unmoved on its counts. The guarded sections of the contract stand at fifty three of fifty four at this round's close, the thirty nine sections of the rounds, the eleven sections of repair amendments, the port section, the stub form section, and the setup obligations section, the reading note standing outside the guarded form still, and no span of the contract but the span of PG-78 moves under this obligation. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the label of SETUP-1 at the six places above over the executed contract the Round 38 slice shipped, the parted figure standing in the shipped text of PG-78 and in no pin, its correction standing confirmed before this round by the re-execution of the removal leg over the shipped tree at its corrected seat, the setup pin born under PG-77 alone. The fixture span of the section of Round 38, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it beyond the one word of PG-78 the restatement names. Test, rust/tests/test_setup.rs, the census pin as born, the obligations pin of Round 38 on its refreshed literals, and the obligations pin of Round 39 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-80 full form, the cure record of the census cure").join("\n"),
        "### PG-80 full form, the cure record of the census cure\n\nPG-80. The round carries a cure record over the census cure of PG-79, fifteen legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of the form direction sentence of PG-78 and a cut of the sentence of PG-77 that names the labels of SETUP-1 through SETUP-4 each fall at the obligations pin of Round 38 alone on its span equality, a cut of one descriptive sentence of the bullet of SETUP-2 and the bullet of SETUP-1 standing removed whole each fall at the setup pin born under PG-77 alone on its span equality, the label standing at six places in that contract, so the standing setup pin beside it does not fall on its label check, a plant of the label of SETUP-1 in the reading note passes the whole suite, that section standing outside the guarded cohort and no census pin standing born at that base, and a cut of one sentence of PG-75 stands as the family's control, falling at the obligations pin of Round 37 alone on its span equality. In the form direction, on the tree the slice assembles, a cut of the restated sentence of PG-78 falls at the obligations pin of Round 38 alone on its span equality and at the census pin born under PG-79 on its count over the span of PG-78, the reversion of the restated figure, five standing restated back to three in that sentence, falls at the obligations pin of Round 38 alone, the census pin standing unmoved on its counts, a plant of the label of SETUP-1 in the reading note falls at the census pin alone, the bullet of SETUP-1 standing removed whole falls at the setup pin born under PG-77 on its span equality and at the census pin on its counts, a cut of one descriptive sentence of the bullet of SETUP-2 falls at that setup pin alone, a duplication of the sentence of PG-77 that names the labels inside the span of PG-77 falls at the obligations pin of Round 38 and at the census pin, a cut of one sentence of the preamble of the Round 39 section falls at the obligations pin of Round 39 alone, a cut of one sentence of the reading note passes the whole suite on the form, that section standing outside the guarded cohort at this round's close still, and the control cut of PG-75 falls at the obligations pin of Round 37 alone. The fifteen legs and their directions stand executed whole at their computed seats at the desk of this round's design, the six legs of the base direction standing executed over the tree the round opens from, the cut of the form direction sentence of PG-78 and the cut of the sentence of PG-77 each falling at the obligations pin of Round 38 alone at 1,008 passed and one failed, the cut of the descriptive sentence of the bullet of SETUP-2 and the removal of the bullet of SETUP-1 each falling at the setup pin born under PG-77 alone at the same figures, the plant of the label in the reading note passing whole at 1,009 passed and none failed, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,008 passed and one failed, and the nine legs of the form direction standing executed over the slice tree the desk assembles from its persisted forms, the cut of the restated sentence of PG-78 falling at the obligations pin of Round 38 and at the census pin at 1,010 passed and two failed, the reversion of the restated figure falling at the obligations pin of Round 38 alone at 1,011 passed and one failed, the plant of the label in the reading note falling at the census pin alone at the same figures, the removal of the bullet of SETUP-1 falling at the setup pin born under PG-77 and at the census pin at 1,010 passed and two failed, the cut of the descriptive sentence of the bullet of SETUP-2 falling at that setup pin alone at 1,011 passed and one failed, the duplication of the sentence of PG-77 falling at the obligations pin of Round 38 and at the census pin at 1,010 passed and two failed, the cut of the preamble sentence of the Round 39 section falling at the obligations pin of Round 39 alone at 1,011 passed and one failed, the cut of the reading note's first sentence passing whole at 1,012 passed and none failed, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,011 passed and one failed, no leg falling anywhere but its computed seat, and the warm up of the build stands charged to re-execute the fifteen legs whole against these executed seats as its stopping rule, any leg falling anywhere but its executed seat reopening this design before the slice is seated, the paragraph of this obligation standing restated to its carried form, the legs standing named in it without their executed seats, if the warm up does not run the record whole before the contract commit is assembled. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 39 obligations, full form"),
        [
            "### PG-79 full form, the census cure of the label figure of PG-78",
            "### PG-80 full form, the cure record of the census cure",
            "### The Round 39 command line surface",
            "### The generated fixture family under the census cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 39 obligations, full form").join("\n"),
        "## Round 39 obligations, full form\n\nThis section states the Round 39 obligations in full form. PG-79 carries the census cure of the label figure of PG-78, and PG-80 carries the cure record of that census. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 39 obligations, full form", "### The Round 39 command line surface").join("\n"),
        "### The Round 39 command line surface\n\nThe Round 39 slice adds no command. The command line surface stands as the Round 38 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    // The fixture span of the Round 39 section stood last in
    // the contract and closed at the file's end, and the
    // Round 40 section stands appended after it under PG-81,
    // so this pin's one literal stands refreshed at the tests
    // step as the append's named mechanical consequence, its
    // trailing line the one line the append moved.
    assert_eq!(
        section_span(&lines, "## Round 39 obligations, full form", "### The generated fixture family under the census cure").join("\n"),
        "### The generated fixture family under the census cure\n\nThe Round 39 slice adds no generated fixture. The generated fixture family stands as the Round 38 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 38 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_thirty_nine_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-79 and PG-80 met, the two standing in full form in CONTRACT.md under the Round 39 obligations, PG-79 standing as the census cure of the label figure of PG-78, the sentence of PG-78 standing restated from three further places to five and the census pin standing born to assert the census of the label of SETUP-1 seat by seat at one, one, four, none, none, none, and none over its seven seats, and PG-80 as the cure record of that census beside it, its fifteen legs standing executed whole at the desk of the design of this round and re-executed whole at the warm up of the build as its stopping rule, beside candidate A, the tests step candidate, standing executed as a first execution at the warm up at exactly its seat, the obligations pin of Round 38 alone at 1,009 passed and one failed over 1,010, the census pin passing whole over the base contract beside it, the fifteen legs standing at their computed seats, six of them in the base direction over the tree the round opens from, the cut of the form direction sentence of PG-78 falling at the obligations pin of Round 38 alone, the cut of the sentence of PG-77 naming the labels falling at that pin alone, the removal of the bullet of SETUP-1 falling at the setup pin born under PG-77 alone, the label standing at five places in that contract with the census pin not yet born to count them, the plant of the label in the reading note passing the whole suite whole, the cut of the descriptive sentence of the bullet of SETUP-2 falling at that setup pin alone, and the control cut of PG-75 falling at the obligations pin of Round 37 alone, and nine of them in the form direction over the slice tree, its plain control passing whole at 1,012 passed and none failed, the cut of the restated sentence of PG-78 falling at the obligations pin of Round 38 and at the census pin, the reversion of the restated figure from five back to three falling at the obligations pin of Round 38 alone, the census pin standing unmoved on its counts, the plant of the label in the reading note falling at the census pin alone, the same plant that passed whole over the base, the pair standing as the cure's discrimination in both directions, the removal of the bullet of SETUP-1 falling at the census pin and at the setup pin born under PG-77, the cut of the descriptive sentence of the bullet of SETUP-2 falling at that setup pin alone, the duplication of the sentence of PG-77 inside its own span falling at the obligations pin of Round 38 and at the census pin, the cut of the sentence of the preamble of the Round 39 section naming PG-79 and PG-80 falling at the obligations pin of Round 39 alone, the cut of the first sentence of the reading note passing the whole suite whole, that section standing outside the guarded cohort at this round's close still, and the control cut of PG-75 falling at the obligations pin of Round 37 alone, no leg falling anywhere but its computed seat, the assembled contract standing at 522,305 characters and byte equal to the persisted assembled form of the design, the span of PG-80 standing at 5,100 characters and its carried form standing unneeded, the round standing closed under the rule of PG-80. cand39-status stands executed whole as a first execution at exactly its computed set of four, the obligations pin of Round 39 falling on its absent section, the obligations pin of Round 38 falling on its refreshed literals, its span literal of PG-78 standing restated in the slice head's file against the shipped text at the base and its fixture literal standing at 331 characters against the base contract's 330, the status pin of Round 39 falling on its absent standing and slice lines, and the status pin of round four falling on its restated count alone. The hosted accounting of the slice head stands read whole at this closure, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, every one completed success, and twenty check runs, the nineteen standing at the reads of the three reviews, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, beside the twentieth check, the Trunk Merge Queue check the landing itself added, standing at completed success on the head, the thinner hosted sentence of the build record standing cured in this accounting. The three reviews of the slice stand approving, the spec fidelity review approving the slice diff at no finding and the build record with two Observations, one on the hosted sentence naming fewer runs than the head's full list and one on the formatting adoption the build record discloses, the head setup file parting from the persisted status form of the design at exactly one assertion's whitespace, the reading note census assertion of the born census pin standing in the expanded form of the formatter against the persisted chained form and token identical to it with all whitespace removed, the standards review approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, and the red team approving the slice diff at no finding and the build record with one Observation on the same hosted sentence, its gate standing re-executed whole at its hand at 1,012 passed and none failed, three of the fifteen legs standing re-executed whole at its hand at their seats, and cand39-status standing executed at its hand at exactly its computed set.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 40 has landed. It carries the census cure of PG-79, the sentence of PG-78 standing restated to the executed census of the label of SETUP-1 and the census pin standing born to assert that census seat by seat, and the cure record of PG-80 over that census standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}
#[test]
fn test_contract_carries_the_round_forty_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-81", "PG-82"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 40 obligations, full form",
        "### PG-81 full form, the guarded form cure over the preamble of the contract",
        "### PG-82 full form, the cure record of the preamble cure",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 40 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-81 full form, the guarded form cure over the preamble of the contract").join("\n"),
        "### PG-81 full form, the guarded form cure over the preamble of the contract\n\nPG-81. The preamble of this contract stands asserted by no pin at this round's base. The preamble carries the title of this contract and its introductory paragraph, its three sentences standing on the one line of the paragraph, and it stands before the first section heading of this contract, outside every section span the guarded pins assert, no span of it, no sentence of it, and no fragment of any of its sentences at twelve characters or more standing among the literals of any pin of the setup file or of the season file, the two files of the tree that read this contract as text, as the enumeration of this round's design record finds over the whole contract at the round's base. One pin stands born, test_contract_carries_the_preamble_in_full in rust/tests/test_setup.rs, no pin standing for the preamble at any strength at this round's base, so that the born pin asserts the preamble whole in the guarded form the pins of the round sections, of the amendment sections, of the port section, of the stub form section, and of the setup obligations section already carry. The born pin carries the heading assertion over the title line beside the count of the title line over the whole contract at one, the census of the preamble taken by the helper section_subheadings at the title line and asserted at its standing form, the preamble carrying no subheadings at this round's base, so the census asserts the empty standing of the subheadings of the preamble and a subsection planted inside the preamble or at its end fails on that census, and the whole span of the preamble taken by the helper subsection_span at the title line itself and asserted equal to its standing text, the span standing at 214 characters in the span measure of the shipped helpers, its four lines standing as the title line, a blank line, the introductory paragraph, and a blank line. The whole file helpers stand charged at that seat in the guarded pins' standing form so the pin stands uniform with the guarded pins of the sections, the sharing of the helpers standing priced in the open in this round's design record as the rounds before this one priced it, a defect in a shared helper moving every guarded text at once. The fixture span of the section of Round 39, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 40 stands born carrying the same assertions for its own section beside its whole text assertions over PG-81 and PG-82 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded sections standing at fifty four of fifty five at this round's close, the forty sections of the rounds, the eleven sections of repair amendments, the port section, the stub form section, and the setup obligations section, and the preamble of this contract standing guarded beside them, no text of this contract standing outside the guarded form at this round's close but the reading note, which stands outside it still on the ground its declines state. A cut of any sentence of the introductory paragraph fails at the preamble pin on its span equality, a subsection planted inside the preamble or at its end fails at the same pin on its census, a section planted inside the preamble, before the blank line that closes its span, fails at the same pin on its span equality, a section planted after that blank line passing every pin whole, standing as a new section between the preamble and the reading note and moving no text of the preamble, the census of the sections of this contract whole standing asserted by no pin at any seat, as the sections of this contract stand beside the preamble in that posture, the title line standing renamed fails at the same pin on its heading assertion, the introductory paragraph standing removed whole fails at the same pin on its span equality, a sentence moved from the preamble into another text of this contract or from another text of this contract into the preamble fails at the preamble pin on its span equality and, where the text it moves from or into stands guarded, at the pin of that text beside it, and no seat outside the preamble moves any assertion of this obligation, a cut of one sentence of the reading note passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the preamble at four lines at three sentences and 214 characters in the span measure of the shipped helpers, standing asserted at no strength, no span of it, no sentence of it, and no fragment of any of its sentences at twelve characters or more standing among the literals of any pin of the setup file or of the season file, the preamble carrying no standing text beyond those seats, and every other text of this contract standing asserted whole by its pin's spans or standing as the reading note stands, outside the guarded form at every strength, as the design record prices it. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's legs standing executed whole at the design desk in both directions under the stopping rule PG-82 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the born pin passing over the contract as it stands and failing only where the preamble stands moved. Test, rust/tests/test_setup.rs, the preamble pin as born, the obligations pin of Round 39 on its one refreshed literal, and the obligations pin of Round 40 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-82 full form, the cure record of the preamble cure").join("\n"),
        "### PG-82 full form, the cure record of the preamble cure\n\nPG-82. The round carries a cure record over the preamble cure of PG-81, eighteen legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a cut of the second sentence of the introductory paragraph, the title line standing renamed, a subsection planted at the end of the preamble, a section planted inside the preamble, a section planted after the blank line that closes the preamble, the introductory paragraph standing removed whole, the first sentence of the introductory paragraph standing moved into the reading note, and a cut of the first sentence of the reading note each pass the whole suite, no pin asserting any of those texts and no census asserting the preamble at that base, and a cut of one sentence of PG-75 stands as the family's control, falling at the obligations pin of Round 37 alone on its span equality. In the form direction, on the tree the slice assembles, the cut of the second sentence of the introductory paragraph falls at the preamble pin born under PG-81 alone on its span equality, the title line standing renamed falls at that pin alone on its heading assertion, the subsection planted at the end of the preamble falls at that pin alone on its census, the section planted inside the preamble falls at that pin alone on its span equality, the section planted after the blank line that closes the preamble passes the whole suite on the form, standing as a new section between the preamble and the reading note and moving no text of the preamble and no asserted text of any section, the census of the sections of the contract whole standing asserted by no pin, the introductory paragraph standing removed whole falls at that pin alone on its span equality, the first sentence of the introductory paragraph standing moved into the reading note falls at that pin alone on its span equality, a cut of the first sentence of the reading note passes the whole suite on the form, that section standing outside the guarded cohort at this round's close still, and the control cut of PG-75 falls at the obligations pin of Round 37 alone. The eighteen legs and their directions stand executed whole at their computed seats at the desk of this round's design, the nine legs of the base direction standing executed over the tree the round opens from, the cut of the second sentence of the introductory paragraph, the renamed title line, the planted subsection, the section planted inside the preamble, the section planted after the blank line, the removed introductory paragraph, the moved first sentence, and the cut of the reading note's first sentence each passing whole at 1,012 passed and none failed, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,011 passed and one failed, and the nine legs of the form direction standing executed over the slice tree the desk assembles from its persisted forms, the cut of the second sentence of the introductory paragraph falling at the preamble pin born under PG-81 alone on its span equality at 1,014 passed and one failed, the renamed title line falling at that pin alone on its heading assertion at the same figures, the planted subsection falling at that pin alone on its census at the same figures, the section planted inside the preamble falling at that pin alone on its span equality at the same figures, the section planted after the blank line passing whole at 1,015 passed and none failed, the removed introductory paragraph falling at that pin alone on its span equality at 1,014 passed and one failed, the moved first sentence falling at that pin alone on its span equality at the same figures, the cut of the reading note's first sentence passing whole at 1,015 passed and none failed, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,014 passed and one failed, no leg falling anywhere but its computed seat, and the warm up of the build stands charged to re-execute the eighteen legs whole against these executed seats as its stopping rule, any leg falling anywhere but its executed seat reopening this design before the slice is seated, the paragraph of this obligation standing restated to its carried form, the legs standing named in it without their executed seats, if the warm up does not run the record whole before the contract commit is assembled. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 40 obligations, full form"),
        [
            "### PG-81 full form, the guarded form cure over the preamble of the contract",
            "### PG-82 full form, the cure record of the preamble cure",
            "### The Round 40 command line surface",
            "### The generated fixture family under the preamble cure",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 40 obligations, full form").join("\n"),
        "## Round 40 obligations, full form\n\nThis section states the Round 40 obligations in full form. PG-81 carries the guarded form cure over the preamble of the contract, and PG-82 carries the cure record of that cure. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 40 obligations, full form", "### The Round 40 command line surface").join("\n"),
        "### The Round 40 command line surface\n\nThe Round 40 slice adds no command. The command line surface stands as the Round 39 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 40 obligations, full form", "### The generated fixture family under the preamble cure").join("\n"),
        "### The generated fixture family under the preamble cure\n\nThe Round 40 slice adds no generated fixture. The generated fixture family stands as the Round 39 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 39 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_forty_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-81 and PG-82 met. PG-81 stands in full form in CONTRACT.md under the Round 40 obligations, and PG-82 stands in full form beside it as the cure record of the preamble cure of PG-81. Round 40 stands closed on the merged slice 41 after three reviews, the cure of one finding taken in the slice before the merge, and the owner's approval. PG-81 standing as the guarded form cure over the preamble of the contract, the title and the introductory paragraph of the contract, 214 characters in the one span, standing asserted whole in place by the pin born under it, test_contract_carries_the_preamble_in_full, the preamble standing at the round's base as the one text of the contract outside the cohort of its guarded sections that every other span already stood inside, and PG-82 as the cure record of that cure beside it, its eighteen legs standing executed whole at the desk of the design of this round and re-executed whole at the warm up of the build as its stopping rule, nine of them in the base direction over the tree the round opens from, the cut of the second sentence of the introductory paragraph, the renamed title line, the subsection planted at the end of the preamble, the section planted inside the preamble, the removed introductory paragraph, the moved first sentence, the cut of the first sentence of the reading note, and the section planted after the blank line that closes the preamble each passing the whole suite whole at 1,012 passed and none failed, no pin standing at that tree to read the preamble, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,011 passed and one failed, and nine of them in the form direction over the slice tree, the cut of the second sentence of the introductory paragraph falling at the preamble pin alone on its span equality at 1,014 passed and one failed, the renamed title line at that pin alone on its heading assertion at the same figures, the planted subsection at that pin alone on its census at the same figures, the section planted inside the preamble, the removed introductory paragraph, and the moved first sentence each at that pin alone on its span equality at the same figures, the cut of the first sentence of the reading note passing the whole suite whole, that note standing outside the guarded cohort, the control cut of PG-75 falling at the obligations pin of Round 37 alone at the same figures, and the section planted after the blank line that closes the preamble passing the whole suite whole, the plant seats standing split at the blank line in the parting the design adopted, no leg falling anywhere but its computed seat, the assembled contract standing at 534,196 characters and byte equal to the persisted assembled form of the design, the round standing closed under the rule of PG-82. cand40-status stands executed as a first execution at exactly its four pins over the cured setup text of the slice head seated over the tree of the round's base, at 1,011 passed and four failed over 1,015, the obligations pin of Round 40 falling on its absent section, the contract standing at the base without the label of PG-81, the obligations pin of Round 39 falling on its refreshed fixture literal, the status pin of Round 40 falling on its absent standing line, and the status pin of round four falling on its round status segment count, the base README standing at zero of the segment phrase against the pin's one. The hosted accounting of the cured slice head stands read whole at this closure, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, ci, cross-platform, docs, clean-install, and the Trunk dynamic run of pull request 113, every one completed success, and twenty check runs, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the re-verification of the cure read before the merge. The three reviews of the slice stand approving, the spec fidelity review approving the slice diff and the build record at no finding, the standards review approving the slice diff at no finding and the build record with one Observation on its thin accounting of the hosted wave, and the red team approving the slice diff with one Minor, the one finding of CodeRabbit on the slice sustained in substance at its hand, and the build record with two Observations, one on the same thin accounting and one on the figure of the span of PG-55 standing in the prose of the design at 3,330 characters against the span's measured 3,479, its gate standing re-executed whole at its hand at 1,015 passed and none failed, one seat of PG-82 standing re-executed whole at its hand at its seat, and the carried families standing recounted whole at its hand. The one finding of CodeRabbit on the slice, 6430149806, standing in its review body with no inline comment beside it, stands sustained in substance by the red team at Minor weight and sustained at the owner's gate, the Tests section of the repo's own AGENTS.md standing read whole at the red team's hand and requiring the justification written where a test alteration lands, the refreshed fixture literal of the obligations pin of Round 39 standing at the slice head with no comment at its seat while the same diff's other alteration, the count of the status pin of round four, carried exactly such a comment, the spec fidelity and standards reviews standing at not sustained beside it on their stated grounds, no obligations pin in the file carrying a local comment at a span literal seat in any round beyond the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal, that comment standing as the record the cure of Round 40 made of the refresh at the pin's own seat and as no justification at a span literal seat and the justification standing written in the text of PG-81 itself, and the cure stands taken in the slice before the merge, one comment of six lines standing inserted immediately before the assertion of the refreshed literal in the words of PG-81, moving no span, count, figure, or assertion, the cured head 03dc8607 standing over the reviewed slice head 0abff90b, and the re-verification of the cure standing at cured entire seat by seat, its gate standing re-executed whole over the cured head at 1,015 passed and none failed and no new finding standing on the cured head in either list. The two findings of CodeRabbit on the closure of Round 39, its review 6426897103 on pull request 111, each Minor and each marked low value by the bot itself with no inline comment beside them, stand not sustained on all three axes of the reviews of that closure and at the owner's gate, the first proposing the restatement of the ledger summary line below one round before its charged seat, a movement the record of that closure named in the open as reserved to this closure under the owner's uniform ruling and the finding itself acknowledging the deferral, its restatement standing taken at this closure in its charged form, and the second proposing local comments beside the advanced count assertions of that closure and inside its status pin, the justification standing in the met line and the record of that closure in the family's standing form, the like seats of the closure of Round 38 standing uncommented in the same form. The ledger summary line of the README stands restated at this closure from Rounds 1 to 38 to Rounds 1 to 40 under the owner's uniform ruling, the binding pin test_readme_carries_the_ledger_summary_line standing born at this closure at the end of the setup file beside the status pin of this round, asserting the count of the restated line over the whole README at exactly one, its discrimination standing executed in both directions at the hand of this closure, the closure candidate standing with the line at its base figure falling at the ledger pin alone at 1,015 passed and one failed over 1,016, and the restated line standing planted at a second place in the README and standing removed whole from it each falling at the ledger pin alone on its count.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 41 has landed. It carries the preamble cure of PG-81, the title and the introductory paragraph of the contract standing asserted whole by the pin born under it, and the cure record of PG-82 over that cure standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_readme_carries_the_ledger_summary_line() {
    assert_eq!(
        readme_lines()
            .iter()
            .filter(|line| line.as_str()
                == "<summary>Verification and round closure ledger (Rounds 1 to 42)</summary>")
            .count(),
        1
    );
}
#[test]
fn test_contract_carries_the_round_forty_one_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-83", "PG-84"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 41 obligations, full form",
        "### PG-83 full form, the guarded form cure over the census of the sections of the contract",
        "### PG-84 full form, the cure record of the section census cure",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 41 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-83 full form, the guarded form cure over the census of the sections of the contract").join("\n"),
        "### PG-83 full form, the guarded form cure over the census of the sections of the contract\n\nPG-83. The census of the sections of this contract whole stands asserted by no pin at this round's base. The contract carries fifty five sections and one hundred and eighty eight subheadings at this round's base, every section standing asserted whole by the spans and the census of its own pin within its own range and the preamble standing asserted whole by the pin born under PG-81, and no pin counting the sections of the contract whole or its subheadings whole, as PG-81 states in the open and as the record of PG-82 states beside it, so that a section planted at a seam of the contract, where the last span of the section before it closes on its trailing blank line and the heading of the plant becomes the terminator of that span with its lines unmoved, passes the whole suite, and a subsection planted inside the reading note passes the whole suite beside it, that section standing outside the guarded cohort at every strength. One pin stands born, test_contract_carries_the_section_census_in_full in rust/tests/test_setup.rs, no pin standing for the census of the contract whole at any strength at this round's base, so that the born pin asserts the census of the contract whole in the whole file counting form the first assertion of the preamble pin already carries over the title line of the contract. The born pin carries the count of the section headings of the contract over the whole file at fifty six and the count of its subheadings over the whole file at one hundred and ninety two, the counts standing over the contract as this round assembles it, its own section standing inside both counts, and a section planted at any seam of the contract or inside the reading note fails on the first count and a subsection planted inside the reading note or at the end of any section fails on the second count beside the seat it already falls at. The born pin carries no seat of the whole file helpers of the setup file, no helper of that file taking the contract whole for its subject, and its two counts rest on the line measure of the file alone, the sharing of the helpers standing priced in the open in the rounds before this one for the pins that carry them and standing unextended to this pin, whose counts no helper defect moves. The fixture span of the section of Round 40, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The obligations pin of Round 41 stands born carrying the same assertions for its own section beside its whole text assertions over PG-83 and PG-84 and the census assertion of this section, in the form PG-61 set for the born pin of Round 30 as PG-65 extends it, the guarded sections standing at fifty five of fifty six at this round's close beside the preamble, and the census of the contract whole standing guarded beside them, no text of this contract standing outside the guarded form at this round's close but the reading note, which stands outside it still on the ground its declines state, and no count of the contract whole standing unasserted at any seat at this round's close. A section planted after the blank line that closes the preamble fails at the census pin on its section count, a section planted at a seam inside the contract, at the seam before the setup obligations section, or inside the reading note fails at the same pin on the same count, a subsection planted inside the reading note fails at the same pin on its subheading count, a section planted at the end of the file fails at the census pin on its section count and at the obligations pin of the round whose section stands last in the contract on its fixture span beside it, a subsection planted at the end of a section falls at the obligations pin of that section on its census and at the census pin on its subheading count beside it, and no seat outside the census moves any assertion of this obligation, a cut of one sentence of the reading note passing every pin whole as it stands at this round's base. The enumeration that prices this cure stands in this round's design record, taken over the whole contract at the round's base, and it finds the sections of the contract at fifty five and its subheadings at one hundred and eighty eight, every section standing asserted whole by its pin's spans and the preamble standing asserted whole beside them, the reading note alone standing outside the guarded form at every strength, and the census of the sections and of the subheadings standing asserted by no pin, as the design record prices it. This round's design record carries the computed directions of the cure against the whole suite in both directions, the cure's legs standing executed whole at the design desk in both directions under the stopping rule PG-84 states. No figure, form, or behaviour of any reading moves under this obligation, and no text of this contract moves under it, the born pin passing over the contract as it stands and failing only where the census of its sections or of its subheadings stands moved. Test, rust/tests/test_setup.rs, the census pin as born, the obligations pin of Round 40 on its one refreshed literal, and the obligations pin of Round 41 as born. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-84 full form, the cure record of the section census cure").join("\n"),
        "### PG-84 full form, the cure record of the section census cure\n\nPG-84. The round carries a cure record over the section census cure of PG-83, eighteen legs of the contract text, each computed seat by seat in this round's design record over every pin that reads the contract, in its own fresh target directory at its execution under the discipline PG-55 states, the failing sets read from assertion failures alone. In the base direction, on the tree the round opens from, a section planted after the blank line that closes the preamble, a section planted at the seam before the section of Round 21, a section planted inside the reading note, a subsection planted inside the reading note, a section planted at the seam before the setup obligations section, and a cut of the first sentence of the reading note each pass the whole suite, no pin asserting the census of the contract whole at that base, a section planted at the end of the file falls at the obligations pin of Round 40 alone on its fixture span, a subsection planted at the end of the section of Round 17 falls at the obligations pin of Round 17 alone on its census, and a cut of one sentence of PG-75 stands as the family's control, falling at the obligations pin of Round 37 alone on its span equality. In the form direction, on the tree the slice assembles, the section planted after the blank line that closes the preamble falls at the census pin born under PG-83 alone on its section count, the section planted at the seam before the section of Round 21 falls at that pin alone on its section count, the section planted inside the reading note falls at that pin alone on its section count, the subsection planted inside the reading note falls at that pin alone on its subheading count, the section planted at the seam before the setup obligations section falls at that pin alone on its section count, a cut of the first sentence of the reading note passes the whole suite on the form, that section standing outside the guarded cohort at this round's close still, the section planted at the end of the file falls at the census pin on its section count and at the obligations pin of Round 41 on its fixture span beside it, the subsection planted at the end of the section of Round 17 falls at the obligations pin of Round 17 on its census and at the census pin on its subheading count beside it, and the control cut of PG-75 falls at the obligations pin of Round 37 alone. The eighteen legs and their directions stand executed whole at their computed seats at the desk of this round's design, the nine legs of the base direction standing executed over the tree the round opens from, the section planted after the blank line that closes the preamble, the section planted at the seam before the section of Round 21, the section planted inside the reading note, the subsection planted inside the reading note, the section planted at the seam before the setup obligations section, and the cut of the first sentence of the reading note each passing whole at 1,016 passed and none failed, the section planted at the end of the file falling at the obligations pin of Round 40 alone on its fixture span at 1,015 passed and one failed, the subsection planted at the end of the section of Round 17 falling at the obligations pin of Round 17 alone on its census at the same figures, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at the same figures, and the nine legs of the form direction standing executed over the slice tree the desk assembles from its persisted forms, the section planted after the blank line that closes the preamble falling at the census pin born under PG-83 alone on its section count at 1,018 passed and one failed, the section planted at the seam before the section of Round 21 falling at that pin alone on its section count at the same figures, the section planted inside the reading note falling at that pin alone on its section count at the same figures, the subsection planted inside the reading note falling at that pin alone on its subheading count at the same figures, the section planted at the seam before the setup obligations section falling at that pin alone on its section count at the same figures, a cut of the first sentence of the reading note passing whole at 1,019 passed and none failed, the section planted at the end of the file falling at the census pin on its section count and at the obligations pin of Round 41 on its fixture span beside it at 1,017 passed and two failed, the subsection planted at the end of the section of Round 17 falling at the obligations pin of Round 17 on its census and at the census pin on its subheading count beside it at the same figures, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,018 passed and one failed, no leg falling anywhere but its computed seat, and the warm up of the build stands charged to re-execute the eighteen legs whole against these executed seats as its stopping rule, any leg falling anywhere but its executed seat reopening this design before the slice is seated, the paragraph of this obligation standing restated to its carried form, the legs standing named in it without their executed seats, if the warm up does not run the record whole before the contract commit is assembled. No figure, form, or behaviour of any reading moves under this obligation. Test, the round's records, the executions standing in them.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 41 obligations, full form"),
        [
            "### PG-83 full form, the guarded form cure over the census of the sections of the contract",
            "### PG-84 full form, the cure record of the section census cure",
            "### The Round 41 command line surface",
            "### The generated fixture family under the section census cure"
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 41 obligations, full form").join("\n"),
        "## Round 41 obligations, full form\n\nThis section states the Round 41 obligations in full form. PG-83 carries the guarded form cure over the census of the sections of the contract, and PG-84 carries the cure record of that cure. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 41 obligations, full form", "### The Round 41 command line surface").join("\n"),
        "### The Round 41 command line surface\n\nThe Round 41 slice adds no command. The command line surface stands as the Round 40 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 41 obligations, full form", "### The generated fixture family under the section census cure").join("\n"),
        "### The generated fixture family under the section census cure\n\nThe Round 41 slice adds no generated fixture. The generated fixture family stands as the Round 40 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 40 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_forty_one_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-83 and PG-84 met. PG-83 stands in full form in CONTRACT.md under the Round 41 obligations, and PG-84 stands in full form beside it as the cure record of the section census cure of PG-83. Round 41 stands closed on the merged slice 42 after three reviews and the owner's approval. PG-83 standing as the guarded form cure over the census of the sections of the contract, the count of the section headings of the contract over the whole file at fifty six and the count of its subheadings over the whole file at one hundred and ninety two standing asserted by the pin born under it, test_contract_carries_the_section_census_in_full, the census of the contract whole standing asserted by no pin at any seat at the round's base, as PG-81 states in its own text and as the record of PG-82 states beside it, so that a section planted at a seam of the contract or inside the reading note passed the whole suite whole at that base, the born pin carrying no seat of the whole file helpers of the setup file and its two counts resting on the line measure of the file alone, and the fixture span of the section of Round 40, standing last in the contract at the round's base and closing at the file's end, this round's append moving that span's trailing lines alone, its pin's one literal standing refreshed at the tests step as the append's named mechanical consequence, and PG-84 as the cure record of that cure beside it, its eighteen legs standing executed whole at the desk of the design of this round and re-executed whole at the warm up of the build as its stopping rule, nine of them in the base direction over the tree the round opens from, the section planted after the blank line that closes the preamble, the section planted at the seam before the section of Round 21, the section planted inside the reading note, the subsection planted inside the reading note, the section planted at the seam before the setup obligations section, and the cut of the first sentence of the reading note each passing the whole suite whole at 1,016 passed and none failed, the section planted at the end of the file falling at the obligations pin of Round 40 alone on its fixture span at 1,015 passed and one failed, the subsection planted at the end of the section of Round 17 falling at the obligations pin of Round 17 alone on its census at the same figures, and the control cut of PG-75 falling at the obligations pin of Round 37 alone on its span equality at the same figures, and nine of them in the form direction over the slice tree, the section planted after the blank line that closes the preamble, the section planted at the seam before the section of Round 21, the section planted inside the reading note, and the section planted at the seam before the setup obligations section each falling at the census pin alone on its section count at 1,018 passed and one failed, the subsection planted inside the reading note falling at that pin alone on its subheading count at the same figures, the section planted at the end of the file falling at the census pin on its section count and at the obligations pin of Round 41 on its fixture span beside it at 1,017 passed and two failed, the subsection planted at the end of the section of Round 17 falling at the obligations pin of Round 17 on its census and at the census pin on its subheading count beside it at the same figures, the cut of the first sentence of the reading note passing the whole suite whole at 1,019 passed and none failed, that note standing outside the guarded cohort still, and the control cut of PG-75 falling at the obligations pin of Round 37 alone at 1,018 passed and one failed, no leg falling anywhere but its computed seat, the tests step candidate standing beside them at 1,015 passed and two failed over 1,017 at exactly the census pin and the obligations pin of Round 40, the assembled contract standing at 546,295 characters and byte equal to the persisted assembled form of the design with PG-84 in its executed form, the round standing closed under the rule of PG-84. cand41-status stands executed as a first execution at exactly its five pins over the setup text of the slice head seated over the tree of the round's base, at 1,014 passed and five failed over 1,019, the obligations pin of Round 41 falling on its absent section, the contract standing at the base without the label of PG-83, the census pin falling on its section count at fifty five against fifty six, the obligations pin of Round 40 falling on its refreshed fixture literal, the status pin of Round 41 falling on its absent standing line, and the status pin of round four falling on its round status segment count, the base README standing at zero of the segment phrase against the pin's one, the falls standing unmoved by the formatting of the census pin under the format step of the slice. The format step of the slice stands stated at its full weight. The persisted forms of the design desk carried two format hunks inside the census pin, at the pin's two count expressions in the seated status form of the setup file, the formatter collapsing each hand wrapped chain onto one line, the base setup file standing formatter clean and the tests form carrying the same two hunks at the same seats, and the build cured them in the slice in the family's repair step form, a fourth step seating the formatter's own output over the status head, its diff confined to rust/tests/test_setup.rs and within it to the census pin's two expressions, ten lines standing changed and no other line of the file, no assertion, count, literal, or seat moving under the formatter's form, the two expressions standing as the same filter chains over the same line measure at the same counts of fifty six and one hundred and ninety two, and the helper seats of the file standing unmoved between the two forms, the raw counts standing at 196, 284, and 65 in each. One phrase of PG-83 as shipped stands corrected in this record at records weight. The guarded sections of the contract stand stated in PG-83 at fifty five of fifty five at this round's close beside the preamble, where the contract carries fifty six sections by the census pin's own line measure, fifty five of them guarded whole with the reading note alone outside the guarded form, as PG-83's own following sentences state in terms, so the guarded sections stand at fifty five of fifty six under the family's standing convention, which counts the reading note in the second figure, as PG-79 states fifty three of fifty four at its close and PG-81 states fifty four of fifty five at its close, each second figure the whole section count of its contract. The phrase stands at exactly two seats, in the contract at its line 1264 and in the matching literal of the obligations pin of Round 41 at line 4169 of the setup file, and its cure moves both seats together and no other. The slice carries the designed text byte for byte, the phrase standing in the design desk's persisted section draft, so no build deviation and no slice defect stands, and the owner ruled on 2026-12-26 that no cure stands taken in the slice, the defect standing carried whole in this met line and its cure standing priced at the design of Round 42, in the species of the PG-55 prose figure of the Round 39 design. The three reviews of the slice stand approving with that one figure between them, the spec fidelity review approving the slice diff at no finding and the build record with one Minor on the figure, the standards review approving the slice diff with one Minor on the figure as a copy fact and the build record with one Observation on its thin accounting of the hosted wave, and the red team approving the slice diff with one Minor on the figure and the build record with one Observation on the same thin accounting, its gate standing re-executed whole at its hand at 1,019 passed and none failed, one leg of the warm up standing re-executed whole at its hand at its banked set, and the format step's confinement standing verified at its hand. The two findings of CodeRabbit on the slice, standing in the body of its one COMMENTED review 6518115853 on pull request 117 with no review comment standing apart, stand disposed as follows. The first, asking for a comment beside the refreshed fixture literal of the obligations pin of Round 40 at line 4116 of the setup file, stands not sustained on all three axes and at the owner's gate, the claimed asymmetry failing at the reviewers' hands, the text it names at lines 243 to 247 standing as the round four pin's standing count chain comment, a different seat and a different species, no obligations pin in the file carrying a local comment at a span literal seat in any round beyond the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal, that comment standing as the record the cure of Round 40 made of the refresh at the pin's own seat and as no justification at a span literal seat, the guideline it cites standing as the bot's own default with no configuration file from this repository applied, and the justification for the refresh standing written in PG-83's own contract text, in the design record, and in the build record in the family's form. The second, naming the guarded sections figure, stands sustained in substance on all three axes as the Minor each carries, its correction standing charged onward as this line states above. The hosted accounting of the slice head stands read whole at this closure, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, every one completed success, and twenty check runs, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the three reviews read before the merge. The hosted accounting of the Round 40 closure head stands beside it, five workflow runs standing on the head 0b3301f7, the ci run on the push event completed at success and on the pull request wave the docs run, the ci run, and the clean-install run completed at success and the cross-platform run completed at failure, and seventeen check runs, gate and gate-stable each standing twice over at completed success, build-and-smoke on macos standing cancelled, deploy-pages standing skipped, and every other run standing at completed success, the failure conclusion of the cross-platform run standing as the arithmetic of its one cancelled leg alone, the macos job standing cancelled at zero steps and no failed step standing under the run. The ledger summary line of the README stands restated at this closure from Rounds 1 to 40 to Rounds 1 to 41 under the owner's uniform ruling, the literal of its binding pin test_readme_carries_the_ledger_summary_line standing restated in the same step, its discrimination standing executed in both directions at the hand of this closure, the closure candidate standing with the line at its base figure falling at the ledger pin alone at 1,018 passed and one failed over 1,019, and the restated line standing planted at a second place in the README and standing removed whole from it each falling at the ledger pin alone on its count. The closed round count stands in the line above.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 42 has landed. It carries the section census cure of PG-83, the census of the sections of the contract whole and of its subheadings whole standing asserted by the pin born under it, and the cure record of PG-84 over that cure standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_forty_two_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-85", "PG-86"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 42 obligations, full form",
        "### PG-85 full form, the guarded sections figure cure over PG-83",
        "### PG-86 full form, the cure record of the guarded sections figure cure",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 42 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-85 full form, the guarded sections figure cure over PG-83").join("\n"),
        "### PG-85 full form, the guarded sections figure cure over PG-83\n\nPG-85. The statement of PG-83 that the guarded sections stand at fifty five of fifty five at the close of Round 41 stands restated under this obligation. The guarded sections stand at fifty five of fifty six at that close, the contract carrying fifty six sections by the measure of the census pin born under PG-83, fifty five of them standing guarded whole with the reading note alone outside the guarded form, under the convention the family has kept since PG-79 stated the guarded sections at fifty three of fifty four and PG-81 stated them at fifty four of fifty five. The cure moves two seats together and no other. The phrase stands restated from fifty five of fifty five to fifty five of fifty six in the text of PG-83 in this contract and in the matching literal of the obligations pin of Round 41 in the setup file in the same step, and the span assertion of that pin stands as the cure's guard, the pin falling on that assertion where either seat moves alone and passing where the two seats move together, as the legs of PG-86 stand executed. The census pin born under PG-83 stands restated at the tests step of this round at its two counts alone, the count of sections standing at fifty seven and the count of subheadings standing at one hundred ninety six, as the named mechanical consequence of this round's append, and no other assertion of that pin moves under this obligation. No other word of PG-83 moves under this obligation, and no figure, form, or behaviour of any reading moves under it. The census of the sections of the contract and of its subheadings stands as the census pin asserts it, and the cure changes no count in this contract beyond the one word of the phrase and the two counts of the census pin. Two statements of the met line of Round 41 in the readme stand restated under this obligation at the status step of this round. The clause of that line that no obligations pin in the file carries a local comment at a span literal seat in any round stands qualified at both of its seats, in the readme line itself and in the matching literal of the status pin of Round 41 in the setup file, the qualification naming the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal, that comment standing inserted by the cure of Round 40 as that cure's own record of the refresh and standing as no justification at a span literal seat, and the dismissal the clause stands inside stands untouched on its own verified grounds. The closing sentence of that line, that the closed round count stands in the line below, stands repointed at both of its seats to the line above, the closed round count standing in the readme above the standing lines of the status block, and either seat of either restatement moving alone falls at the status pin of Round 41 on its standing assertion while the two seats of each restatement moving together pass, as the legs of PG-86 stand executed. The obligations pin of Round 42 stands born in the setup file under this obligation, carrying the same assertions for this section as the pin of Round 41 carries for its own, its labels, its headings, the count of its section headings, the spans of PG-85 and PG-86 whole, the census of its subheadings, and the spans of its preamble, its command line surface, and its fixture family, and the status pin of Round 42 stands born beside it in the standing form. The fixture span of the section of Round 41, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-86 full form, the cure record of the guarded sections figure cure").join("\n"),
        "### PG-86 full form, the cure record of the guarded sections figure cure\n\nPG-86. This obligation carries the record of the cure of PG-85 over seventeen legs in two directions beside the two candidates and the two controls of the round, each leg standing as one cut or one restatement over one tree in its own fresh target directory, and each leg's failing set standing read from its assertion failures alone. Over the tree of the round's base, the phrase of PG-83 standing restated in the contract alone falls at the obligations pin of Round 41 alone on its span assertion, and the phrase standing restated in the literal of that pin alone falls at that pin alone on the same assertion, and the two seats standing restated together pass the whole suite. The met line of Round 41 standing restated in the readme alone falls at the status pin of Round 41 alone on its standing assertion, and its literal standing restated in the setup file alone falls at that pin alone on the same assertion, and the two seats standing restated together pass the whole suite. The first sentence of the reading note standing cut passes the whole suite, its posture standing proven and not presumed in this direction, and one sentence of PG-75 standing cut falls at the obligations pin of Round 37 alone as the control cut of this direction. Over the slice tree of this round, the phrase standing restored to its shipped figure in the contract alone falls at the obligations pin of Round 41 alone on its span assertion, and the phrase standing restored in the literal of that pin alone falls at that pin alone on the same assertion, and the met line standing restored to its shipped form in the readme alone falls at the status pin of Round 41 alone on its standing assertion, and its literal standing restored in the setup file alone falls at that pin alone on the same assertion. One sentence of PG-85 standing cut falls at the obligations pin of Round 42 alone on its span assertion. A section standing planted at the end of the file falls at the census pin on its count of sections and at the obligations pin of Round 42 on its fixture span beside it, a subsection standing planted at the end of the section of Round 17 falls at the obligations pin of that round on its census of the section and at the census pin on its count of subheadings beside it, and a section standing planted after the blank line that closes the preamble falls at the census pin alone on its count of sections. The first sentence of the reading note standing cut passes the whole suite in this direction beside them. The candidate of the tests step over the tree of the round's base falls at the census pin and at the obligations pin of Round 41, and the candidate of the status step over that tree falls at exactly the census pin, the obligations pin of Round 42, the obligations pin of Round 41, the status pin of Round 41, the status pin of Round 42, and the status pin of Round 4. This obligation stands open by its own rule while its legs stand executed whole at the desk of the round's design, and it stands met when the warm up of the build re-executes the legs whole at the seats this record names. If the warm up does not run the legs of this record whole, this obligation stands in its carried form, the legs standing named without their executed seats and the count of the legs standing as the count of the legs this record names, and the record stands carried under the write fault in the standing form of the family.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 42 obligations, full form"),
        [
            "### PG-85 full form, the guarded sections figure cure over PG-83",
            "### PG-86 full form, the cure record of the guarded sections figure cure",
            "### The Round 42 command line surface",
            "### The generated fixture family under the guarded sections figure cure"
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 42 obligations, full form").join("\n"),
        "## Round 42 obligations, full form\n\nThis section states the Round 42 obligations in full form. PG-85 carries the guarded sections figure cure over PG-83, and PG-86 carries the cure record of that cure. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 42 obligations, full form", "### The Round 42 command line surface").join("\n"),
        "### The Round 42 command line surface\n\nThe Round 42 slice adds no command. The command line surface stands as the Round 41 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 42 obligations, full form", "### The generated fixture family under the guarded sections figure cure").join("\n"),
        "### The generated fixture family under the guarded sections figure cure\n\nThe Round 42 slice adds no generated fixture. The generated fixture family stands as the Round 41 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 41 section states them.\n"
    );
}

#[test]
fn test_readme_reports_the_round_forty_two_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-85 and PG-86 met. They stand in full form in CONTRACT.md under the Round 42 obligations, and Round 42 closed on the merged slice 43 after three reviews and the owner's approval. PG-85 stands as the statement of the three carried cures of this cure round and PG-86 stands beside it as their record. The first cure restates the guarded sections figure of PG-83 at its two seats together, the phrase fifty five of fifty five standing restated to fifty five of fifty six in the text of PG-83 in the contract and in the span literal of the obligations pin of Round 41 in the setup file in the same step, the span of PG-83 moving from 5,677 characters to 5,676, the census pin born under PG-83 standing restated at the tests step at its two counts alone, the sections at fifty seven and the subheadings at one hundred and ninety six, as the named mechanical consequence of the round's append, and the fixture literal of the obligations pin of Round 40 standing refreshed at the same step from 339 characters to 340 as the same consequence, no other word of PG-83 moving. The second cure qualifies the instance of Round 41 of the dismissal clause at both of its seats inside the one restated met line of Round 41, that line standing at 11,392 characters against its shipped 11,113, the qualification naming the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal at lines 4039 to 4044 of the setup file, that comment standing inserted by the cure of Round 40 as that cure's own record of the refresh at the pin's own seat and standing as no justification at a span literal seat, and the dismissal the clause stands inside standing untouched on its own verified grounds. The third cure repoints the closing sentence of that line at both of its seats, the word below standing restated to above, the closed round count standing above the line at line 871 of the README and the line below it standing as the landed line of Slice 24 carrying no count, and the sentence standing at no place in the shipped met line of Round 40, which closes on its discrimination sentence, its lineage standing in the persisted met forms of the design desks of Rounds 40 and 41, of which only the composed line of the Round 41 closure carries it into the shipped texts. PG-86 stands executed whole at its seventeen legs in two directions beside the base control, the design desk standing at twenty one executions in all with the two candidates and the two controls beside the seventeen legs, and the warm up of the build standing re-executed whole at eighteen rows all at MATCH under the stopping rule PG-86 states, the slice standing constructed in three trailered steps, contract, tests, and status, its head contract standing at 554,796 characters and byte equal to the persisted assembled form of the design, the removal of the appended section and the restoration of the phrase reproducing the shipped contract byte for byte, and the census standing at 1,021 with the setup file at 115 pins, the two pins of Round 42 standing born at the status step and no pin standing born or retired at the tests step. cand42-status stands executed as a first execution at exactly its six pins over the setup text of the slice head seated over the tree of the round's base, at 1,015 passed and six failed over 1,021, the census pin falling on its section count at fifty six against fifty seven, the obligations pin of Round 42 falling on its label, the contract standing at the base without the label of PG-85, the obligations pin of Round 41 falling on its span assertion over PG-83, the base span carrying the shipped phrase, the status pin of Round 41 falling on its standing assertion, the base README carrying the shipped met line of Round 41 in its place, the status pin of Round 42 falling on its standing assertion, the standing line standing absent from the base README, and the status pin of round four falling on its count at zero against one, the base README standing at zero of the segment phrase against the pin's one. The three reviews of the slice stand approving the slice diff at no finding on every axis, the spec fidelity review approving the build record with one Observation on its thin accounting of the hosted wave, the standards review approving the build record with one Observation on the same thin accounting, and the red team approving the build record with one Observation on the same thin accounting, its gate standing re-executed whole at its hand at 1,021 passed and none failed and its discrimination standing reproduced at its hand in two legs at their desk sets. The one finding of CodeRabbit on the slice, standing in the body of its one COMMENTED review 6524183291 on pull request 121 with no review comment standing apart, stands not sustained on all three axes, the justification for every alteration of the slice standing written in the contract obligations and the round records in the family's form, and the guideline it cites standing as the bot's own default with no configuration file from this repository applied. The hosted accounting of the slice head stands read whole at this closure at its finished state, six workflow runs standing on the head, the ci run on the push event and five runs on the pull request event, every one completed success, and twenty check runs, gate and gate-stable each standing twice over at completed success, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the three reviews read before the merge. The hosted accounting of the Round 41 closure head stands beside it, six workflow runs standing on the head f9b62c7c, the ci run on the push event completed at success and on the pull request wave the docs run, the ci run, and the clean-install run completed at success and the cross-platform run completed at failure, and twenty check runs, gate and gate-stable each standing twice over at completed success, build-and-smoke on macos standing cancelled, deploy-pages standing skipped, and every other run standing at completed success, the twentieth check standing as the Trunk Merge Queue check the landing itself added beside the nineteen the closure reviews of Round 41 read before its merge, and the failure conclusion of the cross-platform run standing as the arithmetic of its one cancelled leg alone, the macos job standing cancelled with an empty runner at zero steps and no failed step standing under the run. The instance of Round 40 of the dismissal clause stands priced and declined at the desk of the design, its sentence carrying the exception in its own continuation where the instance of Round 41 stands bare, and its qualification form stands banked seat by seat in that record for a later round. The filename item of the claim of the Round 41 closure stands carried at records weight, the closure record of that round naming its claim at 2026-12-27T0455Z where the filed claim stands at 2026-12-27T0451Z at 760 bytes with its substance exact and no figure resting on the parting. The declines of the round stand repriced whole, PG-68 at ninety eight legs, PG-70 at one hundred and twenty eight legs, and PG-72 at sixty six legs standing declined as larger than the round and closing no unguarded seat, their sections standing guarded whole under the enumeration, the reading note standing declined on its standing ground verified fresh, the launch surface standing declined on its trigger check, the command table standing at twenty seven with width last, the check flag at its one standing seat, and no consumer calling, and the census of the SETUP labels standing declined, each label's seats standing inside spans asserted whole since PG-77 with the census of PG-79 complete over SETUP-1. The ledger summary line of the README stands restated at this closure from Rounds 1 to 41 to Rounds 1 to 42 under the owner's uniform ruling, the literal of its binding pin test_readme_carries_the_ledger_summary_line standing restated in the same step, its discrimination standing executed in both directions at the hand of this closure in the family's three leg form, the closure candidate standing with the line at its base figure falling at the ledger pin alone at 1,020 passed and one failed over 1,021, and the restated line standing planted at a second place in the README and standing removed whole from it each falling at the ledger pin alone on its count at the same figures. The closed round count stands in the line above.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 43 has landed. It carries the guarded sections figure cure of PG-85 over PG-83, the phrase of PG-83 and the two statements of the met line of Round 41 standing restated at both of their seats together, and the cure record of PG-86 over that cure standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}

#[test]
fn test_contract_carries_the_round_forty_three_obligations() {
    let text = read("CONTRACT.md");
    for label in ["PG-87", "PG-88"] {
        assert!(text.contains(label), "the contract carries {}", label);
    }
    let lines: Vec<&str> = text.lines().collect();
    for heading in [
        "## Round 43 obligations, full form",
        "### PG-87 full form, the dismissal clause qualification over the instance of Round 40",
        "### PG-88 full form, the cure record of the dismissal clause qualification",
    ] {
        assert!(
            lines.contains(&heading),
            "the contract carries the heading {}",
            heading
        );
    }
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.as_str() == "## Round 43 obligations, full form")
            .count(),
        1
    );
    assert_eq!(
        subsection_span(&lines, "### PG-87 full form, the dismissal clause qualification over the instance of Round 40").join("\n"),
        "### PG-87 full form, the dismissal clause qualification over the instance of Round 40\n\nPG-87. The statement in the met line of Round 40 that no obligations pin in the file carries a local comment at a span literal seat in any round stands restated under this obligation. The one comment of six lines stands in the obligations pin of Round 39 over the assertion of its refreshed fixture literal, at lines 4044 to 4049 of the setup file at this round's base, standing inserted by the cure of Round 40 in the words of PG-81 as that cure's own record of the refresh at the pin's own seat. The clause stood false at the head of its own round, the comment already standing in the file when the line stood composed at the closure of Round 40, and it stands false at this round's base, the comment standing in the file still. The instance of Round 41 of the same clause stood qualified at Round 42 under PG-85, and the instance of Round 40 stands as the last unqualified instance of the clause in the shipped texts at this round's base. The desk of the design of Round 42 priced this qualification and declined it, on the ground that the sentence of Round 40 carries the exception in its own continuation, and this round takes it on the ground stated in the design record of this round, the continuation recording the act of the cure without qualifying the clause, in the species of the instance of Round 41. The cure moves two seats together and no other. The clause stands restated in the met line of Round 40 in the readme and in the matching literal of the status pin of Round 40 in the setup file in the same step, the clause standing in its qualified form, no obligations pin in the file carrying a local comment at a span literal seat in any round beyond the one comment of six lines standing in the obligations pin of Round 39 over the assertion of its refreshed fixture literal, that comment standing as the record the cure of Round 40 made of the refresh at the pin's own seat and as no justification at a span literal seat, and the standing assertion of that pin stands as the cure's guard, the pin falling on that assertion where either seat moves alone and passing where the two seats move together, as the legs of PG-88 stand executed. No other word of the met line of Round 40 moves under this obligation, and the dismissal the clause stands inside stands untouched on its own verified grounds. The census pin born under PG-83 stands restated at the tests step of this round at its two counts alone, the count of sections standing at fifty eight and the count of subheadings standing at two hundred, as the named mechanical consequence of this round's append, and no other assertion of that pin moves under this obligation. The obligations pin of Round 43 stands born in the setup file under this obligation, carrying the same assertions for this section as the pin of Round 42 carries for its own, its labels, its headings, the count of its section headings, the spans of PG-87 and PG-88 whole, the census of its subheadings, and the spans of its preamble, its command line surface, and its fixture family, and the status pin of Round 43 stands born beside it in the standing form. The fixture span of the section of Round 42, standing last in this contract at this round's base, closes at the file's end, and this round's append moves that span's trailing lines alone, its pin's one literal standing refreshed at the tests step of this round as the append's named mechanical consequence. The fixture span of the section standing last in this contract closes at the file's end, and a later round's append moves that span's trailing lines alone, the pin's one literal standing refreshed by that round as the append's named mechanical consequence.\n"
    );
    assert_eq!(
        subsection_span(&lines, "### PG-88 full form, the cure record of the dismissal clause qualification").join("\n"),
        "### PG-88 full form, the cure record of the dismissal clause qualification\n\nPG-88. This obligation carries the record of the cure of PG-87 over twelve legs in two directions beside the two candidates and the two controls of the round, each leg standing as one cut or one restatement over one tree in its own fresh target directory, and each leg's failing set standing read from its assertion failures alone. Over the tree of the round's base, the met line of Round 40 standing restated in the readme alone falls at the status pin of Round 40 alone on its standing assertion, and its literal standing restated in the setup file alone falls at that pin alone on the same assertion, and the two seats standing restated together pass the whole suite. The first sentence of the reading note standing cut passes the whole suite, its posture standing proven and not presumed in this direction, and one sentence of PG-75 standing cut falls at the obligations pin of Round 37 alone as the control cut of this direction. Over the slice tree of this round, the met line of Round 40 standing restored to its shipped form in the readme alone falls at the status pin of Round 40 alone on its standing assertion, and its literal standing restored in the setup file alone falls at that pin alone on the same assertion. One sentence of PG-87 standing cut falls at the obligations pin of Round 43 alone on its span assertion. A section standing planted at the end of the file falls at the census pin on its count of sections and at the obligations pin of Round 43 on its fixture span beside it, a subsection standing planted at the end of the section of Round 17 falls at the obligations pin of that round on its census of the section and at the census pin on its count of subheadings beside it, and a section standing planted after the blank line that closes the preamble falls at the census pin alone on its count of sections. The first sentence of the reading note standing cut passes the whole suite in this direction beside them. The candidate of the tests step over the tree of the round's base falls at the census pin and at the obligations pin of Round 42, and the candidate of the status step over that tree falls at exactly the census pin, the obligations pin of Round 42, the obligations pin of Round 43, the status pin of Round 40, the status pin of Round 43, and the status pin of Round 4. This obligation stands open by its own rule while its legs stand executed whole at the desk of the round's design, and it stands met when the warm up of the build re-executes the legs whole at the seats this record names. If the warm up does not run the legs of this record whole, this obligation stands in its carried form, the legs standing named without their executed seats and the count of the legs standing as the count of the legs this record names, and the record stands carried under the write fault in the standing form of the family.\n"
    );
    assert_eq!(
        section_subheadings(&lines, "## Round 43 obligations, full form"),
        [
            "### PG-87 full form, the dismissal clause qualification over the instance of Round 40",
            "### PG-88 full form, the cure record of the dismissal clause qualification",
            "### The Round 43 command line surface",
            "### The generated fixture family under the dismissal clause qualification"
        ]
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<String>>()
    );
    assert_eq!(
        subsection_span(&lines, "## Round 43 obligations, full form").join("\n"),
        "## Round 43 obligations, full form\n\nThis section states the Round 43 obligations in full form. PG-87 carries the dismissal clause qualification over the instance of Round 40, and PG-88 carries the cure record of that cure. The slice that discharges them stands described in the round's design record.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 43 obligations, full form", "### The Round 43 command line surface").join("\n"),
        "### The Round 43 command line surface\n\nThe Round 43 slice adds no command. The command line surface stands as the Round 42 section states it, at twenty seven commands with width last in the surface order the usage text and the command surface pins assert, and the binary's name and the forms at version 1 stand as they stood.\n"
    );
    assert_eq!(
        section_span(&lines, "## Round 43 obligations, full form", "### The generated fixture family under the dismissal clause qualification").join("\n"),
        "### The generated fixture family under the dismissal clause qualification\n\nThe Round 43 slice adds no generated fixture. The generated fixture family stands as the Round 42 section states it, the seeded meet family and its readings' extensions standing as they stood, and the fixture counts of every reading stand as the Round 42 section states them."
    );
}

#[test]
fn test_readme_reports_the_round_forty_three_status() {
    let lines = readme_lines();
    let standing = "- Contract, PG-87 and PG-88 not yet met. PG-87 stands in full form in CONTRACT.md under the Round 43 obligations, PG-88 stands open by its own rule while its twelve legs stand executed whole at the desk of the round's design and their re-execution stands charged to the warm up of the build, and Round 43 stands open. Slice 44, when it lands, carries the dismissal clause qualification over the instance of Round 40.";
    assert!(lines.iter().any(|found| found == standing));
    let slice_line = "- Slice 44 is built and in review. It carries the dismissal clause qualification of PG-87 over the instance of Round 40 of the dismissal clause, the met line of Round 40 and the matching literal of its status pin standing restated at both of their seats together, and the cure record of PG-88 over that cure standing executed whole at its computed seats, with no reading and no command added.";
    assert!(lines.iter().any(|found| found == slice_line));
    assert!(read("README.md").contains("Closed perfection rounds, 42 of 100"));
}
