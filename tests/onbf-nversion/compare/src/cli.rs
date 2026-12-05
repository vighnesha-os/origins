//! The comparison's run, as one function its two clients call: the command line (`main.rs`) and
//! `cargo xtask onbf-nversion`, which calls it in process (ADR-0011 Amendment 4, T1). It prints
//! nothing: it returns its report.
//!
//! ```text
//! [--full] [--images DIR] [--out FILE] [--show NAME] [--self]
//! ```
//!
//! - `--full`: the whole sweep (CI); without it, the fast form `cargo xtask check` runs.
//! - `--images DIR`: also read the images the build wrote there.
//! - `--out FILE`: write every disagreement there.
//! - `--show NAME`: both verdicts of every input whose name contains NAME, and nothing compared.
//! - `--self`: compare the second side with itself, which checks the run's own wiring, sizes and
//!   time, and nothing about the specification.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use crate::sweep::{self, Level};
use crate::{Input, Render, Runner, corpus, known};

/// The first side: its adapter's `render` (VERDICT.md §2; contract Q1).
fn first_side() -> Option<Render> {
    Some(onbf_first::render)
}

/// Whether the first side has landed: the one switch, which `cargo xtask onbf-nversion` reads too
/// (the review's R164-7).
pub fn first_side_landed() -> bool {
    first_side().is_some()
}

/// Keeps the caller's panic hook's text out of the report while a side renders, where the runner
/// catches the panic and reports it, and lets the hook print any other panic: one in the
/// comparison's own code is not caught, and must say where it is. Puts the caller's hook back
/// however the run ends (the review's R164-8).
/// A panic hook, as `std::panic::take_hook` returns it.
type Hook = dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static;

struct QuietPanics(Option<Arc<Box<Hook>>>);

impl QuietPanics {
    fn new() -> Self {
        let previous = Arc::new(std::panic::take_hook());
        let inner = Arc::clone(&previous);
        std::panic::set_hook(Box::new(move |info| {
            if !crate::rendering() {
                inner(info);
            }
        }));
        Self(Some(previous))
    }
}

impl Drop for QuietPanics {
    fn drop(&mut self) {
        // `set_hook` and `take_hook` may not be called while the thread panics: the forwarding
        // hook then stays, and still prints every panic outside a render.
        if let Some(previous) = self.0.take()
            && !std::thread::panicking()
        {
            drop(std::panic::take_hook());
            std::panic::set_hook(match Arc::try_unwrap(previous) {
                Ok(hook) => hook,
                Err(shared) => Box::new(move |info| shared(info)),
            });
        }
    }
}

/// The least each stage must be reached, compared or marked `unimplemented`, so that a sweep that
/// silently stops reaching a stage fails the run (control C-e). Fast form, then full; see
/// [`RESEALED_FULL`] for where the figures come from.
const MINIMUM: [(&str, usize, usize); 9] = [
    ("structure", 90_000, 900_000),
    ("digest", 24_000, 110_000),
    ("sigblock", 1_300, 90_000),
    ("binding", 450, 65_000),
    ("integrity", 400, 65_000),
    ("ocbor", 300, 38_000),
    ("manifest", 280, 26_000),
    ("relocs", 150, 10_500),
    ("merkle", 6, 6),
];
/// The stages a declared case covers wholly (VERDICT.md §3.3, U1): every other stage must be
/// really compared on at least one input.
const WHOLLY_DECLARED: [&str; 1] = ["binding"];
/// The least the resealed inputs must pass the content digest, fast form and full (control C-e).
/// Each minimum here is about a quarter of what the sweep reached on 2026-12-04 (contract §5),
/// with the first side of TASKS items 182, 189, 190 and 238 and the program images of item 241.
const RESEALED_FAST: usize = 110;
const RESEALED_FULL: usize = 64_000;
/// The fuzz seeds, read from four directories (TASKS item 144; VERDICT.md §7): eight in each, and
/// four program images from the first side's packer (TASKS item 238).
const SEEDS: usize = 36;

struct Args {
    level: Level,
    images: Option<PathBuf>,
    out: Option<PathBuf>,
    show: Option<String>,
    itself: bool,
}

fn args(given: &[String]) -> Result<Args, String> {
    let mut a = Args {
        level: Level::Fast,
        images: None,
        out: None,
        show: None,
        itself: false,
    };
    let mut it = given.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--full" => a.level = Level::Full,
            "--self" => a.itself = true,
            "--images" => a.images = Some(it.next().ok_or("--images needs a directory")?.into()),
            "--out" => a.out = Some(it.next().ok_or("--out needs a file")?.into()),
            "--show" => a.show = Some(it.next().ok_or("--show needs a name")?.clone()),
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    Ok(a)
}

/// What a run found: whether it passed, and its report.
#[derive(Debug)]
pub struct Finished {
    pub agreed: bool,
    pub report: String,
}

/// One run with `given` arguments. An error is a run that could not be made (a missing file, a
/// bad argument), not a disagreement.
pub fn cli(given: &[String]) -> Result<Finished, String> {
    let a = args(given)?;
    let first: Render = match (first_side(), a.itself) {
        (_, true) => onbf_second::render,
        (Some(f), false) => f,
        (None, false) => {
            return Err("the first side's adapter has not landed: only --self runs".to_owned());
        }
    };
    let root = corpus::root();
    let start = Instant::now();
    let mut base = corpus::seeds(&root)?;
    let seeds = base.len();
    base.extend(corpus::index(&root)?);
    base.extend(corpus::merkle_generated(&root)?);
    if let Some(dir) = &a.images {
        base.extend(corpus::images(dir)?);
    }
    let mut text = String::new();

    if let Some(name) = &a.show {
        let mut show = |i: &Input| {
            if i.name.contains(name.as_str()) {
                let _ = write!(
                    text,
                    "== {} ({})\n-- first\n{}-- second\n{}",
                    i.name,
                    i.mode,
                    first(&i.bytes, &i.mode),
                    onbf_second::render(&i.bytes, &i.mode)
                );
            }
        };
        for i in &base {
            show(i);
        }
        sweep::each(&base, a.level, &mut |i| show(i));
        return Ok(Finished {
            agreed: true,
            report: text,
        });
    }

    // Panics are findings, caught by the runner. Each mutant is made, compared and dropped in
    // turn, so the run holds one at a time (the review's R164-1).
    let quiet = QuietPanics::new();
    let mut runner = Runner::new(first, onbf_second::render);
    for i in &base {
        runner.one(i);
    }
    sweep::each(&base, a.level, &mut |i| runner.one(i));
    drop(quiet);
    let report = runner.report;
    let elapsed = start.elapsed();

    let listed = known(
        &std::fs::read_to_string(root.join("tests/onbf-nversion/known-disagreements"))
            .map_err(|e| format!("known-disagreements: {e}"))?,
    )?;

    let mut ok = true;
    let _ = writeln!(
        text,
        "onbf-nversion: {} inputs ({}), {} level, made and compared in {:.1} s{}",
        report.inputs,
        report
            .by_source
            .iter()
            .map(|(s, n)| format!("{s} {n}"))
            .collect::<Vec<_>>()
            .join(", "),
        if a.level == Level::Full {
            "full"
        } else {
            "fast"
        },
        elapsed.as_secs_f64(),
        if a.itself {
            ", the second side against itself (--self)"
        } else {
            ""
        }
    );
    for (stage, low_fast, low_full) in MINIMUM {
        let compared = report.compared.get(stage).copied().unwrap_or(0);
        let reached = report.reached(stage);
        let low = if a.level == Level::Full {
            low_full
        } else {
            low_fast
        };
        let cases: Vec<String> = report
            .unimplemented
            .iter()
            .filter(|((s, _), _)| s == stage)
            .map(|((_, case), n)| format!("{case} {n}"))
            .collect();
        let mut fail = Vec::new();
        if reached < low {
            fail.push(format!("reached fewer than {low}"));
        }
        // VERDICT.md §3.3: every stage outside the declared list really compared at least once.
        if compared == 0 && !WHOLLY_DECLARED.contains(&stage) {
            fail.push("compared on no input".to_owned());
        }
        let _ = writeln!(
            text,
            "  {stage:<10} really compared {compared:>7}, uncompared (first side unimplemented) {}{}",
            if cases.is_empty() {
                "0".to_owned()
            } else {
                cases.join(", ")
            },
            if fail.is_empty() {
                String::new()
            } else {
                format!("  FAIL: {}", fail.join("; "))
            }
        );
        ok &= fail.is_empty();
    }
    let uncompared: Vec<String> = report
        .result_uncompared
        .iter()
        .map(|(c, n)| format!("{c} {n}"))
        .collect();
    let _ = writeln!(
        text,
        "  result     really compared {:>7}, uncompared through a declared case {}{}",
        report.result_compared,
        if uncompared.is_empty() {
            "0".to_owned()
        } else {
            uncompared.join(", ")
        },
        if report.result_compared == 0 {
            "  FAIL: compared on no input"
        } else {
            ""
        }
    );
    ok &= report.result_compared > 0;
    let named: Vec<&str> = crate::CASES
        .iter()
        .copied()
        .filter(|c| {
            report.unimplemented.keys().any(|(_, k)| k == c)
                || report.result_uncompared.contains_key(c)
        })
        .collect();
    if !named.is_empty() {
        let _ = writeln!(
            text,
            "  uncompared cases, limits on what TASKS item 164 shows (VERDICT.md §3.3): {}",
            named.join(", ")
        );
    }
    let low = if a.level == Level::Full {
        RESEALED_FULL
    } else {
        RESEALED_FAST
    };
    let short = report.resealed_past_digest < low;
    let _ = writeln!(
        text,
        "  resealed inputs past the content digest on both sides: {}{}",
        report.resealed_past_digest,
        if short {
            format!("  FAIL: fewer than {low}")
        } else {
            String::new()
        }
    );
    ok &= !short;
    if report.stopped > 0 {
        let _ = writeln!(
            text,
            "  {} inputs not compared past a stage the first side has not implemented and the second refused",
            report.stopped
        );
    }
    if seeds != SEEDS {
        let _ = writeln!(text, "  FAIL: {seeds} seed files, not {SEEDS}");
        ok = false;
    }
    for p in &report.panics {
        let _ = writeln!(text, "  FAIL: {p}");
        ok = false;
    }
    // Each disagreement is listed under exactly one cause, and each cause still occurs.
    let mut unlisted = 0;
    let mut doubly = 0;
    let mut matched = vec![0usize; listed.len()];
    let mut lines = Vec::new();
    for d in &report.disagreements {
        let hits: Vec<usize> = (0..listed.len())
            .filter(|&i| listed[i].matches(d))
            .collect();
        for &i in &hits {
            matched[i] += 1;
        }
        unlisted += usize::from(hits.is_empty());
        doubly += usize::from(hits.len() > 1);
        let label = match hits.as_slice() {
            [] => "DISAGREEMENT".to_owned(),
            [i] => format!("listed {}", listed[*i].id),
            _ => "DISAGREEMENT under several causes".to_owned(),
        };
        lines.push(format!(
            "{label} {:?} at {} on {} ({}, {}) [first {}, second {}]\n  first:  {}\n  second: {}",
            d.class,
            d.stage,
            d.input,
            d.mode,
            d.source,
            d.first_result,
            d.second_rule,
            d.first.join("\n          "),
            d.second.join("\n          ")
        ));
    }
    for (k, n) in listed.iter().zip(&matched) {
        let _ = writeln!(
            text,
            "  {} {} at {} (first {}, second {}{}): {n}{}",
            k.id,
            k.triage,
            k.stage,
            k.first,
            k.rule,
            k.name
                .as_ref()
                .map(|n| format!(", inputs named *{n}*"))
                .unwrap_or_default(),
            // --self compares nothing with the first side, so no listed cause can occur.
            if *n == 0 && !a.itself {
                "  FAIL: listed, and no longer occurs: remove it"
            } else {
                ""
            }
        );
        ok &= *n > 0 || a.itself;
    }
    if doubly > 0 {
        let _ = writeln!(
            text,
            "  FAIL: {doubly} disagreements fall under more than one listed cause"
        );
        ok = false;
    }
    let _ = writeln!(
        text,
        "  disagreements: {} ({} listed, {unlisted} not)",
        report.disagreements.len(),
        report.disagreements.len() - unlisted
    );
    for l in lines
        .iter()
        .filter(|l| l.starts_with("DISAGREEMENT"))
        .take(20)
    {
        let _ = writeln!(text, "{l}");
    }
    if let Some(out) = &a.out {
        std::fs::write(out, lines.join("\n") + "\n")
            .map_err(|e| format!("{}: {e}", out.display()))?;
        let _ = writeln!(text, "  every disagreement: {}", out.display());
    }
    ok &= unlisted == 0;
    let verdict = if ok { "agreed" } else { "FAILED" };
    if a.itself {
        // A self-check compares the second side with itself: it shows the run works, and
        // nothing about the specification (the review's R164-7).
        let _ = writeln!(
            text,
            "onbf-nversion: self-check only, nothing compared with the first implementation: {verdict}"
        );
    } else {
        let _ = writeln!(text, "onbf-nversion: {verdict}");
    }
    Ok(Finished {
        agreed: ok,
        report: text,
    })
}
