//! Purpose: the migration composition law (openspec change
//! `add-sigma-pi-migration`, beads `catherine-aci`) — with maps
//! `f: A→B`, `g: B→C` and the composite `h: A→C`, migrating an instance
//! through `f` then `g` MUST equal migrating it through `h`; the first
//! disagreement is a violation naming the differing row and both
//! composed values, and a budget that expires is `unknown` with the
//! exact scope explored — never "clean" and never
//! zero-findings-as-pass.
//!
//! Responsibilities: take the three documents' declared maps as given
//! (`h` is declared data, never computed), run the two-hop pipeline
//! (Δ_f then Δ_g) and the one-hop reindex (Δ_h) over the same source
//! instance, and diff the resulting instances — row spaces first (name
//! order, then position), then arrow tables (name order, then row
//! order) — each comparison costing one candidate against the caller's
//! budget.
//!
//! Rationale: this is a law about *instances*, not schemas (design
//! Decision 3): both sides are plain [`super::reindex`] runs, so the
//! check inherits the transport's determinism and its honesty. A side
//! that lost the row or the cell reports `None` there, and an absence
//! is itself a comparable value — a pipeline that silently drops what
//! the one-hop keeps is caught, naming the row. The maps must meet
//! (`g` maps `f`'s target; `h` shares `f`'s source and `g`'s target) —
//! a mismatch is a labeled refusal, never a guessed comparison.

use std::collections::BTreeMap;

use super::{reindex, MigrationOutcome, SchemaMap};
use crate::model::{Ident, Model, RowId, Schema};

/// The first disagreement between the two-hop pipeline and the one-hop
/// composite: the differing row, named where it lives, and both composed
/// values. `None` values are honest absences — a side that lost the row
/// or the cell reports that, and the loss is itself a violation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposeDisagreement {
    /// The final-schema arrow whose table differed (`None` for a row
    /// space difference, which belongs to no arrow).
    pub arrow: Option<Ident>,
    /// The final object whose row space (or arrow table) differed; for
    /// a cell, the arrow's source object — where the row lives.
    pub object: Ident,
    /// The differing row, in that object's row space.
    pub row: RowId,
    /// The object the composed cell values live in (the arrow's target;
    /// the same object for a row space difference).
    pub value_object: Ident,
    /// The one-hop (Δ_h) value.
    pub one_hop: Option<RowId>,
    /// The two-hop (Δ_g∘Δ_f) value.
    pub two_hop: Option<RowId>,
}

/// The composition verdict: agree, the first disagreement, or the
/// bounded non-answer with the exact scope explored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComposeOutcome {
    /// Both migrations agree on every compared row and cell.
    Agree,
    /// The first differing row, with both composed values.
    Violation(ComposeDisagreement),
    /// The budget expired before the comparison finished: the exact
    /// scope explored, never a clean verdict.
    Unknown {
        /// Row comparisons completed before expiry.
        rows_compared: usize,
        /// Cell comparisons completed before expiry.
        cells_compared: usize,
    },
}

/// The three maps do not meet, so `g∘f` and `h` are not comparable:
/// the labeled refusal names what was expected and what was declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposeSchemaMismatch {
    /// The schema the checked map must declare.
    pub expected: String,
    /// The schema the document actually declares.
    pub found: String,
}

/// The composition check: `Δ_g ∘ Δ_f` (the two-hop pipeline) versus
/// `Δ_h` (the one-hop composite), over the first document's instance.
/// All three models must carry a schema map — the caller reports a
/// mapless document as its own labeled error. `max_candidates` bounds
/// the comparison walk; expiry is `Unknown`, never a silent pass.
pub fn compose(
    first: &Model,
    second: &Model,
    composite: &Model,
    max_candidates: usize,
) -> Result<ComposeOutcome, ComposeSchemaMismatch> {
    check_schema_maps(first, second, composite)?;
    let map_g = schema_map("second", second);
    let map_h = schema_map("h", composite);
    let one_hop = Model {
        schema_map: Some(map_h.clone()),
        ..first.clone()
    };
    let one_hop = reindex(&one_hop).expect("h exists, so the one-hop reindex runs");
    let pipeline = two_hop(first, map_g).expect("f and g exist, so both hops run");
    Ok(diff(
        &Sides {
            one_hop: &one_hop,
            pipeline: &pipeline,
        },
        &map_g.target,
        max_candidates,
    ))
}

/// The three maps must meet: `g` maps `f`'s target, `h` shares `f`'s
/// source and `g`'s target — a mismatch is a labeled refusal, never a
/// guessed comparison.
fn check_schema_maps(
    first: &Model,
    second: &Model,
    composite: &Model,
) -> Result<(), ComposeSchemaMismatch> {
    let map_f = schema_map("first", first);
    let map_g = schema_map("second", second);
    let map_h = schema_map("h", composite);
    if second.schema != map_f.target {
        return Err(mismatch(&map_f.target, &second.schema));
    }
    if composite.schema != first.schema {
        return Err(mismatch(&first.schema, &composite.schema));
    }
    if map_h.target != map_g.target {
        return Err(mismatch(&map_g.target, &map_h.target));
    }
    Ok(())
}

/// The model's declared schema map. All three models must carry one —
/// the caller reports a mapless document as its own labeled error
/// before this runs.
fn schema_map<'a>(carries: &str, model: &'a Model) -> &'a SchemaMap {
    match &model.schema_map {
        Some(map) => map,
        None => panic!("{carries} carries its map"),
    }
}

/// The labeled refusal: the schema the checked map must declare, and
/// the schema the document actually declares.
fn mismatch(expected: &Schema, found: &Schema) -> ComposeSchemaMismatch {
    ComposeSchemaMismatch {
        expected: schema_spelling(expected),
        found: schema_spelling(found),
    }
}

/// The two-hop pipeline: Δ_f on the source document, then Δ_g on the
/// middle instance (whose schema is f's target).
fn two_hop(first: &Model, map_g: &SchemaMap) -> Option<MigrationOutcome> {
    let middle = reindex(first)?;
    let middle_model = Model {
        schema: first.schema_map.as_ref()?.target.clone(),
        instance: middle.instance,
        schema_map: Some(map_g.clone()),
        ..Model::empty()
    };
    reindex(&middle_model)
}

/// A schema's one-line spelling for the mismatch error.
fn schema_spelling(schema: &Schema) -> String {
    let objects: Vec<&str> = schema.objects.keys().map(|o| o.0.as_str()).collect();
    format!("objects [{}]", objects.join(", "))
}

/// The instance diff: row spaces first (name order, then position),
/// then arrow tables (name order, then row order) — the first
/// disagreement wins. Each comparison is one candidate; a budget that
/// would be exceeded stops the walk as `Unknown` with the exact scope.
fn diff(sides: &Sides<'_>, schema: &Schema, max_candidates: usize) -> ComposeOutcome {
    let mut budget = Budget {
        max: max_candidates,
        rows: 0,
        cells: 0,
    };
    if let Some(outcome) = diff_rows(sides, &mut budget) {
        return outcome;
    }
    if let Some(outcome) = diff_cells(sides, schema, &mut budget) {
        return outcome;
    }
    ComposeOutcome::Agree
}

/// The two compared migrations: the one-hop (Δ_h) and the two-hop
/// (Δ_g∘Δ_f) outcomes over the same source instance.
struct Sides<'a> {
    one_hop: &'a MigrationOutcome,
    pipeline: &'a MigrationOutcome,
}

/// The comparison budget: `max_candidates` row and cell comparisons
/// together, spent in walk order.
struct Budget {
    max: usize,
    rows: usize,
    cells: usize,
}

impl Budget {
    /// Spend one row comparison; `false` when the combined budget
    /// (row and cell comparisons together) expired.
    fn row(&mut self) -> bool {
        self.rows += 1;
        self.rows + self.cells <= self.max
    }

    /// Spend one cell comparison; `false` when the combined budget
    /// (row and cell comparisons together) expired.
    fn cell(&mut self) -> bool {
        self.cells += 1;
        self.rows + self.cells <= self.max
    }

    /// The bounded non-answer after a row comparison expired the budget.
    fn expired_rows(&self) -> ComposeOutcome {
        ComposeOutcome::Unknown {
            rows_compared: self.rows - 1,
            cells_compared: self.cells,
        }
    }

    /// The bounded non-answer after a cell comparison expired the budget.
    fn expired_cells(&self) -> ComposeOutcome {
        ComposeOutcome::Unknown {
            rows_compared: self.rows,
            cells_compared: self.cells - 1,
        }
    }
}

/// The row-space diff: name order, then position — the first differing
/// row wins. Both sides' objects are compared (the sorted, deduplicated
/// union of the two instances' row spaces; a missing object is an empty
/// row slice), so an object only one side produced is still compared.
fn diff_rows(sides: &Sides<'_>, budget: &mut Budget) -> Option<ComposeOutcome> {
    let objects = union(
        sides.one_hop.instance.rows.keys(),
        sides.pipeline.instance.rows.keys(),
    );
    for object in objects {
        let one_hop_rows = table(&sides.one_hop.instance.rows, object);
        let two_hop_rows = table(&sides.pipeline.instance.rows, object);
        let width = one_hop_rows.len().max(two_hop_rows.len());
        for index in 0..width {
            let one_hop_value = one_hop_rows.get(index).copied();
            let two_hop_value = two_hop_rows.get(index).copied();
            if !budget.row() {
                return Some(budget.expired_rows());
            }
            if one_hop_value != two_hop_value {
                return Some(ComposeOutcome::Violation(row_disagreement(
                    object,
                    index,
                    one_hop_value,
                    two_hop_value,
                )));
            }
        }
    }
    None
}

/// The arrow-table diff: name order, then row order — the first
/// differing cell wins.
fn diff_cells(sides: &Sides<'_>, schema: &Schema, budget: &mut Budget) -> Option<ComposeOutcome> {
    let arrows: Vec<&Ident> = union(
        sides.one_hop.instance.values.keys(),
        sides.pipeline.instance.values.keys(),
    );
    for arrow in arrows {
        let one_table = table(&sides.one_hop.instance.values, arrow);
        let pipeline_table = table(&sides.pipeline.instance.values, arrow);
        // Cell tables are dense over the arrow's source object's row
        // space: the differing row is the index where they diverge.
        let width = one_table.len().max(pipeline_table.len());
        for index in 0..width {
            let one_hop_value = one_table.get(index).copied().flatten();
            let two_hop_value = pipeline_table.get(index).copied().flatten();
            if !budget.cell() {
                return Some(budget.expired_cells());
            }
            if one_hop_value != two_hop_value {
                let site = CellSite::lookup(schema, arrow);
                return Some(site.violation(index, one_hop_value, two_hop_value));
            }
        }
    }
    None
}

/// A row-addressed column over a keyed table — an arrow's transported
/// cells or an object's rows; a missing key compares as empty (an
/// absence is itself a comparable value).
fn table<'a, V>(values: &'a BTreeMap<Ident, Vec<V>>, key: &Ident) -> &'a [V] {
    values.get(key).map(Vec::as_slice).unwrap_or(&[])
}

/// The row-space disagreement: the differing row, named where it lives.
fn row_disagreement(
    object: &Ident,
    index: usize,
    one_hop: Option<RowId>,
    two_hop: Option<RowId>,
) -> ComposeDisagreement {
    ComposeDisagreement {
        arrow: None,
        object: object.clone(),
        row: RowId(index),
        value_object: object.clone(),
        one_hop,
        two_hop,
    }
}

/// Where a differing cell lives: the arrow, its source object (where
/// the row lives), and its target (where the composed values live).
struct CellSite {
    arrow: Ident,
    src: Ident,
    tgt: Ident,
}

impl CellSite {
    /// The site of `arrow`'s cells, from the schema's arrow declaration;
    /// an undeclared arrow is its own source and target.
    fn lookup(schema: &Schema, arrow: &Ident) -> Self {
        let (src, tgt) = schema
            .arrows
            .get(arrow)
            .map(|decl| (decl.src.clone(), decl.tgt.clone()))
            .unwrap_or_else(|| (arrow.clone(), arrow.clone()));
        CellSite {
            arrow: arrow.clone(),
            src,
            tgt,
        }
    }

    /// The cell disagreement's violation at this site's row index.
    fn violation(
        &self,
        index: usize,
        one_hop: Option<RowId>,
        two_hop: Option<RowId>,
    ) -> ComposeOutcome {
        ComposeOutcome::Violation(ComposeDisagreement {
            arrow: Some(self.arrow.clone()),
            object: self.src.clone(),
            row: RowId(index),
            value_object: self.tgt.clone(),
            one_hop,
            two_hop,
        })
    }
}

/// The sorted, deduplicated union of two key orders.
fn union<'a, I, J, K>(left: I, right: J) -> Vec<&'a K>
where
    I: IntoIterator<Item = &'a K>,
    J: IntoIterator<Item = &'a K>,
    K: Ord + 'a + ?Sized,
{
    let mut merged: Vec<&'a K> = left.into_iter().chain(right).collect();
    merged.sort();
    merged.dedup();
    merged
}
