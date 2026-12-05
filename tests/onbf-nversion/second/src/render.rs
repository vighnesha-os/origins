//! The verdict text of `VERDICT.md` §3, stage by stage.

use std::fmt::Write as _;

use crate::Refusal;
use crate::bytes::hex;
use crate::container::{self, Image, kind};
use crate::manifest::{self, Manifest, Program, Toolchain};
use crate::merkle;
use crate::relocs;
use crate::sha2::sha256;
use crate::sigblock::{self, Context, Entry};

/// The stages of the image modes, in order (VERDICT.md §4).
const STAGES: [&str; 8] = [
    "structure",
    "digest",
    "sigblock",
    "binding",
    "integrity",
    "ocbor",
    "manifest",
    "relocs",
];

/// The verdict on `input` in `mode` (VERDICT.md §2).
pub fn render(input: &[u8], mode: &str) -> String {
    let mut out = String::new();
    let kind = match parse_mode(mode) {
        Some(k) => k,
        None => return "mode unknown\n".to_owned(),
    };
    out.push_str("onbf-verdict 1\n");
    let _ = writeln!(out, "mode {mode}");
    match kind {
        Mode::Image { nested } => image(&mut out, input, nested),
        Mode::Manifest(p) => match manifest::decode(input) {
            Ok(top) => {
                out.push_str("ocbor ok\n");
                match manifest::schema(&top, p) {
                    Ok(m) => manifest_lines(&mut out, &m),
                    Err(r) => refused(&mut out, "manifest", r),
                }
            }
            Err(r) => {
                refused(&mut out, "ocbor", r);
                out.push_str("manifest skipped\n");
            }
        },
        Mode::Sigblock => match sigblock::parse(input, None) {
            Ok(entries) => sigblock_lines(&mut out, &entries),
            Err(r) => refused(&mut out, "sigblock", r),
        },
        Mode::Merkle => {
            let t = merkle::tree(input);
            let store = if t.blocks == 0 {
                "-".to_owned()
            } else {
                hex(&sha256(&[&t.store]))
            };
            let _ = writeln!(
                out,
                "merkle ok content_size={} levels={} blocks={} root={} store_sha256={store}",
                input.len(),
                t.levels,
                t.blocks,
                hex(&t.root)
            );
        }
    }
    // The result line (VERDICT.md §3.2): accepted when no stage was refused.
    let refused_any = out.lines().any(|l| l.split(' ').nth(1) == Some("refused"));
    out.push_str(if refused_any {
        "result refused\n"
    } else {
        "result accepted\n"
    });
    out.push_str("end\n");
    out
}

enum Mode {
    Image { nested: bool },
    Manifest(u16),
    Sigblock,
    Merkle,
}

fn parse_mode(mode: &str) -> Option<Mode> {
    Some(match mode {
        "image" => Mode::Image { nested: false },
        "nested" => Mode::Image { nested: true },
        "sigblock" => Mode::Sigblock,
        "merkle" => Mode::Merkle,
        _ => {
            let p = mode.strip_prefix("manifest-")?;
            // Exactly one decimal digit, 1–8: no sign, no leading zero.
            match p.as_bytes() {
                [d @ b'1'..=b'8'] => Mode::Manifest(u16::from(d.saturating_sub(b'0'))),
                _ => return None,
            }
        }
    })
}

fn refused(out: &mut String, stage: &str, r: Refusal) {
    let _ = writeln!(out, "{stage} refused # {}", r.0);
}

/// Every stage after `from` (exclusive), rendered `skipped`.
fn skip_after(out: &mut String, from: &str) {
    let mut after = false;
    for s in STAGES {
        if after {
            let _ = writeln!(out, "{s} skipped");
        }
        if s == from {
            after = true;
        }
    }
}

fn image(out: &mut String, file: &[u8], nested: bool) {
    // structure
    let img = match container::parse(file, nested) {
        Ok(img) => img,
        Err(r) => {
            refused(out, "structure", r);
            return skip_after(out, "structure");
        }
    };
    structure_lines(out, &img);
    // digest
    match container::digest_matches(file, &img) {
        Ok(true) => out.push_str("digest ok\n"),
        Ok(false) => {
            refused(out, "digest", Refusal("D1"));
            return skip_after(out, "digest");
        }
        Err(r) => {
            refused(out, "digest", r);
            return skip_after(out, "digest");
        }
    }
    // sigblock, then binding
    let h = &img.header;
    if h.sig_offset == 0 {
        out.push_str("sigblock none\nbinding none\n");
    } else {
        let block = crate::bytes::range(file, h.sig_offset, h.sig_size, "L3");
        let entries = match block.and_then(|b| sigblock::parse(b, Some(h.profile))) {
            Ok(entries) => {
                sigblock_lines(out, &entries);
                entries
            }
            Err(r) => {
                refused(out, "sigblock", r);
                return skip_after(out, "sigblock");
            }
        };
        let ctx = Context {
            profile: h.profile,
            content_digest: &h.content_digest,
        };
        match sigblock::binding(&entries, ctx) {
            Ok(()) => out.push_str("binding ok\n"),
            Err(r) => {
                refused(out, "binding", r);
                return skip_after(out, "binding");
            }
        }
    }
    // integrity
    match integrity(file, &img) {
        Ok(lines) => {
            out.push_str("integrity ok\n");
            out.push_str(&lines);
        }
        Err(r) => {
            refused(out, "integrity", r);
            return skip_after(out, "integrity");
        }
    }
    // ocbor: the manifest's encoding
    let top = img
        .sections
        .iter()
        .find(|s| s.kind == kind::MANIFEST)
        .ok_or(Refusal("T1"))
        .and_then(|s| container::stored(file, s))
        .and_then(manifest::decode);
    let top = match top {
        Ok(top) => {
            out.push_str("ocbor ok\n");
            top
        }
        Err(r) => {
            refused(out, "ocbor", r);
            return skip_after(out, "ocbor");
        }
    };
    // manifest: its schema, with its cross-checks
    let parsed =
        manifest::schema(&top, h.profile).and_then(|m| manifest::cross(file, &img, &m).map(|()| m));
    match parsed {
        Ok(m) => manifest_lines(out, &m),
        Err(r) => {
            refused(out, "manifest", r);
            return skip_after(out, "manifest");
        }
    }
    // relocs
    match img.sections.iter().find(|s| s.kind == kind::RELOCS) {
        None => out.push_str("relocs none\n"),
        Some(s) if s.compression != 0 => out.push_str("relocs unchecked\n"),
        Some(s) => match container::stored(file, s).and_then(|c| relocs::slots(c, &img)) {
            Ok(slots) => {
                let _ = writeln!(
                    out,
                    "relocs ok slots={} slots_sha256={}",
                    slots.count,
                    hex(&slots.sha256)
                );
            }
            Err(r) => refused(out, "relocs", r),
        },
    }
}

fn structure_lines(out: &mut String, img: &Image) {
    let h = &img.header;
    let _ = writeln!(
        out,
        "structure ok minor={} profile={} sections={} sig_offset={} sig_size={} content_digest={}",
        h.minor,
        h.profile,
        h.section_count,
        h.sig_offset,
        h.sig_size,
        hex(&h.content_digest)
    );
    for (i, s) in img.sections.iter().enumerate() {
        let _ = writeln!(
            out,
            "section {i} kind={} flags={} file_offset={} stored_size={} content_size={} mem_offset={} mem_size={} compression={} integrity={} merkle_index={} digest={}",
            s.kind,
            s.flags,
            s.file_offset,
            s.stored_size,
            s.content_size,
            s.mem_offset,
            s.mem_size,
            s.compression,
            s.integrity,
            s.merkle_index,
            hex(&s.digest)
        );
    }
}

/// The `integrity` stage (VERDICT.md §4.5): its detail lines, or a refusal.
fn integrity(file: &[u8], img: &Image) -> Result<String, Refusal> {
    let mut lines = String::new();
    for (i, s) in img.sections.iter().enumerate() {
        let how = match (s.integrity, s.compression) {
            (0 | 1, 1) => "unchecked".to_owned(),
            (0, _) => {
                let content = container::stored(file, s)?;
                if sha256(&[content]) != s.digest {
                    return Err(Refusal("I0"));
                }
                "sha256".to_owned()
            }
            (1, _) => {
                let content = container::stored(file, s)?;
                let t = merkle::tree(content);
                if t.root != s.digest {
                    return Err(Refusal("I1"));
                }
                if t.blocks > 0 {
                    let index = usize::try_from(s.merkle_index).map_err(|_| Refusal("I1"))?;
                    let store = img.sections.get(index).ok_or(Refusal("I1"))?;
                    if container::stored(file, store)? != t.store.as_slice() {
                        return Err(Refusal("I1"));
                    }
                }
                format!("merkle levels={} blocks={}", t.levels, t.blocks)
            }
            (2, _) => "store".to_owned(),
            _ => "parent".to_owned(),
        };
        let _ = writeln!(lines, "integrity {i} {how}");
    }
    Ok(lines)
}

fn sigblock_lines(out: &mut String, entries: &[Entry]) {
    let _ = writeln!(out, "sigblock ok entries={}", entries.len());
    for (i, e) in entries.iter().enumerate() {
        let _ = writeln!(
            out,
            "entry {i} role={} suite={} key_id={} profile={} content_digest={} id={} version={} signing_time={} statement={} sig_ed25519={} sig_mldsa={}",
            e.role,
            e.suite,
            hex(&e.key_id),
            e.profile,
            hex(&e.content_digest),
            hex(e.id.as_bytes()),
            hex(e.version.as_bytes()),
            e.signing_time,
            hex(&sha256(&[&e.statement])),
            hex(&e.sig_ed25519),
            hex(&sha256(&[&e.sig_mldsa]))
        );
    }
}

fn toolchain_fields(t: &Toolchain) -> String {
    format!(
        "rustc={} rustc_commit={} llvm={} flags_digest={}",
        hex(t.rustc.as_bytes()),
        hex(t.rustc_commit.as_bytes()),
        hex(t.llvm.as_bytes()),
        hex(&t.flags_digest)
    )
}

fn program_fields(p: &Program) -> String {
    format!(
        "build_id={} {} cpu_features={} shstk={} ibt={} entry={}",
        hex(&p.build_id),
        toolchain_fields(&p.toolchain),
        p.cpu_features,
        u8::from(p.shstk),
        u8::from(p.ibt),
        p.entry
    )
}

fn manifest_lines(out: &mut String, m: &Manifest) {
    match m {
        Manifest::Schema => out.push_str("manifest ok schema=1\n"),
        Manifest::Exe(e) => {
            let _ = writeln!(
                out,
                "manifest ok schema=1 {} abi={},{} image_span={} stack_reserve={} stack_commit={}",
                program_fields(&e.program),
                e.abi.0,
                e.abi.1,
                e.image_span,
                e.stack_reserve,
                e.stack_commit
            );
        }
        Manifest::Krn(k) => {
            let _ = writeln!(
                out,
                "manifest ok schema=1 {} boot_info_abi={},{}",
                program_fields(&k.program),
                k.boot_info_abi.0,
                k.boot_info_abi.1
            );
        }
        Manifest::Sym(s) => {
            let tc = s
                .toolchain
                .as_ref()
                .map_or_else(|| "toolchain=none".to_owned(), toolchain_fields);
            let _ = writeln!(
                out,
                "manifest ok schema=1 build_id={} {tc}",
                hex(&s.build_id)
            );
            for (index, name) in &s.dwarf {
                let _ = writeln!(out, "dwarf {index} {}", hex(name.as_bytes()));
            }
        }
    }
}
