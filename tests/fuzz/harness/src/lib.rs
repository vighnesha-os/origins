//! The fuzz harnesses' library (TASKS item 144; owner item 359; CLAUDE.md §72).
//!
//! Each fuzz target in `tests/fuzz/targets` is a few lines over this crate:
//!
//! - **Writers** turn the fuzzer's bytes into well-formed or nearly well-formed inputs, through
//!   an [`arbitrary::Unstructured`]: an ONBF image with its layout and digests sealed
//!   ([`onbf::image`]), an OCBOR-1 document ([`ocbor::item`], [`ocbor::krn_manifest`],
//!   [`ocbor::exe_manifest`]), a
//!   signature block ([`signature::block`]) and an AML term list ([`aml::definition_block`]).
//!   A fuzzer that mutates bytes rarely gets past a digest or a length field; these let it
//!   reach the code behind them. Each writer can also break what it writes, so the refusals
//!   are reached too.
//! - **Exercisers** run every reader of untrusted bytes Origin has for one input
//!   ([`onbf::exercise`], [`onbf::exercise_loader`], [`ocbor::exercise`],
//!   [`signature::exercise`], [`aml::exercise`]), and judge it: no panic, and, for what a
//!   parser accepts, the rules of the specification that its public interface shows.
//! - **ACPI's tables fed directly** (TASKS item 153): [`acpi::exercise`] runs every reader of
//!   `origin-acpi-tables` on one table, written by [`acpi::table`] or as raw bytes, and
//!   [`spcr::exercise`] runs the header check and `origin-spcr`'s parser, as their callers do.
//! - **The kernel's parsers of what a device hands it** (TASKS item 153, the device parsers),
//!   through the kernel library's host build: [`nvme::exercise`], [`virtio::exercise`],
//!   [`virtqueue::exercise`] and [`pci::exercise`], each over the target's own model of the
//!   device's registers, rings or configuration space ([`devices`] holds what they share).
//!
//! Written for Origin from `docs/spec/ONBF.md`, ACPI 6.6 chapter 20 and the crates' public
//! interfaces. No other project's harnesses or grammars were read (CLAUDE.md §3). The device
//! targets (TASKS item 153) were written from NVMe Base 2.4, the NVM Command Set 1.3 and NVMe over
//! PCIe Transport 1.4, virtio 1.1, the PCI Local Bus 3.0 and PCI Express Base specifications, PCI
//! Firmware 3.3, and the kernel modules' own documentation.
//!
//! Fuzzing finds bugs and proves nothing: a run that finds nothing says only that the inputs
//! it reached did not fail (requirements matrix row S73-12).
#![forbid(unsafe_code)]

pub mod acpi;
pub mod aml;
pub mod devices;
pub mod mldsa;
pub mod nvme;
pub mod ocbor;
pub mod onbf;
pub mod pci;
pub mod signature;
pub mod spcr;
pub mod virtio;
pub mod virtqueue;

/// Panics unless integer overflow panics in this build.
///
/// `cargo fuzz` builds in release mode with `-Cdebug-assertions`, and rustc ties overflow
/// checks to debug assertions unless told otherwise; Cargo is not told otherwise. Each target
/// calls this once at start-up, so a build that loses the checks stops instead of fuzzing
/// without them. libFuzzer's panic hook aborts the process, so it is set aside while the probe
/// overflows on purpose.
pub fn require_overflow_checks() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let overflowed = std::panic::catch_unwind(|| {
        let x: u8 = std::hint::black_box(u8::MAX);
        std::hint::black_box(x + std::hint::black_box(1u8))
    });
    std::panic::set_hook(hook);
    assert!(
        overflowed.is_err(),
        "overflow checks are off in this fuzz build; the parsers' arithmetic would go unchecked"
    );
}

/// `n` bytes from a fixed generator (xorshift64*) started at `seed`: the same on every run, for
/// the tests and the seed writer (`examples/seeds.rs`).
pub fn fixed_bytes(seed: u64, n: usize) -> Vec<u8> {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        s ^= s >> 12;
        s ^= s << 25;
        s ^= s >> 27;
        out.extend_from_slice(&s.wrapping_mul(0x2545_F491_4F6C_DD1D).to_le_bytes());
    }
    out.truncate(n);
    out
}

/// ONBF's N-version corpus (TASKS item 164) exports what the `*_built` targets' writers make
/// from their committed seeds, so that both parsers read those inputs too: each target, the
/// stem its files are named with, and their extension. The stem says the mode they are read
/// in: `image`, `manifest` (`manifest-6`) and `sigblock`.
pub const NVERSION_BUILT: [(&str, &str, &str); 3] = [
    ("onbf_image_built", "image", "onbf"),
    ("ocbor_built", "manifest", "ocbor"),
    ("signature_built", "sigblock", "sig"),
];

/// What `target`'s writer makes of `seed`, if it finishes.
pub fn nversion_written(target: &str, seed: &[u8]) -> Option<Vec<u8>> {
    match target {
        "onbf_image_built" => onbf::written(seed),
        "ocbor_built" => ocbor::written(seed),
        "signature_built" => signature::written(seed).map(|(_, _, block)| block),
        _ => None,
    }
}

/// The committed seeds, one directory per target.
pub fn seeds_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../seeds")
}

/// Where the N-version corpus keeps the written inputs.
pub fn nversion_built_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../onbf-nversion/corpus/built")
}

/// The written inputs of the seeds under `seeds`, as `<stem>-NNNN.<extension>`, numbered from 1
/// in each target's seeds' order. Only the seeds named `seed-*` are taken: the EXE images that
/// `onbf_image_built`'s `exe-*` seeds write are in `onbf_image`'s own seeds, which the
/// comparison reads already (TASKS item 238). `examples/seeds.rs` writes them into [`nversion_built_dir`],
/// and the harness's test `the_nversion_built_inputs_are_current` checks them.
pub fn nversion_built(seeds: &std::path::Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    let mut out = Vec::new();
    for (target, stem, extension) in NVERSION_BUILT {
        let mut paths = std::fs::read_dir(seeds.join(target))?
            .map(|e| e.map(|e| e.path()))
            .collect::<std::io::Result<Vec<_>>>()?;
        paths.retain(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("seed-"))
        });
        paths.sort();
        let mut n = 0u32;
        for path in paths {
            if let Some(bytes) = nversion_written(target, &std::fs::read(&path)?) {
                n += 1;
                out.push((format!("{stem}-{n:04}.{extension}"), bytes));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
