//! The independent reachability reference for the parity property
//! (moved from the former single-file `projection.rs`): a plain BFS
//! over row-level edges built from an instance's tables. Owned values
//! throughout — nothing here takes or holds mutable state.

use catherine_analysis::projection::Projection;
use catherine_core::model::{Arrow, Ident, Model};
use std::collections::BTreeSet;

/// The BFS cursor: visited rows paired with the fresh frontier.
type Cursor = (BTreeSet<(String, usize)>, Vec<(String, usize)>);

/// Undirected object connectivity, as sorted components. Row-level
/// components over the instance's arrow tables, merged at the object
/// level, then merged by schema adjacency (an endpoint with 0 rows).
pub(crate) fn row_reachable_objects(m: &Model) -> Vec<BTreeSet<String>> {
    let row_components = Graph::of(m).components_of(row_seeds(m));
    let merged = schema_joined(m, object_components(&row_components));
    // Lexicographic set order — the same order `Vec::sort` gives.
    merged
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The undirected row-level edge set: one pair per resolved arrow cell,
/// stored both ways.
struct Graph {
    edges: Vec<((String, usize), (String, usize))>,
}

impl Graph {
    fn of(m: &Model) -> Graph {
        Graph {
            edges: m
                .schema
                .arrows
                .iter()
                .flat_map(|(name, arrow)| {
                    m.instance
                        .values
                        .get(name)
                        .into_iter()
                        .flatten()
                        .enumerate()
                        .filter_map(move |(i, cell)| cell.map(|to| edge(arrow, (i, to.0))))
                })
                .collect(),
        }
    }

    fn neighbors(&self, node: &(String, usize)) -> Vec<(String, usize)> {
        self.edges
            .iter()
            .filter(|(a, _)| a == node)
            .map(|(_, b)| b.clone())
            .collect()
    }

    /// The BFS component one row seed belongs to.
    fn component(&self, seed: &(String, usize)) -> BTreeSet<(String, usize)> {
        self.expand((BTreeSet::from([seed.clone()]), vec![seed.clone()]))
    }

    /// Functional BFS: absorb the frontier, recurse on what is fresh.
    fn expand(&self, cursor: Cursor) -> BTreeSet<(String, usize)> {
        let (seen, frontier) = cursor;
        let fresh: BTreeSet<_> = frontier
            .iter()
            .flat_map(|node| self.neighbors(node))
            .filter(|next| !seen.contains(next))
            .collect();
        if fresh.is_empty() {
            return seen;
        }
        self.expand((
            seen.union(&fresh).cloned().collect(),
            fresh.into_iter().collect(),
        ))
    }

    /// One BFS component per unreached seed, in seed order.
    fn components_of(&self, seeds: Vec<(String, usize)>) -> Vec<BTreeSet<(String, usize)>> {
        seeds
            .into_iter()
            .fold((BTreeSet::new(), Vec::new()), |(seen, comps), seed| {
                if seen.contains(&seed) {
                    (seen, comps)
                } else {
                    let comp = self.component(&seed);
                    (
                        seen.union(&comp).cloned().collect(),
                        [comps, vec![comp]].concat(),
                    )
                }
            })
            .1
    }
}

fn edge(arrow: &Arrow, cell: (usize, usize)) -> ((String, usize), (String, usize)) {
    (
        (arrow.src.0.to_string(), cell.0),
        (arrow.tgt.0.to_string(), cell.1),
    )
}

/// Every row of the instance as a BFS seed.
fn row_seeds(m: &Model) -> Vec<(String, usize)> {
    m.instance
        .rows
        .iter()
        .flat_map(|(object, rows)| (0..rows.len()).map(move |r| (object.0.to_string(), r)))
        .collect()
}

/// Row components merged at the object level: components sharing an
/// object join (transitively, through the sequential fold).
fn object_components(row_components: &[BTreeSet<(String, usize)>]) -> Vec<BTreeSet<String>> {
    let object_sets: Vec<BTreeSet<String>> = row_components
        .iter()
        .map(|comp| comp.iter().map(|(object, _)| object.clone()).collect())
        .collect();
    object_sets.iter().fold(Vec::new(), absorb)
}

/// Union the components touching `comp` into one; none → a fresh one.
fn absorb(groups: Vec<BTreeSet<String>>, comp: &BTreeSet<String>) -> Vec<BTreeSet<String>> {
    let (hits, rest): (Vec<_>, Vec<_>) = groups
        .into_iter()
        .partition(|group| group.iter().any(|object| comp.contains(object)));
    match hits.as_slice() {
        [] => [rest, vec![comp.clone()]].concat(),
        _ => {
            let merged: BTreeSet<_> = hits
                .iter()
                .flat_map(|group| group.iter().cloned())
                .chain(comp.iter().cloned())
                .collect();
            [rest, vec![merged]].concat()
        }
    }
}

/// Merge by schema adjacency: an arrow with an empty endpoint unions
/// the components containing each endpoint; if none (both endpoints
/// unpopulated), open a fresh component.
fn schema_joined(m: &Model, components: Vec<BTreeSet<String>>) -> Vec<BTreeSet<String>> {
    m.schema
        .arrows
        .values()
        .filter(|arrow| has_empty_endpoint(m, arrow))
        .fold(components, join)
}

fn has_empty_endpoint(m: &Model, arrow: &Arrow) -> bool {
    [arrow.src.0.to_string(), arrow.tgt.0.to_string()]
        .iter()
        .any(|name| unpopulated(m, name))
}

fn unpopulated(m: &Model, name: &str) -> bool {
    m.instance
        .rows
        .get(&Ident(name.to_string()))
        .is_none_or(|rows| rows.is_empty())
}

fn join(components: Vec<BTreeSet<String>>, arrow: &Arrow) -> Vec<BTreeSet<String>> {
    let endpoints = [arrow.src.0.to_string(), arrow.tgt.0.to_string()];
    let (touched, rest): (Vec<_>, Vec<_>) = components
        .into_iter()
        .partition(|comp| comp.iter().any(|object| endpoints.contains(object)));
    let merged: BTreeSet<String> = if touched.is_empty() {
        endpoints.into_iter().collect()
    } else {
        touched
            .iter()
            .flat_map(|comp| comp.iter().cloned())
            .collect()
    };
    [rest, vec![merged]].concat()
}

/// The projection's islands as object sets, comparable to the reference.
pub(crate) fn islands(proj: &Projection) -> Vec<BTreeSet<String>> {
    proj.islands
        .iter()
        .map(|island| island.objects.iter().cloned().collect())
        .collect()
}
