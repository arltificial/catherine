//! The findings reservation's wide-space boundary. The capacity bound
//! and the walk are `pub(crate)`, so the cap is pinned here in-crate.
//! Reserving the bound verbatim is quadratic — 960 GB on a 10⁵-row
//! keyed document, an aborting allocation (benched for catherine-6f2,
//! pre-existing since the compact walk) — so the reservation is the
//! cap whenever the bound exceeds it, and the sink grows amortized
//! past that. This shape is sized under the growth boundary
//! (emissions < cap) so the pinned capacity is exact on any machine.

use super::*;
use crate::model::{Arrow, Key, Schema};
use std::collections::BTreeMap;

#[test]
fn findings_reservation_stays_capped_on_wide_keyed_spaces() {
    let compiled = wide_keyed_schema();
    let rows = 512;
    let typed = typed_with_resolved_cells(rows);
    let findings = engine_families(&compiled, &typed);
    assert_eq!(
        findings.len(),
        rows * (rows - 1) / 2,
        "one finding per unordered pair of the single tuple run"
    );
    assert_eq!(
        findings.capacity(),
        FINDINGS_RESERVE_CAP,
        "the reservation is the cap, not the quadratic bound"
    );
}

/// One record object with a 512-row space, one stamp object with one
/// row, and an accepted single-arrow key over `record` — the bound is
/// 512 (arrows) + 512² (key pairs) + 1 = 263,169 > the cap.
fn wide_keyed_schema() -> EngineSchema {
    let ident = |name: &str| Ident(name.to_string());
    let schema = Schema {
        objects: BTreeMap::from([(ident("record"), ()), (ident("stamp"), ())]),
        arrows: BTreeMap::from([(
            ident("record_stamp"),
            Arrow {
                src: ident("record"),
                tgt: ident("stamp"),
            },
        )]),
        equations: Vec::new(),
        keys: vec![Key {
            object: ident("record"),
            arrows: vec![ident("record_stamp")],
            status: ConstraintStatus::Accepted,
        }],
        coproducts: Vec::new(),
        pullbacks: Vec::new(),
        orders: Vec::new(),
        stored: BTreeMap::new(),
    };
    EngineSchema::compile(&schema)
}

/// The compiled schema's typed instance: 512 keyed rows whose every
/// cell resolves to stamp's row 0 — one tuple run, so the walk emits
/// C(512, 2) = 130,816 findings, under the cap, and no growth
/// reallocation ever happens.
fn typed_with_resolved_cells(rows: usize) -> EngineTyped {
    let cells = (0..rows).map(|row| Some(RowId(0))).collect::<Vec<_>>();
    EngineTyped {
        row_counts: vec![Some(rows), Some(1)],
        tables: vec![Bounded::<RowId, ROWS_CAP>::from_option_vec(cells)],
        typing_violations: Bounded::new(),
        dangling: Bounded::new(),
    }
}
