//! Purpose: the consistency radius — a declared per-field pseudometric
//! measurement over the agreement check's comparison space (beads
//! `catherine-s3t`, design note
//! `docs/design/consistency-radius-2026-12-30.md`).
//!
//! Responsibilities: walk the same comparison space as
//! [`crate::agree`] — shared arrows (same name, same src/tgt) × rows
//! matched by presentation name — assign each compared cell a distance
//! per the pinned table (graded through the declared value map,
//! discrete `1` otherwise, dangling `1`), and report the aggregate sup,
//! the argmax field, and the per-field breakdown. The radius is a
//! measurement: it never gates exit codes and never smooths the
//! disagreement witnesses.
//!
//! Rationale: reuses agree's name-based matching so both surfaces
//! describe the same space; the one graded channel is the declared
//! value map (`instance.scales`, format minor 11) — the kernel declares
//! numbers, it never parses them. Pseudometric by design:
//! numerically-equal spellings contribute distance `0` while their
//! witness still fires — the radius measures distance to agreement, the
//! witness list names the disagreement.

use std::collections::BTreeMap;

use crate::agree::{cell, matched_rows};
use catherine_core::model::{ArrowScale, Ident, MappedNumber, Model, RowId, Scales};
use catherine_core::parse::RowNames;

/// The radius measurement: the aggregate sup over compared cells (null
/// when nothing was compared — no shared rows or no shared arrows), the
/// argmax arrow (null on a clean sweep), and the per-arrow field radii
/// with distance > 0, sorted by arrow name.
#[derive(Debug, Clone, PartialEq)]
pub struct RadiusReport {
    pub value: Option<f64>,
    pub max_field: Option<Ident>,
    pub breakdown: Vec<(Ident, f64)>,
}

/// One arrow shared by both sides: same name, same src/tgt endpoints —
/// the agreement check's comparison unit.
struct SharedArrow<'a> {
    name: &'a Ident,
    src: &'a Ident,
    tgt: &'a Ident,
}

/// One side's walk context: the model, its presentation names, and its
/// declared scales.
struct SideView<'a> {
    model: &'a Model,
    names: &'a RowNames,
    scales: Option<&'a Scales>,
}

impl<'a> SideView<'a> {
    fn new(model: &'a Model, names: &'a RowNames) -> Self {
        Self {
            model,
            names,
            scales: model.scales.as_ref(),
        }
    }

    /// The side's declared scale for one arrow, `None` when undeclared.
    fn scale_for(&self, arrow: &Ident) -> Option<&'a ArrowScale> {
        self.scales.and_then(|scales| scales.by_arrow.get(arrow))
    }

    /// One arrow cell; `None` for a dangling cell or an out-of-space
    /// row — same reading as agree's comparison.
    fn cell(&self, arrow: &Ident, row: RowId) -> Option<RowId> {
        cell(self.model, arrow, row)
    }

    /// A projected row's spelling, falling back to the dense id when
    /// the side table has no spelled name — same fallback as agree's
    /// witness.
    fn text(&self, target: &Ident, row: RowId) -> String {
        self.names
            .get(target)
            .and_then(|spelled| spelled.get(row.0))
            .map(|ident| ident.0.clone())
            .unwrap_or_else(|| format!("#{}", row.0))
    }

    /// One spelling's number under the side's declared scale.
    fn mapped(&self, arrow: &Ident, spelling: &str) -> Option<f64> {
        self.scale_for(arrow)
            .and_then(|scale| scale.values.get(&Ident(spelling.to_string())))
            .map(MappedNumber::get)
    }
}

/// One side's projected cell in the comparison walk.
struct Cell<'a> {
    side: &'a SideView<'a>,
    value: Option<RowId>,
}

/// Walk the agreement comparison space and measure. Each side's
/// spelling resolves through its own declaration first (cross-fallback
/// to the other side's map); the divisor is side A's when declared —
/// the first document is the measurement's reference side.
pub fn radius(a: &Model, b: &Model, names_a: &RowNames, names_b: &RowNames) -> RadiusReport {
    let (per_field, compared) = measure(&SideView::new(a, names_a), &SideView::new(b, names_b));
    report_from(&per_field, compared)
}

/// The comparison walk: sup distance per shared arrow, beside the count
/// of compared cells (a `None`/`None` pair is silent agreement on both
/// surfaces and enters neither).
fn measure(a: &SideView<'_>, b: &SideView<'_>) -> (BTreeMap<Ident, f64>, usize) {
    let mut per_field: BTreeMap<Ident, f64> = BTreeMap::new();
    let mut compared = 0usize;
    for (arrow_name, arrow) in &a.model.schema.arrows {
        let Some(shared) = b.model.schema.arrows.get(arrow_name) else {
            continue;
        };
        if shared.src != arrow.src || shared.tgt != arrow.tgt {
            continue;
        }
        let shared = SharedArrow {
            name: arrow_name,
            src: &arrow.src,
            tgt: &arrow.tgt,
        };
        compared += measure_rows(a, b, &shared, &mut per_field);
    }
    (per_field, compared)
}

/// One shared arrow's row sweep: sup distance into the field map, the
/// compared-cell count returned.
fn measure_rows(
    a: &SideView<'_>,
    b: &SideView<'_>,
    shared: &SharedArrow<'_>,
    per_field: &mut BTreeMap<Ident, f64>,
) -> usize {
    let mut compared = 0usize;
    for (row_a, row_b, _key) in matched_rows(shared.src, a.names, b.names) {
        let cell_a = Cell {
            side: a,
            value: a.cell(shared.name, row_a),
        };
        let cell_b = Cell {
            side: b,
            value: b.cell(shared.name, row_b),
        };
        if cell_a.value.is_none() && cell_b.value.is_none() {
            continue;
        }
        compared += 1;
        let distance = cell_distance(&cell_a, &cell_b, shared.name, shared.tgt);
        let field = per_field.entry(shared.name.clone()).or_insert(0.0);
        if distance > *field {
            *field = distance;
        }
    }
    compared
}

/// One compared cell's distance per the pinned table: graded when both
/// spellings are mapped, discrete `1` otherwise; a dangling cell is `1`;
/// a `None`/`None` pair never reaches here.
fn cell_distance(a: &Cell<'_>, b: &Cell<'_>, arrow_name: &Ident, target: &Ident) -> f64 {
    match (a.value, b.value) {
        (Some(value_a), Some(value_b)) => {
            let text_a = a.side.text(target, value_a);
            let text_b = b.side.text(target, value_b);
            if text_a == text_b {
                return 0.0;
            }
            graded_or_discrete(a.side, b.side, arrow_name, (&text_a, &text_b))
        }
        _ => 1.0,
    }
}

/// Graded when both spellings are mapped under the declared scale,
/// discrete otherwise — the map is the author's assertion, the fallback
/// honest. The divisor is side A's when declared, else side B's.
fn graded_or_discrete(
    a: &SideView<'_>,
    b: &SideView<'_>,
    arrow_name: &Ident,
    texts: (&str, &str),
) -> f64 {
    let (text_a, text_b) = texts;
    let number_a = a
        .mapped(arrow_name, text_a)
        .or_else(|| b.mapped(arrow_name, text_a));
    let number_b = b
        .mapped(arrow_name, text_b)
        .or_else(|| a.mapped(arrow_name, text_b));
    match (number_a, number_b) {
        (Some(number_a), Some(number_b)) => {
            let divisor = a
                .scale_for(arrow_name)
                .map(|scale| scale.divisor)
                .or_else(|| b.scale_for(arrow_name).map(|scale| scale.divisor))
                .unwrap_or(1);
            (number_a - number_b).abs() / divisor as f64
        }
        _ => 1.0,
    }
}

/// The report: sup over the compared cells (`null` when nothing was
/// compared), the argmax field when the sup carries distance, and the
/// per-field breakdown with distance > 0.
fn report_from(per_field: &BTreeMap<Ident, f64>, compared: usize) -> RadiusReport {
    let sup = per_field
        .values()
        .fold(0.0_f64, |acc, distance| acc.max(*distance));
    let breakdown: Vec<(Ident, f64)> = per_field
        .iter()
        .filter(|(_, distance)| **distance > 0.0)
        .map(|(arrow, distance)| (arrow.clone(), *distance))
        .collect();
    let (value, max_field) = if compared == 0 {
        (None, None)
    } else if sup > 0.0 {
        let max_field = per_field
            .iter()
            .max_by(|(_, x), (_, y)| x.total_cmp(*y))
            .map(|(arrow, _)| arrow.clone());
        (Some(sup), max_field)
    } else {
        (Some(0.0), None)
    };
    RadiusReport {
        value,
        max_field,
        breakdown,
    }
}
