use super::*;

/// The pages as `docs/design/ALPHA_SCREENS.md` shows them: on QEMU's software processor, what is different under
/// KVM, and what is different where a failure is not expected. `cargo xtask limits-gate` holds the files to the
/// document: compiled in from there, a change to the document alone would change this crate's tests, and a change
/// to documents alone runs no other job than `check` (TASKS item 229).
const FIRST: &str = include_str!("first.txt");
const FIRST_KVM: &str = include_str!("first-kvm.txt");
const LAST: &str = include_str!("last.txt");
const LAST_KVM: &str = include_str!("last-kvm.txt");
const LAST_REPORT: &str = include_str!("last-report.txt");

/// The count of checks that the documents and this file's texts were written at.
const WRITTEN_AT: usize = 84;

/// `page` as the document shows it, with the number that grows with the kernel. "83 of 84" keeps the 1 that did not
/// pass, whatever the count, and is read first: "83 of 84 checks" holds "84 checks" too (TASKS item 253, a correction).
fn shown(page: &str) -> String {
    let total = Proof::ALL.len();
    let of = format!(" of {WRITTEN_AT}");
    let mut shown = String::new();
    let mut rest = page;
    while let Some(at) = rest.find(&of) {
        let before = rest[..at].trim_end_matches(|c: char| c.is_ascii_digit());
        let passed: usize = rest[before.len()..at]
            .parse()
            .expect("a number before \"of\"");
        shown += before;
        shown += &format!("{} of {total}", total - (WRITTEN_AT - passed));
        rest = &rest[at + of.len()..];
    }
    shown += rest;
    shown.replace(&format!("{WRITTEN_AT} checks"), &format!("{total} checks"))
}

/// QEMU's software processor, as the kernel knows it at the end.
const SOFTWARE: Known = Known {
    host: Host::Software,
    controls: Controls::None,
    filter: Filter::Otherwise,
};
/// A machine under KVM whose processor offers some of the controls.
const KVM: Known = Known {
    host: Host::Kvm,
    controls: Controls::Some,
    filter: Filter::AsUnderKvm,
};

/// A page's rows, each without the blanks at its end.
fn text(page: &Page) -> String {
    let mut text = String::new();
    for row in page.cells().iter().take(page.rows()) {
        text.push_str(std::str::from_utf8(row).unwrap().trim_end());
        text.push('\n');
    }
    text
}

fn first_on(tally: Tally, known: Known) -> Page {
    let mut page = Page::new();
    write_first(&mut page, tally, known).unwrap();
    page
}

/// The first page where nothing is expected.
fn first(tally: Tally) -> Page {
    first_on(tally, Known::NOTHING)
}

fn last_on(tally: Tally, found: Found, known: Known) -> Page {
    let mut page = Page::new();
    write_last(&mut page, tally, found, known).unwrap();
    page
}

/// The last page where nothing is expected.
fn last(tally: Tally, found: Found) -> Page {
    last_on(tally, found, Known::NOTHING)
}

/// A boot whose every check passed, but for `failed`.
fn all_but(failed: &[Proof]) -> Tally {
    let mut tally = Tally::new();
    for &proof in Proof::ALL {
        tally.record(proof, !failed.contains(&proof));
    }
    tally
}

/// What the package's own machine comes to.
const WORKED: Found = Found {
    disk: Disk::Written,
    network_card: true,
    picture: Picture::Worked,
    others: Others::ALL,
};

/// The machine without one of the parts that the last page has no row for, and that part's name in the record.
fn without_one() -> [(Others, &'static str); 7] {
    let all = Others::ALL;
    [
        (
            Others {
                protection: false,
                ..all
            },
            "device protection",
        ),
        (
            Others {
                second_processor: false,
                ..all
            },
            "second processor",
        ),
        (
            Others {
                device_interrupts: false,
                ..all
            },
            "device interrupts",
        ),
        (
            Others {
                disk_interrupts: false,
                ..all
            },
            "disk interrupts",
        ),
        (
            Others {
                firmware_tables: false,
                ..all
            },
            "firmware tables",
        ),
        (
            Others {
                loader_value: false,
                ..all
            },
            "random value from the loader",
        ),
        (
            Others {
                record: false,
                ..all
            },
            "full record",
        ),
    ]
}

/// The machine without any of them.
const NO_OTHERS: Others = Others {
    protection: false,
    second_processor: false,
    device_interrupts: false,
    disk_interrupts: false,
    firmware_tables: false,
    loader_value: false,
    record: false,
};

/// A boot that has come to the `ended`th check of the row that begins with `row`, `failed` having failed.
fn until(row: Proof, ended: usize, failed: &[Proof]) -> Tally {
    let mut tally = Tally::new();
    for &proof in &Proof::ALL[..row as usize + ended] {
        tally.record(proof, !failed.contains(&proof));
    }
    tally
}

#[test]
fn the_first_page_is_the_documents() {
    // The document's is a boot that has come to the twelfth check of "Programs".
    let tally = until(Proof::Preemption, 12, &[Proof::SpeculationControls]);
    assert_eq!(text(&first_on(tally, SOFTWARE)), shown(FIRST));
}

/// The rows of the progress.
fn progress(page: &Page) -> Vec<String> {
    let rows: Vec<String> = text(page).lines().map(str::to_string).collect();
    rows[rows.len() - PARTS.len()..].to_vec()
}

#[test]
fn the_first_page_under_kvm_is_the_documents() {
    // The document's is a boot that has come to the seventh check of "Disk and network".
    let failed = [Proof::SpeculationControls, Proof::IoApicRemapped];
    let tally = until(Proof::Pcie, 7, &failed);
    let rows = progress(&first_on(tally, KVM));
    let shown: Vec<&str> = FIRST_KVM.lines().collect();
    assert_eq!(rows[2], shown[0]);
    assert_eq!(rows[4], shown[2]);
    assert!(rows[3].starts_with(shown[1]), "{}", rows[3]);
    // A processor that has all of them: the note stands beside the one row.
    let all = Known {
        controls: Controls::All,
        ..KVM
    };
    let rows = progress(&first_on(until(Proof::Pcie, 7, &failed[1..]), all));
    assert!(!rows[2].contains("expected"), "{}", rows[2]);
    assert_eq!(rows[4], shown[2]);
}

/// The note is there before the first dot, in no other row, and never where no failure is expected.
#[test]
fn the_note_stands_beside_its_row_from_the_start() {
    let notes = |known| -> Vec<usize> {
        let rows = progress(&first_on(Tally::new(), known));
        (0..rows.len())
            .filter(|&row| rows[row].contains("One X is expected in this row."))
            .collect()
    };
    let early = |known| Known {
        filter: Filter::NotAsked,
        ..known
    };
    assert_eq!(notes(early(SOFTWARE)), [2]);
    assert_eq!(notes(early(KVM)), [2, 4]);
    assert!(notes(Known::NOTHING).is_empty());
    // A whole row of marks leaves the note its place, where a row has one.
    let failed = [Proof::SpeculationControls, Proof::IoApicRemapped];
    let whole = progress(&first_on(all_but(&failed), KVM));
    for row in [2, 4] {
        let line = &whole[row];
        assert_eq!(line.find("One X is expected"), Some(NOTE), "{line}");
        assert!(line[..NOTE].ends_with("   "), "{line}");
    }
}

/// The note goes with an X that it does not mean, and with the check that it means, if that one passed. The other
/// row keeps its own.
#[test]
fn the_note_stands_beside_no_other_x() {
    use Proof::{IoApicRemapped, Iommu, Pcie, SpeculationControls};
    let notes = |failed: &[Proof], known| -> Vec<usize> {
        let rows = progress(&first_on(all_but(failed), known));
        (0..rows.len())
            .filter(|&row| rows[row].contains("expected"))
            .collect()
    };
    let both = [SpeculationControls, IoApicRemapped];
    assert_eq!(notes(&both, KVM), [2, 4]);
    assert_eq!(notes(&both[..1], KVM), [2]);
    assert_eq!(notes(&both[1..], KVM), [4]);
    assert!(notes(&[], KVM).is_empty());
    assert_eq!(notes(&[both[0], both[1], Pcie], KVM), [2]);
    assert_eq!(notes(&[both[0], both[1], Iommu], KVM), [4]);
    let otherwise = Known {
        filter: Filter::Otherwise,
        ..KVM
    };
    assert_eq!(notes(&both, otherwise), [2]);
}

#[test]
fn the_last_page_is_the_documents() {
    let tally = all_but(&[Proof::SpeculationControls]);
    assert_eq!(text(&last_on(tally, WORKED, SOFTWARE)), shown(LAST));
    let tally = all_but(&[Proof::SpeculationControls, Proof::IoApicRemapped]);
    assert_eq!(text(&last_on(tally, WORKED, KVM)), shown(LAST_KVM));
}

/// With one failure under KVM, the page has that one's rows, and the count is one.
#[test]
fn the_last_page_under_kvm_has_the_failures_there_were() {
    let shown = shown(LAST_KVM);
    let (remapped, speculation) = {
        let from = shown.find("  FAILED: remapped").unwrap();
        let to = shown.find("  FAILED: speculation").unwrap();
        let end = to + shown[to..].find("\n\n").unwrap() + 1;
        (&shown[from..to], &shown[to..end])
    };
    for (proof, other) in [
        (Proof::IoApicRemapped, speculation),
        (Proof::SpeculationControls, remapped),
    ] {
        let total = Proof::ALL.len();
        let one = shown.replace(other, "").replace(
            &format!("{} of {total} checks passed. 2 FAILED", total - 2),
            &format!("{} of {total} checks passed. 1 FAILED", total - 1),
        );
        assert_eq!(text(&last_on(all_but(&[proof]), WORKED, KVM)), one);
    }
}

/// What fails where it is not expected: the document's rows, and the word "expected" nowhere on the page.
#[test]
fn a_failure_that_is_not_expected_is_to_be_reported() {
    let offered = Known {
        controls: Controls::Wrong,
        ..SOFTWARE
    };
    let tally = all_but(&[Proof::SpeculationControls]);
    for known in [Known::NOTHING, offered, KVM_ELSEWHERE] {
        let page = text(&last_on(tally, WORKED, known));
        assert!(!page.contains("expected"), "{page}");
        let blocks: Vec<String> = shown(LAST_REPORT).split("\n\n").map(Into::into).collect();
        let [result, failure, record] = blocks.as_slice() else {
            panic!("{blocks:?}");
        };
        assert!(page.contains(&format!("\n\n{result}\n\n")), "{page}");
        assert!(
            page.contains(&format!("\n\n{failure}\n\n{record}")),
            "{page}"
        );
        // Everything else is the page's of a boot that has an explanation.
        let rest = |page: &str| -> Vec<String> {
            let rows = page.lines().filter(|row| !row.starts_with("    "));
            rows.filter(|row| !row.contains("RESULT") && !row.contains("FAILED"))
                .filter(|row| !row.contains("degraded"))
                .map(Into::into)
                .collect()
        };
        assert_eq!(rest(&page), rest(&shown(LAST)));
    }
    // One failure more, and the one that would be expected is not called that either.
    for known in [SOFTWARE, KVM] {
        for &beside in Proof::ALL {
            if known.expects(beside) {
                continue;
            }
            let tally = all_but(&[Proof::SpeculationControls, beside]);
            let page = text(&last_on(tally, WORKED, known));
            assert!(!page.contains("expected"), "{page}");
            assert!(page.contains(". 2 FAILED. Please report it.\n"), "{page}");
        }
    }
}

/// The picture comes after the verdict, and fails nowhere without a fault: no other failure is expected beside it,
/// and it is to be reported where it is the only one.
#[test]
fn a_picture_that_failed_is_to_be_reported() {
    let found = Found {
        picture: Picture::Failed,
        ..WORKED
    };
    let total = Proof::ALL.len();
    let speculation = [Proof::SpeculationControls];
    for (failed, known, result, record) in [
        (
            &speculation[..],
            SOFTWARE,
            format!(
                "{} of {total} checks passed. 1 FAILED. Please report it.",
                total - 1
            ),
            "It calls this result \"degraded\". START-HERE.txt says how to report it.",
        ),
        (
            &[],
            Known {
                controls: Controls::All,
                ..KVM
            },
            format!("all {total} checks passed, but the picture FAILED. Please report it."),
            "START-HERE.txt says how to report it.",
        ),
    ] {
        let page = text(&last_on(all_but(failed), found, known));
        assert!(
            page.contains(&format!("\n\n  RESULT: {result}\n\n")),
            "{page}"
        );
        assert!(page.contains("\n  Picture    FAILED. Arnava OS went on without it.\n"));
        assert!(page.contains(&format!("\n  {record}\n")), "{page}");
        assert!(!page.contains("expected"), "{page}");
    }
}

/// The disk, the network and the picture, each with every other thing that it can come to: never all that is expected
/// of the package's machine.
fn not_whole() -> Vec<Found> {
    let mut not_whole = Vec::new();
    for disk in [Disk::Written, Disk::ReadOnly, Disk::None] {
        for network_card in [true, false] {
            for picture in [
                Picture::Worked,
                Picture::NotRun,
                Picture::NotTested,
                Picture::Failed,
            ] {
                not_whole.push(Found {
                    disk,
                    network_card,
                    picture,
                    others: Others::ALL,
                });
            }
        }
    }
    not_whole.retain(|found| *found != WORKED);
    let others = without_one().map(|(others, _)| others);
    for others in others.into_iter().chain([NO_OTHERS]) {
        not_whole.push(Found { others, ..WORKED });
    }
    assert_eq!(not_whole.len(), 23 + 8);
    not_whole
}

/// Nothing is expected beside a disk, a network card or a picture that was not found, only read, or not tested, nor on a
/// machine without one of the others, and nobody is told that every check passed and no more: the package's machine has
/// them all.
#[test]
fn a_part_that_did_not_work_is_to_be_reported() {
    let total = Proof::ALL.len();
    let speculation = [Proof::SpeculationControls];
    let both = [Proof::SpeculationControls, Proof::IoApicRemapped];
    for found in not_whole() {
        for (failed, known) in [
            (&speculation[..], SOFTWARE),
            (&speculation, KVM),
            (&both, KVM),
        ] {
            let page = text(&last_on(all_but(failed), found, known));
            let result = format!(
                "\n\n  RESULT: {} of {total} checks passed. {} FAILED. Please report it.\n\n",
                total - failed.len(),
                failed.len()
            );
            assert!(page.contains(&result), "{page}");
            assert!(!page.contains("expected"), "{page}");
            assert!(
                page.contains(
                    "\n  It calls this result \"degraded\". START-HERE.txt says how to report it.\n"
                ),
                "{page}"
            );
        }
        let but = if found.picture == Picture::Failed {
            "the picture FAILED"
        } else {
            "a part was not tested"
        };
        for known in [Known::NOTHING, SOFTWARE, KVM] {
            let page = text(&last_on(all_but(&[]), found, known));
            let result = format!(
                "\n\n  RESULT: all {total} checks passed, but {but}. Please report it.\n\n"
            );
            assert!(page.contains(&result), "{page}");
            assert!(
                page.contains("\n  START-HERE.txt says how to report it.\n"),
                "{page}"
            );
        }
    }
}

/// The result that the last page shows, and the record's. The record names the parts that did not work, as the last
/// page has them: those whose row does not begin with that they did. After them it names those that have no row.
fn results(tally: Tally, found: Found, known: Known) -> [String; 2] {
    let page = text(&last_on(tally, found, known));
    let mut shown = page
        .lines()
        .filter_map(|row| row.strip_prefix("  RESULT: "));
    let mut record = String::new();
    write_recorded(&mut record, tally, found, known).unwrap();
    let mut lines = record.strip_suffix('\n').unwrap().split('\n');
    let recorded = lines.next().unwrap().strip_prefix(RECORDED).unwrap();
    let results = [shown.next().unwrap(), recorded].map(String::from);
    assert_eq!(shown.next(), None);
    let parts = ["Disk", "Network", "Picture"].map(|name| {
        let mut rows = page.lines().filter(|row| {
            row.strip_prefix("  ")
                .and_then(|row| row.strip_prefix(name))
                .is_some_and(|rest| rest.starts_with(' '))
        });
        let worked = rows.next().unwrap()[13..].starts_with("Worked. ");
        assert_eq!(rows.next(), None, "{page}");
        (!worked).then(|| name.to_lowercase())
    });
    let others = without_one()
        .into_iter()
        .filter(|&(without, _)| lacks(found.others, without))
        .map(|(_, name)| name.to_string());
    let parts: Vec<String> = parts.into_iter().flatten().chain(others).collect();
    let said = lines
        .next()
        .map(|line| line.strip_prefix(RECORDED_PARTS).unwrap());
    assert_eq!(said.unwrap_or(""), parts.join(", "), "{page}");
    assert_eq!(said.is_some(), !parts.is_empty());
    assert_eq!(lines.next(), None, "{record}");
    results
}

/// Whether `others` is without the one part that `without` is without.
fn lacks(others: Others, without: Others) -> bool {
    let each = |o: Others| {
        [
            o.protection,
            o.second_processor,
            o.device_interrupts,
            o.disk_interrupts,
            o.firmware_tables,
            o.loader_value,
            o.record,
        ]
    };
    let missing = |(has, one): (bool, bool)| !has && !one;
    each(others).into_iter().zip(each(without)).any(missing)
}

/// The record's line about the parts, word for word, and none where each of them worked.
#[test]
fn the_record_names_the_parts_that_did_not_work() {
    let line = |tally, found| {
        let mut record = String::new();
        write_recorded(&mut record, tally, found, SOFTWARE).unwrap();
        record.split_once('\n').unwrap().1.to_string()
    };
    let speculation = all_but(&[Proof::SpeculationControls]);
    assert_eq!(line(speculation, WORKED), "");
    let nothing = Found {
        disk: Disk::None,
        network_card: false,
        picture: Picture::NotTested,
        others: NO_OTHERS,
    };
    assert_eq!(
        line(speculation, nothing),
        "origin-kernel: alpha: did not work, or was not tested: disk, network, picture, device protection, second processor, device interrupts, disk interrupts, firmware tables, random value from the loader, full record\n"
    );
    for (others, name) in without_one() {
        let found = Found { others, ..WORKED };
        assert_eq!(
            line(speculation, found),
            format!("{RECORDED_PARTS}{name}\n")
        );
    }
    let only_read = Found {
        disk: Disk::ReadOnly,
        ..WORKED
    };
    assert_eq!(
        line(speculation, only_read),
        format!("{RECORDED_PARTS}disk\n")
    );
    // What its check did not pass is no part that worked, whatever was found before.
    let failed = all_but(&[Proof::Nvme, Proof::NetworkCard]);
    assert_eq!(
        line(failed, WORKED),
        format!("{RECORDED_PARTS}disk, network\n")
    );
    assert_eq!(
        line(Tally::new(), WORKED),
        format!("{RECORDED_PARTS}disk, network\n")
    );
}

/// Every result ends in one of the three ways that the start files and the boot tests know: with the words that ask for a
/// report, or with one of the two that say something good. No other has them anywhere.
#[test]
fn a_result_asks_for_a_report_in_one_way() {
    for (tally, found, known, asks) in [
        (all_but(&[]), WORKED, KVM, false),
        (
            all_but(&[Proof::SpeculationControls]),
            WORKED,
            SOFTWARE,
            false,
        ),
        (
            all_but(&[Proof::SpeculationControls]),
            WORKED,
            KVM_ELSEWHERE,
            true,
        ),
        (Tally::new(), WORKED, SOFTWARE, true),
        (all_but(Proof::ALL), WORKED, KVM, true),
        (all_but(&[]), not_whole()[0], KVM, true),
    ] {
        for result in results(tally, found, known) {
            assert_eq!(result.ends_with(REPORT), asks, "{result}");
            assert_eq!(result.contains("report"), asks, "{result}");
            assert_eq!(is_good(&result), !asks, "{result}");
            // No beginning of it says anything good, which is what is left of one that was cut.
            for end in 0..result.len() {
                assert!(
                    !is_good(&result[..end]),
                    "{result}, cut to {end} characters"
                );
            }
        }
    }
}

/// The record says what the last page says, in each case that there is (`every_page_of_every_boot_fits` compares
/// them in every boot).
#[test]
fn the_record_has_the_last_pages_result() {
    let failed_picture = Found {
        picture: Picture::Failed,
        ..WORKED
    };
    let no_disk = Found {
        disk: Disk::None,
        ..WORKED
    };
    let speculation = all_but(&[Proof::SpeculationControls]);
    let both = all_but(&[Proof::SpeculationControls, Proof::IoApicRemapped]);
    let mut short = Tally::new();
    for &proof in &Proof::ALL[2..] {
        short.record(proof, proof != Proof::Raster);
    }
    for (tally, found, known, result) in [
        (all_but(&[]), WORKED, KVM, "all 84 checks passed."),
        (
            all_but(&[]),
            failed_picture,
            KVM,
            "all 84 checks passed, but the picture FAILED. Please report it.",
        ),
        (
            speculation,
            WORKED,
            SOFTWARE,
            "83 of 84 checks passed. 1 FAILED, as expected here.",
        ),
        (
            both,
            WORKED,
            KVM,
            "82 of 84 checks passed. 2 FAILED, as expected here.",
        ),
        (
            both,
            WORKED,
            KVM_ELSEWHERE,
            "82 of 84 checks passed. 2 FAILED. Please report it.",
        ),
        (
            speculation,
            failed_picture,
            SOFTWARE,
            "83 of 84 checks passed. 1 FAILED. Please report it.",
        ),
        (
            speculation,
            no_disk,
            SOFTWARE,
            "83 of 84 checks passed. 1 FAILED. Please report it.",
        ),
        (
            all_but(&[]),
            no_disk,
            KVM,
            "all 84 checks passed, but a part was not tested. Please report it.",
        ),
        (
            short,
            WORKED,
            SOFTWARE,
            "81 of 84 checks passed. 1 FAILED, 2 did not run. Please report it.",
        ),
    ] {
        let result = shown(result);
        assert_eq!(results(tally, found, known), [result.clone(), result]);
    }
}

/// Another hypervisor, which offers what a machine under KVM does.
const KVM_ELSEWHERE: Known = Known {
    host: Host::Other,
    ..KVM
};

#[test]
fn a_dot_is_a_check_that_ended_and_every_row_is_there_from_the_start() {
    let names = [
        "1 Memory",
        "2 Clocks",
        "3 Processors",
        "4 Programs",
        "5 Disk and network",
        "6 Other parts",
    ];
    let mut tally = Tally::new();
    assert_eq!(
        progress(&first(tally)),
        names.map(|name| format!("  {name}"))
    );
    let mut dots = 0;
    for &proof in Proof::ALL {
        let before: Vec<usize> = progress(&first(tally)).iter().map(String::len).collect();
        tally.record(proof, true);
        dots += 1;
        let shown = progress(&first(tally));
        for (row, (shown, name)) in shown.iter().zip(names).enumerate() {
            assert_eq!(shown.get(..MARKS).unwrap_or(shown).trim(), name);
            assert_eq!(shown.len() != before[row], row == part(proof), "{proof:?}");
        }
        let now: usize = shown.iter().map(|row| row.matches('.').count()).sum();
        assert_eq!(now, dots, "{proof:?}");
    }
    // A second result of a check is no second dot.
    let before = first(tally);
    tally.record(Proof::Heap, true);
    assert_eq!(first(tally), before);
}

/// The rows below the limits that begin with `name`.
fn rows(page: &Page, name: &str) -> Vec<String> {
    let text = text(page);
    let mut rows: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with(&format!("  {name}")) {
            rows.push(line.to_string());
        } else if !rows.is_empty() {
            if !line.starts_with("             ") {
                break;
            }
            rows.push(line.to_string());
        }
    }
    rows
}

#[test]
fn a_boot_with_no_failure_says_so_and_nothing_of_degraded() {
    let page = text(&last(all_but(&[]), WORKED));
    let total = Proof::ALL.len();
    assert!(page.contains(&format!("\n\n  RESULT: all {total} checks passed.\n\n")));
    for absent in ["degraded", "FAILED", "did not run", "expected", "report"] {
        assert!(!page.contains(absent), "{absent}: {page}");
    }
}

#[test]
fn the_counts_add_up_when_checks_did_not_run() {
    let mut tally = Tally::new();
    for &proof in &Proof::ALL[..10] {
        tally.record(proof, proof != Proof::Clocks);
    }
    let page = text(&last(tally, WORKED));
    let total = Proof::ALL.len();
    assert!(page.contains(&format!(
        "\n  RESULT: 9 of {total} checks passed. 1 FAILED, {} did not run. Please report it.\n",
        total - 10
    )));
    assert!(page.contains("\n  FAILED: clock sources\n"), "{page}");
    for name in ["Programs", "Isolation", "Messages", "Disk", "Network"] {
        let rows = rows(&last(tally, WORKED), name);
        assert_eq!(rows, [format!("  {name:<11}{NOT_RUN}")]);
    }
    // None failed, and some did not run: that too is to be reported, on every machine.
    let mut tally = Tally::new();
    for &proof in &Proof::ALL[..10] {
        tally.record(proof, true);
    }
    let page = text(&last_on(tally, WORKED, SOFTWARE));
    assert!(page.contains(&format!(
        "\n  RESULT: 10 of {total} checks passed. {} did not run. Please report it.\n",
        total - 10
    )));
    assert!(page.contains("START-HERE.txt says how to report it."));
}

#[test]
fn each_line_says_what_the_boot_found() {
    let passed = all_but(&[]);
    let line = |found, name| rows(&last(passed, found), name).join("\n");
    for (disk, says) in [
        (
            Disk::Written,
            "Worked. Test data was written to a virtual disk",
        ),
        (Disk::ReadOnly, "Read only. It is not a prepared test disk"),
        (Disk::None, "Not tested. No disk of a kind it knows"),
    ] {
        assert!(line(Found { disk, ..WORKED }, "Disk").contains(says));
    }
    let no_card = Found {
        network_card: false,
        ..WORKED
    };
    assert!(line(no_card, "Network").contains("Not tested. No network card of a kind it knows"));
    for (picture, says) in [
        (Picture::Worked, "Worked. A test program drew"),
        (Picture::NotRun, NOT_RUN),
        (
            Picture::NotTested,
            "Not tested. It has no screen that this picture can be drawn on.",
        ),
        (Picture::Failed, "FAILED. Arnava OS went on without it."),
    ] {
        assert!(line(Found { picture, ..WORKED }, "Picture").contains(says));
    }
    // What failed says so, whatever else was found.
    for (proof, name, says) in [
        (
            Proof::IsolationExample,
            "Isolation",
            "FAILED. It did not show what it should. Arnava OS went on.",
        ),
        (
            Proof::MessagesExample,
            "Messages",
            "FAILED. It did not show what it should. Arnava OS went on.",
        ),
        (Proof::Nvme, "Disk", "FAILED. Arnava OS went on without it."),
        (
            Proof::NetworkCard,
            "Network",
            "FAILED. Arnava OS went on without it.",
        ),
    ] {
        let row = rows(&last(all_but(&[proof]), WORKED), name);
        assert_eq!(row, [format!("  {name:<11}{says}")]);
    }
}

#[test]
fn the_two_texts_stand_only_where_they_fit() {
    use Proof::{IoApicRemapped, Nvme, SpeculationControls};
    // The rows between the two empty ones that the failed checks stand between.
    let failures = |failed: &[Proof]| -> String {
        let text = text(&last(all_but(failed), WORKED));
        let rows = text.lines().skip_while(|row| !row.contains("FAILED: "));
        rows.take_while(|row| !row.is_empty())
            .flat_map(|row| [row, "\n"])
            .collect()
    };
    let speculation: String = LAST_REPORT
        .lines()
        .skip(2)
        .take(4)
        .flat_map(|row| [row, "\n"])
        .collect();
    let remapped = format!("  FAILED: remapped I/O APIC\n    {REMAPPED}\n");
    assert_eq!(failures(&[SpeculationControls]), speculation);
    assert_eq!(failures(&[IoApicRemapped]), remapped);
    // Two of them, in the order of the boot, but for the one that comes last.
    assert_eq!(
        failures(&[IoApicRemapped, SpeculationControls]),
        format!("{remapped}{speculation}")
    );
    assert_eq!(
        failures(&[Nvme, IoApicRemapped]),
        format!("  FAILED: NVMe (no storage)\n{remapped}")
    );
    // With a third, no text.
    assert_eq!(
        failures(&[Nvme, IoApicRemapped, SpeculationControls]),
        "  FAILED: NVMe (no storage)\n  FAILED: remapped I/O APIC\n  FAILED: speculation controls\n"
    );
}

/// The rows that name failed checks.
fn named(page: &Page) -> Vec<String> {
    text(page)
        .lines()
        .filter(|line| line.contains("FAILED: ") || line.contains("more FAILED"))
        .map(|line| line.trim().to_string())
        .collect()
}

#[test]
fn failures_are_in_boot_order_with_the_speculation_controls_last_and_explained() {
    let one = last(all_but(&[Proof::SpeculationControls, Proof::Nvme]), WORKED);
    assert_eq!(
        named(&one),
        ["FAILED: NVMe (no storage)", "FAILED: speculation controls"]
    );
    assert!(text(&one).contains("    These guards keep one program"));
    // With more than one other the explanation is left out.
    let two = last(
        all_but(&[Proof::SpeculationControls, Proof::Nvme, Proof::Raster]),
        WORKED,
    );
    assert_eq!(named(&two).len(), 3);
    assert!(!text(&two).contains("These guards"));
    let six: Vec<Proof> = Proof::ALL[..6].to_vec();
    assert_eq!(named(&last(all_but(&six), WORKED)).len(), 6);
    assert!(!text(&last(all_but(&six), WORKED)).contains("more FAILED"));
    let nine: Vec<Proof> = Proof::ALL[..9].to_vec();
    let nine = named(&last(all_but(&nine), WORKED));
    assert_eq!(nine.len(), 6);
    assert_eq!(
        nine[5],
        "And 4 more FAILED. The end of the full record names them all."
    );
}

#[test]
fn every_page_of_every_boot_fits() {
    let worst = all_but(Proof::ALL);
    let every = [Known::NOTHING, SOFTWARE, KVM];
    for known in every {
        for tally in [Tally::new(), worst, all_but(&[])] {
            let page = first_on(tally, known);
            assert!(!page.lost());
            assert_eq!(page.rows(), 23);
        }
    }
    for found in not_whole().into_iter().chain([WORKED]) {
        let mut tallies = vec![worst, all_but(&[]), Tally::new()];
        // Two digits in each of the three counts.
        let mut half = Tally::new();
        for &proof in &Proof::ALL[..Proof::ALL.len() / 2] {
            half.record(proof, (proof as usize).is_multiple_of(2));
        }
        tallies.push(half);
        // Each check failed alone, and with each of the two that have a text of their own.
        for &proof in Proof::ALL {
            tallies.push(all_but(&[proof]));
            tallies.push(all_but(&[proof, Proof::SpeculationControls]));
            tallies.push(all_but(&[proof, Proof::IoApicRemapped]));
        }
        for tally in tallies {
            for known in every {
                let page = last_on(tally, found, known);
                assert!(!page.lost(), "{}", text(&page));
                assert!(page.rows() <= 24, "{}", text(&page));
                let [shown, recorded] = results(tally, found, known);
                assert_eq!(shown, recorded);
                assert_ne!(is_good(&shown), shown.ends_with(REPORT), "{shown}");
            }
        }
    }
}

#[test]
fn what_does_not_fit_is_said_to_be_lost() {
    let mut page = Page::new();
    write!(page, "{:80}", "").unwrap();
    assert!(!page.lost());
    page.write_str("x").unwrap();
    assert!(page.lost());
    let mut page = Page::new();
    page.write_str(&"\n".repeat(ROWS)).unwrap();
    assert!(!page.lost());
    page.write_str("x").unwrap();
    assert!(page.lost());
    for other in ["\t", "é"] {
        let mut page = Page::new();
        page.write_str(other).unwrap();
        assert!(page.lost(), "{other:?}");
    }
}

#[test]
fn the_name_is_written_once() {
    for page in [first(all_but(&[])), last(all_but(&[]), WORKED)] {
        assert!(!text(&page).contains(NAME));
        assert!(text(&page).contains(PUBLIC_NAME));
        assert!(!text(&page).contains(origin_version::PRODUCT));
    }
    // Not in this module's own text: the pages take it from the one constant.
    let source = include_str!("../alpha_page.rs");
    assert!(!source.contains(PUBLIC_NAME));
}
