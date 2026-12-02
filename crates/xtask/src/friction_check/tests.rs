use super::*;

const AREAS: &str = "| Area | What it covers |\n| ---- | ---- |\n| `menu` | menus |\n| `list cursor` | cursors |\n| `drawing` | panels |\n| `game` | the game |\n";
const HEADER: &str = "| Date | Ticket | The job | Area | Estimate | Measured | Net | Ratio | Outcome | Follow-up |\n| - | - | - | - | - | - | - | - | - | - |\n";
const ROADMAP: &str = "# Roadmap\n\n## Milestones\n\n| Block | Milestone | Outcome | Tickets |\n| ----- | --------- | ------- | ------- |\n| `05xx` | M4 Enemy AI | bots | 0501–0509 |\n| `11xx` | The engine | carve | 1101–1187 |\n\n## Later\n\n| Block | x |\n| - | - |\n| `07xx` | not a milestone |\n";

fn row(ticket: &str, area: &str, net: &str, ratio: &str, outcome: &str) -> String {
    format!(
        "| 2026-11-29 | {ticket} | a job | {area} | 10 | 20 | {net} | {ratio} | {outcome} | — |\n"
    )
}

fn log(rows: &[String]) -> String {
    format!(
        "# Engine friction log\n\n## Areas\n\n{AREAS}\n## Log\n\n{HEADER}{}\n## Sweeps\n",
        rows.concat()
    )
}

fn file(name: &str, text: &str) -> TicketFile {
    (name.to_owned(), text.to_owned())
}

/// Tickets open in both blocks, so no milestone trigger fires.
fn busy() -> Vec<TicketFile> {
    vec![file("0505-a.md", "a"), file("1170-b.md", "b")]
}

fn accept(ticket: &str, area: &str) -> String {
    row(ticket, area, "+12", "1.5×", "accept: fine")
}

fn three_on_menu() -> String {
    log(&[
        accept("1201", "`menu`"),
        accept("1202", "`menu`"),
        accept("1203", "`menu`"),
    ])
}

#[test]
fn three_counting_rows_on_one_area_fire_with_the_message() {
    let report = evaluate(&three_on_menu(), ROADMAP, &busy(), &[]);
    assert_eq!(
        report.problems,
        [
            "friction-check: a sweep is due: three rows on \"menu\" since the last sweep (1201, 1202, 1203) count as accept or 2×–3×.\n\
             Write the next sweep ticket now, in this PR, with the write-ticket skill: copy the last sweep ticket as the \
             engine-friction skill's Sweep section says, and put \"**Sweep trigger:** area `menu`\" in its Context."
        ]
    );
}

#[test]
fn an_open_sweep_ticket_lets_three_rows_pass() {
    let mut open = busy();
    open.push(file(
        "1450-sweep.md",
        "## Context\n\n**Sweep trigger:** milestone `11xx`\n",
    ));
    let report = evaluate(&three_on_menu(), ROADMAP, &open, &[]);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert_eq!(report.open_sweep.as_deref(), Some("1450-sweep.md"));
}

#[test]
fn a_quoted_trigger_is_not_a_sweep_ticket() {
    let mut open = busy();
    open.push(file(
        "1451-x.md",
        "- `**Sweep trigger:** area \\`menu\\`` in its Context\n",
    ));
    assert_eq!(
        evaluate(&three_on_menu(), ROADMAP, &open, &[])
            .problems
            .len(),
        1
    );
}

#[test]
fn which_rows_count() {
    let rows = [
        // A refactor: a negative or zero net turns the ratio off.
        row("1", "`menu`", "−40", "5.0×", "4: accept"),
        row("2", "`menu`", "0", "2.5×", "accept"),
        // A ratio from 2× to under 3×, and an accept with no net.
        row("3", "`menu`", "+5", "2.5×", "under 3×, fine"),
        row("4", "`menu`", "—", "—", "accept: a sweep's leftover"),
        // Outcome 3 at 1.5× doesn't; outcome 4 after a `;` does.
        row("5", "`menu`", "+5", "1.5×", "3: game-side structure"),
        row(
            "6",
            "`menu`",
            "+5",
            "1.2×",
            "1: engine; 4: a small leftover",
        ),
        // 3× is a review, not the middling band.
        row("7", "`menu`", "+5", "3.0×", "1: engine feature"),
        row("8", "`menu`", "+5", "1.0×", "40 lines, under 2×"),
    ];
    let report = evaluate(&log(&rows), ROADMAP, &busy(), &[]);
    assert_eq!(report.counts["menu"], ["3", "4", "6"]);
    assert_eq!(report.problems.len(), 1);
}

#[test]
fn rows_before_the_last_sweep_or_an_area_review_dont_count() {
    let rows = [
        accept("1", "`menu`"),
        accept("2", "`menu`"),
        row("1153 (sweep)", "`drawing`", "—", "1.2×", "1: a box"),
        accept("3", "`menu`"),
        accept("4", "`list cursor`"),
        accept("5", "`menu`"),
        row(
            "1174 (area review)",
            "`menu`; `drawing`",
            "—",
            "—",
            "4: accept",
        ),
        accept("6", "`menu`"),
        accept("7", "`list cursor`"),
    ];
    let report = evaluate(&log(&rows), ROADMAP, &busy(), &[]);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert_eq!(report.counts["menu"], ["6"]);
    assert_eq!(report.counts["list cursor"], ["4", "7"]);
    assert!(!report.counts.contains_key("drawing"));
}

#[test]
fn a_row_with_two_areas_counts_for_both() {
    let rows = [
        accept("1", "`menu`; `game`"),
        accept("2", "`menu`"),
        accept("3", "`game`"),
    ];
    let report = evaluate(&log(&rows), ROADMAP, &busy(), &[]);
    assert_eq!(report.counts["menu"], ["1", "2"]);
    assert_eq!(report.counts["game"], ["1", "3"]);
    assert_eq!(
        success_line(&report),
        "friction-check: no sweep due (areas since the last sweep: game 2, menu 2)"
    );
}

#[test]
fn an_unknown_or_empty_area_and_a_bad_net_fail() {
    let rows = [
        row("1", "`menus`", "+1", "1.0×", "under 2×"),
        row("2", "", "+1", "1.0×", "under 2×"),
        row("3", "`menu`", "", "1.0×", "under 2×"),
    ];
    let problems = evaluate(&log(&rows), ROADMAP, &busy(), &[]).problems;
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(
        problems[0].contains("area \"menus\" is not in the Areas list"),
        "{}",
        problems[0]
    );
    assert!(problems[1].contains("an empty Area"), "{}", problems[1]);
    assert!(problems[2].contains("Net is \"\""), "{}", problems[2]);
}

#[test]
fn a_log_without_the_columns_fails() {
    let old = format!(
        "{AREAS}\n| Date | Ticket | The job | Outcome |\n| - | - | - | - |\n| d | 1 | j | accept |\n"
    );
    let problems = evaluate(&old, ROADMAP, &busy(), &[]).problems;
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("no `Area` column"), "{}", problems[0]);
}

#[test]
fn a_block_with_only_a_sweep_ticket_open_is_closed() {
    let open = [
        file("0505-a.md", "a"),
        file("1450-sweep.md", "**Sweep trigger:** milestone `05xx`\n"),
    ];
    assert_eq!(closed_blocks(ROADMAP, &open), ["11xx"]);
}

#[test]
fn a_closed_block_passes_when_a_done_ticket_names_it_and_fails_when_none_does() {
    let empty = log(&[]);
    let open = [file("1170-b.md", "b")];
    let problems = evaluate(&empty, ROADMAP, &open, &[]).problems;
    assert_eq!(
        problems,
        [
            "friction-check: a sweep is due: the `05xx` block has no open tickets left and no sweep ticket names it.\n\
             Write the next sweep ticket now, in this PR, with the write-ticket skill: copy the last sweep ticket as the \
             engine-friction skill's Sweep section says, and put \"**Sweep trigger:** milestone `05xx`\" in its Context."
        ]
    );
    // Another block's trigger doesn't name it.
    let other = [file(
        "1440-sweep.md",
        "**Sweep trigger:** milestone `11xx`\n",
    )];
    assert_eq!(evaluate(&empty, ROADMAP, &open, &other).problems.len(), 1);
    let done = [file(
        "1440-sweep.md",
        "**Sweep trigger:** area `menu`\n**Sweep trigger:** milestone `05xx`\n",
    )];
    let problems = evaluate(&empty, ROADMAP, &open, &done).problems;
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn nets_ratios_and_outcome_4() {
    assert_eq!(parse_net("+67"), Ok(Some(67)));
    assert_eq!(parse_net("−151"), Ok(Some(-151)));
    assert_eq!(parse_net("-151"), Ok(Some(-151)));
    assert_eq!(parse_net("0"), Ok(Some(0)));
    assert_eq!(parse_net("—"), Ok(None));
    assert!(parse_net("about 40").is_err());
    assert_eq!(parse_ratio("2.65×"), Some(2.65));
    assert_eq!(parse_ratio("17×"), Some(17.0));
    assert_eq!(parse_ratio("—"), None);
    assert!(is_outcome_4("4"));
    assert!(is_outcome_4("4: accept"));
    assert!(!is_outcome_4("40 lines"));
    assert!(!is_outcome_4("4.2× over"));
}

#[test]
fn ticket_files_reads_only_numbered_markdown() {
    let dir = std::env::temp_dir().join(format!("xtask-friction-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("1450-sweep.md"),
        "**Sweep trigger:** area `menu`\n",
    )
    .unwrap();
    fs::write(dir.join("README.md"), "not a ticket").unwrap();
    fs::write(dir.join("1451-notes.txt"), "not a ticket either").unwrap();
    let files = ticket_files(&dir).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        files,
        [file("1450-sweep.md", "**Sweep trigger:** area `menu`\n")]
    );
}

/// The acceptance criterion: the repository's own log, roadmap and tickets
/// pass.
#[test]
fn the_repository_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let line = check(&root).unwrap_or_else(|problems| panic!("{}", problems.join("\n")));
    assert!(line.starts_with("friction-check: no sweep due"), "{line}");
}
