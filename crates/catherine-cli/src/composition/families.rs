//! Purpose: the composition families' anchor law (beads
//! `catherine-svn`, design note
//! `docs/design/composition-families-2026-12-30.md`) — resolve each
//! finding the joint check emits to the schema object its offending
//! cell(s) live on, and hand the grouping to the analysis cluster.
//!
//! Responsibilities: [`anchor`] resolves the entity plus the arrows
//! involved per witness shape — the declaration-indexed shapes through
//! their declaration, the arrow-named shapes through the arrow, the
//! path-named shapes through their first arrow; [`families`] anchors
//! every finding and clusters the anchored ones in walk order.
//! Structurally anchorless shapes — the uncovered-inputs class and the
//! granularity lint — name no shared object and render only as
//! findings, never as families (documented, not silent: both still
//! render fully in `data.findings`).
//!
//! Rationale: one aggregate view beside the findings, never a second
//! detection pass; the anchor law is total over every shape the check
//! walk emits (`engine_families` + `order_findings`: dangling,
//! equations, keys, coproducts, pullbacks, orders). Unreachable shapes
//! (naturality over instance maps, migration naturality) resolve by the
//! same law when the schema can resolve their path.

use catherine_analysis::obstructions::{cluster, Entry, Family};
use catherine_core::findings::{
    ConnectionWitness, ContradictionWitness, DomainQuestion, FindingKind, OrderWitness,
    ViolationWitness,
};
use catherine_core::model::{Ident, Path, Schema};

use crate::render::SourcedFinding;

/// The composition families: every anchored finding clusters on its
/// anchor entity, members in the walk's natural order.
pub(crate) fn families<'a>(
    schema: &'a Schema,
    findings: &'a [SourcedFinding],
) -> Vec<Family<'a, Ident, SourcedFinding>> {
    cluster(findings.iter().filter_map(|finding| {
        anchor(schema, finding).map(|(entity, arrows)| Entry {
            entity,
            arrows,
            member: finding,
        })
    }))
}

/// One finding's anchor: the entity plus the arrows involved, `None`
/// when the shape names no shared object.
fn anchor<'a>(
    schema: &'a Schema,
    finding: &'a SourcedFinding,
) -> Option<(&'a Ident, Vec<&'a Ident>)> {
    match &finding.finding.kind {
        FindingKind::Violation(witness) => violation_anchor(schema, witness),
        FindingKind::Dangling(witness) => arrow_anchor(schema, &witness.arrow),
        FindingKind::Redundant(witness) => {
            path_anchor(schema, &witness.derivable, Some(&witness.reducing))
        }
        FindingKind::Contradiction(witness) => contradiction_anchor(schema, witness),
        FindingKind::Underconstraint(witness) => match &witness.case {
            DomainQuestion::ParallelPaths { lhs, rhs } => path_anchor(schema, lhs, Some(rhs)),
            DomainQuestion::UncoveredInputs { .. } => None,
        },
        FindingKind::Granularity(_) => None,
    }
}

/// A violation witness's anchor through its violated declaration or
/// named arrow.
fn violation_anchor<'a>(
    schema: &'a Schema,
    witness: &'a ViolationWitness,
) -> Option<(&'a Ident, Vec<&'a Ident>)> {
    match witness {
        ViolationWitness::Equation(witness) => schema
            .equations
            .get(witness.equation)
            .and_then(|equation| path_anchor(schema, &equation.lhs, Some(&equation.rhs))),
        ViolationWitness::Key(witness) => {
            let key = schema.keys.get(witness.key)?;
            Some((&key.object, borrowed(&key.arrows)))
        }
        ViolationWitness::Naturality(witness) => arrow_anchor(schema, &witness.arrow),
        ViolationWitness::MigrationNaturality(witness) => witness.path.first().and_then(|first| {
            arrow_anchor(schema, first).map(|(entity, _)| (entity, borrowed(&witness.path)))
        }),
        ViolationWitness::Coproduct(witness) => {
            let coproduct = schema.coproducts.get(witness.coproduct)?;
            Some((&coproduct.object, borrowed(&coproduct.arrows)))
        }
        ViolationWitness::Pullback(witness) => pullback_anchor(schema, witness),
        ViolationWitness::Order(witness) => order_anchor(schema, witness),
    }
}

/// A pullback verdict's anchor: the square's apex object, with the legs
/// and cospan arrows involved.
fn pullback_anchor<'a>(
    schema: &'a Schema,
    witness: &'a catherine_core::findings::PullbackWitness,
) -> Option<(&'a Ident, Vec<&'a Ident>)> {
    let pullback = schema.pullbacks.get(witness.pullback())?;
    let arrows = pullback.legs.iter().chain(pullback.cospan.iter()).collect();
    Some((&pullback.apex, arrows))
}

/// An order-family witness's anchor: the declaring order's object, with
/// the verdict's arrows involved.
fn order_anchor<'a>(
    schema: &'a Schema,
    witness: &'a OrderWitness,
) -> Option<(&'a Ident, Vec<&'a Ident>)> {
    let index = match witness {
        OrderWitness::Extensive { order, .. } | OrderWitness::Monotone { order, .. } => *order,
        OrderWitness::Connection(connection) => connection.order(),
    };
    let declared = schema.orders.get(index)?;
    let arrows = match witness {
        OrderWitness::Extensive {
            closure, predicate, ..
        } => std::iter::once(closure).chain(predicate.iter()).collect(),
        OrderWitness::Monotone { closure, .. } => vec![closure],
        OrderWitness::Connection(connection) => match connection {
            ConnectionWitness::Forward { f, g, .. } | ConnectionWitness::Converse { f, g, .. } => {
                vec![f, g]
            }
        },
    };
    Some((&declared.object, arrows))
}

/// A contradiction scope's anchor: the first declaration family that
/// resolves, with every named declaration's arrows involved.
fn contradiction_anchor<'a>(
    schema: &'a Schema,
    witness: &'a ContradictionWitness,
) -> Option<(&'a Ident, Vec<&'a Ident>)> {
    let entity = contradiction_entity(schema, witness)?;
    Some((entity, contradiction_arrows(schema, witness)))
}

/// The scope's entity: the first declaration family that resolves —
/// equations, then keys, coproducts, pullbacks.
fn contradiction_entity<'a>(
    schema: &'a Schema,
    witness: &'a ContradictionWitness,
) -> Option<&'a Ident> {
    witness
        .scope
        .iter()
        .filter_map(|index| equation_entity(schema, *index))
        .next()
        .or_else(|| keys_entity(schema, witness))
        .or_else(|| coproducts_entity(schema, witness))
        .or_else(|| pullbacks_entity(schema, witness))
}

/// The first key declaration's object, when the witness names one.
fn keys_entity<'a>(schema: &'a Schema, witness: &'a ContradictionWitness) -> Option<&'a Ident> {
    witness
        .keys
        .first()
        .and_then(|i| schema.keys.get(*i))
        .map(|k| &k.object)
}

/// The first coproduct declaration's object, when the witness names one.
fn coproducts_entity<'a>(
    schema: &'a Schema,
    witness: &'a ContradictionWitness,
) -> Option<&'a Ident> {
    witness
        .coproducts
        .first()
        .and_then(|i| schema.coproducts.get(*i))
        .map(|c| &c.object)
}

/// The first pullback declaration's apex, when the witness names one.
fn pullbacks_entity<'a>(
    schema: &'a Schema,
    witness: &'a ContradictionWitness,
) -> Option<&'a Ident> {
    witness
        .pullbacks
        .first()
        .and_then(|i| schema.pullbacks.get(*i))
        .map(|p| &p.apex)
}

/// One equation's domain object, via its lhs path's first arrow.
fn equation_entity<'a>(schema: &'a Schema, index: usize) -> Option<&'a Ident> {
    let equation = schema.equations.get(index)?;
    let first = equation.lhs.0.first()?;
    Some(&schema.arrows.get(first)?.src)
}

/// Every named declaration's arrows: the scope equations' paths, the
/// keys' tuples, the coproducts' injections, the pullbacks' squares.
fn contradiction_arrows<'a>(
    schema: &'a Schema,
    witness: &'a ContradictionWitness,
) -> Vec<&'a Ident> {
    let equations = witness
        .scope
        .iter()
        .filter_map(|index| schema.equations.get(*index))
        .flat_map(|equation| equation.lhs.0.iter().chain(equation.rhs.0.iter()));
    let keys = witness
        .keys
        .iter()
        .filter_map(|index| schema.keys.get(*index))
        .flat_map(|key| key.arrows.iter());
    let coproducts = witness
        .coproducts
        .iter()
        .filter_map(|index| schema.coproducts.get(*index))
        .flat_map(|coproduct| coproduct.arrows.iter());
    let pullbacks = witness
        .pullbacks
        .iter()
        .filter_map(|index| schema.pullbacks.get(*index))
        .flat_map(|pullback| pullback.legs.iter().chain(pullback.cospan.iter()));
    equations
        .chain(keys)
        .chain(coproducts)
        .chain(pullbacks)
        .collect()
}

/// An arrow-named witness's anchor: the arrow's source object.
fn arrow_anchor<'a>(schema: &'a Schema, arrow: &'a Ident) -> Option<(&'a Ident, Vec<&'a Ident>)> {
    let declared = schema.arrows.get(arrow)?;
    Some((&declared.src, vec![arrow]))
}

/// A path-named witness's anchor: the first path's source object, with
/// both paths' arrows involved.
fn path_anchor<'a>(
    schema: &'a Schema,
    lhs: &'a Path,
    rhs: Option<&'a Path>,
) -> Option<(&'a Ident, Vec<&'a Ident>)> {
    let first = lhs.0.first()?;
    let declared = schema.arrows.get(first)?;
    let arrows = match rhs {
        Some(rhs) => lhs.0.iter().chain(rhs.0.iter()).collect(),
        None => borrowed(&lhs.0),
    };
    Some((&declared.src, arrows))
}

/// A borrowed copy of an arrow list, order preserved.
fn borrowed(arrows: &[Ident]) -> Vec<&Ident> {
    arrows.iter().collect()
}
