//! OCBOR-1 (ONBF §5): RFC 8949's core deterministic encoding, restricted further. Rules O1–O8 of
//! `VERDICT.md` §4.6, which also bind the signature block's maps (§7.1).
//!
//! The decoder recurses once per nested container, and refuses a container deeper than 16 before
//! it recurses, so its depth is bounded by the specification's limit, never by the input.

use crate::Refusal;

/// The deepest a container may sit: the outermost is depth 1 (R5).
const MAX_DEPTH: u32 = 16;
/// The most elements (array) or pairs (map) a container may hold (R5).
const MAX_ITEMS: u64 = 65_536;
/// The longest text string, in bytes (§5; reading A18).
const MAX_TEXT: u64 = 65_536;
/// The first extension key: keys from here up are optional and skipped (§5).
pub(crate) const FIRST_EXTENSION_KEY: u64 = 1000;

/// One decoded data item, with where its encoding lies in the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub(crate) value: Value,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    Uint(u64),
    /// A negative integer, −1 − n.
    Nint(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Item>),
    /// A map, its keys unsigned and strictly ascending (O5).
    Map(Vec<(u64, Item)>),
    Bool(bool),
    Null,
}

impl Item {
    pub(crate) fn uint(&self) -> Option<u64> {
        match self.value {
            Value::Uint(v) => Some(v),
            _ => None,
        }
    }

    pub(crate) fn bytes(&self) -> Option<&[u8]> {
        match &self.value {
            Value::Bytes(b) => Some(b),
            _ => None,
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        match &self.value {
            Value::Text(t) => Some(t),
            _ => None,
        }
    }

    pub(crate) fn array(&self) -> Option<&[Item]> {
        match &self.value {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }

    pub(crate) fn map(&self) -> Option<&[(u64, Item)]> {
        match &self.value {
            Value::Map(m) => Some(m),
            _ => None,
        }
    }

    pub(crate) fn boolean(&self) -> Option<bool> {
        match self.value {
            Value::Bool(b) => Some(b),
            _ => None,
        }
    }
}

/// Decodes `input` as exactly one OCBOR-1 data item (O1).
pub(crate) fn decode(input: &[u8]) -> Result<Item, Refusal> {
    let mut d = Decoder { b: input, pos: 0 };
    let item = d.item(0)?;
    if d.pos != input.len() {
        return Err(Refusal("O1"));
    }
    Ok(item)
}

struct Decoder<'a> {
    b: &'a [u8],
    pos: usize,
}

impl Decoder<'_> {
    fn byte(&mut self) -> Result<u8, Refusal> {
        let v = *self.b.get(self.pos).ok_or(Refusal("O1"))?;
        self.pos = self.pos.checked_add(1).ok_or(Refusal("O1"))?;
        Ok(v)
    }

    fn take(&mut self, len: u64) -> Result<&[u8], Refusal> {
        let len = usize::try_from(len).map_err(|_| Refusal("O1"))?;
        let end = self.pos.checked_add(len).ok_or(Refusal("O1"))?;
        let s = self.b.get(self.pos..end).ok_or(Refusal("O1"))?;
        self.pos = end;
        Ok(s)
    }

    /// The argument of a head whose initial byte was `ib` (major type 0–6), in its shortest form
    /// (O3).
    fn argument(&mut self, ib: u8) -> Result<u64, Refusal> {
        let ai = ib & 0x1f;
        let (value, minimum) = match ai {
            0..=23 => return Ok(u64::from(ai)),
            24 => (u64::from(self.byte()?), 24),
            25 => {
                let s = self.take(2)?;
                let a: [u8; 2] = s.try_into().map_err(|_| Refusal("O1"))?;
                (u64::from(u16::from_be_bytes(a)), 0x100)
            }
            26 => {
                let s = self.take(4)?;
                let a: [u8; 4] = s.try_into().map_err(|_| Refusal("O1"))?;
                (u64::from(u32::from_be_bytes(a)), 0x1_0000)
            }
            27 => {
                let s = self.take(8)?;
                let a: [u8; 8] = s.try_into().map_err(|_| Refusal("O1"))?;
                (u64::from_be_bytes(a), 0x1_0000_0000)
            }
            // 28–30 are reserved; 31 is an indefinite length or a break (O2).
            _ => return Err(Refusal("O2")),
        };
        if value < minimum {
            return Err(Refusal("O3"));
        }
        Ok(value)
    }

    /// One data item, inside a container at depth `depth` (0 at the top).
    fn item(&mut self, depth: u32) -> Result<Item, Refusal> {
        let start = self.pos;
        let ib = self.byte()?;
        let major = ib >> 5;
        let value = match major {
            0 => Value::Uint(self.argument(ib)?),
            1 => Value::Nint(self.argument(ib)?),
            2 => {
                let len = self.argument(ib)?;
                Value::Bytes(self.take(len)?.to_vec())
            }
            3 => {
                let len = self.argument(ib)?;
                if len > MAX_TEXT {
                    return Err(Refusal("O4"));
                }
                let raw = self.take(len)?;
                let text = std::str::from_utf8(raw).map_err(|_| Refusal("O4"))?;
                Value::Text(text.to_owned())
            }
            4 => {
                let count = self.container(ib, depth)?;
                let mut items = Vec::new();
                let mut left = count;
                while left > 0 {
                    items.push(self.item(depth.saturating_add(1))?);
                    left = left.saturating_sub(1);
                }
                Value::Array(items)
            }
            5 => {
                let count = self.container(ib, depth)?;
                let mut pairs: Vec<(u64, Item)> = Vec::new();
                let mut left = count;
                while left > 0 {
                    let kb = self.byte()?;
                    if kb >> 5 != 0 {
                        return Err(Refusal("O5"));
                    }
                    let key = self.argument(kb)?;
                    if let Some((last, _)) = pairs.last()
                        && key <= *last
                    {
                        return Err(Refusal("O5"));
                    }
                    let value = self.item(depth.saturating_add(1))?;
                    pairs.push((key, value));
                    left = left.saturating_sub(1);
                }
                Value::Map(pairs)
            }
            // Tags (O2).
            6 => return Err(Refusal("O2")),
            // Major type 7: only false, true and null, in their one-byte form (O2).
            _ => match ib & 0x1f {
                20 => Value::Bool(false),
                21 => Value::Bool(true),
                22 => Value::Null,
                _ => return Err(Refusal("O2")),
            },
        };
        Ok(Item {
            value,
            start,
            end: self.pos,
        })
    }

    /// The count of a container opened at `depth`, checked against the depth and item limits.
    fn container(&mut self, ib: u8, depth: u32) -> Result<u64, Refusal> {
        if depth.saturating_add(1) > MAX_DEPTH {
            return Err(Refusal("O6"));
        }
        let count = self.argument(ib)?;
        if count > MAX_ITEMS {
            return Err(Refusal("O7"));
        }
        Ok(count)
    }
}

/// A map's fields, checked against a schema. [`Fields::check`] is the manifest's: every key in
/// `required` present, keys in `optional` allowed, every other key below 1000 refused and every
/// key from 1000 up skipped (§5; the registry's encoding rules; errata A9). [`Fields::exact`] is
/// the signature block's: exactly the listed keys (errata A31).
pub(crate) struct Fields<'a> {
    map: &'a [(u64, Item)],
}

impl<'a> Fields<'a> {
    pub(crate) fn check(
        item: &'a Item,
        required: &[u64],
        optional: &[u64],
        rule: &'static str,
    ) -> Result<Self, Refusal> {
        let map = item.map().ok_or(Refusal(rule))?;
        for (key, _) in map {
            if *key < FIRST_EXTENSION_KEY && !required.contains(key) && !optional.contains(key) {
                return Err(Refusal(rule));
            }
        }
        for key in required {
            if !map.iter().any(|(k, _)| k == key) {
                return Err(Refusal(rule));
            }
        }
        Ok(Self { map })
    }

    /// Strict in v1 (errata A31, owner item 406): every key in `keys` present, and no other key,
    /// 1000 and above included. For an entry's map and its statement's, whose extensions come with
    /// a format minor version.
    pub(crate) fn exact(item: &'a Item, keys: &[u64], rule: &'static str) -> Result<Self, Refusal> {
        let map = item.map().ok_or(Refusal(rule))?;
        if map.len() != keys.len() || !map.iter().all(|(key, _)| keys.contains(key)) {
            return Err(Refusal(rule));
        }
        Ok(Self { map })
    }

    pub(crate) fn get(&self, key: u64) -> Option<&'a Item> {
        self.map.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    /// A required field: [`Fields::check`] or [`Fields::exact`] has made sure it is there.
    pub(crate) fn req(&self, key: u64, rule: &'static str) -> Result<&'a Item, Refusal> {
        self.get(key).ok_or(Refusal(rule))
    }
}
