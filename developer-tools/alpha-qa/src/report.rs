//! Each test's result, as text: its name from `docs/engineering/QA.md`'s list, its outcome, and
//! what was seen. "Not run" is never a pass, and nor is a test left for a person.

use std::fmt;
use std::io::Write;

use crate::Result;

/// How a test came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// What the list says it should see was seen.
    Passed,
    /// Something else was seen.
    Failed,
    /// The test did not run, or not all of it, for the reason given.
    NotRun,
    /// A person must do it: the tool does not.
    ForAPerson,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Passed => "passed",
            Self::Failed => "FAILED",
            Self::NotRun => "not run",
            Self::ForAPerson => "for a person",
        })
    }
}

/// One test's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The test's name in QA's list, such as "C1", with a part after it where a test has several.
    pub test: String,
    /// How it came out.
    pub outcome: Outcome,
    /// What was seen, in words.
    pub seen: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.test, self.outcome, self.seen)
    }
}

/// The results so far, each written out as it comes.
#[derive(Debug, Default)]
pub struct Report {
    /// Every result, in the order they came.
    pub findings: Vec<Finding>,
}

impl Report {
    /// Records a result and writes it to `out` as a line.
    pub fn add(
        &mut self,
        out: &mut dyn Write,
        test: &str,
        outcome: Outcome,
        seen: impl Into<String>,
    ) -> Result<()> {
        let finding = Finding {
            test: test.to_owned(),
            outcome,
            seen: seen.into().replace('\n', " / "),
        };
        writeln!(out, "{finding}")?;
        out.flush()?;
        self.findings.push(finding);
        Ok(())
    }

    /// Records `passed` as a pass, anything else as a failure, with what was seen.
    pub fn check(
        &mut self,
        out: &mut dyn Write,
        test: &str,
        passed: bool,
        seen: impl Into<String>,
    ) -> Result<()> {
        let outcome = if passed {
            Outcome::Passed
        } else {
            Outcome::Failed
        };
        self.add(out, test, outcome, seen)
    }

    /// The command's exit status: 0 when every test passed or is a person's, 1 otherwise.
    #[must_use]
    pub fn status(&self) -> u8 {
        let clean = self
            .findings
            .iter()
            .all(|f| matches!(f.outcome, Outcome::Passed | Outcome::ForAPerson));
        u8::from(!clean)
    }

    /// The count of each outcome, as one line.
    #[must_use]
    pub fn summary(&self) -> String {
        let count = |o| self.findings.iter().filter(|f| f.outcome == o).count();
        format!(
            "{} passed, {} FAILED, {} not run, {} for a person",
            count(Outcome::Passed),
            count(Outcome::Failed),
            count(Outcome::NotRun),
            count(Outcome::ForAPerson)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_run_is_never_a_pass() {
        let mut out = Vec::new();
        let mut report = Report::default();
        report
            .add(&mut out, "A2", Outcome::ForAPerson, "one folder")
            .unwrap();
        report.check(&mut out, "A1", true, "the same").unwrap();
        assert_eq!(report.status(), 0);
        report
            .add(&mut out, "D7", Outcome::NotRun, "the screen is locked")
            .unwrap();
        assert_eq!(report.status(), 1);
        report.check(&mut out, "E2", false, "two\nlines").unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            text,
            "A2 for a person: one folder\nA1 passed: the same\n\
             D7 not run: the screen is locked\nE2 FAILED: two / lines\n"
        );
        assert_eq!(
            report.summary(),
            "1 passed, 1 FAILED, 1 not run, 1 for a person"
        );
    }
}
