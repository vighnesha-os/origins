//! ONBF's two parsers compared (ONBF §13 item 6; TASKS item 164).
//!
//! Every input is rendered by both sides in the text of `tests/onbf-nversion/VERDICT.md`, and the
//! two renderings must be equal stage by stage. The inputs are the corpus (the fuzz seeds, the
//! files `corpus/INDEX` lists, and the images the build writes) and the mutation sweeps generated
//! from it ([`sweep`]). A difference is a specification bug: it is reported with the input, the
//! stage and both lines, and the run fails unless `known-disagreements` lists it under the
//! coordinating session's number (contract Q6).
//!
//! This crate's author never read the first implementation or its adapter: the first side is
//! only a function that returns text.
#![forbid(unsafe_code)]

pub mod cli;
pub mod corpus;
mod program;
pub mod sweep;

use std::collections::BTreeMap;

/// One side's renderer (VERDICT.md §2).
pub type Render = fn(&[u8], &str) -> String;

/// One input: its name, its mode and its bytes.
#[derive(Clone, Debug)]
pub struct Input {
    pub name: String,
    pub source: &'static str,
    pub mode: String,
    pub bytes: Vec<u8>,
}

/// The stages a verdict may hold, in order (VERDICT.md §3, §4, §5).
pub const STAGES: [&str; 9] = [
    "structure",
    "digest",
    "sigblock",
    "binding",
    "integrity",
    "ocbor",
    "manifest",
    "relocs",
    "merkle",
];

/// One stage of a verdict: its result line and its detail lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage {
    pub name: String,
    pub result: String,
    pub lines: Vec<String>,
}

/// A verdict cut into its stages and its `result` line, with refusal reasons stripped
/// (VERDICT.md §1, §3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub preamble: Vec<String>,
    pub stages: Vec<Stage>,
    /// `accepted` or `refused`; anything else is kept as written, and so differs.
    pub result: Option<String>,
    /// Lines after the `result` line other than `end`: none in a well-formed verdict.
    pub trailer: Vec<String>,
    /// Whether the verdict ends with its one `end` line, holds no CR, and has that `end` nowhere
    /// else (VERDICT.md §3; the review's R164-8).
    pub well_formed: bool,
}

const RESULTS: [&str; 6] = [
    "ok",
    "refused",
    "skipped",
    "unimplemented",
    "none",
    "unchecked",
];

pub fn parse(verdict: &str) -> Parsed {
    let ends = verdict.ends_with("\nend\n") && verdict.lines().filter(|l| *l == "end").count() == 1;
    let mut p = Parsed {
        preamble: Vec::new(),
        stages: Vec::new(),
        result: None,
        trailer: Vec::new(),
        well_formed: ends && !verdict.contains('\r'),
    };
    for raw in verdict.lines() {
        // A reason after ` # ` is never compared.
        let line = match raw.split_once(" # ") {
            Some((head, _)) if head.ends_with(" refused") => head,
            _ => raw,
        };
        let mut words = line.split(' ');
        let first = words.next().unwrap_or("");
        let second = words.next().unwrap_or("");
        if p.result.is_some() {
            if line != "end" {
                p.trailer.push(line.to_owned());
            }
        } else if first == "result" {
            p.result = Some(line.to_owned());
        } else if STAGES.contains(&first) && RESULTS.contains(&second) {
            p.stages.push(Stage {
                name: first.to_owned(),
                result: second.to_owned(),
                lines: vec![line.to_owned()],
            });
        } else if let Some(stage) = p.stages.last_mut() {
            stage.lines.push(line.to_owned());
        } else {
            p.preamble.push(line.to_owned());
        }
    }
    p
}

/// How a disagreement shows (for triage only: every one is a disagreement).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// One side accepts the whole input and the other refuses it.
    Outcome,
    /// Both refuse, at different stages.
    Stage,
    /// The same stage outcomes, with different fields.
    Fields,
    /// The preamble differs (the mode, or a malformed verdict), or the first side rendered
    /// `unimplemented` outside VERDICT.md §3.3's declared list.
    Form,
}

#[derive(Clone, Debug)]
pub struct Disagreement {
    pub input: String,
    pub source: &'static str,
    pub mode: String,
    pub stage: String,
    pub class: Class,
    pub first: Vec<String>,
    pub second: Vec<String>,
    /// The first side's result at `stage` (`ok`, `refused` and so on; `accepted` or `refused` at
    /// `result`), or `-` where it has none. With [`Self::second_rule`], what a cause in
    /// `known-disagreements` is matched by.
    pub first_result: String,
    /// The rule the second side's own text gives for refusing at `stage` (at `result`, for its
    /// first refused stage), which the comparison itself strips; `-` where it did not refuse.
    pub second_rule: String,
}

/// The declared cases in which the first side may render a stage `unimplemented` (VERDICT.md
/// §3.3), by name.
pub const CASES: [&str; 3] = ["U1", "U2", "U3"];

/// What VERDICT.md §3.3's cases need to know of an input: its profile and, for a KRN image, how
/// far its segments span.
#[derive(Clone, Copy, Debug, Default)]
struct Context {
    profile: Option<u16>,
    span: u64,
}

/// The profile and segment span a verdict's `structure` lines state, if they do.
fn context(p: &Parsed) -> Option<Context> {
    let s = p
        .stages
        .iter()
        .find(|s| s.name == "structure" && s.result == "ok")?;
    let field = |line: &str, name: &str| -> Option<u64> {
        line.split(' ')
            .find_map(|w| w.strip_prefix(name)?.strip_prefix('=')?.parse().ok())
    };
    let profile = s
        .lines
        .first()
        .and_then(|l| field(l, "profile"))
        .and_then(|v| u16::try_from(v).ok());
    let mut span = 0u64;
    for l in s.lines.iter().skip(1) {
        if field(l, "kind") == Some(0x10) {
            let end = field(l, "mem_offset")
                .unwrap_or(0)
                .saturating_add(field(l, "mem_size").unwrap_or(0));
            span = span.max(end);
        }
    }
    Some(Context { profile, span })
}

/// The declared case, if any, under which the first side may render `stage` unimplemented on an
/// input in `mode` (VERDICT.md §3.3).
fn declared(stage: &str, mode: &str, ctx: Context) -> Option<&'static str> {
    let profile = mode
        .strip_prefix("manifest-")
        .and_then(|p| p.parse::<u16>().ok())
        .or(ctx.profile);
    match stage {
        // U1: every profile.
        "binding" => Some("U1"),
        // U2: every profile but EXE and KRN, and every manifest-P but 1 and 6.
        "manifest" if profile.is_some_and(|p| p != 1 && p != 6) => Some("U2"),
        // U3: LIB, and KRN images whose segments span more than 32 MiB.
        "relocs" if profile == Some(2) => Some("U3"),
        "relocs" if profile == Some(6) && ctx.span > 1 << 25 => Some("U3"),
        _ => None,
    }
}

fn accepted(p: &Parsed) -> bool {
    p.result.as_deref() == Some("result accepted")
}

/// The rule `verdict` gives for refusing at `stage` (`<stage> refused # <rule>`), or at its first
/// refused stage when `stage` is `result`.
fn rule(verdict: &str, stage: &str) -> Option<String> {
    verdict.lines().find_map(|l| {
        let (head, reason) = l.split_once(" refused # ")?;
        (head == stage || (stage == "result" && STAGES.contains(&head)))
            .then(|| reason.split(' ').next().unwrap_or("").to_owned())
    })
}

fn refused_at(p: &Parsed) -> Option<&str> {
    p.stages
        .iter()
        .find(|s| s.result == "refused")
        .map(|s| s.name.as_str())
}

/// What one comparison of one input found.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Stages compared, by name: those that ran on both sides and agreed.
    pub compared: Vec<String>,
    /// Stages the first side marked `unimplemented`, each under its declared case.
    pub unimplemented: Vec<(String, &'static str)>,
    /// Whether comparing stopped at an unimplemented stage the second side refused (§3.1).
    pub stopped: bool,
    /// Whether the two `result` lines were compared and agreed.
    pub result_compared: bool,
    /// The declared cases a difference in `result` came from alone: counted as uncompared.
    pub result_uncompared: Vec<&'static str>,
    /// Whether both sides passed the content digest (`digest ok`).
    pub past_digest: bool,
    pub disagreement: Option<Disagreement>,
}

/// Compares the two sides' verdicts on one input (VERDICT.md §3.1–§3.3).
pub fn compare(input: &Input, first: &str, second: &str) -> Outcome {
    let a = parse(first);
    let b = parse(second);
    let mut out = Outcome::default();
    let digest_ok = |p: &Parsed| {
        p.stages
            .iter()
            .any(|s| s.name == "digest" && s.result == "ok")
    };
    out.past_digest = digest_ok(&a) && digest_ok(&b);
    let ctx = context(&b).or_else(|| context(&a)).unwrap_or_default();
    let disagree = |stage: &str, class: Class, fa: Vec<String>, fb: Vec<String>| {
        let staged = STAGES.contains(&stage) || stage == "result";
        let first_result = fa
            .first()
            .and_then(|l| l.split(' ').nth(1))
            .filter(|_| staged)
            .unwrap_or("-")
            .to_owned();
        Disagreement {
            input: input.name.clone(),
            source: input.source,
            mode: input.mode.clone(),
            stage: stage.to_owned(),
            class,
            first: fa,
            second: fb,
            first_result,
            second_rule: rule(second, stage)
                .filter(|_| staged)
                .unwrap_or_else(|| "-".to_owned()),
        }
    };
    if a.preamble != b.preamble
        || !a.trailer.is_empty()
        || !b.trailer.is_empty()
        || !a.well_formed
        || !b.well_formed
    {
        let fa = a.preamble.iter().chain(&a.trailer).cloned().collect();
        let fb = b.preamble.iter().chain(&b.trailer).cloned().collect();
        out.disagreement = Some(disagree("preamble", Class::Form, fa, fb));
        return out;
    }
    let class = || {
        if accepted(&a) != accepted(&b) {
            Class::Outcome
        } else if refused_at(&a) != refused_at(&b) {
            Class::Stage
        } else {
            Class::Fields
        }
    };
    let mut i = 0;
    loop {
        let (sa, sb) = (a.stages.get(i), b.stages.get(i));
        match (sa, sb) {
            (None, None) => break,
            (Some(sa), Some(sb)) if sa.name == sb.name && sa.result == "unimplemented" => {
                let Some(case) = declared(&sa.name, &input.mode, ctx) else {
                    // §3.3: an `unimplemented` outside the declared list fails the run.
                    out.disagreement = Some(disagree(
                        &sa.name,
                        Class::Form,
                        sa.lines.clone(),
                        sb.lines.clone(),
                    ));
                    return out;
                };
                out.unimplemented.push((sa.name.clone(), case));
                if sb.result == "refused" {
                    out.stopped = true;
                    break;
                }
            }
            // Two equal `skipped` lines compare nothing: a stage counts only where it ran.
            (Some(sa), Some(sb)) if sa == sb => {
                if sa.result != "skipped" {
                    out.compared.push(sa.name.clone());
                }
            }
            _ => {
                let stage = sa.or(sb).map_or("end", |s| s.name.as_str()).to_owned();
                let fa = sa.map(|s| s.lines.clone()).unwrap_or_default();
                let fb = sb.map(|s| s.lines.clone()).unwrap_or_default();
                out.disagreement = Some(disagree(&stage, class(), fa, fb));
                return out;
            }
        }
        i += 1;
    }
    // §3.2 and §3.3: the result line, on every input.
    if a.result == b.result {
        out.result_compared = true;
    } else if !out.unimplemented.is_empty() {
        let mut cases: Vec<&'static str> = out.unimplemented.iter().map(|(_, c)| *c).collect();
        cases.sort_unstable();
        cases.dedup();
        out.result_uncompared = cases;
    } else {
        let fa = a.result.iter().cloned().collect();
        let fb = b.result.iter().cloned().collect();
        out.disagreement = Some(disagree("result", Class::Outcome, fa, fb));
    }
    out
}

/// How a listed disagreement was triaged (VERDICT.md §1): `open` until it is.
pub const TRIAGE: [&str; 4] = ["open", "ambiguity", "first-side", "second-side"];

/// One listed cause (contract Q6, as the coordinating session ruled it on 2026-11-28): its
/// `D164-n`, its triage, and the disagreements it covers, by stage, the first side's result there,
/// the second side's rule there and, optionally, a part of the input's name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Known {
    pub id: String,
    pub triage: String,
    pub stage: String,
    pub first: String,
    pub rule: String,
    pub name: Option<String>,
}

impl Known {
    /// Whether `d` is one of this cause's disagreements.
    pub fn matches(&self, d: &Disagreement) -> bool {
        d.stage == self.stage
            && d.first_result == self.first
            && d.second_rule == self.rule
            && self
                .name
                .as_ref()
                .is_none_or(|n| d.input.contains(n.as_str()))
    }
}

/// What the first side's result at a stage may be in a listed cause.
const FIRST_RESULTS: [&str; 8] = [
    "ok",
    "refused",
    "skipped",
    "unimplemented",
    "none",
    "unchecked",
    "accepted",
    "-",
];

/// Reads `known-disagreements`: `D164-<n> <triage> <stage> <first> <rule> [<name>]` a line; `#`
/// starts a comment.
pub fn known(text: &str) -> Result<Vec<Known>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [id, triage, stage, first, rule, name @ ..]
                if id.starts_with("D164-")
                    && TRIAGE.contains(triage)
                    && (STAGES.contains(stage) || *stage == "result")
                    && FIRST_RESULTS.contains(first)
                    && name.len() <= 1 =>
            {
                out.push(Known {
                    id: (*id).to_owned(),
                    triage: (*triage).to_owned(),
                    stage: (*stage).to_owned(),
                    first: (*first).to_owned(),
                    rule: (*rule).to_owned(),
                    name: name.first().map(|n| (*n).to_owned()),
                });
            }
            _ => return Err(format!("known-disagreements line {}: `{line}`", n + 1)),
        }
    }
    Ok(out)
}

/// The whole run's findings.
#[derive(Debug, Default)]
pub struct Report {
    pub inputs: usize,
    pub by_source: BTreeMap<&'static str, usize>,
    /// Inputs really compared at each stage: run on both sides, and equal.
    pub compared: BTreeMap<String, usize>,
    /// Inputs a stage was marked `unimplemented` on, by stage and declared case.
    pub unimplemented: BTreeMap<(String, &'static str), usize>,
    pub stopped: usize,
    /// Inputs whose `result` lines were compared and agreed.
    pub result_compared: usize,
    /// Inputs whose `result` lines differed only through a declared case, by case.
    pub result_uncompared: BTreeMap<&'static str, usize>,
    /// Resealed inputs (VERDICT.md's sweeps whose content digest was recomputed) that both sides
    /// passed the digest of: a reseal that stopped working would leave this at zero (control C-e).
    pub resealed_past_digest: usize,
    pub disagreements: Vec<Disagreement>,
    pub panics: Vec<String>,
}

impl Report {
    /// Inputs a stage was compared on, or marked `unimplemented` on under any case.
    pub fn reached(&self, stage: &str) -> usize {
        let unimplemented: usize = self
            .unimplemented
            .iter()
            .filter(|((s, _), _)| s == stage)
            .map(|(_, n)| *n)
            .sum();
        self.compared.get(stage).copied().unwrap_or(0) + unimplemented
    }
}

/// The sweeps whose inputs are resealed ([`sweep::reseal`]).
const RESEALED: [&str; 4] = [
    "+flip-resealed:",
    "+field:",
    "+content-resealed:",
    "+manifest-flip:",
];

/// Renders inputs on both sides and compares them, one at a time, keeping only the counts and
/// the disagreements (the review's R164-1). A panic on either side is a finding of its own
/// (VERDICT.md §2).
#[derive(Debug)]
pub struct Runner {
    first: Render,
    second: Render,
    pub report: Report,
}

impl Runner {
    pub fn new(first: Render, second: Render) -> Self {
        Self {
            first,
            second,
            report: Report::default(),
        }
    }

    pub fn one(&mut self, input: &Input) {
        let r = &mut self.report;
        let (first, second) = (self.first, self.second);
        r.inputs += 1;
        *r.by_source.entry(input.source).or_default() += 1;
        let a = guarded(first, input);
        let b = guarded(second, input);
        let (a, b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                let side = match (a.is_err(), b.is_err()) {
                    (true, true) => "both sides",
                    (true, false) => "the first side",
                    _ => "the second side",
                };
                r.panics
                    .push(format!("{} ({}): {side} panicked", input.name, input.mode));
                return;
            }
        };
        let o = compare(input, &a, &b);
        for s in o.compared {
            *r.compared.entry(s).or_default() += 1;
        }
        for (s, case) in o.unimplemented {
            *r.unimplemented.entry((s, case)).or_default() += 1;
        }
        r.stopped += usize::from(o.stopped);
        r.result_compared += usize::from(o.result_compared);
        for case in o.result_uncompared {
            *r.result_uncompared.entry(case).or_default() += 1;
        }
        let resealed = RESEALED.iter().any(|k| input.name.contains(k));
        r.resealed_past_digest += usize::from(resealed && o.past_digest);
        if let Some(d) = o.disagreement {
            r.disagreements.push(d);
        }
    }
}

thread_local! {
    /// Whether this thread is inside a side's `render`, where a panic is a finding the runner
    /// catches and reports, so its hook's text is kept out of the report.
    static RENDERING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether this thread is inside a side's `render` ([`Runner::one`]). A panic hook prints a
/// panic only outside one: a panic in the comparison's own code is not caught, and must say where
/// it is.
pub fn rendering() -> bool {
    RENDERING.with(std::cell::Cell::get)
}

/// One side's `render` of `input`, with a panic caught.
fn guarded(side: Render, input: &Input) -> std::thread::Result<String> {
    RENDERING.with(|r| r.set(true));
    let v = std::panic::catch_unwind(|| side(&input.bytes, &input.mode));
    RENDERING.with(|r| r.set(false));
    v
}

/// [`Runner`] over a list of inputs.
pub fn run(inputs: &[Input], first: Render, second: Render) -> Report {
    let mut runner = Runner::new(first, second);
    for input in inputs {
        runner.one(input);
    }
    runner.report
}

#[cfg(test)]
mod tests;
