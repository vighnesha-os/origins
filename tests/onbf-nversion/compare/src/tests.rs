//! The comparison's own rules (VERDICT.md §3.1–§3.3), on hand-written verdicts.

use crate::{Class, Input, compare, known, parse};

fn input(mode: &str) -> Input {
    Input {
        name: "t".to_owned(),
        source: "test",
        mode: mode.to_owned(),
        bytes: Vec::new(),
    }
}

/// A verdict in `mode` with `body` between the mode line and the result line.
fn v(mode: &str, body: &str, result: &str) -> String {
    format!("onbf-verdict 1\nmode {mode}\n{body}result {result}\nend\n")
}

const KRN_OK: &str = "structure ok minor=0 profile=6 sections=2 sig_offset=0 sig_size=0 content_digest=aa\n\
section 0 kind=1 flags=1 file_offset=4096 stored_size=9 content_size=9 mem_offset=0 mem_size=9 compression=0 integrity=0 merkle_index=4294967295 digest=bb\n\
section 1 kind=16 flags=23 file_offset=8192 stored_size=9 content_size=9 mem_offset=0 mem_size=4096 compression=0 integrity=1 merkle_index=4294967295 digest=cc\n\
digest ok\nsigblock none\nbinding none\nintegrity ok\nintegrity 0 sha256\nintegrity 1 merkle levels=0 blocks=0\nocbor ok\n";

#[test]
fn equal_verdicts_compare_every_stage_that_ran_and_the_result() {
    let body = format!("{KRN_OK}manifest ok schema=1\nrelocs none\n");
    let o = compare(
        &input("image"),
        &v("image", &body, "accepted"),
        &v("image", &body, "accepted"),
    );
    assert!(o.disagreement.is_none());
    assert!(o.result_compared);
    assert_eq!(
        o.compared,
        [
            "structure",
            "digest",
            "sigblock",
            "binding",
            "integrity",
            "ocbor",
            "manifest",
            "relocs"
        ]
    );
}

#[test]
fn reasons_are_stripped_and_skipped_stages_count_nothing() {
    let a = v("image", "structure refused\ndigest skipped\n", "refused");
    let b = v(
        "image",
        "structure refused # H4\ndigest skipped\n",
        "refused",
    );
    let o = compare(&input("image"), &a, &b);
    assert!(o.disagreement.is_none());
    assert_eq!(o.compared, ["structure"]);
}

#[test]
fn a_field_difference_is_a_disagreement_at_its_stage() {
    let a = v("image", "structure ok profile=6\n", "accepted");
    let b = v("image", "structure ok profile=2\n", "accepted");
    let d = compare(&input("image"), &a, &b)
        .disagreement
        .expect("a disagreement");
    assert_eq!((d.stage.as_str(), d.class), ("structure", Class::Fields));
}

#[test]
fn a_result_difference_alone_is_a_disagreement() {
    let body = "merkle ok content_size=0\n";
    let d = compare(
        &input("merkle"),
        &v("merkle", body, "refused"),
        &v("merkle", body, "accepted"),
    )
    .disagreement
    .expect("a disagreement");
    assert_eq!((d.stage.as_str(), d.class), ("result", Class::Outcome));
}

#[test]
fn a_missing_result_line_is_a_disagreement() {
    let body = "merkle ok content_size=0\n";
    let a = format!("onbf-verdict 1\nmode merkle\n{body}end\n");
    assert!(
        compare(&input("merkle"), &a, &v("merkle", body, "accepted"))
            .disagreement
            .is_some()
    );
}

#[test]
fn a_declared_unimplemented_stage_is_counted_and_its_result_difference_uncompared() {
    // U2: a LIB manifest; the first side refuses the whole input through it.
    let a = v(
        "image",
        "structure ok profile=2\nmanifest unimplemented\nrelocs unimplemented\n",
        "refused",
    );
    let b = v(
        "image",
        "structure ok profile=2\nmanifest ok schema=1\nrelocs none\n",
        "accepted",
    );
    let o = compare(&input("image"), &a, &b);
    assert!(o.disagreement.is_none(), "{:?}", o.disagreement);
    assert_eq!(
        o.unimplemented,
        [("manifest".to_owned(), "U2"), ("relocs".to_owned(), "U3")]
    );
    assert_eq!(o.result_uncompared, ["U2", "U3"]);
    assert!(!o.result_compared);
}

#[test]
fn an_unimplemented_stage_outside_the_list_fails() {
    // Neither an EXE's nor a KRN's manifest is declared (U2 covers every other profile), nor an
    // EXE's relocations, whatever its segments span (U3).
    for (profile, stage, right) in [
        (1, "manifest", "manifest ok schema=1"),
        (6, "manifest", "manifest ok schema=1"),
        (1, "relocs", "relocs none"),
    ] {
        let structure = format!(
            "structure ok profile={profile}\nsection 0 kind=16 mem_offset=0 mem_size=2147483648\n"
        );
        let a = v(
            "image",
            &format!("{structure}{stage} unimplemented\n"),
            "accepted",
        );
        let b = v("image", &format!("{structure}{right}\n"), "accepted");
        let d = compare(&input("image"), &a, &b)
            .disagreement
            .unwrap_or_else(|| panic!("profile {profile}'s {stage} is taken for declared"));
        assert_eq!((d.stage.as_str(), d.class), (stage, Class::Form));
    }
    // `ocbor` is never declared.
    let a = v(
        "manifest-2",
        "ocbor unimplemented\nmanifest unimplemented\n",
        "accepted",
    );
    let b = v("manifest-2", "ocbor ok\nmanifest ok schema=1\n", "accepted");
    assert!(compare(&input("manifest-2"), &a, &b).disagreement.is_some());
    // A manifest-P mode but 1 and 6 is U2's.
    let a = v(
        "manifest-2",
        "ocbor ok\nmanifest unimplemented\n",
        "accepted",
    );
    let o = compare(&input("manifest-2"), &a, &b);
    assert!(o.disagreement.is_none());
    assert_eq!(o.unimplemented, [("manifest".to_owned(), "U2")]);
    for mode in ["manifest-1", "manifest-6"] {
        let a = v(mode, "ocbor ok\nmanifest unimplemented\n", "accepted");
        let b = v(mode, "ocbor ok\nmanifest ok schema=1\n", "accepted");
        assert!(
            compare(&input(mode), &a, &b).disagreement.is_some(),
            "{mode}"
        );
    }
}

#[test]
fn u3_covers_a_kernel_only_past_32_mib() {
    let small = "structure ok profile=6\nsection 0 kind=16 mem_offset=0 mem_size=33554432\n";
    let large = "structure ok profile=6\nsection 0 kind=16 mem_offset=4096 mem_size=33554432\n";
    for (structure, declared) in [(small, false), (large, true)] {
        let a = v(
            "image",
            &format!("{structure}relocs unimplemented\n"),
            "accepted",
        );
        let b = v("image", &format!("{structure}relocs none\n"), "accepted");
        let o = compare(&input("image"), &a, &b);
        assert_eq!(o.disagreement.is_none(), declared, "{structure}");
    }
}

#[test]
fn comparing_stops_where_the_second_side_refused_an_unimplemented_stage() {
    let a = v(
        "image",
        "structure ok profile=6\nbinding unimplemented\nintegrity ok\n",
        "refused",
    );
    let b = v(
        "image",
        "structure ok profile=6\nbinding refused # N2\nintegrity skipped\n",
        "refused",
    );
    let o = compare(&input("image"), &a, &b);
    assert!(o.disagreement.is_none());
    assert!(o.stopped);
    assert!(o.result_compared);
}

#[test]
fn lines_after_the_result_are_a_disagreement() {
    let a = "onbf-verdict 1\nmode merkle\nresult accepted\nextra\nend\n";
    let b = v("merkle", "", "accepted");
    assert_eq!(
        compare(&input("merkle"), a, &b)
            .disagreement
            .map(|d| d.class),
        Some(Class::Form)
    );
}

#[test]
fn parse_keeps_the_result_apart() {
    let p = parse(&v("merkle", "merkle ok content_size=1\n", "accepted"));
    assert_eq!(p.result.as_deref(), Some("result accepted"));
    assert_eq!(p.stages.len(), 1);
    assert_eq!(p.stages[0].lines, ["merkle ok content_size=1"]);
}

#[test]
fn known_disagreements_carry_their_triage_and_selector() {
    let k = known(
        "# a comment\nD164-1 open manifest ok X1\nD164-2 ambiguity sigblock refused - extension-key\n",
    )
    .unwrap();
    assert_eq!(k.len(), 2);
    assert_eq!(
        (
            k[1].triage.as_str(),
            k[1].stage.as_str(),
            k[1].name.as_deref()
        ),
        ("ambiguity", "sigblock", Some("extension-key"))
    );
    assert!(known("D164-1 manifest ok X1\n").is_err());
    assert!(known("D164-1 maybe manifest ok X1\n").is_err());
    assert!(known("D164-1 open manifest fine X1\n").is_err());
    assert!(known("D164-1 open manifest ok X1 a b\n").is_err());
}

#[test]
fn a_cause_matches_by_stage_first_result_second_rule_and_name() {
    let a = v(
        "image",
        "structure ok profile=6\nmanifest ok schema=1\n",
        "accepted",
    );
    let b = v(
        "image",
        "structure ok profile=6\nmanifest refused # X1\n",
        "refused",
    );
    let d = compare(&input("image"), &a, &b)
        .disagreement
        .expect("a disagreement");
    assert_eq!(
        (d.first_result.as_str(), d.second_rule.as_str()),
        ("ok", "X1")
    );
    let k = known(
        "D164-1 ambiguity manifest ok X1\nD164-2 ambiguity manifest ok X2\nD164-3 ambiguity manifest ok X1 other\nD164-4 ambiguity manifest refused X1\n",
    )
    .unwrap();
    let hits: Vec<bool> = k.iter().map(|k| k.matches(&d)).collect();
    assert_eq!(hits, [true, false, false, false]);
    // Where the second side passed the stage, its rule is `-`.
    let d = compare(&input("image"), &b, &a)
        .disagreement
        .expect("a disagreement");
    assert_eq!(
        (d.first_result.as_str(), d.second_rule.as_str()),
        ("refused", "-")
    );
    // At `result`, the rule is the second side's first refused stage's.
    let d = compare(
        &input("merkle"),
        &v("merkle", "merkle ok content_size=0\n", "accepted"),
        &v("merkle", "merkle ok content_size=0\n", "refused"),
    )
    .disagreement
    .expect("a disagreement");
    assert_eq!(
        (
            d.stage.as_str(),
            d.first_result.as_str(),
            d.second_rule.as_str()
        ),
        ("result", "accepted", "-")
    );
}

#[test]
fn a_verdict_without_its_end_or_with_a_cr_is_malformed() {
    let good = v("merkle", "merkle ok content_size=0\n", "accepted");
    let no_end = good.trim_end_matches("end\n").to_owned();
    let crlf = good.replace('\n', "\r\n");
    let two_ends = good.replace("merkle ok", "end\nmerkle ok");
    for bad in [no_end, crlf, two_ends] {
        let d = compare(&input("merkle"), &bad, &good)
            .disagreement
            .expect("malformed");
        assert_eq!(d.class, Class::Form, "{bad:?}");
    }
}
