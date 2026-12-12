//! `cargo xtask coverage`: what the host tests cover, crate by crate (owner item 377; TASKS item
//! 161; CLAUDE.md §72 and §1, role 24; matrix row S72-01). It measures and judges nothing: no
//! figure fails it, and no threshold gates a merge.
//!
//! - **What runs.** Each crate `cargo xtask check` tests on the host ([`places`]), built with
//!   stable `-C instrument-coverage` and run by `cargo test` as `check` runs it, but for three
//!   things. The flag. The build directory, `target/coverage`, so that no other build is touched.
//!   And `--target` with the host's own triple, so that the flag reaches no build script and no
//!   procedural macro. The flag goes on Cargo's command line (`--config`), never in `RUSTFLAGS`,
//!   so the tests' environment holds no compiler variable. The one variable they gain is
//!   `LLVM_PROFILE_FILE`, which gives each process its own profile, a test's child processes
//!   included. Cargo starts the test programs; xtask starts none (ADR-0011 Amendment 4, T1). A
//!   crate's unit, binary and integration tests run. Its doctests do not, since stable rustdoc
//!   deletes their programs after running them, and neither do `check`'s two release-only runs,
//!   whose code the debug runs reach.
//! - **The figures.** Lines and functions, from the pinned toolchain's `llvm-profdata` and
//!   `llvm-cov` (`llvm-tools`), each counted twice: by the crate's own tests, from its own
//!   programs and its own profiles alone, and by all the host tests, from every program and
//!   profile. A line is one `llvm-cov` instruments, covered if any of its regions ran. A function
//!   is one start line in a file, covered if any instantiation of it ran. Branches are not
//!   measured: stable Rust 1.100.0 has no branch counters (`-Z coverage-options=branch` is a
//!   nightly flag, CLAUDE.md §12; the coordinating session's ruling on Q2). Only code compiled
//!   for the host counts, so code under another architecture's `cfg` is in no figure; CI's
//!   x86-64 figures are the reference.
//! - **What is left out.** A crate's figures count its own files, each file belonging to the
//!   deepest package directory that holds it. Test code is left out: a file that only tests reach
//!   ([`reach`]: every path of `mod` declarations to it, from every target of every package, runs
//!   through a `#[cfg(test)]` item or starts at an integration test's root), and in the other files
//!   every item under a `cfg` that requires `test` (`#[cfg(test)]`, `#[cfg(all(test, …))]`), found
//!   by the lexer ([`test_spans`]). A file one path reaches as code is code: xtask's
//!   `image_inputs.rs` makes `runtime/version/manifest.rs` a module of its own, so that file counts,
//!   in `intuence-version`'s row, although the version crate's tests include it too. A file no `mod`
//!   reaches is judged by its name: in a `tests` directory or named `tests.rs`. The table gives, for
//!   each crate, how many instrumented lines its own test build left out so. Not handled: a
//!   `#[path]` on an inline module, a `cfg_attr` that sets a path, and a `mod` of a file that one
//!   path reaches through `#[path]` and another by its name, which the walk resolves by the first.
//! - **What fails it.** A build, a test or a tool step that fails. The report is written all the
//!   same, its first line says what failed, and then the command fails, naming the packages. Under
//!   GitHub Actions each failure is also a `::warning::` annotation. CI's job runs the command
//!   with `continue-on-error`, so the job itself fails nothing (ruling Q5).
//! - **What it writes.** `target/xtask/coverage/summary.md`, the table, which CI adds to the run's
//!   summary, and `target/xtask/coverage/lcov/`, each crate's lcov records, by its own tests and
//!   by all. The lcov files name functions and lines; the table names neither (ruling Q9: the
//!   session that writes `vnbf-second` must not see `vnbf-format`'s).
//! - **The gate** ([`gate`], in `check`): every workspace member is placed once, covered or not
//!   with its reason, and the covered ones are exactly the packages `check`'s test steps name,
//!   with the same tests.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::json::Json;
use crate::lex::{self, Kind, Token};
use crate::{
    ALPHA_PACKAGE, FRAMEWORK_PACKAGE, FREESTANDING_LIBS, KERNEL_PACKAGE, LOADER_PACKAGE,
    NVERSION_FIRST_PACKAGE, PACK_PACKAGE, QA_PACKAGE, RESERVED_PACKAGE, Result, SERVICE_LIBS,
    SIGN_PACKAGE, VERSION_PACKAGE, VIDL_PACKAGE, cargo, host_tools, llvm_tool, repo_root, ring3,
    run_step, target_dir, toolchain,
};
use host_tools::literal;

/// Which of a crate's tests `cargo test` builds and runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tests {
    /// `--tests`: its unit, binary and integration tests, and not its doctests.
    All,
    /// `--lib`: its library's unit tests alone, for a crate whose binary cannot be built for the
    /// host.
    Lib,
}

impl Tests {
    /// The argument that chooses these tests.
    pub(crate) fn argument(self) -> &'static str {
        match self {
            Tests::All => "--tests",
            Tests::Lib => "--lib",
        }
    }
}

/// Where a workspace member stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// Its host tests run under coverage.
    Covered(Tests),
    /// Not covered, and why.
    NotCovered(&'static str),
}

/// Why the ring-3 crates are not covered.
const RING3: &str = "a ring-3 crate, built only for the userspace triple (CLAUDE.md §11)";

/// Why the N-version check's other two crates are not covered.
const NVERSION: &str = "run by `cargo xtask vnbf-nversion`, not by `check` (TASKS item 164)";

/// Every workspace member and where it stands: the covered ones in the order `check` tests them,
/// from the same constants, then the others.
pub(crate) fn places() -> Vec<(&'static str, Place)> {
    let mut places = vec![
        ("xtask", Place::Covered(Tests::All)),
        (LOADER_PACKAGE, Place::Covered(Tests::Lib)),
        (RESERVED_PACKAGE, Place::Covered(Tests::Lib)),
        (VERSION_PACKAGE, Place::Covered(Tests::All)),
        (PACK_PACKAGE, Place::Covered(Tests::All)),
        (SIGN_PACKAGE, Place::Covered(Tests::All)),
        (ALPHA_PACKAGE, Place::Covered(Tests::All)),
        (QA_PACKAGE, Place::Covered(Tests::All)),
        (VIDL_PACKAGE, Place::Covered(Tests::All)),
        (NVERSION_FIRST_PACKAGE, Place::Covered(Tests::All)),
    ];
    places.extend(
        FREESTANDING_LIBS
            .iter()
            .map(|&package| (package, Place::Covered(Tests::All))),
    );
    places.extend(
        SERVICE_LIBS
            .iter()
            .map(|&package| (package, Place::Covered(Tests::All))),
    );
    places.push((FRAMEWORK_PACKAGE, Place::Covered(Tests::All)));
    places.push((ring3::MEM_PACKAGE, Place::Covered(Tests::All)));
    places.push((KERNEL_PACKAGE, Place::Covered(Tests::Lib)));
    places.extend(
        ring3::CRATES
            .iter()
            .filter(|&&package| package != ring3::MEM_PACKAGE)
            .map(|&package| (package, Place::NotCovered(RING3))),
    );
    places.push(("vnbf-nversion", Place::NotCovered(NVERSION)));
    places.push(("vnbf-second", Place::NotCovered(NVERSION)));
    places
}

/// The lists `check` loops over to test each package in them, by the name `check` gives them.
fn check_lists() -> BTreeMap<&'static str, &'static [&'static str]> {
    BTreeMap::from([
        ("FREESTANDING_LIBS", FREESTANDING_LIBS),
        ("SERVICE_LIBS", SERVICE_LIBS),
    ])
}

// ------------------------------------------------------------------ check's test steps

/// One `cargo test --package` step of `check`: the package, and its tests, or `None` for a step
/// that runs its doctests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) package: String,
    pub(crate) tests: Option<Tests>,
}

/// The `cargo test` steps of `fn check` in `source` (`main.rs`), read from its text.
///
/// A step is a bracketed list of arguments whose first is the literal `"test"`. Its second must be
/// `"--package"`, then the package; or `"--release"`, `"--package"` and anything after, a
/// release-only run, which coverage does not repeat and which is not read. The package is a
/// literal; a `const` (`consts`), or a path ending in one (`ring3::MEM_PACKAGE`); or the variable
/// of a `for &package in LIST` loop around the step, which stands for each package of LIST
/// (`lists`). Each argument after it must be `--lib`, the library's tests, or `--doc`, its
/// doctests, as a literal or a `const`; with neither, the step runs all its tests. Anything else
/// is an error, so a step written another way, or one that builds something coverage would not,
/// stops the gate instead of passing it (the review of TASKS item 161, finding 2).
pub(crate) fn check_steps(
    source: &str,
    consts: &BTreeMap<String, String>,
    lists: &BTreeMap<&str, &[&str]>,
) -> Result<Vec<Step>> {
    let tokens = lex::tokens(source);
    let start = (0..tokens.len())
        .find(|&i| {
            tokens[i].is_ident("fn")
                && tokens.get(i + 1).is_some_and(|t| t.is_ident("check"))
                && tokens.get(i + 2).is_some_and(|t| t.is_punct('('))
        })
        .ok_or("coverage gate: main.rs has no `fn check(`")?;
    let open = (start..tokens.len())
        .find(|&i| tokens[i].is_punct('{'))
        .ok_or("coverage gate: `fn check` has no body")?;
    let close =
        lex::closing(&tokens, open).ok_or("coverage gate: `fn check`'s body never closes")?;
    // What one element of a list stands for, if it is a literal or a `const`.
    let value = |element: &[Token<'_>]| -> Option<String> {
        match element {
            [token] => literal(token).or_else(|| {
                (token.kind == Kind::Ident)
                    .then(|| consts.get(token.text).cloned())
                    .flatten()
            }),
            _ => None,
        }
    };
    let mut steps = Vec::new();
    for i in open..close {
        let opens_list = i.checked_sub(1).is_some_and(|b| tokens[b].is_punct('['));
        if !opens_list || tokens.get(i).and_then(literal).as_deref() != Some("test") {
            continue;
        }
        let line = lex::line_of(source, tokens[i].start);
        let list_end = lex::closing(&tokens, i - 1).ok_or_else(|| {
            format!("coverage gate: main.rs line {line}: a test step's list never closes")
        })?;
        let elements = list_elements(&tokens[i..list_end]);
        match elements.get(1).and_then(|e| value(e)).as_deref() {
            Some("--package") => {}
            Some("--release")
                if elements.get(2).and_then(|e| value(e)).as_deref() == Some("--package") =>
            {
                continue;
            }
            _ => {
                return Err(format!(
                    "coverage gate: main.rs line {line}: a test step this cannot read: after `test` it takes `--package`, or `--release` and `--package`"
                ));
            }
        }
        let package = elements.get(2).copied().unwrap_or_default();
        let packages = if let Some(name) = package.first().and_then(literal) {
            vec![name]
        } else {
            // A path of identifiers, `a::b::NAME`: its last names the package.
            let name = package
                .last()
                .filter(|t| t.kind == Kind::Ident)
                .map(|t| t.text)
                .ok_or_else(|| {
                    format!(
                        "coverage gate: main.rs line {line}: a test step whose package this cannot read"
                    )
                })?;
            if let Some(value) = consts.get(name) {
                vec![value.clone()]
            } else if let Some(list) = loop_list(&tokens, i, name) {
                lists
                    .get(list)
                    .ok_or_else(|| {
                        format!(
                            "coverage gate: main.rs line {line}: check tests each package of `{list}`, a list coverage does not read"
                        )
                    })?
                    .iter()
                    .map(|p| (*p).to_string())
                    .collect()
            } else {
                return Err(format!(
                    "coverage gate: main.rs line {line}: check tests the package `{name}`, which is neither a constant nor a loop's variable"
                ));
            }
        };
        let mut tests = Some(Tests::All);
        for element in elements.iter().skip(3) {
            match value(element).as_deref() {
                Some("--doc") => tests = None,
                Some("--lib") => {
                    if tests.is_some() {
                        tests = Some(Tests::Lib);
                    }
                }
                other => {
                    return Err(format!(
                        "coverage gate: main.rs line {line}: a test step with the argument {}, which coverage does not reproduce: read it in coverage.rs first",
                        other.map_or_else(|| "this cannot read".to_string(), |a| format!("`{a}`"))
                    ));
                }
            }
        }
        steps.extend(packages.into_iter().map(|package| Step { package, tests }));
    }
    Ok(steps)
}

/// The elements of a bracketed list's inside, split at its commas outside brackets, empty ones
/// (after a trailing comma) left out.
fn list_elements<'t, 'a>(inside: &'t [Token<'a>]) -> Vec<&'t [Token<'a>]> {
    let mut elements = Vec::new();
    let mut depth = 0;
    let mut from = 0;
    for (k, token) in inside.iter().enumerate() {
        depth += lex::bracket(token).unwrap_or(0);
        if depth == 0 && token.is_punct(',') {
            elements.push(&inside[from..k]);
            from = k + 1;
        }
    }
    elements.push(&inside[from..]);
    elements.retain(|e| !e.is_empty());
    elements
}

/// The list a `for &<variable> in <LIST> {` loop around token `at` iterates, the innermost one.
fn loop_list<'a>(tokens: &[Token<'a>], at: usize, variable: &str) -> Option<&'a str> {
    (0..at).rev().find_map(|f| {
        let matches = tokens[f].is_ident("for")
            && tokens.get(f + 1).is_some_and(|t| t.is_punct('&'))
            && tokens.get(f + 2).is_some_and(|t| t.is_ident(variable))
            && tokens.get(f + 3).is_some_and(|t| t.is_ident("in"))
            && tokens.get(f + 4).is_some_and(|t| t.kind == Kind::Ident)
            && tokens.get(f + 5).is_some_and(|t| t.is_punct('{'));
        if !matches {
            return None;
        }
        let end = lex::closing(tokens, f + 5)?;
        (end > at).then(|| tokens[f + 4].text)
    })
}

// ------------------------------------------------------------------ the gate

/// The workspace's members, each with its directory, from `cargo metadata --no-deps`.
pub(crate) fn members(metadata: &str) -> Result<Vec<(String, PathBuf)>> {
    let value = Json::parse(metadata).map_err(|e| format!("cargo metadata: {e}"))?;
    let packages = value
        .get("packages")
        .and_then(Json::as_array)
        .ok_or("cargo metadata: no `packages` list")?;
    packages
        .iter()
        .map(|package| {
            let name = package.get("name").and_then(Json::as_str);
            let manifest = package.get("manifest_path").and_then(Json::as_str);
            match (name, manifest.map(Path::new).and_then(Path::parent)) {
                (Some(name), Some(directory)) => Ok((name.to_string(), normalize(directory))),
                _ => Err("cargo metadata: a package without a name or a manifest path".to_string()),
            }
        })
        .collect()
}

/// Every target's root file, from `cargo metadata --no-deps`, and whether the target is a test:
/// an integration test or a bench, whose whole tree is test code. A library, a binary, a build
/// script and an example are code.
pub(crate) fn targets(metadata: &str) -> Result<Vec<(PathBuf, bool)>> {
    let value = Json::parse(metadata).map_err(|e| format!("cargo metadata: {e}"))?;
    let mut roots = Vec::new();
    for package in value
        .get("packages")
        .and_then(Json::as_array)
        .ok_or("cargo metadata: no `packages` list")?
    {
        for target in package
            .get("targets")
            .and_then(Json::as_array)
            .ok_or("cargo metadata: a package without a `targets` list")?
        {
            let root = target
                .get("src_path")
                .and_then(Json::as_str)
                .ok_or("cargo metadata: a target without a `src_path`")?;
            let kinds = target
                .get("kind")
                .and_then(Json::as_array)
                .ok_or("cargo metadata: a target without a `kind` list")?;
            let test = kinds
                .iter()
                .any(|k| matches!(k.as_str(), Some("test" | "bench")));
            roots.push((normalize(Path::new(root)), test));
        }
    }
    Ok(roots)
}

/// What is wrong with `places` against the workspace's `members` and `check`'s `steps`.
pub(crate) fn problems(
    places: &[(&str, Place)],
    members: &[String],
    steps: &[Step],
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut placed: BTreeMap<&str, Place> = BTreeMap::new();
    for &(package, place) in places {
        if placed.insert(package, place).is_some() {
            problems.push(format!("`{package}` is placed twice"));
        }
        if let Place::NotCovered(reason) = place
            && reason.trim().is_empty()
        {
            problems.push(format!(
                "`{package}` is not covered, and no reason is given"
            ));
        }
    }
    let members: BTreeSet<&str> = members.iter().map(String::as_str).collect();
    for member in &members {
        if !placed.contains_key(member) {
            problems.push(format!(
                "the workspace member `{member}` is not placed: name it in coverage.rs's places, covered or not with its reason"
            ));
        }
    }
    for package in placed.keys() {
        if !members.contains(package) {
            problems.push(format!(
                "`{package}` is placed but is not a workspace member"
            ));
        }
    }
    let mut tested: BTreeMap<&str, Tests> = BTreeMap::new();
    for step in steps {
        let Some(tests) = step.tests else { continue };
        if let Some(earlier) = tested.insert(step.package.as_str(), tests)
            && earlier != tests
        {
            problems.push(format!(
                "check tests `{}` both with `{}` and with `{}`",
                step.package,
                earlier.argument(),
                tests.argument()
            ));
        }
    }
    for (package, tests) in &tested {
        match placed.get(package) {
            Some(Place::Covered(covered)) if covered == tests => {}
            Some(Place::Covered(covered)) => problems.push(format!(
                "check tests `{package}` with `{}`, and coverage with `{}`",
                tests.argument(),
                covered.argument()
            )),
            Some(Place::NotCovered(_)) => problems.push(format!(
                "check tests `{package}` on the host, and coverage says it is not covered"
            )),
            None => {}
        }
    }
    for (package, place) in &placed {
        if matches!(place, Place::Covered(_)) && !tested.contains_key(package) {
            problems.push(format!(
                "coverage covers `{package}`, which check does not test"
            ));
        }
    }
    problems
}

/// `cargo metadata --no-deps`'s text.
fn metadata() -> Result<String> {
    let output = cargo()
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(format!("cargo metadata failed ({})", output.status));
    }
    String::from_utf8(output.stdout).map_err(|_| "cargo metadata: output that is not UTF-8".into())
}

/// A file of xtask's own source, as text.
fn xtask_source(name: &str) -> Result<String> {
    let path = repo_root().join("developer-tools/xtask/src").join(name);
    std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// `cargo xtask coverage-gate`, part of `check`. It builds and runs nothing.
pub(crate) fn gate() -> Result {
    let main = xtask_source("main.rs")?;
    let ring = xtask_source("ring3.rs")?;
    let consts = host_tools::string_consts(&[&main, &ring]);
    let steps = check_steps(&main, &consts, &check_lists())?;
    let members: Vec<String> = members(&metadata()?)?
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let places = places();
    let problems = problems(&places, &members, &steps);
    if !problems.is_empty() {
        return Err(format!(
            "coverage gate (TASKS item 161): {}",
            problems.join("\n  ")
        ));
    }
    let covered = places
        .iter()
        .filter(|(_, place)| matches!(place, Place::Covered(_)))
        .count();
    println!(
        "xtask: coverage gate (TASKS item 161): {} workspace members placed, {covered} covered as check tests them and {} not, each with its reason",
        members.len(),
        members.len() - covered
    );
    Ok(())
}

// ------------------------------------------------------------------ running the tests

/// Where the instrumented builds go, beside the normal ones.
fn build_dir() -> PathBuf {
    target_dir().join("coverage")
}

/// Where the report goes.
fn report_dir() -> PathBuf {
    target_dir().join("xtask").join("coverage")
}

/// The flag, as `--config` takes it for the host's triple.
pub(crate) fn rustflags_config(host: &str) -> String {
    format!("target.{host}.rustflags=[\"-C\", \"instrument-coverage\"]")
}

/// The `cargo test` that builds `package`'s tests under coverage and lists their programs
/// (`profiles` is `None`), or runs them, each process writing its profile into `profiles`.
pub(crate) fn test_command(
    package: &str,
    tests: Tests,
    host: &str,
    build: &Path,
    profiles: Option<&Path>,
) -> Command {
    let mut command = cargo();
    command
        .args([
            "test",
            "--package",
            package,
            tests.argument(),
            "--target",
            host,
        ])
        .arg("--target-dir")
        .arg(build)
        .arg("--config")
        .arg(rustflags_config(host));
    match profiles {
        None => {
            command.args(["--no-run", "--message-format=json-render-diagnostics"]);
        }
        Some(directory) => {
            command
                .arg("--no-fail-fast")
                .env("LLVM_PROFILE_FILE", directory.join("%p-%m.profraw"));
        }
    }
    command
}

/// The programs one `cargo test --no-run --message-format=json-render-diagnostics` built, from its
/// standard output (the compiler's own messages go to standard error, rendered):
/// every artifact with an executable, build scripts apart. They are the package's test programs
/// and the binaries its integration tests run, which write profiles too.
pub(crate) fn executables(stdout: &str) -> Result<Vec<PathBuf>> {
    let mut programs = Vec::new();
    for line in stdout.lines().filter(|line| !line.trim().is_empty()) {
        let message = Json::parse(line).map_err(|e| format!("cargo's message: {e}"))?;
        if message.get("reason").and_then(Json::as_str) != Some("compiler-artifact") {
            continue;
        }
        let build_script = message
            .get("target")
            .and_then(|t| t.get("kind"))
            .and_then(Json::as_array)
            .is_some_and(|kinds| kinds.iter().any(|k| k.as_str() == Some("custom-build")));
        if build_script {
            continue;
        }
        if let Some(program) = message.get("executable").and_then(Json::as_str) {
            programs.push(PathBuf::from(program));
        }
    }
    programs.sort();
    programs.dedup();
    Ok(programs)
}

/// The programs one figure reads: `package`'s own, or every package's (`None`).
pub(crate) fn programs_of(
    programs: &BTreeMap<&str, Vec<PathBuf>>,
    package: Option<&str>,
) -> Vec<PathBuf> {
    match package {
        Some(package) => programs.get(package).cloned().unwrap_or_default(),
        None => programs.values().flatten().cloned().collect(),
    }
}

/// The directory of the profiles one figure reads: `package`'s own, which its test run writes
/// into, or every package's (`None`).
pub(crate) fn profiles_of(profiles: &Path, package: Option<&str>) -> PathBuf {
    match package {
        Some(package) => profiles.join(package),
        None => profiles.to_path_buf(),
    }
}

/// Builds `package`'s tests under coverage, and gives the programs built.
fn build_tests(package: &str, tests: Tests, host: &str, build: &Path) -> Result<Vec<PathBuf>> {
    println!(
        "xtask: coverage: building {package}'s tests ({})",
        tests.argument()
    );
    let output = test_command(package, tests, host, build, None)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cannot run cargo test for {package}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "the build of {package}'s tests failed ({})",
            output.status
        ));
    }
    let stdout = String::from_utf8(output.stdout)
        .map_err(|_| format!("cargo test for {package}: output that is not UTF-8"))?;
    executables(&stdout)
}

/// Every profile in `directory` and the directories in it, sorted.
fn profiles_in(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("cannot read {}: {e}", dir.display())),
        };
        for entry in entries {
            let path = entry
                .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
                .path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == "profraw") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// `llvm-profdata merge -sparse` of `profiles` into `output`, the list passed in a file.
fn merge(profdata: &Path, profiles: &[PathBuf], output: &Path) -> Result {
    let list = output.with_extension("list");
    let text: String = profiles
        .iter()
        .map(|p| format!("{}\n", p.display()))
        .collect();
    std::fs::write(&list, text).map_err(|e| format!("cannot write {}: {e}", list.display()))?;
    let status = Command::new(profdata)
        .args(["merge", "-sparse", "-f"])
        .arg(&list)
        .arg("-o")
        .arg(output)
        .status()
        .map_err(|e| format!("cannot run llvm-profdata: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "llvm-profdata merge into {} failed ({status})",
            output.display()
        ))
    }
}

/// `llvm-cov export -format=lcov` of `programs` against `profile`, as text, and how many warnings
/// it wrote (a function whose data does not match its program, say, which is then in no figure).
/// Its standard error is passed on to the command's own, whole.
fn export(llvm_cov: &Path, profile: &Path, programs: &[PathBuf]) -> Result<(String, usize)> {
    let (first, rest) = programs
        .split_first()
        .ok_or("llvm-cov export: no program to read")?;
    let mut command = Command::new(llvm_cov);
    command
        .args(["export", "-format=lcov", "-instr-profile"])
        .arg(profile)
        .arg(first);
    for program in rest {
        command.arg("-object").arg(program);
    }
    let output = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("cannot run llvm-cov: {e}"))?;
    let errors = String::from_utf8_lossy(&output.stderr);
    eprint!("{errors}");
    if !output.status.success() {
        return Err(format!("llvm-cov export failed ({})", output.status));
    }
    let warnings = errors.lines().filter(|l| l.contains("warning")).count();
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "llvm-cov export: output that is not UTF-8".to_string())?;
    Ok((text, warnings))
}

// ------------------------------------------------------------------ lcov

/// One file's records in an lcov text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) file: PathBuf,
    /// Each instrumented line, and how many times it ran.
    pub(crate) lines: BTreeMap<usize, u64>,
    /// Each function by name: its start line, and how many times it ran.
    pub(crate) functions: BTreeMap<String, (usize, u64)>,
    /// The record as read, `end_of_record` included, for the lcov files the report keeps.
    pub(crate) text: String,
}

/// A number in an lcov line.
fn number<T: std::str::FromStr>(text: &str, line: &str) -> Result<T> {
    text.trim()
        .parse()
        .map_err(|_| format!("lcov: `{line}` holds `{text}`, which is not a count"))
}

/// The records of an lcov text, as `llvm-cov export -format=lcov` writes it: `SF`, `FN`,
/// `FNDA`, `FNF`, `FNH`, `DA`, `LF`, `LH`, the branch lines and `end_of_record`. Anything else, a
/// line outside a record, a count that is not a number, or a function that ran without being
/// named, is refused: a figure read from a text it does not understand would say nothing.
pub(crate) fn read_lcov(text: &str) -> Result<Vec<Record>> {
    let mut records = Vec::new();
    let mut current: Option<Record> = None;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(file) = line.strip_prefix("SF:") {
            if current.is_some() {
                return Err(format!("lcov: `{line}` before the last record ended"));
            }
            current = Some(Record {
                file: PathBuf::from(file),
                text: format!("{line}\n"),
                ..Record::default()
            });
            continue;
        }
        if line.starts_with("TN:") && current.is_none() {
            continue;
        }
        let record = current
            .as_mut()
            .ok_or_else(|| format!("lcov: `{line}` outside a record"))?;
        record.text.push_str(line);
        record.text.push('\n');
        if line == "end_of_record" {
            if let Some(done) = current.take() {
                records.push(done);
            }
        } else if let Some(rest) = line.strip_prefix("DA:") {
            let mut parts = rest.split(',');
            let at: usize = number(parts.next().unwrap_or_default(), line)?;
            let count: u64 = number(parts.next().unwrap_or_default(), line)?;
            let seen = record.lines.entry(at).or_insert(0);
            *seen = (*seen).max(count);
        } else if let Some(rest) = line.strip_prefix("FNDA:") {
            let (count, name) = rest
                .split_once(',')
                .ok_or_else(|| format!("lcov: `{line}` names no function"))?;
            let count: u64 = number(count, line)?;
            let entry = record
                .functions
                .get_mut(name)
                .ok_or_else(|| format!("lcov: `{line}` counts a function no FN line named"))?;
            entry.1 = entry.1.max(count);
        } else if let Some(rest) = line.strip_prefix("FN:") {
            let (at, name) = rest
                .split_once(',')
                .ok_or_else(|| format!("lcov: `{line}` names no function"))?;
            let at: usize = number(at, line)?;
            record.functions.entry(name.to_string()).or_insert((at, 0));
        } else if ["FNF:", "FNH:", "LF:", "LH:", "BRDA:", "BRF:", "BRH:", "TN:"]
            .iter()
            .any(|prefix| line.starts_with(prefix))
        {
            // Totals the figures recompute, and branches, which stable Rust never emits.
        } else {
            return Err(format!("lcov: a line this does not read: `{line}`"));
        }
    }
    if current.is_some() {
        return Err("lcov: the last record has no end_of_record".into());
    }
    Ok(records)
}

// ------------------------------------------------------------------ test code

/// Which of a file's lines are test code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TestCode {
    /// The whole file: only tests reach it ([`reach`]), or no `mod` reaches it and its name
    /// marks it a test file ([`is_test_file`]).
    File,
    /// The lines of its `#[cfg(test)]` items, as inclusive ranges.
    Lines(Vec<(usize, usize)>),
}

impl TestCode {
    pub(crate) fn holds(&self, line: usize) -> bool {
        match self {
            TestCode::File => true,
            TestCode::Lines(ranges) => ranges.iter().any(|&(a, b)| a <= line && line <= b),
        }
    }
}

/// Whether a file, by its path from its package's directory, is test code by its name: in a
/// `tests` directory (a package's integration tests, or a test module's own directory) or named
/// `tests.rs`. Only for a file no `mod` declaration reaches.
pub(crate) fn is_test_file(relative: &Path) -> bool {
    let mut components: Vec<&std::ffi::OsStr> =
        relative.components().map(|c| c.as_os_str()).collect();
    let name = components.pop();
    name.is_some_and(|n| n == "tests.rs") || components.iter().any(|c| *c == "tests")
}

/// Whether a `cfg` predicate, the tokens between `cfg(` and its `)`, holds only in a test build:
/// `test`; `all(…)` with such a predicate among its arguments; or `any(…)` whose every argument is
/// one. `not(…)` never is, and neither is anything else (the review of TASKS item 161, finding 1:
/// `intuence-sync`'s test modules are under `cfg(all(test, not(loom)))`).
pub(crate) fn requires_test(predicate: &[Token<'_>]) -> bool {
    match predicate {
        [single] => single.is_ident("test"),
        [head, open, inner @ .., close] if open.is_punct('(') && close.is_punct(')') => {
            let arguments = list_elements(inner);
            if head.is_ident("all") {
                arguments.iter().any(|a| requires_test(a))
            } else if head.is_ident("any") {
                !arguments.is_empty() && arguments.iter().all(|a| requires_test(a))
            } else {
                false
            }
        }
        _ => false,
    }
}

/// The words that open an item or a statement, after its attributes and visibility: such an item
/// ends at its `;` or with its block, never at a comma (`fn f() -> Result<(), E> { … }`, whose
/// comma is inside `<…>`, which is no bracket to the lexer).
const ITEM_WORDS: &[&str] = &[
    "fn",
    "mod",
    "impl",
    "struct",
    "enum",
    "union",
    "trait",
    "const",
    "static",
    "use",
    "type",
    "extern",
    "unsafe",
    "async",
    "macro_rules",
    "let",
];

/// The index of the last token of the item that starts at `from`, just after an attribute on it:
/// its `;`, the close of its block, or for a field, a variant or a match arm, its `,`, or the token
/// before the bracket that closes the list it ends.
fn item_end(tokens: &[Token<'_>], from: usize) -> Option<usize> {
    // Past any other attributes and the visibility, to the word that says what the item is.
    let mut k = from;
    while tokens.get(k).is_some_and(|t| t.is_punct('#'))
        && tokens.get(k + 1).is_some_and(|t| t.is_punct('['))
    {
        k = lex::closing(tokens, k + 1)? + 1;
    }
    if tokens.get(k).is_some_and(|t| t.is_ident("pub")) {
        k += 1;
        if tokens.get(k).is_some_and(|t| t.is_punct('(')) {
            k = lex::closing(tokens, k)? + 1;
        }
    }
    let is_item = tokens
        .get(k)
        .is_some_and(|t| t.kind == Kind::Ident && ITEM_WORDS.contains(&t.text));
    let mut depth = 0;
    for (j, token) in tokens.iter().enumerate().skip(from) {
        if depth == 0 && (token.is_punct(';') || (!is_item && token.is_punct(','))) {
            return Some(j);
        }
        if depth == 0 && token.is_punct('{') {
            return lex::closing(tokens, j);
        }
        depth += lex::bracket(token).unwrap_or(0);
        if depth < 0 {
            return Some(j.saturating_sub(1));
        }
    }
    None
}

/// The token ranges of `tokens`' test-only code: each item under an outer `#[cfg(P)]` whose
/// predicate [`requires_test`], from the attribute through the item's end; and the whole file for
/// an inner `#![cfg(P)]` at its top level.
pub(crate) fn test_spans(tokens: &[Token<'_>]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut depth = 0;
    for i in 0..tokens.len() {
        let here = depth;
        depth += lex::bracket(&tokens[i]).unwrap_or(0);
        if !tokens[i].is_punct('#') {
            continue;
        }
        let inner = tokens.get(i + 1).is_some_and(|t| t.is_punct('!'));
        let at = if inner { i + 2 } else { i + 1 };
        let is_cfg = tokens.get(at).is_some_and(|t| t.is_punct('['))
            && tokens.get(at + 1).is_some_and(|t| t.is_ident("cfg"))
            && tokens.get(at + 2).is_some_and(|t| t.is_punct('('));
        if !is_cfg {
            continue;
        }
        let Some(close) = lex::closing(tokens, at + 2) else {
            continue;
        };
        if !tokens.get(close + 1).is_some_and(|t| t.is_punct(']'))
            || !requires_test(&tokens[at + 3..close])
        {
            continue;
        }
        if inner {
            if here == 0 && !tokens.is_empty() {
                spans.push((0, tokens.len() - 1));
            }
        } else if let Some(end) = item_end(tokens, close + 2) {
            spans.push((i, end));
        }
    }
    spans
}

/// A file's test code: by how the targets reach it ([`reach`]); for a file no `mod` reaches, by
/// whether its name marks it a test file ([`is_test_file`]); and otherwise by its test-only items,
/// read from `source` (a file with no source left, one generated and gone, has none).
pub(crate) fn test_code_of(
    reached: Option<Reach>,
    test_by_name: bool,
    source: Option<&str>,
) -> TestCode {
    match reached {
        Some(Reach::Test) => TestCode::File,
        None if test_by_name => TestCode::File,
        Some(Reach::Code) | None => TestCode::Lines(source.map(test_lines).unwrap_or_default()),
    }
}

/// The lines of `source`'s test-only items ([`test_spans`]), as inclusive ranges.
pub(crate) fn test_lines(source: &str) -> Vec<(usize, usize)> {
    let tokens = lex::tokens(source);
    test_spans(&tokens)
        .into_iter()
        .filter_map(|(first, last)| {
            let (a, b) = (tokens.get(first)?, tokens.get(last)?);
            Some((lex::line_of(source, a.start), lex::line_of(source, b.start)))
        })
        .collect()
}

/// `path` with `.` and `..` resolved by its text alone, so that a module a `#[path]` attribute
/// reaches through `..` has one name, the one its package's directory starts.
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// How a source file is reached from the workspace's targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// Through some path of `mod` declarations outside every `#[cfg(test)]` item, from a target
    /// that is not a test: it is code, whatever other paths reach it.
    Code,
    /// Only through `#[cfg(test)]` items, or from an integration test's or a bench's root.
    Test,
}

/// A `mod name;` declaration: its name, its `#[path]` if it has one, the inline modules it is
/// inside, and its token's index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Declaration {
    pub(crate) name: String,
    pub(crate) path: Option<String>,
    pub(crate) inside: Vec<String>,
    pub(crate) at: usize,
}

/// The value of a `#[path = "…"]` attribute among the attributes just before token `item`
/// (after any visibility), or `None`.
fn path_attribute(tokens: &[Token<'_>], item: usize) -> Option<String> {
    let mut k = item;
    // Visibility: `pub`, or `pub(…)`.
    if k > 0 && tokens[k - 1].is_punct(')') {
        let mut depth = 0;
        let mut open = None;
        for j in (0..k).rev() {
            depth += lex::bracket(&tokens[j]).unwrap_or(0);
            if depth == 0 {
                open = Some(j);
                break;
            }
        }
        if let Some(open) = open
            && open > 0
            && tokens[open - 1].is_ident("pub")
        {
            k = open - 1;
        }
    } else if k > 0 && tokens[k - 1].is_ident("pub") {
        k -= 1;
    }
    let mut found = None;
    // Each outer attribute, `#[…]`, from the last back.
    while k > 0 && tokens[k - 1].is_punct(']') {
        let mut depth = 0;
        let mut open = None;
        for j in (0..k).rev() {
            depth += lex::bracket(&tokens[j]).unwrap_or(0);
            if depth == 0 {
                open = Some(j);
                break;
            }
        }
        let Some(open) = open.filter(|&o| o > 0 && tokens[o - 1].is_punct('#')) else {
            break;
        };
        let body = &tokens[open + 1..k - 1];
        if let [p, e, value] = body
            && p.is_ident("path")
            && e.is_punct('=')
            && let Some(text) = literal(value)
        {
            found = Some(text);
        }
        k = open - 1;
    }
    found
}

/// Every `mod name;` in `tokens`, with the inline modules (`mod a { … }`) around it.
pub(crate) fn declarations(tokens: &[Token<'_>]) -> Vec<Declaration> {
    let mut out = Vec::new();
    let mut inline: Vec<(String, usize)> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        while inline.last().is_some_and(|&(_, close)| close < i) {
            inline.pop();
        }
        if !token.is_ident("mod") {
            continue;
        }
        let (Some(name), Some(next)) = (tokens.get(i + 1), tokens.get(i + 2)) else {
            continue;
        };
        if name.kind != Kind::Ident {
            continue;
        }
        if next.is_punct(';') {
            out.push(Declaration {
                name: name.text.to_string(),
                path: path_attribute(tokens, i),
                inside: inline.iter().map(|(n, _)| n.clone()).collect(),
                at: i,
            });
        } else if next.is_punct('{')
            && let Some(close) = lex::closing(tokens, i + 2)
        {
            inline.push((name.text.to_string(), close));
        }
    }
    out
}

/// The file a declaration in `file` names. `mod_rs` is whether `file` is a crate's root, a
/// `mod.rs` or a file a `#[path]` attribute reached, whose modules are beside it rather than in a
/// directory named after it. `exists` tells which of `name.rs` and `name/mod.rs` there is.
pub(crate) fn declared_file(
    file: &Path,
    mod_rs: bool,
    declaration: &Declaration,
    exists: &dyn Fn(&Path) -> bool,
) -> PathBuf {
    let parent = file.parent().unwrap_or(Path::new(""));
    let mut directory = if mod_rs {
        parent.to_path_buf()
    } else {
        parent.join(file.file_stem().unwrap_or_default())
    };
    for module in &declaration.inside {
        directory.push(module);
    }
    if let Some(path) = &declaration.path {
        // Outside inline modules a path is from the file's own directory.
        let base = if declaration.inside.is_empty() {
            parent.to_path_buf()
        } else {
            directory
        };
        return normalize(&base.join(path));
    }
    let flat = directory.join(format!("{}.rs", declaration.name));
    if exists(&flat) {
        normalize(&flat)
    } else {
        normalize(&directory.join(&declaration.name).join("mod.rs"))
    }
}

/// Every file the targets' roots reach through `mod` declarations, and how. `roots` are each
/// target's root file and whether the target is a test (an integration test or a bench); `read`
/// gives a file's text, or `None` if it has none. Code wins: a file one path reaches as code is
/// code, however many reach it only from tests.
pub(crate) fn reach(
    roots: &[(PathBuf, bool)],
    read: &dyn Fn(&Path) -> Option<String>,
) -> BTreeMap<PathBuf, Reach> {
    let mut reached: BTreeMap<PathBuf, Reach> = BTreeMap::new();
    let mut pending: Vec<(PathBuf, bool, bool)> = roots
        .iter()
        .map(|(file, test)| (normalize(file), *test, true))
        .collect();
    while let Some((file, test, mod_rs)) = pending.pop() {
        let reach = if test { Reach::Test } else { Reach::Code };
        match reached.get(&file) {
            Some(Reach::Code) => continue,
            Some(Reach::Test) if test => continue,
            _ => {}
        }
        let Some(source) = read(&file) else { continue };
        reached.insert(file.clone(), reach);
        let tokens = lex::tokens(&source);
        let spans = test_spans(&tokens);
        for declaration in declarations(&tokens) {
            let under_test = test
                || spans
                    .iter()
                    .any(|&(a, b)| a <= declaration.at && declaration.at <= b);
            let exists = |p: &Path| read(p).is_some();
            let child = declared_file(&file, mod_rs, &declaration, &exists);
            let child_mod_rs =
                declaration.path.is_some() || child.file_name().is_some_and(|n| n == "mod.rs");
            pending.push((child, under_test, child_mod_rs));
        }
    }
    reached
}

// ------------------------------------------------------------------ the figures

/// Covered out of counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Count {
    pub(crate) covered: usize,
    pub(crate) counted: usize,
}

impl Count {
    fn add(&mut self, other: Count) {
        self.covered += other.covered;
        self.counted += other.counted;
    }

    /// `82.3% (1234 of 1500)`, or `no code`. The percentage is rounded to a tenth, except that
    /// it reads 100.0% only when every one is covered and 0.0% only when none is.
    fn cell(self) -> String {
        if self.counted == 0 {
            return "no code".into();
        }
        let rounded = (self.covered * 1000 + self.counted / 2) / self.counted;
        let tenths = if self.covered < self.counted {
            rounded.min(999)
        } else {
            rounded
        };
        let tenths = if self.covered > 0 {
            tenths.max(1)
        } else {
            tenths
        };
        format!(
            "{}.{}% ({} of {})",
            tenths / 10,
            tenths % 10,
            self.covered,
            self.counted
        )
    }
}

/// One crate's figure, from one set of records.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Figure {
    pub(crate) lines: Count,
    pub(crate) functions: Count,
    /// Instrumented lines left out as test code.
    pub(crate) left_out: usize,
}

impl Figure {
    fn add(&mut self, other: Figure) {
        self.lines.add(other.lines);
        self.functions.add(other.functions);
        self.left_out += other.left_out;
    }
}

/// The figure of `records`, all of one crate's files, each file's test code given by `test`. A
/// file in several records counts once: a line covered if it ran in any, and a function, one
/// start line, covered if any instantiation of it ran.
pub(crate) fn figure(records: &[&Record], test: &mut dyn FnMut(&Path) -> TestCode) -> Figure {
    let mut lines: BTreeMap<(&Path, usize), u64> = BTreeMap::new();
    let mut functions: BTreeMap<(&Path, usize), bool> = BTreeMap::new();
    for record in records {
        for (&line, &count) in &record.lines {
            let seen = lines.entry((record.file.as_path(), line)).or_insert(0);
            *seen = (*seen).max(count);
        }
        for &(line, count) in record.functions.values() {
            let ran = functions
                .entry((record.file.as_path(), line))
                .or_insert(false);
            *ran |= count > 0;
        }
    }
    let mut codes: BTreeMap<&Path, TestCode> = BTreeMap::new();
    let mut out = Figure::default();
    for (&(file, line), &count) in &lines {
        let code = codes.entry(file).or_insert_with(|| test(file));
        if code.holds(line) {
            out.left_out += 1;
            continue;
        }
        out.lines.counted += 1;
        if count > 0 {
            out.lines.covered += 1;
        }
    }
    for (&(file, line), &ran) in &functions {
        let code = codes.entry(file).or_insert_with(|| test(file));
        if code.holds(line) {
            continue;
        }
        out.functions.counted += 1;
        if ran {
            out.functions.covered += 1;
        }
    }
    out
}

/// The package a file belongs to, and that package's directory: the deepest package directory
/// that holds the file. One package's directory can be inside another's, as the framework's is
/// inside the kernel's.
pub(crate) fn owner<'a>(
    file: &Path,
    directories: &'a [(String, PathBuf)],
) -> Option<(&'a str, &'a Path)> {
    directories
        .iter()
        .filter(|(_, directory)| file.starts_with(directory))
        .max_by_key(|(_, directory)| directory.components().count())
        .map(|(name, directory)| (name.as_str(), directory.as_path()))
}

// ------------------------------------------------------------------ the report

/// One crate's row: its figures by its own tests and by all, `None` where nothing was measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) package: String,
    pub(crate) own: Option<Figure>,
    pub(crate) all: Option<Figure>,
}

/// The report, as Markdown. Its first line says whether every build, test and tool step
/// passed. It names packages and counts, and never a function or a line. `at` says what was
/// measured: the commit, from [`commit`].
pub(crate) fn report(
    rows: &[Row],
    failures: &[String],
    notes: &[String],
    at: &str,
    host: &str,
) -> String {
    let mut out = String::new();
    if failures.is_empty() {
        out.push_str("**Every build, test and tool step passed.**");
    } else {
        let _ = write!(
            out,
            "**A build, a test or a tool step failed: {}.** The figures count only what ran.",
            failures.join(", ")
        );
    }
    let _ = write!(
        out,
        "\n\nWhat the host tests cover, crate by crate, at {at} on `{host}` (`cargo xtask coverage`, TASKS item 161). \
         Lines and functions, from stable `-C instrument-coverage`, by each crate's own tests and by all the host tests, \
         with test code left out (the last column counts its instrumented lines in each crate's own test build). \
         Branches are not measured: stable Rust 1.100.0 has no branch counters. \
         Only code compiled for this host counts. No figure fails anything.\n\n"
    );
    out.push_str(
        "| Crate | Lines, own tests | Functions, own tests | Lines, all host tests | Functions, all host tests | Test lines left out |\n",
    );
    out.push_str("|---|---|---|---|---|---|\n");
    let mut own_total = Figure::default();
    let mut all_total = Figure::default();
    let mut left_total = 0;
    let cells = |figure: Option<Figure>| match figure {
        Some(f) => (f.lines.cell(), f.functions.cell()),
        None => ("—".to_string(), "—".to_string()),
    };
    for row in rows {
        if let Some(f) = row.own {
            own_total.add(f);
        }
        if let Some(f) = row.all {
            all_total.add(f);
        }
        let (own_lines, own_functions) = cells(row.own);
        let (all_lines, all_functions) = cells(row.all);
        let left_out = row.own.or(row.all).map(|f| f.left_out);
        left_total += left_out.unwrap_or(0);
        let left_out = left_out.map_or_else(|| "—".to_string(), |n| n.to_string());
        let _ = writeln!(
            out,
            "| `{}` | {own_lines} | {own_functions} | {all_lines} | {all_functions} | {left_out} |",
            row.package
        );
    }
    let _ = writeln!(
        out,
        "| **All {} crates** | {} | {} | {} | {} | {} |",
        rows.len(),
        own_total.lines.cell(),
        own_total.functions.cell(),
        all_total.lines.cell(),
        all_total.functions.cell(),
        left_total
    );
    out.push_str("\n— : not measured (no test program, or a step failed).\n");
    for note in notes {
        let _ = writeln!(out, "\n{note}");
    }
    out
}

// ------------------------------------------------------------------ the command

/// Removes a directory this command owns and makes it again, empty.
fn fresh(directory: &Path) -> Result {
    match std::fs::remove_dir_all(directory) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot remove {}: {e}", directory.display())),
    }
    std::fs::create_dir_all(directory)
        .map_err(|e| format!("cannot create {}: {e}", directory.display()))
}

/// Writes `text` to `path`, making its directory.
fn write(path: &Path, text: &str) -> Result {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// What the run measured, for the report: the commit, and whether tracked files had changes not
/// committed; or `an unknown commit`, outside a Git checkout.
fn commit() -> String {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(repo_root())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
    };
    let Some(head) = git(&["rev-parse", "HEAD"]) else {
        return "an unknown commit".to_string();
    };
    let changed = git(&["status", "--porcelain", "--untracked-files=no"])
        .is_some_and(|status| !status.trim().is_empty());
    if changed {
        format!("`{}`, with changes not committed", head.trim())
    } else {
        format!("`{}`", head.trim())
    }
}

/// The records of `package`'s files among `records`.
fn of_package<'r>(
    records: &'r [Record],
    package: &str,
    directories: &[(String, PathBuf)],
) -> Vec<&'r Record> {
    records
        .iter()
        .filter(|r| owner(&r.file, directories).map(|(name, _)| name) == Some(package))
        .collect()
}

/// Records whose files are absolute and normalized: a path from `llvm-cov` made absolute against
/// the repository's root if it is not, and with its `..` resolved, so that each file has one name
/// and belongs to the package whose directory holds it.
fn normalized(mut records: Vec<Record>) -> Vec<Record> {
    let root = repo_root();
    for record in &mut records {
        let absolute = if record.file.is_absolute() {
            record.file.clone()
        } else {
            root.join(&record.file)
        };
        record.file = normalize(&absolute);
        // The kept lcov text names the file as the figures do.
        let rest = record.text.split_once('\n').map_or("", |(_, rest)| rest);
        record.text = format!("SF:{}\n{rest}", record.file.display());
    }
    records
}

/// `cargo xtask coverage`: [`measure`]. Each failure is then a `::warning::` under GitHub Actions,
/// and the command's error. The last run's table is removed first, so that a run that stops
/// before its own cannot leave that one to be read as its; such a run writes a table that says it
/// stopped (the review of TASKS item 161, finding 8).
pub(crate) fn run() -> Result {
    let summary = report_dir().join("summary.md");
    match std::fs::remove_file(&summary) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot remove {}: {e}", summary.display())),
    }
    let (failures, stopped) = match measure() {
        Ok(failures) => (failures, None),
        Err(e) => {
            let first = e.lines().next().unwrap_or("").to_string();
            if !summary.is_file() {
                let _ = write(
                    &summary,
                    &format!("**Coverage stopped before its figures:** {first}\n"),
                );
            }
            (
                vec![format!("the run itself, which stopped: {first}")],
                Some(e),
            )
        }
    };
    if failures.is_empty() {
        return Ok(());
    }
    if std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true") {
        for failure in &failures {
            println!("::warning title=coverage::a build, a test or a tool step failed: {failure}");
        }
    }
    Err(stopped.unwrap_or_else(|| {
        format!(
            "coverage: a build, a test or a tool step failed: {}; the report counts only what ran",
            failures.join(", ")
        )
    }))
}

/// Builds and runs the tests, counts, and writes the report and the lcov files; gives what failed.
/// An error is a run that stopped before its figures: the toolchain, the build directory or the
/// workspace's description could not be had, or the table could not be written.
fn measure() -> Result<Vec<String>> {
    let toolchain = toolchain::toolchain()?;
    let host = toolchain.host.as_str();
    let profdata = llvm_tool("llvm-profdata")?;
    let llvm_cov = llvm_tool("llvm-cov")?;
    let build = build_dir();
    let profiles = build.join("profiles");
    let reports = report_dir();
    fresh(&profiles)?;
    fresh(&reports)?;
    let workspace = metadata()?;
    let directories = members(&workspace)?;
    let reached = reach(&targets(&workspace)?, &|file: &Path| {
        std::fs::read_to_string(file).ok()
    });
    let covered: Vec<(&str, Tests)> = places()
        .into_iter()
        .filter_map(|(package, place)| match place {
            Place::Covered(tests) => Some((package, tests)),
            Place::NotCovered(_) => None,
        })
        .collect();

    let mut failures = Vec::new();
    let mut notes = Vec::new();
    let mut programs: BTreeMap<&str, Vec<PathBuf>> = BTreeMap::new();
    for &(package, tests) in &covered {
        let built = match build_tests(package, tests, host, &build) {
            Ok(built) => built,
            Err(e) => {
                eprintln!("xtask: coverage: {e}");
                failures.push(format!("`{package}` (its build)"));
                continue;
            }
        };
        programs.insert(package, built);
        let directory = profiles_of(&profiles, Some(package));
        let ran = std::fs::create_dir_all(&directory)
            .map_err(|e| format!("cannot create {}: {e}", directory.display()))
            .and_then(|()| {
                run_step(&mut test_command(
                    package,
                    tests,
                    host,
                    &build,
                    Some(&directory),
                ))
            });
        if let Err(e) = ran {
            eprintln!("xtask: coverage: {e}");
            failures.push(format!("`{package}` (its tests)"));
        }
    }

    // What one export gives: its records, normalized, with a note when `llvm-cov` warned.
    let mut figures_of = |what: &str, data: &Path, programs: &[PathBuf], found: &[PathBuf]| {
        merge(&profdata, found, data)
            .and_then(|()| export(&llvm_cov, data, programs))
            .and_then(|(text, warnings)| {
                if warnings > 0 {
                    notes.push(format!(
                        "`llvm-cov` wrote {warnings} warning(s) while reading {what}: what they name is in no figure, and the command's log has them."
                    ));
                }
                read_lcov(&text).map(normalized)
            })
    };

    // Each package's own figure, from its own profiles and programs; then every one's.
    let mut own_records: BTreeMap<&str, Vec<Record>> = BTreeMap::new();
    for &(package, _) in &covered {
        let own = programs_of(&programs, Some(package));
        if own.is_empty() {
            continue;
        }
        let found = match profiles_in(&profiles_of(&profiles, Some(package))) {
            Ok(found) if !found.is_empty() => found,
            Ok(_) => {
                // Programs were built and no test wrote a profile: its figure would be missing
                // with nothing to say why (the review, finding 4).
                failures.push(format!("`{package}` (its tests wrote no profile)"));
                continue;
            }
            Err(e) => {
                eprintln!("xtask: coverage: {e}");
                failures.push(format!("`{package}` (its profiles)"));
                continue;
            }
        };
        let data = build.join(format!("{package}.profdata"));
        match figures_of(&format!("`{package}`'s own figures"), &data, &own, &found) {
            Ok(records) => {
                own_records.insert(package, records);
            }
            Err(e) => {
                eprintln!("xtask: coverage: {package}: {e}");
                failures.push(format!("`{package}` (its figures)"));
            }
        }
    }
    let every = programs_of(&programs, None);
    let all_records = match profiles_in(&profiles_of(&profiles, None)) {
        Ok(found) if !every.is_empty() && !found.is_empty() => {
            let data = build.join("all.profdata");
            match figures_of("the figures by all the host tests", &data, &every, &found) {
                Ok(records) => records,
                Err(e) => {
                    eprintln!("xtask: coverage: all: {e}");
                    failures.push("every crate's figures by all the host tests".into());
                    Vec::new()
                }
            }
        }
        Ok(_) => {
            failures.push("every crate's figures (no program or no profile)".into());
            Vec::new()
        }
        Err(e) => {
            eprintln!("xtask: coverage: {e}");
            failures.push("every crate's figures (the profiles)".into());
            Vec::new()
        }
    };

    // Each file's test code, decided once ([`test_code_of`]).
    let mut unreached = BTreeSet::new();
    let mut codes: BTreeMap<PathBuf, TestCode> = BTreeMap::new();
    let mut code_of = |file: &Path| -> TestCode {
        if let Some(code) = codes.get(file) {
            return code.clone();
        }
        let how = reached.get(file).copied();
        if how.is_none() {
            unreached.insert(file.to_path_buf());
        }
        let relative = owner(file, &directories)
            .and_then(|(_, d)| file.strip_prefix(d).ok())
            .unwrap_or(file);
        let source = std::fs::read_to_string(file).ok();
        let code = test_code_of(how, is_test_file(relative), source.as_deref());
        codes.insert(file.to_path_buf(), code.clone());
        code
    };

    let mut rows = Vec::new();
    let mut lcov_files = Vec::new();
    for &(package, _) in &covered {
        let own = own_records.get(package).map(|records| {
            let mine = of_package(records, package, &directories);
            lcov_files.push((
                format!("lcov/own/{package}.info"),
                mine.iter().map(|r| r.text.as_str()).collect::<String>(),
            ));
            figure(&mine, &mut code_of)
        });
        let all = (!all_records.is_empty()).then(|| {
            let mine = of_package(&all_records, package, &directories);
            lcov_files.push((
                format!("lcov/all/{package}.info"),
                mine.iter().map(|r| r.text.as_str()).collect::<String>(),
            ));
            figure(&mine, &mut code_of)
        });
        rows.push(Row {
            package: package.to_string(),
            own,
            all,
        });
    }
    if !unreached.is_empty() {
        notes.push(format!(
            "{} instrumented files are reached by no target's `mod` declarations (one an `include!` brings in, say): their names and their test-only items alone decide what in them is test code.",
            unreached.len()
        ));
    }
    // The lcov files first, so that a failure to write one is in the table's first line.
    for (name, lcov) in &lcov_files {
        if let Err(e) = write(&reports.join(name), lcov) {
            eprintln!("xtask: coverage: {e}");
            failures.push(format!("the lcov file {name}"));
        }
    }
    let summary = reports.join("summary.md");
    let text = report(&rows, &failures, &notes, &commit(), host);
    write(&summary, &text)?;
    print!("{text}");
    println!(
        "xtask: coverage: the table is {}, and each crate's lcov records are under {}",
        summary.display(),
        reports.join("lcov").display()
    );
    Ok(failures)
}

#[cfg(test)]
mod tests;
