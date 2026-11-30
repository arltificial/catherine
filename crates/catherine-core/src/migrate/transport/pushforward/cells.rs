//! Purpose: the Σ/Π cell transport — every transportable source arrow
//! whose source image is a collapsing target has its valued cells
//! written per the direction's layout (Δ already wrote the
//! non-collapsing domains). Split out of `pushforward.rs` under the
//! size gate; verbatim, no behavior change.

use super::super::reindex::path_endpoint;
use super::images::Images;
use super::{Collapsing, Layout, Sections};
use crate::model::{Arrow, Ident, Model, Path, RowId, SchemaMap};
use std::collections::BTreeMap;

/// The shared transport context for one direction build: the document,
/// the map, the collapsing targets, and Δ's correspondence.
pub(super) struct Cells<'a> {
    pub(super) model: &'a Model,
    pub(super) map: &'a SchemaMap,
    pub(super) collapsing: &'a BTreeMap<Ident, Collapsing>,
    pub(super) delta_rows: &'a Rows,
}

type Rows = BTreeMap<Ident, BTreeMap<RowId, RowId>>;

impl<'a> Cells<'a> {
    pub(super) fn new(
        model: &'a Model,
        map: &'a SchemaMap,
        collapsing: &'a BTreeMap<Ident, Collapsing>,
        delta_rows: &'a Rows,
    ) -> Self {
        Self {
            model,
            map,
            collapsing,
            delta_rows,
        }
    }

    /// The cell transport: every transportable source arrow whose source
    /// image is a collapsing target has its valued cells written per the
    /// direction's layout (Δ already wrote the non-collapsing domains).
    /// Arrows are visited in name order, so repeated runs write
    /// identically.
    pub(super) fn transport(&self, values: &mut BTreeMap<Ident, Vec<Option<RowId>>>) {
        for (name, assignment) in &self.map.arrows {
            let Some(path) = assignment.as_ref() else {
                continue;
            };
            let Some((target, decl, table, images)) = arrow_cells(self, name, path) else {
                continue;
            };
            let mut write = |row: RowId, index: usize| {
                let value = table
                    .get(index)
                    .and_then(|cell| *cell)
                    .and_then(|v| images.of(&decl.tgt, v));
                let entry = values.entry(name.clone()).or_default();
                if entry.len() <= row.0 {
                    entry.resize(row.0 + 1, None);
                }
                entry[row.0] = value;
            };
            match &target.layout {
                Layout::Sigma => sigma_cells(self.model, target, &decl.src, &mut write),
                Layout::Pi { at } => pi_cells(target, at, &decl.src, &mut write),
            }
        }
    }
}

/// One arrow's transport context: its collapsing source image, its
/// declaration and cell table, and the per-object image resolution —
/// `None` when the arrow is not transported through a collapsing
/// target (the guard chain is the original loop's, in order).
fn arrow_cells<'a>(
    cells: &Cells<'a>,
    name: &Ident,
    path: &Path,
) -> Option<(
    &'a Collapsing,
    &'a Arrow,
    &'a Vec<Option<RowId>>,
    Images<'a>,
)> {
    let decl = cells.model.schema.arrows.get(name)?;
    let src_image = cells.map.objects.get(&decl.src).and_then(|a| a.as_ref())?;
    let tgt_image = cells.map.objects.get(&decl.tgt).and_then(|a| a.as_ref())?;
    if path.0.len() != 1 || path_endpoint(&cells.map.target, path) != Some(tgt_image) {
        return None;
    }
    let target = cells.collapsing.get(src_image)?;
    let table = cells.model.instance.values.get(name)?;
    Some((
        target,
        decl,
        table,
        Images {
            map: cells.map,
            delta_rows: cells.delta_rows,
            collapsing: cells.collapsing,
        },
    ))
}

/// Σ's cell writes: the union sums each fiber row's cells into every
/// delivered target row it reaches (a fanning-out row lands in each of
/// its images), and each delivered base row keeps its own cells.
fn sigma_cells(
    model: &Model,
    target: &Collapsing,
    object: &Ident,
    write: &mut impl FnMut(RowId, usize),
) {
    if object == &target.base {
        for (position, _) in model.instance.rows[&target.base].iter().enumerate() {
            let delivered = target.fibers[position]
                .iter()
                .any(|factor| !factor.is_empty());
            if delivered {
                write(RowId(position), position);
            }
        }
        return;
    }
    let Some(other_index) = target.others.iter().position(|o| o == object) else {
        return;
    };
    for (index, &row) in model.instance.rows[object].iter().enumerate() {
        for (position, fiber) in target.fibers.iter().enumerate() {
            if fiber[other_index].iter().any(|&member| member.0 == row) {
                write(RowId(position), index);
            }
        }
    }
}

/// Π's cell writes: each product tuple carries its components'
/// transported cells — the base row supplies the arrows whose source
/// is the base, each component row the arrows of its own preimage —
/// and the invented default row carries nothing.
fn pi_cells(
    target: &Collapsing,
    at: &Sections,
    object: &Ident,
    write: &mut impl FnMut(RowId, usize),
) {
    if object == &target.base {
        pi_cells_base(at, write);
        return;
    }
    pi_cells_other(target, at, object, write);
}

/// Π's base-object writes: every positioned tuple with members writes
/// its base position.
fn pi_cells_base(at: &Sections, write: &mut impl FnMut(RowId, usize)) {
    for (position, sections) in at.iter().enumerate() {
        for (row, members) in sections {
            if members.is_some() {
                write(*row, position);
            }
        }
    }
}

/// Π's component writes: each tuple's member row for `object`'s
/// preimage index transports its cells to the tuple's row.
fn pi_cells_other(
    target: &Collapsing,
    at: &Sections,
    object: &Ident,
    write: &mut impl FnMut(RowId, usize),
) {
    let Some(other_index) = target.others.iter().position(|o| o == object) else {
        return;
    };
    for sections in at {
        for (row, members) in sections {
            let Some(tuple) = members else {
                continue;
            };
            let Some(&member) = tuple.get(other_index) else {
                continue;
            };
            write(*row, member.1);
        }
    }
}
