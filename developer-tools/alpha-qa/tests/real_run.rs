//! The readers held against what one real start gave (TASKS item 302's real run, on `main`'s
//! package at `2d89ec5a`): a piece of a picture of page 1, both pages as they were read, and the
//! record's lines that the groups read. None holds a value of the computer it was made on (C6).

use alpha_qa::letters::Letters;
use alpha_qa::ppm;
use alpha_qa::record::Record;
use alpha_qa::screens::{self, Kind, Screens};

const LETTERS: &str = include_str!("fixtures/letters.txt");
/// The repository's screens' page, read as the tool reads it.
fn document() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap()
}

fn rows(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

#[test]
fn a_piece_of_a_real_picture_reads_as_its_letters() {
    let letters = Letters::parse(LETTERS).unwrap();
    let image = ppm::parse(include_bytes!("fixtures/crop-row.ppm")).unwrap();
    let screen = letters.read_at(&image, 2);
    assert!(
        screen.unknown.is_empty(),
        "cells with no letter: {:?}",
        screen.unknown
    );
    assert_eq!(
        screen.rows,
        [include_str!("fixtures/crop-row.txt").trim_end_matches('\n')]
    );
}

#[test]
fn both_real_pages_read_as_the_screens_page_has_them() {
    let screens = Screens::parse(&document()).unwrap();
    let first = rows(include_str!("fixtures/page1.txt"));
    let last = rows(include_str!("fixtures/page2.txt"));
    assert_eq!(screens::kind(&first), Kind::First);
    assert_eq!(screens::kind(&last), Kind::Last);
    let marks = screens.check_first(&first).unwrap();
    assert_eq!(marks.xs, 1);
    let page = screens.check_last(&last).unwrap();
    assert!(
        page.result.ends_with("1 FAILED, as expected here."),
        "{}",
        page.result
    );
}

#[test]
fn a_real_page_with_one_letter_changed_fails() {
    let screens = Screens::parse(&document()).unwrap();
    let changed = rows(include_str!("fixtures/page2-one-letter.txt"));
    let problems = screens.check_last(&changed).unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains("for reel data.")),
        "{problems:?}"
    );
    let real = include_str!("fixtures/page2.txt");
    let differ = real
        .chars()
        .zip(include_str!("fixtures/page2-one-letter.txt").chars())
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(differ, 1);
}

#[test]
fn the_real_record_reads_into_its_checks() {
    let record = Record::parse(include_bytes!("fixtures/record.txt"));
    let verdict = record.verdict().unwrap();
    let counted = verdict.failed.len() + verdict.not_measured.len() + verdict.not_checked.len();
    assert_eq!(verdict.ran as usize, verdict.passed as usize + counted);
    assert_eq!(verdict.total(), verdict.ran + verdict.did_not_run);
    assert_eq!(verdict.failed_names(), ["speculation controls"]);
    assert!(record.finished());
    assert!(record.identity().is_some());
    assert_eq!(record.picture(), Some("worked"));
    assert!(
        record
            .last_after(alpha_qa::record::ISOLATION)
            .unwrap()
            .starts_with("works")
    );
    assert!(
        record
            .last_after(alpha_qa::record::MESSAGES)
            .unwrap()
            .starts_with("works")
    );
    assert!(record.panic().is_empty());
}
