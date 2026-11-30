//! The target-side fiber enumeration Σ and Π share
//! (add-sigma-pi-migration): the per-colliding-target findings behind
//! `super::target_side_losses`. Split out of `transport.rs` with helpers
//! extracted per logical section (mechanical lint refactor); no behavior
//! change.

use std::collections::BTreeSet;

use super::{arrow_reaches, preimages_of};
use crate::migrate::{MigrationFinding, TargetRow};
use crate::model::{Ident, Model, RowId, SchemaMap};

/// Which target-side enumeration one pushforward runs over the shared
/// fiber walk — Σ reports the union's two failures, Π the product's
/// invention (catherine-y95); Δ runs none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::migrate) enum Side {
    Sigma,
    Pi,
}

/// The target-side enumeration shared by Σ and Π (add-sigma-pi-migration):
/// per collapsing target — one with several preimages — the fibers of the
/// base preimage's rows under the shared reach relation. Σ's union
/// reports a source row whose reaches span several target rows as ONE
/// `duplicated_source_row` naming all of them (never one finding per
/// resulting row) and every empty fiber as `undelivered_target_row`; Π's
/// product reports every empty fiber as `invented_default_row` — the
/// terminal element the product invents where no source row supplied one
/// — and nothing else. Determinism: targets in name order, rows by
/// position, reaches via the shared enumeration's arrow-name order.
pub(in crate::migrate) fn target_side_losses(
    map: &SchemaMap,
    model: &Model,
    side: Side,
) -> Vec<MigrationFinding> {
    preimages_of(map)
        .into_iter()
        .filter(|(_, preimages)| preimages.len() >= 2)
        .flat_map(|(target, preimages)| {
            let base = &preimages[0];
            let width = model.instance.rows[base].len();
            let mut walk = Fibers {
                model,
                target: &target,
                base,
                side,
                fibers: vec![Vec::new(); width],
            };
            let duplicated = walk.collect(&preimages[1..]);
            duplicated
                .into_iter()
                .chain(walk.empty_losses(&walk.fibers))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// One collapsing target's fiber walk: the model, the target, its base
/// (sorted-first) preimage, and which side's findings apply.
struct Fibers<'a> {
    model: &'a Model,
    target: &'a Ident,
    base: &'a Ident,
    side: Side,
    /// The base preimage's row fibers, filled during `collect`.
    fibers: Vec<Vec<RowId>>,
}

impl Fibers<'_> {
    /// Every collapsing preimage's rows recorded into the base rows'
    /// fibers: each row's reaches are deduplicated in deterministic
    /// order, Σ's duplication finding fires once per fanning-out row
    /// naming all its targets, and every reached position claims the row.
    fn collect(&mut self, others: &[Ident]) -> Vec<MigrationFinding> {
        let mut duplicated = Vec::new();
        for other in others {
            for (index, &row) in self.model.instance.rows[other].iter().enumerate() {
                if let Some(finding) = self.row_fiber(other, row, index) {
                    duplicated.push(finding);
                }
            }
        }
        duplicated
    }

    /// One row's fiber claim: its reached targets claim the row, and a
    /// fanning-out row yields Σ's duplication finding.
    fn row_fiber(&mut self, other: &Ident, row: RowId, index: usize) -> Option<MigrationFinding> {
        let targets: Vec<RowId> = self
            .positions(other, index)
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        for position in &targets {
            self.fibers[position.0].push(row);
        }
        (self.side == Side::Sigma && targets.len() > 1)
            .then(|| MigrationFinding::duplicated_source_row(other, row, self.named(&targets)))
    }

    /// The target positions (dense ids) one source row reaches: the
    /// shared enumeration's reaches mapped into the base preimage's row
    /// positions.
    fn positions(&self, other: &Ident, index: usize) -> Vec<RowId> {
        arrow_reaches(self.model, other, self.base, index)
            .iter()
            .filter_map(|base_row| {
                self.model.instance.rows[self.base]
                    .iter()
                    .position(|r| r == base_row)
                    .map(RowId)
            })
            .collect()
    }

    /// The Σ witness's named targets: every reached target row, in
    /// deterministic order.
    fn named(&self, targets: &[RowId]) -> Vec<TargetRow> {
        targets
            .iter()
            .map(|&r| TargetRow {
                object: self.target.clone(),
                row: r,
            })
            .collect()
    }

    /// Σ's and Π's empty-fiber findings: one finding per target row no
    /// source row delivers — Σ's `undelivered_target_row`, Π's
    /// `invented_default_row` (the terminal element the product invents).
    fn empty_losses<'a>(
        &'a self,
        fibers: &'a [Vec<RowId>],
    ) -> impl Iterator<Item = MigrationFinding> + 'a {
        fibers
            .iter()
            .enumerate()
            .filter_map(move |(position, fiber)| {
                let finding = match self.side {
                    Side::Sigma => {
                        MigrationFinding::undelivered_target_row(self.target, RowId(position))
                    }
                    Side::Pi => {
                        MigrationFinding::invented_default_row(self.target, RowId(position))
                    }
                };
                fiber.is_empty().then_some(finding)
            })
    }
}
