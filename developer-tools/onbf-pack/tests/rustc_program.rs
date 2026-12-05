//! End to end for a ring-3 program (task S4-1): compile a tiny `no_std` program for the
//! userspace triple with the pinned `rustc` and `rust-lld`, using exactly the flags of
//! `.cargo/userspace.toml`, describe it with `onbf-pack carried`, and relocate it at a base as the
//! kernel's launch path does. Then the negative control: the same program linked with a writable
//! code segment is refused. And the same program through the commands `exe` and `sign-program`, to
//! an image that the boot loader's own check accepts (TASKS item 238).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use onbf_pack::carried::{Access, CarriedError, describe};
use onbf_pack::elf::ElfError;

const PROGRAM: &str = r#"
#![no_std]
#![no_main]

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

static ONE: u64 = 0x4F4E_4500;
static TWO: u64 = 0x5457_4F00;
/// Two pointers: two relative relocations, in a RELRO page.
static POINTERS: [&u64; 2] = [&ONE, &TWO];

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let sum = core::hint::black_box(&POINTERS).iter().map(|p| **p).sum::<u64>();
    core::hint::black_box(sum);
    loop {}
}
"#;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

/// The `-C` flags of `.cargo/userspace.toml`, in order: every quoted string after a `"-C",`.
fn userspace_flags() -> Vec<String> {
    let text = fs::read_to_string(workspace_root().join(".cargo/userspace.toml")).unwrap();
    let mut flags = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("\"-C\", \"") {
            flags.push(rest.trim_end_matches(['"', ',']).to_string());
        }
    }
    assert!(
        flags.iter().any(|f| f == "target-cpu=x86-64-v3")
            && flags.iter().any(|f| f == "panic=abort")
            && flags.iter().any(|f| f == "link-arg=-ztext"),
        "{flags:?}"
    );
    flags
}

/// The pinned toolchain's `rustc` (see `rustc_kernel.rs`).
fn pinned_rustc() -> PathBuf {
    let out = Command::new("rustc")
        .args(["--print", "sysroot"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success());
    Path::new(String::from_utf8(out.stdout).unwrap().trim())
        .join("bin")
        .join("rustc")
}

/// Compiles [`PROGRAM`] with the userspace flags and `extra` and returns its ELF.
fn compile(name: &str, extra: &[&str]) -> Vec<u8> {
    compile_source(name, PROGRAM, extra)
}

/// Compiles `program` with the userspace flags and `extra` and returns its ELF.
fn compile_source(name: &str, program: &str, extra: &[&str]) -> Vec<u8> {
    let dir = std::env::temp_dir().join(format!("onbf-pack-program-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("program.rs");
    fs::write(&source, program).unwrap();
    let output = dir.join("program.elf");
    let mut cmd = Command::new(pinned_rustc());
    cmd.current_dir(&dir)
        .args([
            "--edition",
            "2024",
            "--crate-type",
            "bin",
            "--crate-name",
            "program",
        ])
        .args(["--target", "x86_64-unknown-linux-gnu", "-C", "opt-level=2"]);
    for flag in userspace_flags()
        .iter()
        .map(String::as_str)
        .chain(extra.iter().copied())
    {
        cmd.arg("-C").arg(flag);
    }
    let out = cmd.arg("-o").arg(&output).arg(&source).output().unwrap();
    assert!(
        out.status.success(),
        "rustc failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let elf = fs::read(&output).unwrap();
    let _ = fs::remove_dir_all(&dir);
    elf
}

#[test]
fn a_program_built_with_the_userspace_flags_is_described_and_relocates() {
    let elf = compile("good", &[]);
    let carried = describe(&elf).expect("the program converts");
    let code: Vec<_> = carried
        .segments
        .iter()
        .filter(|s| s.access == Access::ReadExecute)
        .collect();
    assert_eq!(code.len(), 1);
    assert!(carried.entry >= code[0].rva && carried.entry < code[0].rva + code[0].size);
    assert!(
        carried
            .segments
            .iter()
            .any(|s| s.access == Access::ReadAfterRelocation),
        "-z relro gives a RELRO segment"
    );
    assert!(carried.relocations.len() >= 2, "{:?}", carried.relocations);

    // Lay the program out at a base and add the base to every slot, as the launch path does;
    // then every relocated value lies inside the image.
    let base = 0x0000_0123_4560_0000u64;
    let mut memory = vec![0u8; usize::try_from(carried.span).unwrap()];
    for segment in &carried.segments {
        let at = usize::try_from(segment.rva).unwrap();
        memory[at..at + segment.bytes.len()].copy_from_slice(&segment.bytes);
    }
    for &slot in &carried.relocations {
        let at = usize::try_from(slot).unwrap();
        let value = u64::from_le_bytes(memory[at..at + 8].try_into().unwrap()) + base;
        assert!(
            value >= base && value < base + carried.span,
            "slot {slot:#x} holds {value:#x}, outside the image"
        );
        memory[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    // The same ELF gives the same description, twice.
    assert_eq!(
        describe(&elf).unwrap().rust("program", "PROGRAMS"),
        carried.rust("program", "PROGRAMS")
    );
}

#[test]
fn a_program_linked_with_a_writable_code_segment_is_refused() {
    // `-N` (`--omagic`): text and data in one segment, readable, writable and executable.
    let elf = compile("omagic", &["link-arg=-N"]);
    assert_eq!(
        describe(&elf),
        Err(CarriedError::Elf(ElfError::WriteAndExecute { header: 0 }))
    );
}

/// The userspace flags name no entry (task S4-2: they reach `origin.core` too, which has none),
/// so a program's entry is the linker's default, `_start`. A program with no `_start` is linked
/// all the same, with a warning and an entry of 0, and the description refuses it: the kernel
/// never carries a program it could only start at address 0 (the review of 2026-11-13,
/// finding F6 e).
#[test]
fn a_program_with_no_start_is_refused() {
    let nameless = PROGRAM.replace(
        "pub extern \"C\" fn _start()",
        "pub extern \"C\" fn begin()",
    );
    assert_ne!(nameless, PROGRAM);
    let elf = compile_source("nostart", &nameless, &[]);
    assert_eq!(
        describe(&elf).map(|_| ()),
        Err(CarriedError::Elf(ElfError::EntryNotExecutable(0)))
    );
}

// ---------------------------------------------- the command line's output directory (finding F7)

/// Runs `onbf-pack carried` on `elf` for the program `probe`, into `out`.
fn carried_into(elf: &Path, out: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_onbf-pack"))
        .args(["carried", "--name", "probe", "--variable", "ORIGIN_PROBE"])
        .arg("--input")
        .arg(elf)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap()
}

fn mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// `carried` reads only the files its description owns in `--out` (`carried::owned`): a file it
/// does not own is never read, even one it could not read, and one it owns but cannot read stops
/// it before anything is written (the review of 2026-11-14, finding F7). A stale segment file of
/// its own goes; a second run writes nothing.
#[test]
fn the_command_line_reads_only_the_files_its_description_owns() {
    let dir = std::env::temp_dir().join(format!("onbf-pack-carried-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let elf = dir.join("probe.elf");
    fs::write(&elf, compile("owned", &[])).unwrap();

    // Someone else's file that cannot be read, beside the output: never opened.
    let out = dir.join("out");
    fs::create_dir_all(&out).unwrap();
    let foreign = out.join("notes.txt");
    fs::write(&foreign, b"not ours").unwrap();
    mode(&foreign, 0o000);
    let run = carried_into(&elf, &out);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(out.join("probe.rs").is_file());
    let stdout = String::from_utf8(run.stdout).unwrap();
    assert!(
        stdout.contains("files (") && !stdout.contains("(0 written)"),
        "{stdout}"
    );

    // A stale segment file of its own is removed; a second run writes nothing.
    fs::write(out.join("probe.9.bin"), b"stale").unwrap();
    let run = carried_into(&elf, &out);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(!out.join("probe.9.bin").exists());
    assert!(
        String::from_utf8(run.stdout)
            .unwrap()
            .contains("(0 written)")
    );

    // A file it owns that cannot be read: refused, and nothing written.
    let fresh = dir.join("fresh");
    fs::create_dir_all(&fresh).unwrap();
    let unreadable = fresh.join("probe.9.bin");
    fs::write(&unreadable, b"stale").unwrap();
    mode(&unreadable, 0o000);
    let run = carried_into(&elf, &fresh);
    assert_eq!(run.status.code(), Some(1));
    let stderr = String::from_utf8(run.stderr).unwrap();
    assert!(
        stderr.contains("cannot read") && stderr.contains("probe.9.bin"),
        "{stderr}"
    );
    assert!(!fresh.join("probe.rs").exists(), "nothing is written");

    mode(&foreign, 0o600);
    mode(&unreadable, 0o600);
    let _ = fs::remove_dir_all(&dir);
}

// ------------------------------------------------- a program as an EXE image (TASKS item 238)

/// Runs `onbf-pack` with `args`: its exit status, standard output and standard error.
fn onbf_pack(args: &[&std::ffi::OsStr]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_onbf-pack"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// The `exe` command on `elf`, with a stack of `reserve` bytes, into `image` and `imports`.
fn exe_into(
    elf: &Path,
    image: &Path,
    imports: &Path,
    reserve: &str,
) -> (Option<i32>, String, String) {
    onbf_pack(&[
        "exe".as_ref(),
        "--input".as_ref(),
        elf.as_os_str(),
        "--output".as_ref(),
        image.as_os_str(),
        "--imports".as_ref(),
        imports.as_os_str(),
        "--name".as_ref(),
        "probe".as_ref(),
        "--stack-reserve".as_ref(),
        reserve.as_ref(),
        "--stack-commit".as_ref(),
        "0x4000".as_ref(),
        "--flags".as_ref(),
        "-C panic=abort".as_ref(),
        "--rustc-version".as_ref(),
        "1.100.0".as_ref(),
        "--rustc-commit".as_ref(),
        "58cf8f9c35b355199727627d07ae34a4e2846d67".as_ref(),
        "--llvm-version".as_ref(),
        "23.1.2".as_ref(),
    ])
}

/// A compiled program goes through the two commands: `exe` writes the image and the table of its
/// import slots, `sign-program` signs the image in the program's role, and the loader's check
/// accepts it. What either refuses leaves nothing behind.
#[test]
fn the_command_line_makes_and_signs_a_program() {
    use onbf_format::signature::Role;
    use onbf_format::{ExeManifest, Image, ParseOptions, Profile};
    use onbf_verify::{PublicKey, TrustedKey, key_id, verify_krn_block, verify_program_block};

    let dir = std::env::temp_dir().join(format!("onbf-pack-exe-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let elf = dir.join("probe.elf");
    fs::write(&elf, compile("exe", &[])).unwrap();
    let (image, imports) = (dir.join("probe.ose"), dir.join("probe.imports.rs"));

    // A stack that is no whole number of pages: refused, and neither file is there.
    let (code, _, stderr) = exe_into(&elf, &image, &imports, "0x4001");
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("a stack of 0x4001 bytes"), "{stderr}");
    assert!(!image.exists() && !imports.exists());
    // An option left out, and one of another command.
    let (code, _, stderr) = onbf_pack(&["exe".as_ref(), "--input".as_ref(), elf.as_os_str()]);
    assert_eq!(code, Some(2), "{stderr}");
    let (code, _, stderr) = onbf_pack(&["exe".as_ref(), "--key".as_ref(), elf.as_os_str()]);
    assert_eq!(code, Some(2), "{stderr}");

    let (code, stdout, stderr) = exe_into(&elf, &image, &imports, "0x100000");
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        stdout.starts_with("onbf-pack: wrote EXE ") && stdout.contains(", 0 imports, "),
        "{stdout}"
    );
    let bytes = fs::read(&image).unwrap();
    let developer = ParseOptions {
        developer_mode: true,
        ..ParseOptions::default()
    };
    let parsed = Image::parse(&bytes, developer).unwrap();
    assert_eq!(parsed.header().profile, Profile::Exe);
    let manifest = ExeManifest::decode(parsed.manifest().unwrap().stored).unwrap();
    manifest.check_against(&parsed).unwrap();
    assert_eq!(
        (manifest.stack.reserve, manifest.stack.commit),
        (0x10_0000, 0x4000)
    );
    assert_eq!(manifest.toolchain.rustc, "1.100.0");
    let table = fs::read_to_string(&imports).unwrap();
    assert!(
        table.contains("pub(crate) static PROBE: ProgramImports = ProgramImports {")
            && table.contains("    core: None,\n    imports: &[\n    ],\n"),
        "{table}"
    );
    // The same input gives the same two files.
    let (again, table_again) = (dir.join("again.ose"), dir.join("again.rs"));
    let (code, _, stderr) = exe_into(&elf, &again, &table_again, "0x100000");
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(fs::read(&again).unwrap(), bytes);
    assert_eq!(fs::read_to_string(&table_again).unwrap(), table);

    // A path given twice, however it is written, is refused before anything is read, and so is an
    // `--imports` that is there and is no table of this program. Nothing of either is written.
    let before = fs::read(&elf).unwrap();
    let dotted = dir.join(".").join("probe.elf");
    let missing = dir.join("none.ose");
    for (output, table) in [
        (&elf, &table_again),
        (&dotted, &table_again),
        (&image, &elf),
        (&missing, &missing),
        (&missing, &dir.join(".").join("none.ose")),
    ] {
        let (code, _, stderr) = exe_into(&elf, output, table, "0x100000");
        assert_eq!(code, Some(2), "{stderr}");
        assert!(stderr.contains(" are the same file, "), "{stderr}");
    }
    let notes = dir.join("notes.rs");
    fs::write(&notes, "// Someone's own file.\n").unwrap();
    let (code, _, stderr) = exe_into(&elf, &missing, &notes, "0x100000");
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("no earlier table of probe"), "{stderr}");
    assert_eq!(fs::read(&notes).unwrap(), b"// Someone's own file.\n");
    assert!(!missing.exists());
    assert_eq!(fs::read(&elf).unwrap(), before);
    assert_eq!(fs::read(&image).unwrap(), bytes);
    // Its own earlier table is replaced.
    let (code, _, stderr) = exe_into(&elf, &again, &table_again, "0x200000");
    assert_eq!(code, Some(0), "{stderr}");
    assert_ne!(fs::read(&again).unwrap(), bytes);
    // A number is digits: no sign, and no prefix alone.
    for number in ["+1048576", "-1", "0x+100000", "0x", "", "1 ", "0x100000g"] {
        let (code, _, stderr) = exe_into(&elf, &image, &imports, number);
        assert_eq!(code, Some(2), "{number}: {stderr}");
    }

    // Signing it. `sign` is the kernel's command and refuses it.
    let (key, ed, ml) = (
        dir.join("k.key"),
        dir.join("k.ed25519"),
        dir.join("k.mldsa"),
    );
    let (code, _, stderr) = onbf_pack(&[
        "keygen".as_ref(),
        "--key".as_ref(),
        key.as_os_str(),
        "--public-ed25519".as_ref(),
        ed.as_os_str(),
        "--public-mldsa".as_ref(),
        ml.as_os_str(),
        "--insecure-test-seed".as_ref(),
        "TEST-ONLY a program's key".as_ref(),
    ]);
    assert_eq!(code, Some(0), "{stderr}");
    let signed = dir.join("signed.ose");
    let sign = |command: &str, id: Option<&str>| {
        let mut args: Vec<&std::ffi::OsStr> = vec![
            command.as_ref(),
            "--input".as_ref(),
            image.as_os_str(),
            "--output".as_ref(),
            signed.as_os_str(),
            "--key".as_ref(),
            key.as_os_str(),
            "--signing-time".as_ref(),
            "1794000000".as_ref(),
        ];
        if let Some(id) = id {
            args.extend(["--id".as_ref(), id.as_ref()] as [&std::ffi::OsStr; 2]);
        }
        onbf_pack(&args)
    };
    let (code, _, stderr) = sign("sign", None);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(!signed.exists(), "{stderr}");
    let (code, _, _) = sign("sign-program", None);
    assert_eq!(code, Some(2), "--id is required");
    let (code, stdout, stderr) = sign("sign-program", Some("origin-probe"));
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        stdout.starts_with("onbf-pack: signed EXE ")
            && stdout.contains(" in the role origin-boot-program with a TEST KEY, key ID "),
        "{stdout}"
    );
    let bytes = fs::read(&signed).unwrap();
    let parsed = Image::parse(&bytes, ParseOptions::default()).unwrap();
    let ed25519: [u8; 32] = fs::read(&ed).unwrap().try_into().unwrap();
    let mldsa = fs::read(&ml).unwrap();
    let public = PublicKey {
        ed25519: &ed25519,
        mldsa: &mldsa,
    };
    let store = |role| [TrustedKey { role, key: public }];
    let block = parsed.signature_block().unwrap();
    let digest = &parsed.header().content_digest;
    assert_eq!(
        verify_program_block(block, &store(Role::BootProgram), digest),
        Ok(key_id(&public))
    );
    // A key that is trusted for the kernel alone verifies no program, and the block is no
    // kernel's.
    assert!(verify_program_block(block, &store(Role::Kernel), digest).is_err());
    assert!(verify_krn_block(block, &store(Role::Kernel), digest).is_err());
    let _ = fs::remove_dir_all(&dir);
}
