//! How the pages are printed. Each table stands in a page under a header that is found by its words; what is around it is written by hand and stays as it is.

use crate::{decisions, premises, results, Decision, Kind, Premise, Result, Standing};

fn list(ns: &[u32]) -> String {
    ns.iter().map(|n| format!("#{n}")).collect::<Vec<_>>().join(", ")
}

fn joined(parts: &[&str], by: &str) -> String {
    parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(by)
}

/// A row of the ledger.
pub fn row(r: &Result) -> String {
    let title = match r.title {
        "" => String::new(),
        t if t.ends_with(['?', '!']) => format!("**{t}**"),
        t => format!("**{t}.**"),
    };
    let standing = match r.standing {
        Standing::Plain => String::new(),
        Standing::ToReview => "*Adopted by Claude, to be reviewed.*".into(),
        Standing::Reviewed => "*Adopted by Claude, reviewed December 2026.*".into(),
        Standing::ByAuthor(day) => format!("*With a decision of the author, {day}.*"),
        Standing::Confirmed(day) => format!("*Confirmed by the author, {day}.*"),
    };
    let by: Vec<u32> = r.amended_by().collect();
    let amended = if by.is_empty() { String::new() } else { format!("*Amended by {}.*", list(&by)) };
    let full = if r.full.is_empty() { String::new() } else { format!("[In full](results/{}.md#{})", r.full, r.n) };
    let rests = if r.rests_in.is_empty() { joined(&[&r.rests.iter().map(|p| p.printed()).collect::<Vec<_>>().join(", "), &list(r.on)], ", ") } else { r.rests_in.into() };
    let names: Vec<String> = r.lean.iter().map(|n| format!("`{n}`")).collect();
    let lean = if names.is_empty() { String::new() } else { format!("L {}", names.join(", ")) };
    let shown = joined(&[&lean, r.shown], if r.shown.starts_with(';') { "" } else { " " });
    let see = if r.see_in.is_empty() { joined(&[&list(r.see), r.also], "; ") } else { r.see_in.into() };
    format!("| {} | {} | {rests} | {shown} | {see} |", r.n, joined(&[&title, r.says, &standing, &amended, &full], " "))
}

fn premise_row(p: &Premise) -> String {
    let status = if p.status.is_empty() { String::new() } else { format!(" {} |", p.status) };
    format!("| {} | {} |{status}", p.id.printed(), p.says)
}

/// A row of docs/decisions.md.
pub fn decision_row(d: &Decision) -> String {
    let since: String = d.since.iter().map(|(n, what)| format!(" *(#{n}: {what})*")).collect();
    format!("| #{} | {}{since} | {} | {} |", d.of, d.says, d.rival, d.tells)
}

/// The page with other rows under the table that has this header after `from`.
pub fn with_table(page: &str, from: &str, header: &str, rows: &[String]) -> std::result::Result<String, String> {
    let start = page.find(from).ok_or(format!("no {from:?}"))?;
    let at = start + page[start..].find(header).ok_or(format!("no table {header:?} after {from:?}"))?;
    let mut ends = page[at..].match_indices('\n').map(|(i, _)| at + i + 1);
    let body = ends.nth(1).ok_or("a table without rows")?;
    let rest = page[body..].split_inclusive('\n').take_while(|l| l.starts_with('|')).map(str::len).sum::<usize>();
    Ok(format!("{}{}\n{}", &page[..body], rows.join("\n"), &page[body + rest..]))
}

/// The pages that are printed from here, each with what makes the new one from the old.
type Print = fn(&str) -> std::result::Result<String, String>;
pub const PAGES: [(&str, Print); 3] = [("docs/premises.md", premises_page), ("docs/decisions.md", decisions_page), ("docs/reread.md", reread_page)];

fn premises_page(old: &str) -> std::result::Result<String, String> {
    let of = |kind: Kind| premises::ALL.iter().filter(|p| p.of == kind).map(premise_row).collect::<Vec<_>>();
    let page = with_table(old, "### Readings (", "| Id |", &of(Kind::Readings))?;
    let page = with_table(&page, "### Readings that are conventions", "| Id |", &of(Kind::Conventions))?;
    let page = with_table(&page, "### Facts", "| Id |", &of(Kind::Facts))?;
    let page = with_table(&page, "### Design choices", "| Id |", &of(Kind::Design))?;
    with_table(&page, "## 2. Results", "| # |", &results::ALL.iter().flat_map(|p| p.iter()).map(row).collect::<Vec<_>>())
}

fn decisions_page(old: &str) -> std::result::Result<String, String> {
    with_table(old, "# Decisions", "| Result |", &decisions::ALL.iter().filter(|d| !d.says.is_empty()).map(decision_row).collect::<Vec<_>>())
}

fn reread_page(old: &str) -> std::result::Result<String, String> {
    let mut rows: Vec<(u32, String)> = results::ALL.iter().flat_map(|p| p.iter()).flat_map(|r| r.gloss.iter().map(move |(of, how)| (*of, format!("| #{of} | #{} | {how} |", r.n)))).collect();
    rows.sort();
    with_table(old, "# Read", "| Result |", &rows.into_iter().map(|r| r.1).collect::<Vec<_>>())
}

/// The first line in which two pages differ, for a test or a reader.
pub fn first_difference(old: &str, new: &str) -> Option<String> {
    if old == new {
        return None;
    }
    let (mut a, mut b) = (old.lines(), new.lines());
    for n in 1.. {
        let (x, y) = (a.next(), b.next());
        if x != y {
            let at = |l: Option<&str>| l.map_or("(the page ends)".to_string(), |l| l.to_string());
            let (x, y) = (at(x), at(y));
            let same = x.chars().zip(y.chars()).take_while(|(p, q)| p == q).count().saturating_sub(40);
            let cut = |s: &str| s.chars().skip(same).take(160).collect::<String>();
            return Some(format!("line {n}:\n  the page:    …{}\n  the records: …{}", cut(&x), cut(&y)));
        }
    }
    None
}
