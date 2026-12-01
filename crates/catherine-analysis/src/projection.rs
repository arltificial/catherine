//! Purpose: the read-only diagram projection (openspec change
//! `add-diagram-surface`, tasks 2.1–2.2) — the derived rows every
//! renderer of task group 3 consumes: rails (declared objects + row
//! counts), wires (declared arrows), the equation legend, the island
//! partition, and the annotated absences.
//!
//! Responsibilities: `project` turns a parsed [`Model`] into a
//! [`Projection`] deterministically — no check execution, no mutation,
//! no new analysis beyond the island WCC, which falls out of the
//! existing `query` closure run over each arrow together with its
//! reverse (`Decision 4`); 0-row objects have no rows to travel through
//! and cluster by schema adjacency instead. Absence is annotated, never
//! silently clean (`Decision 3`): missing wires, empty-armed objects,
//! the all-empty state, and the empty-wiring marker all ride along.
//! Rationale: the projection carries declared facts and the component
//! partition only — no rendering, no ordering beyond the deterministic
//! sorts pinned here, no path calculus over equations (the legend is
//! presentation of declared text). Multiplicity is the edges view's
//! contract (`Decision 7`): dedup happens in renderers, not here.

use crate::query::{self, Direction, NodeRef, Query};
use catherine_core::instance::TypedInstance;
use catherine_core::model::{Arrow, ConstraintStatus, Equation, Ident, Model, Schema};
use serde::Serialize;
use std::collections::BTreeSet;

/// One declared object as a rail: its instance row count and whether it
/// renders empty-and-armed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rail {
    pub object: String,
    pub rows: usize,
    /// `true` iff the object has 0 rows and at least one accepted
    /// equation names it as domain object (design Decision 4's armed
    /// definition).
    pub armed: bool,
}

/// One declared arrow as a wire between its source and target rails.
/// Declared facts only — a duplicated declaration's multiplicity is the
/// edges view's contract, dedup happens in renderers (`Decision 7`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Wire {
    pub arrow: String,
    pub from: String,
    pub to: String,
}

/// One accepted equation as an identified path pair for the legend —
/// presentation of declared text, never a fused diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LegendRow {
    /// The equation's spelling, `lhs = rhs` with arrow names composed
    /// in order.
    pub equation: String,
    /// The lhs path as its arrow-name sequence.
    pub lhs: Vec<String>,
    /// The rhs path as its arrow-name sequence.
    pub rhs: Vec<String>,
}

/// One island: the objects of one weakly-connected component, sorted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Island {
    pub objects: Vec<String>,
}

/// The annotated absences (`Decision 3`): a view is never cleaner than
/// the artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Annotation {
    /// A cluster disconnected from the rest — no declared populated
    /// arrow carries a row between it and any other cluster.
    MissingWire { cluster: String, reason: String },
    /// An object with 0 rows that an accepted equation names as domain
    /// object: empty-and-armed, distinct from merely empty.
    EmptyArmed { object: String },
    /// Every declared object has 0 rows — the all-empty state.
    AllEmpty,
    /// The declared wiring is empty — the labeled empty-case marker
    /// (`no_wiring`-style), never a silently clean view.
    NoWiring,
}

/// The full projection of one parsed document: everything the four
/// views derive from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Projection {
    pub rails: Vec<Rail>,
    pub wires: Vec<Wire>,
    pub legend: Vec<LegendRow>,
    pub islands: Vec<Island>,
    pub annotations: Vec<Annotation>,
}

/// Project a parsed document: rails in canonical (sorted) object order,
/// wires in canonical arrow order, the legend in the schema's canonical
/// equation order, islands sorted by first object name. Pure: parses
/// nothing, executes no check, mutates nothing.
pub fn project(model: &Model) -> Projection {
    let schema = &model.schema;
    let typed = TypedInstance::build(schema, &model.instance);
    let rails = rails(schema, &typed);
    let wires = wires(schema);
    let legend = legend(schema);
    let islands = islands(schema, &typed);
    let annotations = annotations(&rails, &wires, &islands);
    Projection {
        rails,
        wires,
        legend,
        islands,
        annotations,
    }
}

/// Every declared object is a rail, in canonical order, with its row
/// count and the armed flag (`armed` = 0 rows and an accepted equation
/// naming it as domain object).
fn rails(schema: &Schema, typed: &TypedInstance) -> Vec<Rail> {
    let armed_objects = armed_domain_objects(schema);
    schema
        .objects
        .keys()
        .map(|name| {
            let rows = typed.rows().get(name).map_or(0, |r| r.len());
            Rail {
                object: name.0.clone(),
                rows,
                armed: rows == 0 && armed_objects.contains(&name.0),
            }
        })
        .collect()
}

/// The objects some accepted equation names as its domain object: the
/// source of the lhs path's first arrow (the rhs is parallel; the lhs
/// is the presentation side).
fn armed_domain_objects(schema: &Schema) -> BTreeSet<String> {
    schema
        .equations
        .iter()
        .filter(|equation| equation.status == ConstraintStatus::Accepted)
        .filter_map(|equation| domain_arrow(schema, equation))
        .map(|arrow| arrow.src.0.clone())
        .collect()
}

/// The arrow an accepted equation's presentation side starts from; a
/// path whose first arrow is unknown to the schema names nothing.
fn domain_arrow<'a>(schema: &'a Schema, equation: &Equation) -> Option<&'a Arrow> {
    let path = if equation.lhs.0.is_empty() {
        &equation.rhs.0
    } else {
        &equation.lhs.0
    };
    schema.arrows.get(path.first()?)
}

/// Every declared arrow is a wire, in canonical order.
fn wires(schema: &Schema) -> Vec<Wire> {
    schema
        .arrows
        .iter()
        .map(|(name, arrow)| Wire {
            arrow: name.0.clone(),
            from: arrow.src.0.clone(),
            to: arrow.tgt.0.clone(),
        })
        .collect()
}

/// Accepted equations as legend rows, in the schema's canonical order —
/// path spellings as arrow-name sequences.
fn legend(schema: &Schema) -> Vec<LegendRow> {
    let spell = |path: &[Ident]| -> Vec<String> { path.iter().map(|a| a.0.clone()).collect() };
    let render = |lhs: &[String], rhs: &[String]| -> String {
        let side = |p: &[String]| p.join(" ∘ ");
        format!("{} = {}", side(lhs), side(rhs))
    };
    schema
        .equations
        .iter()
        .filter(|e| e.status == ConstraintStatus::Accepted)
        .map(|e| {
            let lhs = spell(&e.lhs.0);
            let rhs = spell(&e.rhs.0);
            LegendRow {
                equation: render(&lhs, &rhs),
                lhs,
                rhs,
            }
        })
        .collect()
}

/// The weakly-connected components (`Decision 4`): the `query` closure
/// over each seed row in both directions groups populated rows; 0-row
/// objects have no rows to travel through and join by schema adjacency
/// instead — a declared arrow incident to a 0-row object merges its
/// endpoint clusters even though no row moves.
fn islands(schema: &Schema, typed: &TypedInstance) -> Vec<Island> {
    let groups = row_groups(schema, typed);
    let groups = ensure_declared_objects(schema, &groups);
    let mut groups = merge_empty_adjacency(schema, typed, groups);
    // Islands sorted by their first object name.
    groups.sort_by(|a, b| a.iter().next().cmp(&b.iter().next()));
    groups
        .into_iter()
        .map(|objects| Island {
            objects: objects.into_iter().collect(),
        })
        .collect()
}

/// Everything the closure runs share: the schema, the typed instance,
/// and the declared arrow names (the morphism set, both directions).
struct ClosureCtx<'a> {
    schema: &'a Schema,
    typed: &'a TypedInstance,
    morphisms: Vec<&'a str>,
}

impl<'a> ClosureCtx<'a> {
    fn new(schema: &'a Schema, typed: &'a TypedInstance) -> Self {
        ClosureCtx {
            schema,
            typed,
            morphisms: schema.arrows.keys().map(|k| k.0.as_str()).collect(),
        }
    }
}

/// Row-level components over the undirected closure, merged into
/// object groups: every populated object starts a singleton, and each
/// row component unions its member objects pairwise — two objects
/// share an island iff some row component spans both.
fn row_groups(schema: &Schema, typed: &TypedInstance) -> Vec<BTreeSet<String>> {
    let ctx = ClosureCtx::new(schema, typed);
    let singletons: Vec<BTreeSet<String>> = typed
        .rows()
        .keys()
        .map(|name| BTreeSet::from([(name.0.clone())]))
        .collect();
    component_object_pairs(&ctx, typed)
        .into_iter()
        .fold(singletons, |groups, (a, b)| merge_groups(groups, &a, &b))
}

/// The pairwise object joins implied by each undirected row component,
/// in deterministic seed order.
fn component_object_pairs(ctx: &ClosureCtx<'_>, typed: &TypedInstance) -> Vec<(String, String)> {
    let mut seen: BTreeSet<NodeRef> = BTreeSet::new();
    let mut pairs = Vec::new();
    for seed in sorted_seeds(typed) {
        if seen.contains(&seed) {
            continue;
        }
        pairs.extend(seed_component_objects(&seed, ctx, &mut seen));
    }
    pairs
}

/// Every row of the instance as a seed node, sorted.
fn sorted_seeds(typed: &TypedInstance) -> Vec<NodeRef> {
    let mut seeds: Vec<NodeRef> = typed
        .rows()
        .iter()
        .flat_map(|(name, rows)| {
            rows.iter()
                .map(|row| NodeRef {
                    object: name.clone(),
                    row: *row,
                })
                .collect::<Vec<_>>()
        })
        .collect();
    seeds.sort();
    seeds
}

/// The consecutive object joins of the undirected component one seed
/// belongs to, sorted; marks the whole row component visited.
fn seed_component_objects(
    seed: &NodeRef,
    ctx: &ClosureCtx<'_>,
    seen: &mut BTreeSet<NodeRef>,
) -> Vec<(String, String)> {
    let component: BTreeSet<NodeRef> = closure(Direction::Forward, seed, ctx)
        .into_iter()
        .chain(closure(Direction::Backward, seed, ctx))
        .collect();
    seen.extend(component.iter().cloned());
    // A `BTreeSet` sorts and dedups: consecutive pairs are the join
    // chain the pairwise merge unions from.
    let objects: BTreeSet<String> = component.into_iter().map(|node| node.object.0).collect();
    objects
        .iter()
        .zip(objects.iter().skip(1))
        .map(|(a, b)| (a.clone(), b.clone()))
        .collect()
}

/// 0-row objects have no rows to travel through; they start as their
/// own groups unless a row component already claimed them. Unclaimed
/// objects are appended after the claimed groups, in canonical order.
fn ensure_declared_objects(schema: &Schema, groups: &[BTreeSet<String>]) -> Vec<BTreeSet<String>> {
    let claimed = |name: &Ident| groups.iter().any(|group| group.contains(&name.0));
    let missing = schema.objects.keys().filter(|name| !claimed(name));
    groups
        .iter()
        .cloned()
        .chain(missing.map(|name| BTreeSet::from([(name.0.clone())])))
        .collect()
}

/// Schema adjacency: an arrow with a 0-row endpoint unions the two
/// endpoint groups (whether both, one, or neither endpoint is empty —
/// an unpopulated object hangs off its arrow's schema neighbor).
fn merge_empty_adjacency(
    schema: &Schema,
    typed: &TypedInstance,
    groups: Vec<BTreeSet<String>>,
) -> Vec<BTreeSet<String>> {
    let empty = |name: &Ident| typed.rows().get(name).map_or(0, |r| r.len()) == 0;
    schema
        .arrows
        .values()
        .filter(|arrow| empty(&arrow.src) || empty(&arrow.tgt))
        .fold(groups, |groups, arrow| {
            merge_groups(groups, &arrow.src.0, &arrow.tgt.0)
        })
}

/// Union the two endpoint groups; a group joined with itself or a
/// missing endpoint leaves the groups unchanged.
fn merge_groups(groups: Vec<BTreeSet<String>>, a: &str, b: &str) -> Vec<BTreeSet<String>> {
    let (joined, rest): (Vec<_>, Vec<_>) = groups
        .into_iter()
        .partition(|group| group.contains(a) || group.contains(b));
    match joined.as_slice() {
        // Neither or exactly one endpoint claimed: nothing to union.
        [] | [_] => [rest, joined].concat(),
        _ => {
            let merged: BTreeSet<String> = joined
                .iter()
                .flat_map(|group| group.iter().cloned())
                .collect();
            [rest, vec![merged]].concat()
        }
    }
}

fn closure(direction: Direction, seed: &NodeRef, ctx: &ClosureCtx<'_>) -> Vec<NodeRef> {
    match query::run(
        &Query {
            direction,
            seeds: std::iter::once(seed.clone()).collect(),
            morphisms: ctx.morphisms.iter().map(|m| Ident(m.to_string())).collect(),
        },
        ctx.schema,
        ctx.typed,
    ) {
        Ok(reached) => reached.into_iter().collect(),
        // Unreachable: the seeds are the instance's own rows, so
        // `seeds_exist` cannot reject — and the traversal is total.
        Err(_) => Vec::new(),
    }
}

/// The annotated absences (`Decision 3`), in a deterministic order:
/// missing wires, empty-armed objects, then the state markers.
fn annotations(rails: &[Rail], wires: &[Wire], islands: &[Island]) -> Vec<Annotation> {
    let mut out = Vec::new();
    if islands.len() > 1 {
        for island in islands {
            let cluster = island.objects.join(", ");
            out.push(Annotation::MissingWire {
                cluster,
                reason:
                    "no declared populated arrow carries a row between this cluster and any other"
                        .to_string(),
            });
        }
    }
    for rail in rails {
        if rail.armed {
            out.push(Annotation::EmptyArmed {
                object: rail.object.clone(),
            });
        }
    }
    if rails.iter().all(|r| r.rows == 0) && !rails.is_empty() {
        out.push(Annotation::AllEmpty);
    }
    if wires.is_empty() {
        out.push(Annotation::NoWiring);
    }
    out
}
