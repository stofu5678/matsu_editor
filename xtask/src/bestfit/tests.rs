//! The test that runs only on Windows (CI runs it on windows-x64 and windows-arm64): it measures
//! again and compares the result with the committed tables.

use std::fs;

use super::{body, committed, measure, measured_dir};
use matsu_core::encoding::bestfit::embedded_pages;

/// The first differences between the lines of two table bodies, for the message of a failure.
fn first_differences(committed: &[&str], measured: &[&str]) -> Vec<String> {
    let mut differences = Vec::new();
    let longest = committed.len().max(measured.len());
    for index in 0..longest {
        let (old, new) = (committed.get(index), measured.get(index));
        if old != new {
            differences.push(format!(
                "  line {}: committed {:?}, measured {:?}",
                index + 1,
                old.unwrap_or(&"(none)"),
                new.unwrap_or(&"(none)")
            ));
            if differences.len() == 5 {
                break;
            }
        }
    }
    differences
}

#[test]
fn bestfit_tables_match_what_windows_writes() {
    let measured = measure();
    let files = measured.files();
    let mut problems = Vec::new();
    for result in &measured.pages {
        let new = files
            .iter()
            .find(|(page, _)| *page == result.page)
            .map(|(_, text)| text.as_str());
        let old = committed(result.page);
        let new_body = new.map(body).unwrap_or_default();
        let old_body = old.as_deref().map(body).unwrap_or_default();
        if old_body != new_body {
            problems.push(format!(
                "code page {}: committed {} line(s), measured {}\n{}",
                result.page,
                old_body.len(),
                new_body.len(),
                first_differences(&old_body, &new_body).join("\n")
            ));
        }
    }
    // The files that the program embeds are the pages that have entries.
    let measured_pages = measured.embedded_pages();
    if embedded_pages() != measured_pages.as_slice() {
        problems.push(format!(
            "the embedded! list of bestfit.rs is {:?}, the pages with entries are {measured_pages:?}",
            embedded_pages()
        ));
    }
    if problems.is_empty() {
        return;
    }
    let dir = measured_dir();
    fs::create_dir_all(&dir).expect("create target/bestfit-measured");
    for (page, text) in &files {
        fs::write(dir.join(format!("{page}.txt")), text).expect("write a measured table");
    }
    fs::write(dir.join("report.txt"), measured.report()).expect("write the report");
    panic!(
        "the committed tables differ from what Windows writes; the measured files are in {}\n{}",
        dir.display(),
        problems.join("\n")
    );
}
