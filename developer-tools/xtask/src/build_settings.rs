//! What the images are compiled with, beyond their source: overflow checks, and the code-generation
//! features each target's flags name (CLAUDE.md §14; decision item 123; SF-31; TASKS item 22). Part of
//! `cargo xtask image-graph-gate`.
//!
//! - **Every release build has overflow checks.** The workspace's `[profile.release]` sets
//!   `overflow-checks = true`, and nothing turns it off: no other line of `Cargo.toml` names the
//!   setting, so no package is exempt (the Founder session's ruling, item 440); `.cargo/config.toml`
//!   has no `[profile]` table and no flag that names it; and xtask refuses to run with
//!   `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS` set (`toolchain::REFUSED`). Cargo applies only the
//!   workspace's profiles, so a member's manifest cannot turn them off. The libraries the no-panic
//!   check covers are written so that their release objects reference no overflow panic.
//! - **The loader stays at the baseline.** `[target.x86_64-unknown-uefi]` names no target feature and
//!   no target processor. The loader is what refuses a processor below `x86-64-v3`, so it must run on
//!   one: boot-alpha's refused boot without BMI2 is the proof that it does.
//! - **The kernel stays without SIMD.** `[target.x86_64-unknown-none]` names no target processor, every
//!   one of which implies SSE, and enables no feature of [`SIMD_FEATURES`]. Forms that turn a feature
//!   off (`-sse`, `-mmx`) and `+soft-float`, which the target itself uses, stay allowed, and so do the
//!   integer instructions `x86-64-v3` adds, which the loader's refusal makes safe (the Founder
//!   session's ruling on Q6, 2026-12-12).
//! - **Nothing else in the file names either:** no other table's flags, `[build]`'s among them.
//!
//! The file is read as text, a line at a time, as `image_inputs::linker_text_in` reads it: a table
//! is the lines after its header, a flag list the quoted strings from `rustflags = [` to the line
//! that closes it, and a comment line is skipped. xtask refuses to run with a variable that would
//! add flags (`toolchain::REFUSED`), and its own `--config` entries are its tests'.

use crate::{KERNEL_TARGET, Result, UEFI_TARGET};

/// The configuration file every image's flags are in.
const CONFIG: &str = ".cargo/config.toml";

/// The workspace's manifest, whose profiles Cargo applies to every package it builds.
const MANIFEST: &str = "Cargo.toml";

/// The setting's two spellings: rustc reads a `-C` option with either.
const OVERFLOW_NAMES: [&str; 2] = ["overflow-checks", "overflow_checks"];

/// `line` without a trailing comment, trimmed. A `#` inside a quoted string is not looked for: no
/// line this gate reads holds one.
fn uncommented(line: &str) -> &str {
    line.split_once('#')
        .map_or(line, |(before, _)| before)
        .trim()
}

/// What is wrong with how `manifest` and `config` set overflow checks for release builds.
fn overflow_problems(manifest: &str, config: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut table = String::new();
    let mut set = 0;
    for line in manifest.lines().map(uncommented) {
        if line.starts_with('[') {
            table = line.to_string();
            continue;
        }
        if !OVERFLOW_NAMES.iter().any(|name| line.contains(name)) {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .map_or((line, ""), |(key, value)| (key.trim(), value.trim()));
        if table == "[profile.release]" && key == "overflow-checks" && value == "true" {
            set += 1;
        } else {
            problems.push(format!(
                "{MANIFEST}'s `{table}` holds `{line}`: only `[profile.release]` sets overflow checks, on, and no package turns them off (SF-31; item 440)"
            ));
        }
    }
    if set != 1 {
        problems.push(format!(
            "{MANIFEST}'s `[profile.release]` sets `overflow-checks = true` {set} times, not once: every release build, the kernel's and the loader's among them, has overflow checks (CLAUDE.md §14; SF-31)"
        ));
    }
    for line in config.lines().map(uncommented) {
        if line.starts_with("[profile") {
            problems.push(format!(
                "{CONFIG} has a `{line}` table: the release profile is set in {MANIFEST} alone"
            ));
        } else if OVERFLOW_NAMES.iter().any(|name| line.contains(name)) {
            problems.push(format!(
                "{CONFIG} names overflow checks in `{line}`: no flag sets them (SF-31)"
            ));
        }
    }
    problems
}

/// The features that give the compiler SIMD registers to use, by the start of their names: the
/// ruling's `sse*`, `avx*`, `fma`, `f16c`, `mmx` and `amx*`, and the rest of the x86 features whose
/// instructions work on `xmm`, `ymm`, `zmm` or tile registers. Enabling any of them in the kernel's
/// flags is refused; turning one off is not.
const SIMD_FEATURES: &[&str] = &[
    "sse",
    "ssse3",
    "avx",
    "fma",
    "f16c",
    "mmx",
    "amx",
    "xop",
    "3dnow",
    "aes",
    "pclmulqdq",
    "vaes",
    "vpclmulqdq",
    "gfni",
    "sha",
    "sm3",
    "sm4",
    "kl",
    "widekl",
];

/// Whether `feature`, as a flag gives it, enables a feature of [`SIMD_FEATURES`]. A name with no
/// sign enables it, as `+` does.
fn enables_simd(feature: &str) -> bool {
    if feature.starts_with('-') || feature == "+soft-float" {
        return false;
    }
    let name = feature.strip_prefix('+').unwrap_or(feature);
    SIMD_FEATURES.iter().any(|simd| name.starts_with(simd))
}

/// The quoted strings of each `rustflags` list in `config`, with the header of the table it is in.
fn flag_lists(config: &str) -> Result<Vec<(String, Vec<String>)>> {
    let mut lists = Vec::new();
    let mut table = String::new();
    let mut open: Option<Vec<String>> = None;
    for line in config.lines().map(str::trim) {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if open.is_none() && line.starts_with('[') {
            table = line.to_string();
            continue;
        }
        let text = if open.is_some() {
            line
        } else {
            let Some(rest) = line
                .strip_prefix("rustflags")
                .and_then(|rest| rest.trim_start().strip_prefix('='))
            else {
                continue;
            };
            rest
        };
        let body = text.split_once('#').map_or(text, |(before, _)| before);
        let flags = open.get_or_insert_with(Vec::new);
        let mut parts = body.split('"');
        let _ = parts.next();
        while let Some(quoted) = parts.next() {
            if quoted.contains('\\') {
                return Err(format!(
                    "{CONFIG}: a flag of `{table}` holds a backslash, which this gate does not read: `{quoted}`"
                ));
            }
            flags.push(quoted.to_string());
            let _ = parts.next();
        }
        if body.contains(']') {
            lists.push((table.clone(), open.take().unwrap_or_default()));
        }
    }
    if open.is_some() {
        return Err(format!(
            "{CONFIG}: a `rustflags` list of `{table}` is never closed"
        ));
    }
    Ok(lists)
}

/// What is wrong with the features and processors `config`'s flags name.
fn feature_problems(config: &str) -> Result<Vec<String>> {
    let kernel = format!("[target.{KERNEL_TARGET}]");
    let mut problems = Vec::new();
    for (table, flags) in flag_lists(config)? {
        for flag in &flags {
            if flag.contains("target-cpu") {
                problems.push(format!(
                    "`{table}` names a target processor (`{flag}`): the images are built for the baseline, and what more they use is named feature by feature (CLAUDE.md §14)"
                ));
            }
            let Some((_, features)) = flag.split_once("target-feature=") else {
                if flag.contains("target-feature") {
                    problems.push(format!(
                        "`{table}` names target features in a form this gate does not read: `{flag}`"
                    ));
                }
                continue;
            };
            if table != kernel {
                let why = if table == format!("[target.{UEFI_TARGET}]") {
                    "the loader is what refuses a processor below x86-64-v3, so it is built for any x86-64 processor"
                } else {
                    "only the kernel's table may name features"
                };
                problems.push(format!(
                    "`{table}` names target features (`{flag}`): {why} (CLAUDE.md §14; decision item 123)"
                ));
                continue;
            }
            for feature in features.split(',') {
                if enables_simd(feature) {
                    problems.push(format!(
                        "`{table}` names `{feature}`, which gives the kernel SIMD instructions (CLAUDE.md §14: the kernel stays without SIMD; decision item 123)"
                    ));
                }
            }
        }
    }
    Ok(problems)
}

/// A file of the repository, by its path from the root.
fn read(relative: &str) -> Result<String> {
    let path = crate::repo_root().join(relative);
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The gate on overflow checks and [`CONFIG`]'s code-generation features, run by
/// `image_inputs::graph_gate`.
pub(crate) fn gate() -> Result {
    let config = read(CONFIG)?;
    let mut problems = overflow_problems(&read(MANIFEST)?, &config);
    problems.extend(feature_problems(&config)?);
    if !problems.is_empty() {
        return Err(format!(
            "the images would not be built as CLAUDE.md §14 requires (TASKS item 22):\n  {}",
            problems.join("\n  ")
        ));
    }
    println!(
        "xtask: build settings: every release build has overflow checks, and no package is exempt; the loader's flags name no target feature or processor; the kernel's name no processor and enable no SIMD feature"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The repository's own file, as the gate reads it.
    fn repository() -> String {
        read(CONFIG).expect("the configuration file")
    }

    /// The repository's manifest.
    fn manifest() -> String {
        read(MANIFEST).expect("the manifest")
    }

    #[test]
    fn the_repositorys_profile_has_overflow_checks_and_passes() {
        assert_eq!(
            overflow_problems(&manifest(), &repository()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_profile_without_the_setting_is_refused() {
        // The control: `main`'s manifest before TASKS item 22 set nothing, and Cargo's release
        // default is off.
        let before = manifest().replace("overflow-checks = true\n", "");
        let problems = overflow_problems(&before, &repository());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("0 times"), "{problems:?}");
        let off = manifest().replace("overflow-checks = true\n", "overflow-checks = false\n");
        assert_eq!(overflow_problems(&off, &repository()).len(), 2);
    }

    #[test]
    fn a_package_or_a_flag_that_turns_them_off_is_refused() {
        // No package is exempt (item 440): the libraries the no-panic check covers among them.
        for planted in [
            "[profile.release.package.intuence-paging]\noverflow-checks = false\n",
            "[profile.release.package.\"*\"]\noverflow-checks = false\n",
            "[profile.release.build-override]\noverflow-checks = false\n",
            "[profile]\nrelease.overflow-checks = false\n",
        ] {
            let planted = format!("{}\n{planted}", manifest());
            let problems = overflow_problems(&planted, &repository());
            assert_eq!(problems.len(), 1, "{planted}: {problems:?}");
            assert!(
                problems[0].contains("no package turns them off"),
                "{problems:?}"
            );
        }
        for planted in [
            "\n[profile.release]\noverflow-checks = false\n",
            "\n[target.x86_64-unknown-none]\nrustflags = [\"-C\", \"overflow_checks=off\"]\n",
        ] {
            let config = format!("{}{planted}", repository());
            let problems = overflow_problems(&manifest(), &config);
            assert!(!problems.is_empty(), "{planted}");
            assert!(
                problems.iter().all(|p| p.starts_with(CONFIG)),
                "{problems:?}"
            );
        }
    }

    #[test]
    fn the_repositorys_flags_pass_and_are_all_read() {
        let config = repository();
        assert_eq!(feature_problems(&config), Ok(vec![]));
        let lists = flag_lists(&config).expect("readable");
        let tables: Vec<&str> = lists.iter().map(|(table, _)| table.as_str()).collect();
        assert_eq!(
            tables,
            [
                format!("[target.{UEFI_TARGET}]"),
                format!("[target.{KERNEL_TARGET}]")
            ]
        );
        // The kernel's list is read whole, to its last flag, past the comments inside it.
        let (_, kernel) = &lists[1];
        assert_eq!(kernel.first().map(String::as_str), Some("-C"));
        assert_eq!(
            kernel.last().map(String::as_str),
            Some("link-arg=-znoexecstack")
        );
        assert!(
            kernel
                .iter()
                .any(|flag| flag == "target-feature=+harden-sls-ret")
        );
        assert!(
            kernel
                .iter()
                .any(|flag| flag == "target-feature=+popcnt,+lzcnt,+bmi1,+bmi2,+movbe")
        );
    }

    #[test]
    fn a_feature_for_the_loader_is_refused() {
        let planted = repository().replace(
            "\"-C\", \"link-arg=/TIMESTAMP:0\",",
            "\"-C\", \"link-arg=/TIMESTAMP:0\",\n    \"-C\", \"target-feature=+bmi2\",",
        );
        let problems = feature_problems(&planted).expect("readable");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with(&format!(
                "`[target.{UEFI_TARGET}]` names target features (`target-feature=+bmi2`): the loader"
            )),
            "{problems:?}"
        );
    }

    #[test]
    fn a_simd_feature_or_a_processor_for_the_kernel_is_refused() {
        for (planted, named) in [
            ("+harden-sls-ret,+avx2", "`+avx2`"),
            ("+harden-sls-ret,+sse4.2", "`+sse4.2`"),
            (
                "+harden-sls-ret\", \"-C\", \"target-cpu=x86-64-v3",
                "target processor",
            ),
        ] {
            let config = repository().replace(
                "\"target-feature=+harden-sls-ret\"",
                &format!("\"target-feature={planted}\""),
            );
            let problems = feature_problems(&config).expect("readable");
            assert_eq!(problems.len(), 1, "{planted}: {problems:?}");
            assert!(problems[0].contains(named), "{planted}: {problems:?}");
        }
    }

    #[test]
    fn turning_simd_off_and_the_integer_features_pass() {
        // The positive control: the forms the target itself uses, written into the kernel's flags.
        let config = repository().replace(
            "\"target-feature=+harden-sls-ret\"",
            "\"target-feature=+harden-sls-ret,-sse,-sse2,-mmx,-avx,+soft-float\"",
        );
        assert_eq!(feature_problems(&config), Ok(vec![]));
        for feature in [
            "+popcnt",
            "+lzcnt",
            "+bmi1",
            "+bmi2",
            "+movbe",
            "+harden-sls-ret",
            "-avx512f",
        ] {
            assert!(!enables_simd(feature), "{feature}");
        }
        for feature in [
            "+sse4.2",
            "+ssse3",
            "avx2",
            "+avx512f",
            "+fma",
            "+f16c",
            "+mmx",
            "+amx-tile",
            "+vaes",
        ] {
            assert!(enables_simd(feature), "{feature}");
        }
    }

    #[test]
    fn features_anywhere_else_are_refused() {
        let config = format!(
            "{}\n[build]\nrustflags = [\"-Ctarget-feature=+popcnt\"]\n",
            repository()
        );
        let problems = feature_problems(&config).expect("readable");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("`[build]` names target features"),
            "{problems:?}"
        );
        // A form the gate cannot read is refused rather than passed.
        let odd =
            "[target.x86_64-unknown-none]\nrustflags = [\"-C\", \"target-feature\", \"+avx2\"]\n";
        assert_eq!(feature_problems(odd).expect("readable").len(), 1);
    }

    #[test]
    fn a_list_left_open_is_refused() {
        assert!(flag_lists("[target.x]\nrustflags = [\n  \"-C\",\n").is_err());
    }
}
