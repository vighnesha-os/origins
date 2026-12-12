//! The loader's refusal of a processor below the `x86-64-v3` baseline (CLAUDE.md §14; decision
//! item 123; TASKS item 22). The kernel is built for that baseline, and with integer
//! instructions it adds that an older processor runs as others rather than refusing them: LZCNT
//! as BSR, TZCNT as BSF (Intel SDM Vol. 2A, LZCNT and TZCNT). So the loader judges the processor
//! before it reads the kernel, by the table the kernel judges it by
//! (`intuence-cpu-features`), and says what is missing while it still has the firmware's console.
//! The kernel still checks for itself, with the XCR0 state it enables.
#![forbid(unsafe_code)]

use core::fmt;

use intuence_cpu_features::{Cpuid, Features};

/// A processor below the baseline, with what it lacks.
#[derive(Debug)]
pub struct BelowBaseline(Features);

impl BelowBaseline {
    /// The refusal for the processor whose CPUID leaves are `id`, or `None` if it meets the
    /// baseline.
    pub fn of(id: &Cpuid) -> Option<Self> {
        let features = Features::decode(id);
        (!features.meets_baseline()).then_some(Self(features))
    }
}

impl fmt::Display for BelowBaseline {
    /// What the loader prints after `intuence-boot: `: the baseline's requirements the processor
    /// lacks, by the table's names and in its order. Below the baseline there is always one.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "this processor is below the x86-64-v3 baseline Intuence Operating System requires; missing:",
        )?;
        for name in self.0.missing_baseline() {
            write!(f, " {name}")?;
        }
        f.write_str("; the kernel is not started")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Leaf 1 ECX, leaf 1 EDX, leaf 7 EBX, leaf 8000_0001h ECX and EDX: which array and register
    /// of [`Cpuid`] each requirement's bit is in.
    #[derive(Clone, Copy)]
    enum At {
        Ecx1,
        Edx1,
        Ebx7,
        EcxExt,
        EdxExt,
    }

    /// Each of the baseline's 21 requirements, by the name the table gives it, with its bit (Intel
    /// SDM Vol. 2A, CPUID; AMD64 APM Vol. 3, CPUID Fn8000_0001).
    const REQUIREMENTS: [(&str, At, u32); 21] = [
        ("long mode", At::EdxExt, 29),
        ("FPU", At::Edx1, 0),
        ("CMOV", At::Edx1, 15),
        ("SSE", At::Edx1, 25),
        ("SSE2", At::Edx1, 26),
        ("SSE3", At::Ecx1, 0),
        ("SSSE3", At::Ecx1, 9),
        ("SSE4.1", At::Ecx1, 19),
        ("SSE4.2", At::Ecx1, 20),
        ("POPCNT", At::Ecx1, 23),
        ("CMPXCHG16B", At::Ecx1, 13),
        ("LAHF/SAHF", At::EcxExt, 0),
        ("AVX", At::Ecx1, 28),
        ("AVX2", At::Ebx7, 5),
        ("FMA", At::Ecx1, 12),
        ("F16C", At::Ecx1, 29),
        ("BMI1", At::Ebx7, 3),
        ("BMI2", At::Ebx7, 8),
        ("LZCNT", At::EcxExt, 5),
        ("MOVBE", At::Ecx1, 22),
        ("XSAVE", At::Ecx1, 26),
    ];

    /// A processor with every bit of `REQUIREMENTS` but those named in `without`.
    fn processor(without: &[&str]) -> Cpuid {
        let mut id = Cpuid {
            max_basic: 0x0D,
            max_ext: 0x8000_0001,
            ..Cpuid::default()
        };
        for &(name, at, bit) in &REQUIREMENTS {
            if without.contains(&name) {
                continue;
            }
            let register = match at {
                At::Ecx1 => &mut id.leaf1[2],
                At::Edx1 => &mut id.leaf1[3],
                At::Ebx7 => &mut id.leaf7[1],
                At::EcxExt => &mut id.ext1[2],
                At::EdxExt => &mut id.ext1[3],
            };
            *register |= 1 << bit;
        }
        id
    }

    fn line(missing: &str) -> String {
        format!(
            "this processor is below the x86-64-v3 baseline Intuence Operating System requires; missing: {missing}; the kernel is not started"
        )
    }

    #[test]
    fn a_processor_at_the_baseline_is_not_refused() {
        assert!(BelowBaseline::of(&processor(&[])).is_none());
    }

    #[test]
    fn each_requirement_missing_alone_is_refused_and_named() {
        for &(name, _, _) in &REQUIREMENTS {
            let refused = BelowBaseline::of(&processor(&[name]))
                .unwrap_or_else(|| panic!("a processor without {name} was not refused"));
            assert_eq!(refused.to_string(), line(name));
        }
    }

    #[test]
    fn every_requirement_missing_is_named_in_the_tables_order() {
        let refused = BelowBaseline::of(&processor(&["BMI2", "AVX2"])).map(|r| r.to_string());
        assert_eq!(refused, Some(line("AVX2 BMI2")));
    }

    #[test]
    fn a_processor_without_leaf_7_lacks_what_it_reports() {
        // Leaf 7 above the largest basic leaf is not read, whatever it holds: AVX2, BMI1 and BMI2
        // are missing.
        let id = Cpuid {
            max_basic: 6,
            ..processor(&[])
        };
        let refused = BelowBaseline::of(&id).map(|r| r.to_string());
        assert_eq!(refused, Some(line("AVX2 BMI1 BMI2")));
    }
}
