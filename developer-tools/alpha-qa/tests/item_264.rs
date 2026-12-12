//! The record's lines of TASKS item 264, as its records give them at `main` `3e63367a`: the
//! begin lines and a failed check's row under the result, which say why the result is what it is
//! on a screen above 1280 by 800 (D9). `fixtures/record-264.txt` is a piece of a record put
//! together from the examples in item 264's entry, in `docs/design/ALPHA_SCREENS.md` and in the
//! last page's text there, and not from a real start: a real start of a package built with item
//! 264 is report 6's step. It holds no value of any computer (C6).

use alpha_qa::record::Record;

const RECORD: &str = include_str!("fixtures/record-264.txt");

#[test]
fn item_264_s_begin_lines_name_each_run_s_checks() {
    let record = Record::parse(RECORD.as_bytes());
    assert_eq!(record.begin_lines(), 4);
    assert_eq!(record.last_begun(), Some(vec!["rasterizer"]));
    let joined = Record::parse(
        RECORD
            .split_inclusive('\n')
            .take(2)
            .collect::<String>()
            .as_bytes(),
    );
    assert_eq!(joined.last_begun(), Some(vec!["NMI delivery", "NMI stack"]));
}

#[test]
fn the_prefix_this_tool_had_before_is_no_begin_line() {
    let old = RECORD.replace(
        "intuence-kernel: begins: ",
        "intuence-kernel: alpha: begins: ",
    );
    let record = Record::parse(old.as_bytes());
    assert_eq!(record.begin_lines(), 0);
    assert_eq!(record.last_begun(), None);
}

#[test]
fn item_264_s_reason_is_recognised() {
    let record = Record::parse(RECORD.as_bytes());
    let rows = record.failed_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "speculation controls");
    assert!(rows[0].expected);
    let words = record.reason().unwrap();
    assert!(words.contains("as expected here."), "{words}");
}

#[test]
fn a_reason_in_another_form_is_refused() {
    let forms = [
        // As before item 264: no failure's row.
        RECORD
            .lines()
            .filter(|line| !line.contains("alpha: FAILED: "))
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
        // The row without its mark.
        RECORD.replace(" (expected here). QEMU", ". QEMU"),
        // A result that asks for a report.
        RECORD.replace(
            "1 FAILED, as expected here.",
            "1 FAILED (expected here). Please report it.",
        ),
        // A row for a check the verdict does not name.
        RECORD.replace("FAILED: speculation controls", "FAILED: NUMA distances"),
    ];
    for (at, text) in forms.iter().enumerate() {
        assert_ne!(text, RECORD, "{at}: the fixture did not change");
        let record = Record::parse(text.as_bytes());
        assert!(record.reason().is_err(), "{at}: {:?}", record.reason());
    }
}
