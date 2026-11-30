//! The Σ/Π payload construction (CORR-003): the direction-specific
//! instance and row correspondence behind `super::super::sigma` and
//! `super::super::pi`.
//!
//! Σ (the union) keeps exactly the target rows some source row delivers
//! — a row with an empty fiber is not part of the union, and is
//! reported, never carried silently — and sums every fiber row's cells
//! into every target row that row reaches: a fanning-out source row
//! lands in each of its images, which is the duplication the finding
//! names. Π (the product) keeps one anchor row per target position —
//! the fiber's first product tuple, or the invented default row where
//! the fiber is empty (the terminal element, carrying no cell) — plus
//! one row per further tuple, each carrying its components'
//! transported cells.
//!
//! Rationale: the shared Δ transport runs first and owns every shared
//! finding (lost rows, lost cells, null drops); this construction
//! replaces only the collapsing targets' payload — rows, tables,
//! correspondence — and adds no finding of its own, so Σ's and Π's
//! finding sets stay exactly the pinned target-side enumerations.
//! Single-preimage targets have no collapse and no fibers, so Σ ≡ Δ ≡ Π
//! there: their pieces are kept from the Δ build verbatim. Cell values
//! are resolved per source object (a transported value is a row of the
//! arrow's target object, and its image is read from that object's own
//! placement — sibling preimages' coincident row ids never leak across
//! objects, `Placement::of`'s rule). Determinism: targets in name
//! order, rows by position, fibers in preimage-then-position order,
//! tuples lexicographic, arrows in name order — repeated runs build
//! identical payloads.

mod cells;
mod images;

use super::super::MigrationOutcome;
use super::target_side::Side;
use super::{arrow_reaches, preimages_of};
use crate::model::{Ident, Instance, Model, RowId, SchemaMap};
use std::collections::BTreeMap;
use std::collections::BTreeSet;

use cells::Cells;
use images::merged;

/// The kept rows' correspondence, keyed by target object.
type Rows = BTreeMap<Ident, BTreeMap<RowId, RowId>>;

/// One fiber member: the source row and its index in its object's rows
/// (the cell table runs parallel to the rows).
type Member = (RowId, usize);

/// One collapsing target's per-object placements: each source object's
/// rows' target images, kept apart so coincident row ids never merge.
type ObjectImages = BTreeMap<Ident, BTreeMap<RowId, RowId>>;

/// The direction-specific payload over the Δ build: the collapsing
/// targets' rows, tables and correspondence are rebuilt; everything
/// without a collapse keeps Δ's verbatim.
pub(in crate::migrate) fn direction_payload(
    model: &Model,
    map: &SchemaMap,
    mut delta: MigrationOutcome,
    side: Side,
) -> MigrationOutcome {
    let mut instance = Instance {
        rows: delta.instance.rows,
        values: delta.instance.values,
    };
    let mut row_map = delta.row_map;
    let mut collapsing: BTreeMap<Ident, Collapsing> = BTreeMap::new();
    for (target, preimages) in preimages_of(map) {
        if preimages.len() < 2 {
            continue;
        }
        let (rows, built) = collapsing_target(model, &preimages, side);
        let width = rows.last().map_or(0, |r| r.0 + 1);
        reset_tables(map, &target, width, &mut instance.values);
        instance.rows.insert(target.clone(), rows);
        row_map.insert(target.clone(), merged(&built.images));
        collapsing.insert(target, built);
    }
    Cells::new(model, map, &collapsing, &row_map).transport(&mut instance.values);
    delta.instance = instance;
    delta.row_map = row_map;
    delta
}

/// One collapsing target's construction: its base (sorted-first
/// preimage), its other preimages, the shared fiber walk, each source
/// object's own placements, and the direction's row layout. Returns
/// the target's row space alongside the built placement.
fn collapsing_target(model: &Model, preimages: &[Ident], side: Side) -> (Vec<RowId>, Collapsing) {
    let base = preimages[0].clone();
    let others = preimages[1..].to_vec();
    let fibers = fiber_sections(model, &base, &others);
    let (rows, images, layout) = match side {
        Side::Sigma => sigma_layout(model, &base, &others, &fibers),
        Side::Pi => pi_layout(model, &base, &others, &fibers),
    };
    let built = Collapsing {
        base,
        others,
        images,
        fibers,
        layout,
    };
    (rows, built)
}

/// One collapsing target's construction: its base (sorted-first
/// preimage), its other preimages, the shared fiber walk, each source
/// object's own placements, and the direction's row layout.
struct Collapsing {
    base: Ident,
    others: Vec<Ident>,
    images: ObjectImages,
    /// Per base position, per other preimage, the fiber members
    /// reaching it (deduplicated, preimage-then-position order).
    fibers: Vec<Vec<Vec<Member>>>,
    layout: Layout,
}

/// Π's per-position product sections: `(row, members)` per tuple,
/// `members: None` for the invented default row.
type Sections = Vec<Vec<(RowId, Option<Vec<Member>>)>>;

enum Layout {
    /// Σ: one row per delivered position; the fiber walk drives the
    /// writes.
    Sigma,
    /// Π: per base position, the fiber's product tuples as
    /// `(row, members)` — one entry per tuple in lexicographic order,
    /// `members: None` for the invented default row (which carries
    /// nothing).
    Pi { at: Sections },
}

/// The fiber sections of one collapsing target: per base position, per
/// other preimage, the source rows reaching it — each row once per
/// position (its reaches are deduplicated), in preimage-then-position
/// order.
fn fiber_sections(model: &Model, base: &Ident, others: &[Ident]) -> Vec<Vec<Vec<Member>>> {
    let width = model.instance.rows[base].len();
    let mut sections = vec![vec![Vec::new(); others.len()]; width];
    for (other_index, other) in others.iter().enumerate() {
        for (index, &row) in model.instance.rows[other].iter().enumerate() {
            let reached: BTreeSet<usize> = arrow_reaches(model, other, base, index)
                .iter()
                .filter_map(|base_row| model.instance.rows[base].iter().position(|r| r == base_row))
                .collect();
            for position in reached {
                sections[position][other_index].push((row, index));
            }
        }
    }
    sections
}

/// Σ's row space and per-object placements: the rows kept are exactly
/// the delivered positions (some fiber row reaches them); each
/// delivered base row maps to itself and each other-preimage row to
/// its first reach — every reach of a fiber row is delivered, the row
/// delivers it.
fn sigma_layout(
    model: &Model,
    base: &Ident,
    others: &[Ident],
    fibers: &[Vec<Vec<Member>>],
) -> (Vec<RowId>, ObjectImages, Layout) {
    let is_delivered = |position: usize| fibers[position].iter().any(|factor| !factor.is_empty());
    let placed: Vec<(RowId, RowId)> = model.instance.rows[base]
        .iter()
        .enumerate()
        .filter(|&(position, _)| is_delivered(position))
        .map(|(position, &row)| (row, RowId(position)))
        .collect();
    let base_images: BTreeMap<RowId, RowId> = placed.iter().copied().collect();
    let rows: Vec<RowId> = placed.into_iter().map(|(_, image)| image).collect();
    let mut images = sigma_others(model, others, fibers);
    images.insert(base.clone(), base_images);
    (rows, images, Layout::Sigma)
}

/// The other preimages' placements under Σ: each row maps to the first
/// position whose fiber reaches it — every reach of a fiber row is
/// delivered, the row delivers it.
fn sigma_others(model: &Model, others: &[Ident], fibers: &[Vec<Vec<Member>>]) -> ObjectImages {
    others
        .iter()
        .enumerate()
        .map(|(other_index, other)| {
            let placed: BTreeMap<RowId, RowId> = model.instance.rows[other]
                .iter()
                .filter_map(|&row| {
                    fibers
                        .iter()
                        .position(|fiber| fiber[other_index].iter().any(|&member| member.0 == row))
                        .map(|first| (row, RowId(first)))
                })
                .collect();
            (other.clone(), placed)
        })
        .collect()
}

/// Π's row space and per-object placements: one anchor row per
/// position — the fiber's first product tuple, or the invented default
/// row (no members) where the fiber is empty — then one row per
/// further tuple, dense after the anchors. Every base row anchors its
/// position's first row; each other-preimage row maps to the first
/// tuple carrying it.
fn pi_layout(
    model: &Model,
    base: &Ident,
    others: &[Ident],
    fibers: &[Vec<Vec<Member>>],
) -> (Vec<RowId>, ObjectImages, Layout) {
    let width = model.instance.rows[base].len();
    let (at, extras) = pi_sections(fibers, width);
    let base_images: BTreeMap<RowId, RowId> = model.instance.rows[base]
        .iter()
        .enumerate()
        .map(|(position, &row)| (row, RowId(position)))
        .collect();
    let mut images = pi_others(model, others, &at);
    images.insert(base.clone(), base_images);
    let rows: Vec<RowId> = (0..width).map(RowId).chain(extras).collect();
    (rows, images, Layout::Pi { at })
}

/// Π's per-position sections and the extra rows beyond the anchors:
/// the empty fiber's product is the terminal element — the invented
/// default row, carrying nothing — and each further tuple is dense
/// after the anchors.
fn pi_sections(fibers: &[Vec<Vec<Member>>], width: usize) -> (Sections, Vec<RowId>) {
    let mut at: Sections = Vec::with_capacity(width);
    let mut extras = Vec::new();
    for fiber in fibers {
        if fiber.iter().any(|factor| factor.is_empty()) {
            // The empty fiber's product is the terminal element: the
            // invented default row, carrying nothing.
            at.push(vec![(RowId(at.len()), None)]);
            continue;
        }
        let placed: Vec<(RowId, Option<Vec<Member>>)> = product(fiber)
            .into_iter()
            .enumerate()
            .map(|(j, tuple)| {
                if j == 0 {
                    (RowId(at.len()), Some(tuple))
                } else {
                    let id = RowId(width + extras.len());
                    extras.push(id);
                    (id, Some(tuple))
                }
            })
            .collect();
        at.push(placed);
    }
    (at, extras)
}

/// The other preimages' placements under Π: each row maps to the first
/// tuple carrying it.
fn pi_others(model: &Model, others: &[Ident], at: &Sections) -> ObjectImages {
    others
        .iter()
        .enumerate()
        .map(|(other_index, other)| {
            let placed: BTreeMap<RowId, RowId> = model.instance.rows[other]
                .iter()
                .filter_map(|&row| first_carrier(at, other_index, row).map(|row_id| (row, row_id)))
                .collect();
            (other.clone(), placed)
        })
        .collect()
}

/// The first tuple carrying `row` among `other_index`'s sections, if
/// any.
fn first_carrier(at: &Sections, other_index: usize, row: RowId) -> Option<RowId> {
    at.iter()
        .flat_map(|sections| sections.iter())
        .find(|(_, members)| {
            members
                .as_ref()
                .is_some_and(|tuple| tuple[other_index].0 == row)
        })
        .map(|(row_id, _)| *row_id)
}

/// The Cartesian product of the fiber's per-preimage factors, in
/// lexicographic order (each factor in position order).
fn product(factors: &[Vec<Member>]) -> Vec<Vec<Member>> {
    factors.iter().fold(vec![Vec::new()], |tuples, factor| {
        tuples
            .iter()
            .flat_map(|prefix| {
                factor.iter().map(move |&member| {
                    let mut tuple = prefix.clone();
                    tuple.push(member);
                    tuple
                })
            })
            .collect()
    })
}

/// Wipe the Δ placements from every target arrow whose domain is the
/// collapsing `target`: the direction rebuilds them over its own row
/// space.
fn reset_tables(
    map: &SchemaMap,
    target: &Ident,
    width: usize,
    values: &mut BTreeMap<Ident, Vec<Option<RowId>>>,
) {
    for (name, decl) in &map.target.arrows {
        if decl.src == *target {
            values.insert(name.clone(), vec![None; width]);
        }
    }
}
