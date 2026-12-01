//! The test that runs only on Windows (CI runs it on windows-x64 and windows-arm64): it measures
//! again and compares the result with the committed tables.

use std::fs;

use super::{Kind, body, committed, measure, measured_dir};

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
    for kind in Kind::ALL {
        for result in &measured.pages {
            let new = files
                .iter()
                .find(|file| file.kind == kind && file.page == result.page)
                .map(|file| file.text.as_str());
            let old = committed(kind, result.page);
            let new_body = new.map(body).unwrap_or_default();
            let old_body = old.as_deref().map(body).unwrap_or_default();
            if old_body != new_body {
                problems.push(format!(
                    "{kind:?}, code page {}: committed {} line(s), measured {}\n{}",
                    result.page,
                    old_body.len(),
                    new_body.len(),
                    first_differences(&old_body, &new_body).join("\n")
                ));
            }
        }
        // The files that the program embeds are the pages that have entries.
        let measured_pages = measured.embedded_pages(kind);
        if kind.embedded() != measured_pages.as_slice() {
            problems.push(format!(
                "the embedded! list of {kind:?} is {:?}, the pages with entries are {measured_pages:?}",
                kind.embedded()
            ));
        }
    }
    if problems.is_empty() {
        return;
    }
    let dir = measured_dir();
    for kind in Kind::ALL {
        let sub = dir.join(format!("{kind:?}"));
        fs::create_dir_all(&sub).expect("create target/bestfit-measured");
        for file in files.iter().filter(|file| file.kind == kind) {
            fs::write(sub.join(format!("{}.txt", file.page)), &file.text)
                .expect("write a measured table");
        }
    }
    fs::write(dir.join("report.txt"), measured.report()).expect("write the report");
    panic!(
        "the committed tables differ from what Windows writes; the measured files are in {}\n{}",
        dir.display(),
        problems.join("\n")
    );
}
