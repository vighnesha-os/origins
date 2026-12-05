//! The first program's image on the boot medium, `\EFI\ORIGIN\FIRST.OSE`, and the boots of one that
//! the loader must not take (ADR-0002 Amendment 8, F1 to F4; TASKS item 245).
//!
//! Nothing starts the program yet. Until the first program exists (TASKS item 248), the image is
//! that of a program the kernel carries anyway, packed as a program is (`onbf_pack::exe`) and signed
//! in memory with the test key `boot/uefi/trust` holds the public half of, as the kernel is. Every
//! boot medium a boot test starts from has it ([`crate::stage`]). A boot that needs another file,
//! or none, puts it there after the medium is laid out ([`absent`] and the functions beside it).
//! The package a tester downloads (`package`) has none: it must be the same bytes from every host,
//! this signature is made with random ones, and nothing would start the program.
//!
//! What the loader and the kernel say of the image is held against the image itself
//! ([`check_listed`]): its length, its root, and which pages may be executable.

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use onbf_format::signature::Role;
use onbf_format::{Image, ParseOptions};
use onbf_pack::exe::{self, ExeOptions, Stack};
use onbf_pack::sign::{sign_program, sign_to_be_refused};
use onbf_pack::{HostKey, SignOptions, Signer as _};

use crate::settings::Settings;
use crate::{OsRandom, Result, Scenario, TEST_SIGNING_TIME, read_file, repo_root, ring3};

/// The file's name in `\EFI\ORIGIN`.
pub(crate) const FILE: &str = "FIRST.OSE";
/// The text the test key is derived from (`boot/uefi/trust/README.md`): public, so it must never
/// sign anything real (CLAUDE.md §59).
const TEST_KEY: &str = "TEST-ONLY origin-boot-program key 1: the test trust store holds it";
/// The program's ID in its signed statement.
const ID: &str = "origin.test.first";
/// The most bytes the loader reads (F1).
const MAX_FILE: usize = 16 << 20;

/// The start of the loader's line on a program it verified.
pub(crate) const VERIFIED: &str = r"origin-boot: program verified: \EFI\ORIGIN\FIRST.OSE, ";
/// The start of the loader's line on what that cost it (cost ledger row CL68).
pub(crate) const COST: &str = "origin-boot: program: ";
/// The start of the loader's line on one it did not.
pub(crate) const NO_PROGRAM: &str = r"origin-boot: no program: \EFI\ORIGIN\FIRST.OSE: ";
/// The start of the kernel's line on the first image of its table.
pub(crate) const LISTED: &str = "origin-kernel: code integrity: image 0: root ";
/// The kernel's last line on its table, with the one image and with none.
pub(crate) const ONE_LISTED: &str = "origin-kernel: code integrity: 1 in the table, in ";
pub(crate) const NONE_LISTED: &str = "origin-kernel: code integrity: 0 in the table, in ";
/// The kernel's line where the sealed images' proof has no program to map
/// (`ipc_proof::prove_sealed_image`).
pub(crate) const NO_IMAGE: &str = "origin-kernel: sealed image: the boot loader verified no program, so there is no image to map, and nothing to prove";
/// The starts of the lines that only a boot with a program says: a boot without one fails at each.
pub(crate) const WITH_A_PROGRAM: [&str; 2] = [VERIFIED, "origin-kernel: code integrity: image "];

/// The program as it was packed, and signed as a program is.
struct Images {
    packed: Vec<u8>,
    signed: Vec<u8>,
}

/// The images, made once in a run: the packing is deterministic, and a signature is not.
fn images() -> Result<&'static Images> {
    static IMAGES: OnceLock<Result<Images>> = OnceLock::new();
    IMAGES.get_or_init(make).as_ref().map_err(String::clone)
}

/// The test key, if the loader's copy of its public half is this one.
fn test_key() -> Result<HostKey> {
    let key = HostKey::from_test_seed(TEST_KEY, Box::new(OsRandom));
    let committed = repo_root().join("boot").join("uefi").join("trust");
    let public = key.public_keys();
    for (name, derived) in [
        ("TEST-ONLY-origin-boot-program.ed25519", &public.ed25519[..]),
        ("TEST-ONLY-origin-boot-program.mldsa87", &public.mldsa87[..]),
    ] {
        if read_file(&committed.join(name))? != derived {
            return Err(format!(
                "boot/uefi/trust/{name} is not the public half of the test key derived from \
                 {TEST_KEY:?}; regenerate it as boot/uefi/trust/README.md describes"
            ));
        }
    }
    Ok(key)
}

fn sign_options() -> Result<SignOptions> {
    Ok(SignOptions {
        claimed_signing_time: TEST_SIGNING_TIME
            .parse()
            .map_err(|e| format!("the test signing time: {e}"))?,
    })
}

fn make() -> Result<Images> {
    let (elf, core) = ring3::first_linked()?;
    let options = ExeOptions {
        cpu_features: 0,
        flags: String::from_utf8(read_file(&repo_root().join(ring3::USERSPACE_CONFIG))?)
            .map_err(|_| format!("{} is not UTF-8", ring3::USERSPACE_CONFIG))?,
        toolchain: crate::toolchain::toolchain()?.krn.clone(),
        stack: Stack {
            reserve: 0x10_0000,
            commit: 0x1_0000,
        },
        core: Some(&core),
    };
    let packed = exe::pack(&elf, &options)
        .map_err(|e| format!("onbf-pack: the first program: {e}"))?
        .bytes;
    let signed = sign_program(&packed, &test_key()?, ID, &sign_options()?)
        .map_err(|e| format!("onbf-pack sign-program: {e}"))?;
    Ok(Images { packed, signed })
}

/// Writes the signed image into `directory`, the medium's `\EFI\ORIGIN`.
pub(crate) fn put(directory: &Path) -> Result {
    replace(directory, &images()?.signed)
}

/// The signed image.
pub(crate) fn signed() -> Result<Vec<u8>> {
    Ok(images()?.signed.clone())
}

fn replace(directory: &Path, bytes: &[u8]) -> Result {
    let path = directory.join(FILE);
    fs::write(&path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

/// Where a boot's medium keeps the file, from the directory [`crate::stage`] works in.
fn directory(work: &Path) -> std::path::PathBuf {
    work.join("esp").join("EFI").join("ORIGIN")
}

// What a scenario does to the medium after it is laid out (`Scenario::qemu_args`): each gives QEMU no
// argument of its own.

/// No file.
fn absent(work: &Path) -> Result<Vec<String>> {
    let path = directory(work).join(FILE);
    fs::remove_file(&path).map_err(|e| format!("remove {}: {e}", path.display()))?;
    Ok(Vec::new())
}

/// A file of one byte more than the loader reads.
fn too_large(work: &Path) -> Result<Vec<String>> {
    replace(&directory(work), &vec![0; MAX_FILE + 1])?;
    Ok(Vec::new())
}

/// The good image without its first byte's lowest bit: no ONBF image.
fn not_an_image(work: &Path) -> Result<Vec<String>> {
    let mut bytes = signed()?;
    bytes[0] ^= 1;
    replace(&directory(work), &bytes)?;
    Ok(Vec::new())
}

/// The medium's own kernel image, signed as a kernel is.
fn a_kernel(work: &Path) -> Result<Vec<String>> {
    let directory = directory(work);
    replace(&directory, &read_file(&directory.join("KERNEL.ONBF"))?)?;
    Ok(Vec::new())
}

/// The program, signed in the kernel's role by the key that the loader trusts for a kernel.
fn in_the_kernels_role(work: &Path) -> Result<Vec<String>> {
    let (kernel_key, _) = crate::test_keys()?;
    let image = sign_to_be_refused(
        &images()?.packed,
        &kernel_key,
        Role::Kernel,
        &sign_options()?,
    )
    .map_err(|e| format!("a program in the kernel's role: {e}"))?;
    replace(&directory(work), &image)?;
    Ok(Vec::new())
}

/// The good image with one bit of its code changed.
fn changed(work: &Path) -> Result<Vec<String>> {
    let mut bytes = signed()?;
    let (start, _) = executable(&bytes)?;
    let at = usize::try_from(start).map_err(|e| e.to_string())?;
    bytes[at] ^= 1;
    replace(&directory(work), &bytes)?;
    Ok(Vec::new())
}

/// The kernel image `unsigned`, signed in the program's role by the key that the loader trusts for a
/// program.
fn kernel_in_the_programs_role(unsigned: &[u8]) -> Result<Vec<u8>> {
    sign_to_be_refused(unsigned, &test_key()?, Role::BootProgram, &sign_options()?)
        .map_err(|e| format!("a kernel in the program's role: {e}"))
}

/// The file's range that may be mapped executable, as an offset and a length.
fn executable(image: &[u8]) -> Result<(u64, u64)> {
    exe::verify(image)
        .map(|verified| verified.executable)
        .map_err(|e| format!("the first program's image: {e}"))
}

/// Which section of the file holds the range that may be mapped executable.
fn code_section(image: &[u8]) -> Result<u16> {
    let (start, _) = executable(image)?;
    Image::parse(image, ParseOptions::default())
        .map_err(|e| format!("the first program's image: {e:?}"))?
        .sections()
        .find(|s| s.entry.file_offset == start)
        .map(|s| s.index)
        .ok_or_else(|| "the first program's image has no code".to_string())
}

/// The loader's refusals of a program, each with the kernel the boot goes on to: the table is empty
/// and the boot steps behind it ran. Then the two of a kernel that is no kernel. `unsigned` is the
/// kernel image without a signature, and `signed` with a good one.
pub(crate) fn scenarios(unsigned: &[u8], signed: &[u8]) -> Result<Vec<(Scenario, Vec<u8>)>> {
    let damaged = format!(
        "section {} does not match its digest",
        code_section(&images()?.signed)?
    );
    let boots: [(&'static str, crate::QemuArgs, &str); 6] = [
        ("no program file", absent, "absent"),
        (
            "program file too large",
            too_large,
            "too large: 16777217 bytes, where 16777216 are the most; it was not read",
        ),
        (
            "program file that is no image",
            not_an_image,
            "not parsable: BadMagic",
        ),
        (
            "kernel in the program's place",
            a_kernel,
            "not a program's image (EXE)",
        ),
        (
            "program in the kernel's role",
            in_the_kernels_role,
            "wrong role: the signature's role (Kernel) is not origin-boot-program",
        ),
        ("changed program", changed, &damaged),
    ];
    let mut all: Vec<_> = boots
        .into_iter()
        .map(|(label, file, why)| (without_a_program(label, file, why), signed.to_vec()))
        .collect();
    all.push((
        crate::refusal_scenario(
            "program in the kernel's place",
            crate::Loader::Verifying,
            "not a KRN (Framekernel) image",
            &[],
        ),
        self::signed()?,
    ));
    all.push((
        crate::refusal_scenario(
            "kernel in the program's role",
            crate::Loader::Verifying,
            "the signature's role (BootProgram) is not origin-kernel",
            &[],
        ),
        kernel_in_the_programs_role(unsigned)?,
    ));
    Ok(all)
}

/// The boot whose program file is what `file` makes of it, and which the loader refuses, saying
/// `why`.
fn without_a_program(label: &'static str, file: crate::QemuArgs, why: &str) -> Scenario {
    Scenario {
        quiet: None,
        picture: None,
        built: None,
        label,
        loader: crate::Loader::Verifying,
        markers: vec![
            "origin-boot: kernel verified: ".into(),
            format!("{NO_PROGRAM}{why}"),
            crate::HANDOVER_LINE.into(),
            NONE_LISTED.into(),
            crate::BOOT_STEPS_LINE.into(),
        ],
        failures: crate::boot_failures()
            .into_iter()
            .chain(WITH_A_PROGRAM)
            .collect(),
        check: None,
        stderr: vec![],
        capture: crate::Capture::Com1,
        qemu_args: Some(file),
    }
}

/// What the loader and the kernel must have said of the image this run put on the medium: the
/// loader's line is in `loader`, the kernel's in `kernel`.
pub(crate) fn check_listed(loader: &str, kernel: &str) -> Result {
    let image = &images()?.signed;
    for (what, text, line) in expected(image, &test_key()?.public_keys().key_id())?
        .iter()
        .zip([loader, kernel])
        .map(|((what, line), text)| (what, text, line))
    {
        let found = text.lines().filter(|l| l.trim_end() == line).count();
        if found != 1 {
            return Err(format!(
                "{what} said {found} times, where it must once: {line:?}"
            ));
        }
    }
    Ok(())
}

/// `scenario`, a boot test's on the machine `settings` describe, for a medium that holds no program
/// file: the package's, which leaves it out (this module's head says why). The loader must say that
/// the file is absent and the kernel that its table is empty, in the places where a boot test's
/// medium has them say what they listed, and the sealed images' proof that it has nothing to prove,
/// where it proves its facts of the program's image; and the boot fails where the loader or the
/// kernel says it listed one.
pub(crate) fn left_out(scenario: &mut Scenario, settings: &Settings) {
    crate::swap_markers(
        scenario,
        &[VERIFIED.into(), COST.into()],
        vec![format!("{NO_PROGRAM}absent")],
    );
    crate::swap_markers(
        scenario,
        &[LISTED.into(), ONE_LISTED.into()],
        vec![NONE_LISTED.into()],
    );
    crate::swap_markers(
        scenario,
        &crate::sealed_image_markers(crate::machine(settings).cpus(), settings.accel),
        vec![NO_IMAGE.into()],
    );
    scenario.failures.extend(WITH_A_PROGRAM);
}

/// What the loader and the kernel must have said of a medium that holds no program file, each once:
/// the loader's line is in `loader`, the kernel's in `kernel` ([`left_out`]).
pub(crate) fn check_none_listed(loader: &str, kernel: &str) -> Result {
    let absent = format!("{NO_PROGRAM}absent");
    for (what, text, line) in [
        ("the loader's line", loader, absent.as_str()),
        ("the kernel's line", kernel, NONE_LISTED),
    ] {
        let found = text.lines().filter(|l| l.starts_with(line)).count();
        if found != 1 {
            return Err(format!(
                "{what} said {found} times, where it must once: {line:?}"
            ));
        }
    }
    Ok(())
}

/// The loader's line and the kernel's on `image`, signed by the test key `signer`, worked out from
/// the image.
fn expected(image: &[u8], signer: &[u8; 32]) -> Result<[(&'static str, String); 2]> {
    let short =
        |bytes: &[u8]| -> String { bytes[..8].iter().map(|b| format!("{b:02x}")).collect() };
    let root = onbf_merkle::root(image).map_err(|e| format!("the program's root: {e:?}"))?;
    let (start, length) = executable(image)?;
    Ok([
        (
            "the loader",
            format!(
                "{VERIFIED}{} bytes, signed by the origin-boot-program key {}... (a development key), root {}...",
                image.len(),
                short(signer),
                short(&root)
            ),
        ),
        (
            "the kernel",
            format!(
                "{LISTED}{}: a program of {} bytes, {} pages, {} of them executable from page {}",
                short(&root),
                image.len(),
                image.len().div_ceil(4096),
                length / 4096,
                start / 4096
            ),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test key is the one the loader holds, and no other text makes it.
    #[test]
    fn the_key_is_the_loaders() {
        assert!(test_key().unwrap().is_test_key());
    }

    /// Each refused boot goes on to the kernel and its empty table, and a boot that listed a program
    /// fails each of them.
    #[test]
    fn a_refused_program_is_judged_by_both_sides() {
        let scenario = without_a_program("a label", absent, "absent");
        let at = |text: &str| scenario.markers.iter().position(|m| m.starts_with(text));
        let (loader, kernel) = (at(NO_PROGRAM), at(NONE_LISTED));
        assert!(loader < at(crate::HANDOVER_LINE) && at(crate::HANDOVER_LINE) < kernel);
        assert!(kernel < at(crate::BOOT_STEPS_LINE));
        for line in [VERIFIED, LISTED] {
            assert!(
                scenario.failures.iter().any(|f| line.starts_with(f)),
                "{line:?}"
            );
        }
    }

    /// A medium without a program: the loader's line that it is absent and the kernel's empty table
    /// must each be there once, and nothing else of the same start counts.
    #[test]
    fn a_medium_without_a_program_is_said_to_be_one_once() {
        let loader = format!("{NO_PROGRAM}absent\r\n");
        let kernel = format!("{NONE_LISTED}12 us\n");
        let log = format!("before\n{loader}between\n{kernel}after\n");
        assert_eq!(check_none_listed(&log, &log), Ok(()));
        assert!(check_none_listed("before\n", &log).is_err());
        assert!(check_none_listed(&log, "after\n").is_err());
        let twice = format!("{log}{kernel}");
        assert!(check_none_listed(&twice, &twice).is_err());
        let other = format!("{NO_PROGRAM}too large\n{kernel}");
        assert!(check_none_listed(&other, &other).is_err());
    }
}
