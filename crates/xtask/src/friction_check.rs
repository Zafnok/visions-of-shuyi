//! `cargo xtask friction-check` (ticket 1174): fails when an engine-friction
//! sweep is due and no sweep ticket is filed (ADR-0092, its 1174
//! amendment). It reads the friction log's outcomes, `docs/ROADMAP.md`'s
//! milestones and the ticket folders; never a diff, a ratio gate or the
//! network.
//!
//! Two triggers, the `engine-friction` skill's *When a sweep runs*:
//!
//! - **area**: three rows on one area since the last `(sweep)` row that
//!   count (outcome "accept" or 4, or a ratio from 2× to under 3×, and a
//!   net above zero or `—`), unless a sweep ticket is open;
//! - **milestone**: a roadmap block with no open ticket left but sweep
//!   tickets, unless a ticket in `open/` or `done/` names it in its
//!   `**Sweep trigger:** milestone` line.
//!
//! [`check`] is the function 0181's `check-pr` calls; [`command`] is the
//! command.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The friction log, from the repository's root.
pub const LOG: &str = "docs/engine/friction.md";
/// The roadmap, whose *Milestones* table names the blocks.
pub const ROADMAP: &str = "docs/ROADMAP.md";
/// The line a sweep ticket's Context starts its trigger with.
const TRIGGER: &str = "**Sweep trigger:**";

/// A ticket file: its name and text.
pub type TicketFile = (String, String);

/// What the check found: the problems (empty when it passes) and, per
/// area, the counting rows since the last sweep.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub problems: Vec<String>,
    pub counts: BTreeMap<String, Vec<String>>,
    /// An open sweep ticket's name, when there is one.
    pub open_sweep: Option<String>,
}

/// The check on `repo_root`'s files: the success line, or the problems.
pub fn check(repo_root: &Path) -> Result<String, Vec<String>> {
    let read = |path: &str| {
        fs::read_to_string(repo_root.join(path))
            .map_err(|e| vec![format!("friction-check: can't read {path}: {e}")])
    };
    let log = read(LOG)?;
    let roadmap = read(ROADMAP)?;
    let open = ticket_files(&repo_root.join("tickets/open")).map_err(|e| vec![e])?;
    let done = ticket_files(&repo_root.join("tickets/done")).map_err(|e| vec![e])?;
    let report = evaluate(&log, &roadmap, &open, &done);
    if report.problems.is_empty() {
        Ok(success_line(&report))
    } else {
        Err(report.problems)
    }
}

/// `cargo xtask friction-check`: prints the result, exit code 1 on a
/// problem.
pub fn command(repo_root: &Path) -> u8 {
    match check(repo_root) {
        Ok(line) => {
            println!("{line}");
            0
        }
        Err(problems) => {
            for problem in problems {
                eprintln!("{problem}");
            }
            1
        }
    }
}

/// The ticket files of `dir` (`NNNN-*.md`), sorted by name.
fn ticket_files(dir: &Path) -> Result<Vec<TicketFile>, String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("friction-check: can't read {}: {e}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_ticket_name(&name) {
            let text = fs::read_to_string(entry.path())
                .map_err(|e| format!("friction-check: can't read {name}: {e}"))?;
            files.push((name, text));
        }
    }
    files.sort();
    Ok(files)
}

fn is_ticket_name(name: &str) -> bool {
    name.len() > 4
        && name.as_bytes()[..4].iter().all(u8::is_ascii_digit)
        && Path::new(name).extension().is_some_and(|e| e == "md")
}

/// Every check, over the files' texts.
pub fn evaluate(log: &str, roadmap: &str, open: &[TicketFile], done: &[TicketFile]) -> Report {
    let mut report = Report {
        open_sweep: open
            .iter()
            .find(|(_, text)| !sweep_triggers(text).is_empty())
            .map(|(name, _)| name.clone()),
        ..Report::default()
    };
    match read_log(log) {
        Ok(rows) => {
            report.counts = area_counts(&rows);
            if report.open_sweep.is_none() {
                for (area, tickets) in &report.counts {
                    if tickets.len() >= 3 {
                        report.problems.push(area_message(area, tickets));
                    }
                }
            }
        }
        Err(problems) => report.problems.extend(problems),
    }
    for block in closed_blocks(roadmap, open) {
        let named = open.iter().chain(done).any(|(_, text)| {
            sweep_triggers(text)
                .iter()
                .any(|t| t.starts_with("milestone") && t.contains(&format!("`{block}`")))
        });
        if !named {
            report.problems.push(milestone_message(&block));
        }
    }
    report
}

/// One row of the log, the cells the check reads.
#[derive(Debug, PartialEq)]
struct Row {
    ticket: String,
    areas: Vec<String>,
    /// `None` for `—`.
    net: Option<i64>,
    ratio: Option<f64>,
    outcome: String,
}

/// The log's rows, or every problem in them.
fn read_log(log: &str) -> Result<Vec<Row>, Vec<String>> {
    let fail = |line: usize, what: String| format!("friction-check: {LOG} line {line}: {what}");
    let areas = table_after(log, "| Area |")
        .map(|(_, _, rows)| {
            rows.into_iter()
                .filter_map(|(_, cells)| cells.first().map(|c| unquote(c)))
                .collect::<Vec<_>>()
        })
        .ok_or_else(|| {
            vec![format!(
                "friction-check: {LOG} has no Areas table (a header row starting `| Area |`)"
            )]
        })?;
    let (header_line, header, rows) = table_after(log, "| Date | Ticket |").ok_or_else(|| {
        vec![format!(
            "friction-check: {LOG} has no log table (a header row starting `| Date | Ticket |`)"
        )]
    })?;
    let column = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| vec![fail(header_line, format!("the log has no `{name}` column"))])
    };
    let (ticket, area, net, ratio, outcome) = (
        column("Ticket")?,
        column("Area")?,
        column("Net")?,
        column("Ratio")?,
        column("Outcome")?,
    );
    let mut problems = Vec::new();
    let mut out = Vec::new();
    for (line, cells) in rows {
        if cells.len() != header.len() {
            problems.push(fail(
                line,
                format!("{} cells, the header has {}", cells.len(), header.len()),
            ));
            continue;
        }
        let row_areas: Vec<String> = cells[area]
            .split(';')
            .map(unquote)
            .filter(|a| !a.is_empty())
            .collect();
        if row_areas.is_empty() {
            problems.push(fail(line, "an empty Area".to_owned()));
        }
        for unknown in row_areas.iter().filter(|a| !areas.contains(a)) {
            problems.push(fail(
                line,
                format!("area \"{unknown}\" is not in the Areas list (add it there in this PR, or use one that is)"),
            ));
        }
        let row_net = match parse_net(&cells[net]) {
            Ok(n) => n,
            Err(what) => {
                problems.push(fail(line, what));
                None
            }
        };
        out.push(Row {
            ticket: cells[ticket].clone(),
            areas: row_areas,
            net: row_net,
            ratio: parse_ratio(&cells[ratio]),
            outcome: cells[outcome].clone(),
        });
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

/// The first table whose header row starts with `start`: the header's line
/// number (from 1), its cells, and each row's line number and cells.
#[allow(clippy::type_complexity)]
fn table_after(text: &str, start: &str) -> Option<(usize, Vec<String>, Vec<(usize, Vec<String>)>)> {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|l| l.starts_with(start))?;
    let rows = lines
        .iter()
        .enumerate()
        .skip(at + 2)
        .take_while(|(_, l)| l.starts_with('|'))
        .map(|(i, l)| (i + 1, cells(l)))
        .collect();
    Some((at + 1, cells(lines[at]), rows))
}

fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|c| c.trim().to_owned()).collect()
}

fn unquote(cell: &str) -> String {
    cell.trim().trim_matches('`').trim().to_owned()
}

/// `+67`, `−151` (or `-151`), `0`, or `—` (a sweep or area review).
fn parse_net(cell: &str) -> Result<Option<i64>, String> {
    let cell = cell.trim();
    if cell == "—" {
        return Ok(None);
    }
    cell.replace('\u{2212}', "-")
        .trim_start_matches('+')
        .parse()
        .map(Some)
        .map_err(|_| {
            format!("Net is \"{cell}\": write the change's net lines (`+67`, `−151`, `0`) or `—`")
        })
}

/// The number before `×`, when there is one.
fn parse_ratio(cell: &str) -> Option<f64> {
    let number: String = cell
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    number.parse().ok()
}

/// Whether a row counts toward its areas' trigger.
fn row_counts(row: &Row) -> bool {
    let grew = row.net.is_none_or(|n| n > 0);
    let outcome = row.outcome.trim();
    let accepted = outcome.to_lowercase().starts_with("accept")
        || outcome.split(';').any(|f| is_outcome_4(f.trim()));
    let middling = row.ratio.is_some_and(|r| (2.0..3.0).contains(&r));
    grew && (accepted || middling)
}

/// A finding of outcome 4: `4`, `4:`, `4,` or `4 …`, not `40` or `4.2×`.
fn is_outcome_4(finding: &str) -> bool {
    finding.strip_prefix('4').is_some_and(|rest| {
        rest.chars()
            .next()
            .is_none_or(|c| matches!(c, ':' | ',' | ' '))
    })
}

/// Per area, the tickets of the counting rows after the last `(sweep)` row;
/// an `(area review)` row restarts the areas it names.
fn area_counts(rows: &[Row]) -> BTreeMap<String, Vec<String>> {
    let from = rows
        .iter()
        .rposition(|r| r.ticket.contains("(sweep)"))
        .map_or(0, |i| i + 1);
    let mut counts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in &rows[from..] {
        if row.ticket.contains("(area review)") {
            for area in &row.areas {
                counts.remove(area);
            }
        } else if row_counts(row) {
            for area in &row.areas {
                counts
                    .entry(area.clone())
                    .or_default()
                    .push(row.ticket.clone());
            }
        }
    }
    counts
}

/// The text after each `**Sweep trigger:**` that starts a line.
fn sweep_triggers(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim_start().strip_prefix(TRIGGER))
        .map(|rest| rest.trim().to_owned())
        .collect()
}

/// The roadmap's blocks (`05xx`) with no open ticket left but sweep tickets.
fn closed_blocks(roadmap: &str, open: &[TicketFile]) -> Vec<String> {
    let Some(at) = roadmap.lines().position(|l| l.trim() == "## Milestones") else {
        return Vec::new();
    };
    let section: String = roadmap
        .lines()
        .skip(at + 1)
        .take_while(|l| !l.starts_with("## "))
        .collect::<Vec<_>>()
        .join("\n");
    let Some((_, _, rows)) = table_after(&section, "| Block |") else {
        return Vec::new();
    };
    rows.into_iter()
        .filter_map(|(_, cells)| cells.first().map(|c| unquote(c)))
        .filter(|block| {
            block.len() == 4
                && block.ends_with("xx")
                && block[..2].bytes().all(|b| b.is_ascii_digit())
        })
        .filter(|block| {
            !open.iter().any(|(name, text)| {
                name.starts_with(&block[..2]) && sweep_triggers(text).is_empty()
            })
        })
        .collect()
}

fn rows_word(n: usize) -> String {
    match n {
        3 => "three".to_owned(),
        4 => "four".to_owned(),
        5 => "five".to_owned(),
        n => n.to_string(),
    }
}

fn area_message(area: &str, tickets: &[String]) -> String {
    format!(
        "friction-check: a sweep is due: {} rows on \"{area}\" since the last sweep ({}) count as accept or 2×–3×.\n\
         Write the next sweep ticket now, in this PR, with the write-ticket skill: copy the last sweep ticket as the \
         engine-friction skill's Sweep section says, and put \"{TRIGGER} area `{area}`\" in its Context.",
        rows_word(tickets.len()),
        tickets.join(", ")
    )
}

fn milestone_message(block: &str) -> String {
    format!(
        "friction-check: a sweep is due: the `{block}` block has no open tickets left and no sweep ticket names it.\n\
         Write the next sweep ticket now, in this PR, with the write-ticket skill: copy the last sweep ticket as the \
         engine-friction skill's Sweep section says, and put \"{TRIGGER} milestone `{block}`\" in its Context."
    )
}

fn success_line(report: &Report) -> String {
    let counts: Vec<String> = report
        .counts
        .iter()
        .map(|(area, t)| format!("{area} {}", t.len()))
        .collect();
    let counts = if counts.is_empty() {
        "none".to_owned()
    } else {
        counts.join(", ")
    };
    let open = report.open_sweep.as_ref().map_or_else(String::new, |name| {
        format!("; a sweep ticket is open: {name}")
    });
    format!("friction-check: no sweep due (areas since the last sweep: {counts}){open}")
}

#[cfg(test)]
mod tests;
