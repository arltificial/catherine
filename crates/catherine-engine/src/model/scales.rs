//! Purpose: the declared per-field numeric scale types (beads
//! `catherine-s3t`) — split from `model/mod.rs` to keep that file under
//! the 400-line size gate; no behavior change.
//!
//! Responsibilities: carry the closed measurement declaration — per
//! arrow, the positive integer divisor plus the explicit value→number
//! map that makes a numeric difference read as graded distance (design
//! note `docs/design/consistency-radius-2026-12-30.md`). The kernel
//! declares numbers, it never parses them: the ident charset forbids
//! digit-led spellings, so the map is the only honest graded channel.
//!
//! Rationale: absent or empty is `None` on `Model` and omitted from
//! canonical bytes, so every pre-1.11 document keeps its hash — the
//! same discipline as `Completeness`.

use std::collections::BTreeMap;

use super::Ident;

/// A declared numeric-scale map (format 1.11): arrow name -> its graded
/// channel. Validated at parse — every key a declared arrow, every
/// divisor strictly positive, every mapped number finite.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scales {
    pub by_arrow: BTreeMap<Ident, ArrowScale>,
}

/// One arrow's graded channel: the divisor ("the difference that reads
/// as one full unit of disagreement") and the spellings mapped into
/// numbers. `Eq` rides `MappedNumber`'s documented invariant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrowScale {
    pub divisor: u64,
    pub values: BTreeMap<Ident, MappedNumber>,
}

/// A declared number. `Eq` is sound because parse admits only finite
/// JSON numbers (NaN is unrepresentable in JSON and non-finite values
/// are rejected at parse) — distinct mapped numbers never compare
/// unequal-by-accident.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MappedNumber(f64);

impl MappedNumber {
    /// The only constructor: the type's `Eq` rides the finite
    /// invariant, so non-finite input is refused at the boundary — the
    /// parse turns the `None` into a named rejection.
    pub fn finite(value: f64) -> Option<Self> {
        if value.is_finite() {
            Some(Self(value))
        } else {
            None
        }
    }

    pub fn get(&self) -> f64 {
        self.0
    }
}

impl Eq for MappedNumber {}
