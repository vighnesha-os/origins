//! The KRN and EXE manifests (`docs/spec/ONBF-manifest-keys.md`, owner decisions K1–K4; errata
//! EX3 to EX7).
//!
//! Per ONBF-R1, decode a manifest only after its section's SHA-256 has been checked
//! ([`crate::Section::verify_sha256`]) and the image's content digest and signature have
//! verified.

use crate::header::Profile;
use crate::image::Image;
use crate::ocbor::{self, Cursor, Item, OcborError};
use crate::section::{Flags, Kind, MAX_IMAGE_SPAN, PAGE_SIZE};

/// A manifest field: a top-level key, and a sub-key inside a nested map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldPath {
    /// Top-level key.
    pub key: u64,
    /// Key inside a nested map (`toolchain`, `cet`, `stack`), if any.
    pub sub: Option<u64>,
}

const fn top(key: u64) -> FieldPath {
    FieldPath { key, sub: None }
}
const fn nested(key: u64, sub: u64) -> FieldPath {
    FieldPath {
        key,
        sub: Some(sub),
    }
}

/// Why a manifest was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestError {
    /// The bytes are not valid OCBOR-1.
    Ocbor(OcborError),
    /// The top-level item is not a map.
    NotAMap,
    /// `schema` (key 0) is not 1.
    UnsupportedSchema(u64),
    /// A key below 1000 that the registry does not define for the profile.
    UnknownKey(FieldPath),
    /// A key the registry reserves by name for EXE, and whose content is not defined yet: "not
    /// supported" (errata EX3). Unlike an unknown key, it says that the image may be newer than
    /// this reader.
    KeyNotSupported(FieldPath),
    /// A required key is absent.
    MissingKey(FieldPath),
    /// A field has the wrong CBOR type.
    WrongType(FieldPath),
    /// A field has the right type but an invalid value (length, range or characters).
    InvalidValue(FieldPath),
    /// `cpu_features` sets a reserved bit (6–63).
    ReservedFeatureBits(u64),
    /// `cet.ibt` is `true`; IBT stays off until stable `rustc` can emit ENDBR64.
    IbtNotSupported,
    /// The image is not a KRN image.
    NotKrn,
    /// The image is not an EXE image.
    NotExe,
    /// `build_id` is not the SHA-256 of the image's SEGMENT contents.
    BuildId,
    /// A SEGMENT ends past `image_span`.
    SegmentPastSpan {
        /// Where it ends.
        end: u64,
        /// `image_span`.
        span: u64,
    },
    /// `entry` is not inside the content of a readable, executable SEGMENT.
    EntryNotExecutable(u64),
}

impl From<OcborError> for ManifestError {
    fn from(e: OcborError) -> Self {
        Self::Ocbor(e)
    }
}

/// Required CPU features beyond `x86-64-v3` (key 3; registry bits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuFeatures(pub u64);

impl CpuFeatures {
    /// AVX-512 Foundation.
    pub const AVX512F: u64 = 1 << 0;
    /// AVX10, version 2 or later.
    pub const AVX10_2: u64 = 1 << 1;
    /// Advanced Performance Extensions.
    pub const APX: u64 = 1 << 2;
    /// SHA-NI.
    pub const SHA: u64 = 1 << 3;
    /// Galois Field New Instructions.
    pub const GFNI: u64 = 1 << 4;
    /// Vector AES.
    pub const VAES: u64 = 1 << 5;
    /// Every bit the registry defines.
    pub const KNOWN: u64 = 0x3F;
}

/// CET settings (key 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cet {
    /// Shadow stack.
    pub shstk: bool,
    /// Indirect-branch tracking; always `false` in v1.
    pub ibt: bool,
}

/// Build provenance (key 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toolchain<'a> {
    /// `rustc` release, such as `1.99.1`.
    pub rustc: &'a str,
    /// `rustc` commit hash: 40 lowercase hex digits.
    pub rustc_commit: &'a str,
    /// LLVM version.
    pub llvm: &'a str,
    /// SHA-256 of the canonical compiler and linker flags.
    pub flags_digest: [u8; 32],
}

/// A decoded KRN manifest. Every field is required.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KrnManifest<'a> {
    /// SHA-256 of all SEGMENT contents in table order (key 1).
    pub build_id: [u8; 32],
    /// Build provenance (key 2).
    pub toolchain: Toolchain<'a>,
    /// Required CPU features (key 3).
    pub cpu_features: CpuFeatures,
    /// CET settings (key 4).
    pub cet: Cet,
    /// Entry point RVA (key 5).
    pub entry: u64,
    /// Boot-info ABI `(major, minor)` (key 24).
    pub boot_info_abi: (u16, u16),
}

/// The first thread's stack (key 8), in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stack {
    /// Address space.
    pub reserve: u64,
    /// What is committed when the process is made; at most `reserve`.
    pub commit: u64,
}

/// A decoded EXE manifest (errata EX3). Every field is required.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExeManifest<'a> {
    /// SHA-256 of all SEGMENT contents in table order (key 1).
    pub build_id: [u8; 32],
    /// Build provenance (key 2).
    pub toolchain: Toolchain<'a>,
    /// Required CPU features (key 3).
    pub cpu_features: CpuFeatures,
    /// CET settings (key 4).
    pub cet: Cet,
    /// Entry point RVA (key 5).
    pub entry: u64,
    /// The userspace ABI `(major, minor)` the image was built against (key 6).
    pub abi: (u16, u16),
    /// Bytes of address space the image takes, from RVA 0 (key 7).
    pub image_span: u64,
    /// The first thread's stack (key 8).
    pub stack: Stack,
}

const KEY_SCHEMA: u64 = 0;
const KEY_BUILD_ID: u64 = 1;
const KEY_TOOLCHAIN: u64 = 2;
const KEY_CPU_FEATURES: u64 = 3;
const KEY_CET: u64 = 4;
const KEY_ENTRY: u64 = 5;
const KEY_ABI: u64 = 6;
const KEY_IMAGE_SPAN: u64 = 7;
const KEY_STACK: u64 = 8;
const KEY_TLS: u64 = 9;
const KEY_DEPS: u64 = 10;
const KEY_CAPABILITIES: u64 = 11;
const KEY_BOOT_INFO_ABI: u64 = 24;
/// Keys at or above this are optional extensions (§5).
const FIRST_EXTENSION: u64 = 1000;

fn uint(c: &mut Cursor<'_>, path: FieldPath) -> Result<u64, ManifestError> {
    match c.next_item()? {
        Item::Unsigned(v) => Ok(v),
        other => {
            c.skip_contents(other)?;
            Err(ManifestError::WrongType(path))
        }
    }
}

fn digest32(c: &mut Cursor<'_>, path: FieldPath) -> Result<[u8; 32], ManifestError> {
    match c.next_item()? {
        Item::Bytes(b) => b.try_into().map_err(|_| ManifestError::InvalidValue(path)),
        _ => Err(ManifestError::WrongType(path)),
    }
}

/// A text field restricted to printable ASCII, which is trivially NFC (§5).
fn ascii_text<'a>(c: &mut Cursor<'a>, path: FieldPath) -> Result<&'a str, ManifestError> {
    match c.next_item()? {
        Item::Text(t) if !t.is_empty() && t.bytes().all(|b| (0x20..=0x7E).contains(&b)) => Ok(t),
        Item::Text(_) => Err(ManifestError::InvalidValue(path)),
        _ => Err(ManifestError::WrongType(path)),
    }
}

fn map_len(c: &mut Cursor<'_>, path: FieldPath) -> Result<u64, ManifestError> {
    match c.next_item()? {
        Item::Map(n) => Ok(n),
        other => {
            c.skip_contents(other)?;
            Err(ManifestError::WrongType(path))
        }
    }
}

/// Reads the key of the next map entry; validation guarantees it is an unsigned integer.
fn key(c: &mut Cursor<'_>) -> Result<u64, ManifestError> {
    match c.next_item()? {
        Item::Unsigned(k) => Ok(k),
        _ => Err(ManifestError::NotAMap),
    }
}

/// Skips one value (an extension's value, for example).
fn skip_value(c: &mut Cursor<'_>) -> Result<(), ManifestError> {
    let item = c.next_item()?;
    c.skip_contents(item)?;
    Ok(())
}

fn decode_toolchain<'a>(c: &mut Cursor<'a>) -> Result<Toolchain<'a>, ManifestError> {
    let n = map_len(c, top(KEY_TOOLCHAIN))?;
    let (mut rustc, mut commit, mut llvm, mut flags) = (None, None, None, None);
    for _ in 0..n {
        let sub = key(c)?;
        let path = nested(KEY_TOOLCHAIN, sub);
        match sub {
            0 => rustc = Some(ascii_text(c, path)?),
            1 => {
                let t = ascii_text(c, path)?;
                let hex = t.len() == 40
                    && t.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
                if !hex {
                    return Err(ManifestError::InvalidValue(path));
                }
                commit = Some(t);
            }
            2 => llvm = Some(ascii_text(c, path)?),
            3 => flags = Some(digest32(c, path)?),
            s if s >= FIRST_EXTENSION => skip_value(c)?,
            _ => return Err(ManifestError::UnknownKey(path)),
        }
    }
    let missing = |sub| ManifestError::MissingKey(nested(KEY_TOOLCHAIN, sub));
    Ok(Toolchain {
        rustc: rustc.ok_or(missing(0))?,
        rustc_commit: commit.ok_or(missing(1))?,
        llvm: llvm.ok_or(missing(2))?,
        flags_digest: flags.ok_or(missing(3))?,
    })
}

fn bool_field(c: &mut Cursor<'_>, path: FieldPath) -> Result<bool, ManifestError> {
    match c.next_item()? {
        Item::Bool(b) => Ok(b),
        other => {
            c.skip_contents(other)?;
            Err(ManifestError::WrongType(path))
        }
    }
}

fn decode_cet(c: &mut Cursor<'_>) -> Result<Cet, ManifestError> {
    let n = map_len(c, top(KEY_CET))?;
    let (mut shstk, mut ibt) = (None, None);
    for _ in 0..n {
        let sub = key(c)?;
        let path = nested(KEY_CET, sub);
        match sub {
            0 => shstk = Some(bool_field(c, path)?),
            1 => ibt = Some(bool_field(c, path)?),
            s if s >= FIRST_EXTENSION => skip_value(c)?,
            _ => return Err(ManifestError::UnknownKey(path)),
        }
    }
    let cet = Cet {
        shstk: shstk.ok_or(ManifestError::MissingKey(nested(KEY_CET, 0)))?,
        ibt: ibt.ok_or(ManifestError::MissingKey(nested(KEY_CET, 1)))?,
    };
    if cet.ibt {
        return Err(ManifestError::IbtNotSupported);
    }
    Ok(cet)
}

fn decode_version_pair(c: &mut Cursor<'_>, path: FieldPath) -> Result<(u16, u16), ManifestError> {
    match c.next_item()? {
        Item::Array(2) => {}
        other => {
            c.skip_contents(other)?;
            return Err(ManifestError::WrongType(path));
        }
    }
    let major = uint(c, path)?;
    let minor = uint(c, path)?;
    let narrow = |v: u64| u16::try_from(v).map_err(|_| ManifestError::InvalidValue(path));
    Ok((narrow(major)?, narrow(minor)?))
}

/// A size in bytes that is not zero, a multiple of a page and at most 2 GiB.
fn pages(c: &mut Cursor<'_>, path: FieldPath) -> Result<u64, ManifestError> {
    let bytes = uint(c, path)?;
    if bytes == 0 || !bytes.is_multiple_of(PAGE_SIZE) || bytes > MAX_IMAGE_SPAN {
        return Err(ManifestError::InvalidValue(path));
    }
    Ok(bytes)
}

fn decode_stack(c: &mut Cursor<'_>) -> Result<Stack, ManifestError> {
    let n = map_len(c, top(KEY_STACK))?;
    let (mut reserve, mut commit) = (None, None);
    for _ in 0..n {
        let sub = key(c)?;
        let path = nested(KEY_STACK, sub);
        match sub {
            0 => reserve = Some(pages(c, path)?),
            1 => commit = Some(pages(c, path)?),
            s if s >= FIRST_EXTENSION => skip_value(c)?,
            _ => return Err(ManifestError::UnknownKey(path)),
        }
    }
    let stack = Stack {
        reserve: reserve.ok_or(ManifestError::MissingKey(nested(KEY_STACK, 0)))?,
        commit: commit.ok_or(ManifestError::MissingKey(nested(KEY_STACK, 1)))?,
    };
    if stack.commit > stack.reserve {
        return Err(ManifestError::InvalidValue(nested(KEY_STACK, 1)));
    }
    Ok(stack)
}

/// Keys 0 to 5, which have the same meaning and the same checks in KRN and EXE (K1; errata EX7).
#[derive(Default)]
struct Shared<'a> {
    schema: bool,
    build_id: Option<[u8; 32]>,
    toolchain: Option<Toolchain<'a>>,
    cpu_features: Option<CpuFeatures>,
    cet: Option<Cet>,
    entry: Option<u64>,
}

impl<'a> Shared<'a> {
    /// Reads the value of key `k`, if it is one of these. `false` leaves it unread.
    fn take(&mut self, k: u64, c: &mut Cursor<'a>) -> Result<bool, ManifestError> {
        let path = top(k);
        match k {
            KEY_SCHEMA => {
                let v = uint(c, path)?;
                if v != 1 {
                    return Err(ManifestError::UnsupportedSchema(v));
                }
                self.schema = true;
            }
            KEY_BUILD_ID => self.build_id = Some(digest32(c, path)?),
            KEY_TOOLCHAIN => self.toolchain = Some(decode_toolchain(c)?),
            KEY_CPU_FEATURES => {
                let bits = uint(c, path)?;
                if bits & !CpuFeatures::KNOWN != 0 {
                    return Err(ManifestError::ReservedFeatureBits(
                        bits & !CpuFeatures::KNOWN,
                    ));
                }
                self.cpu_features = Some(CpuFeatures(bits));
            }
            KEY_CET => self.cet = Some(decode_cet(c)?),
            KEY_ENTRY => self.entry = Some(uint(c, path)?),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Fails unless key 0 was there; the other keys' absence is each field's own.
    fn schema_there(&self) -> Result<(), ManifestError> {
        self.schema.then_some(()).ok_or(missing(KEY_SCHEMA))
    }
}

const fn missing(k: u64) -> ManifestError {
    ManifestError::MissingKey(top(k))
}

/// Validates `bytes` as OCBOR-1 and opens its top-level map: a cursor on the first key, and how
/// many entries follow.
fn open(bytes: &[u8]) -> Result<(Cursor<'_>, u64), ManifestError> {
    ocbor::validate(bytes)?;
    let mut c = Cursor::new(bytes);
    match c.next_item()? {
        Item::Map(n) => Ok((c, n)),
        _ => Err(ManifestError::NotAMap),
    }
}

/// Whether `entry` lies inside the content, not the zero-filled tail, of a SEGMENT of `image`
/// that is readable and executable (errata A4).
fn entry_in_code(entry: u64, image: &Image<'_>) -> Result<(), ManifestError> {
    let in_code = image.sections().any(|s| {
        let e = &s.entry;
        e.kind() == Kind::Segment
            && e.flags.has(Flags::READ | Flags::EXECUTE)
            && entry >= e.mem_offset
            && e.mem_offset
                .checked_add(e.content_size)
                .is_some_and(|end| entry < end)
    });
    if in_code {
        Ok(())
    } else {
        Err(ManifestError::EntryNotExecutable(entry))
    }
}

impl<'a> KrnManifest<'a> {
    /// Validates `bytes` as OCBOR-1 and decodes the KRN schema.
    pub fn decode(bytes: &'a [u8]) -> Result<Self, ManifestError> {
        let (mut c, n) = open(bytes)?;
        let mut shared = Shared::default();
        let mut boot_info_abi = None;
        for _ in 0..n {
            let k = key(&mut c)?;
            if shared.take(k, &mut c)? {
                continue;
            }
            match k {
                KEY_BOOT_INFO_ABI => boot_info_abi = Some(decode_version_pair(&mut c, top(k))?),
                k if k >= FIRST_EXTENSION => skip_value(&mut c)?,
                _ => return Err(ManifestError::UnknownKey(top(k))),
            }
        }
        shared.schema_there()?;
        Ok(Self {
            build_id: shared.build_id.ok_or(missing(KEY_BUILD_ID))?,
            toolchain: shared.toolchain.ok_or(missing(KEY_TOOLCHAIN))?,
            cpu_features: shared.cpu_features.ok_or(missing(KEY_CPU_FEATURES))?,
            cet: shared.cet.ok_or(missing(KEY_CET))?,
            entry: shared.entry.ok_or(missing(KEY_ENTRY))?,
            boot_info_abi: boot_info_abi.ok_or(missing(KEY_BOOT_INFO_ABI))?,
        })
    }

    /// Checks the manifest against the image it came from: the image is KRN, and `entry`
    /// lies inside the content (not the zero-filled tail) of a SEGMENT that is readable and
    /// executable.
    pub fn check_against(&self, image: &Image<'_>) -> Result<(), ManifestError> {
        if image.header().profile != Profile::Krn {
            return Err(ManifestError::NotKrn);
        }
        entry_in_code(self.entry, image)
    }
}

impl<'a> ExeManifest<'a> {
    /// Validates `bytes` as OCBOR-1 and decodes the EXE schema (errata EX3 to EX7).
    pub fn decode(bytes: &'a [u8]) -> Result<Self, ManifestError> {
        let (mut c, n) = open(bytes)?;
        let mut shared = Shared::default();
        let (mut abi, mut image_span, mut stack) = (None, None, None);
        for _ in 0..n {
            let k = key(&mut c)?;
            if shared.take(k, &mut c)? {
                continue;
            }
            match k {
                KEY_ABI => abi = Some(decode_version_pair(&mut c, top(k))?),
                KEY_IMAGE_SPAN => image_span = Some(pages(&mut c, top(k))?),
                KEY_STACK => stack = Some(decode_stack(&mut c)?),
                KEY_TLS | KEY_DEPS | KEY_CAPABILITIES => {
                    return Err(ManifestError::KeyNotSupported(top(k)));
                }
                k if k >= FIRST_EXTENSION => skip_value(&mut c)?,
                _ => return Err(ManifestError::UnknownKey(top(k))),
            }
        }
        shared.schema_there()?;
        Ok(Self {
            build_id: shared.build_id.ok_or(missing(KEY_BUILD_ID))?,
            toolchain: shared.toolchain.ok_or(missing(KEY_TOOLCHAIN))?,
            cpu_features: shared.cpu_features.ok_or(missing(KEY_CPU_FEATURES))?,
            cet: shared.cet.ok_or(missing(KEY_CET))?,
            entry: shared.entry.ok_or(missing(KEY_ENTRY))?,
            abi: abi.ok_or(missing(KEY_ABI))?,
            image_span: image_span.ok_or(missing(KEY_IMAGE_SPAN))?,
            stack: stack.ok_or(missing(KEY_STACK))?,
        })
    }

    /// Checks the manifest against the image it came from: the image is EXE, `entry` lies in its
    /// code as a KRN's does, and every SEGMENT ends at or below `image_span` (errata EX3).
    /// `build_id` is [`Self::check_build_id`]'s: this crate computes no digest itself.
    pub fn check_against(&self, image: &Image<'_>) -> Result<(), ManifestError> {
        if image.header().profile != Profile::Exe {
            return Err(ManifestError::NotExe);
        }
        for s in image.sections() {
            let e = &s.entry;
            let end = e.mem_offset.saturating_add(e.mem_size);
            if e.kind() == Kind::Segment && end > self.image_span {
                return Err(ManifestError::SegmentPastSpan {
                    end,
                    span: self.image_span,
                });
            }
        }
        entry_in_code(self.entry, image)
    }

    /// Checks `build_id` against the contents of every SEGMENT of `image`, in table order. The
    /// digest comes from the caller: `sha256` hashes the parts it is given, one after another.
    pub fn check_build_id<'i>(
        &self,
        image: &Image<'i>,
        sha256: impl FnOnce(&mut dyn Iterator<Item = &'i [u8]>) -> [u8; 32],
    ) -> Result<(), ManifestError> {
        let mut contents = image
            .sections()
            .filter(|s| s.entry.kind() == Kind::Segment)
            .map(|s| s.stored);
        if sha256(&mut contents) == self.build_id {
            Ok(())
        } else {
            Err(ManifestError::BuildId)
        }
    }
}
