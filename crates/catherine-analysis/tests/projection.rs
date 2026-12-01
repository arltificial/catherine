//! The projection property + scenario tests (openspec change
//! `add-diagram-surface`, RED tasks 2.1–2.2).
//!
//! Purpose: pin the island partition contract — exhaustive and disjoint
//! over every declared object; two objects share a cluster iff their
//! rows are mutually reachable through the `query` closure (or, for
//! 0-row objects, schema adjacency joins them); parity with a plain
//! reference reachability walk over the fixture corpus; the all-empty
//! and empty-armed scenarios render as annotated absences, never a
//! silently clean surface.
//!
//! Responsibilities: build real kernel documents (parsed fixture files
//! and small in-test documents), run `projection::project`, and assert
//! structurally against an independent BFS reference (`projection/
//! reference.rs` — the parity discipline of `query_parity.rs`: two
//! renderings of one walk must agree).

#[path = "projection/builders.rs"]
mod builders;

#[path = "projection/reference.rs"]
mod reference;

use builders::{
    corpus, empty_model, envelope, fixture_at, instance, model, parsed_fixture, rail_of, schema,
    SchemaInput,
};
use catherine_analysis::projection::{project, Annotation};
use catherine_core::parse;
use reference::{islands, row_reachable_objects};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A schema fixture without proposed equations — the common case.
fn plain<'a>(objects: &'a [&'a str], arrows: &'a [(&'a str, &'a str, &'a str)]) -> SchemaInput<'a> {
    SchemaInput {
        objects,
        arrows,
        equations: &[],
        proposed: &[],
    }
}

// ── property 1: the partition is exhaustive and disjoint ──────────────

#[test]
fn partition_is_exhaustive_and_disjoint() {
    let m = model(
        schema(SchemaInput {
            objects: &["a", "b", "c", "d"],
            arrows: &[("f", "a", "b"), ("g", "c", "d")],
            equations: &[],
            proposed: &[],
        }),
        instance(
            &[("a", 2), ("b", 2), ("c", 1), ("d", 1)],
            &[("f", vec![Some(0), None]), ("g", vec![Some(0)])],
        ),
    );
    let proj = project(&m);
    let got = islands(&proj);
    let total: usize = got.iter().map(|cluster| cluster.len()).sum();
    assert_eq!(total, 4, "every declared object appears exactly once");
    // Sorted + deduplicated set order: duplicates would shrink the set.
    let deduped: Vec<BTreeSet<String>> = got
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(
        deduped.len(),
        got.len(),
        "no object appears in two clusters"
    );
    assert_eq!(
        deduped,
        vec![
            BTreeSet::from(["a".into(), "b".into()]),
            BTreeSet::from(["c".into(), "d".into()])
        ],
        "the dangling cell in f leaves a—b one cluster; g joins c—d"
    );
}

#[test]
fn every_declared_object_is_a_rail() {
    let m = model(
        schema(plain(&["live", "ghost"], &[("f", "live", "ghost")])),
        instance(&[("live", 3)], &[("f", vec![None, None, None])]),
    );
    let proj = project(&m);
    assert_eq!(proj.rails.len(), 2, "unpopulated objects are not dropped");
    let ghost = rail_of(&proj, "ghost");
    assert_eq!(ghost.rows, 0, "ghost carries its row count");
    assert!(!ghost.armed, "ghost has no accepted equation naming it");
    let live = rail_of(&proj, "live");
    assert_eq!(live.rows, 3);
    assert_eq!(
        proj.wires.len(),
        1,
        "declared arrows are wires even when dangling"
    );
}

// ── property 2: share a cluster iff rows are mutually reachable ───────

#[test]
fn cluster_iff_rows_mutually_reachable() {
    // a->b populated: one cluster; c isolated (populated, no outgoing
    // row reaches anywhere): its own island; e->f all empty: schema
    // adjacency joins them.
    let m = model(
        schema(SchemaInput {
            objects: &["a", "b", "c", "e", "f"],
            arrows: &[("f", "a", "b"), ("h", "e", "f")],
            equations: &[],
            proposed: &[],
        }),
        instance(&[("a", 1), ("b", 1), ("c", 2)], &[("f", vec![Some(0)])]),
    );
    let proj = project(&m);
    let got = islands(&proj);
    assert_eq!(
        got,
        vec![
            BTreeSet::from(["a".into(), "b".into()]),
            BTreeSet::from(["c".into()]),
            BTreeSet::from(["e".into(), "f".into()]),
        ]
    );
    // Reference walk agrees (already in sorted order).
    assert_eq!(
        got,
        row_reachable_objects(&m),
        "projection agrees with the reference BFS"
    );
}

// ── property 3: parity with the query closure on the fixture corpus ───

#[test]
fn parity_with_query_closure_on_fixture_corpus() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/migration");
    let files = corpus(dir);
    let checked: Vec<&PathBuf> = files
        .iter()
        .filter(|path| {
            let text = fixture_at(path);
            let Ok(m) = parse::parse(&text) else {
                return false; // parse-refusing fixtures are the CLI's contract, not ours
            };
            // The closure discipline: no pair of objects is separated
            // whose rows reach each other — re-checked through the row
            // components before adjacency merging.
            assert_eq!(
                islands(&project(&m)),
                row_reachable_objects(&m),
                "partition parity with the reference walk failed for {}",
                path.display()
            );
            true
        })
        .collect();
    assert!(
        !checked.is_empty(),
        "the corpus contributed at least one document"
    );
}

#[test]
fn connected_body_is_one_cluster_with_no_missing_wire() {
    let m = parsed_fixture("bogart_rehearsal.ct.json");
    let proj = project(&m);
    let got = islands(&proj);
    assert_eq!(got.len(), 1, "fully populated connected body: one cluster");
    assert_eq!(
        got[0],
        BTreeSet::from([
            "RawCapture".to_string(),
            "RawDocument".to_string(),
            "RawPage".to_string(),
        ])
    );
    assert!(
        !proj
            .annotations
            .iter()
            .any(|a| matches!(a, Annotation::MissingWire { .. })),
        "the connected body carries no missing-wire absence"
    );
}

// ── property 4: the all-empty instance renders by schema shape ────────

#[test]
fn all_empty_schema_connected_is_one_cluster() {
    let m = empty_model(schema(SchemaInput {
        objects: &["a", "b", "c"],
        arrows: &[("f", "a", "b"), ("g", "b", "c")],
        equations: &[],
        proposed: &[],
    }));
    let proj = project(&m);
    assert_eq!(
        islands(&proj),
        vec![BTreeSet::from(["a".into(), "b".into(), "c".into()])],
        "schema adjacency clusters empty rails"
    );
    assert!(
        proj.annotations.contains(&Annotation::AllEmpty),
        "the all-empty state is annotated"
    );
    assert!(
        !proj
            .annotations
            .iter()
            .any(|a| matches!(a, Annotation::MissingWire { .. })),
        "a schema-connected model invents no absence"
    );
    for rail in &proj.rails {
        assert_eq!(rail.rows, 0);
    }
}

#[test]
fn wires_empty_carries_the_labeled_marker() {
    let m = empty_model(schema(plain(&["solo"], &[])));
    let proj = project(&m);
    assert!(
        proj.annotations.contains(&Annotation::NoWiring),
        "Decision 3: no wires means the labeled marker, never clean output"
    );
    assert_eq!(islands(&proj), vec![BTreeSet::from(["solo".into()])]);
}

// ── scenario: empty-and-armed renders distinctly ──────────────────────

#[test]
fn empty_armed_object_is_annotated() {
    let m = model(
        schema(SchemaInput {
            objects: &["a", "b"],
            arrows: &[("f", "a", "b")],
            // accepted equation naming f: domain object a
            equations: &[(&["f"], &["f"])],
            proposed: &[],
        }),
        instance(&[("a", 0)], &[]),
    );
    let proj = project(&m);
    let a = rail_of(&proj, "a");
    assert!(
        a.armed,
        "a has 0 rows and an accepted equation names it as domain object"
    );
    assert!(
        proj.annotations
            .contains(&Annotation::EmptyArmed { object: "a".into() }),
        "the empty-armed state is an annotated absence"
    );
    // The legend names both sides of the accepted equation.
    assert_eq!(proj.legend.len(), 1);
    assert_eq!(proj.legend[0].lhs, vec!["f".to_string()]);
    assert_eq!(proj.legend[0].rhs, vec!["f".to_string()]);
    // A merely empty object is not armed.
    let b = rail_of(&proj, "b");
    assert!(!b.armed);
}

#[test]
fn proposed_equations_do_not_arm_or_enter_the_legend() {
    let s = schema(SchemaInput {
        objects: &["a", "b"],
        arrows: &[("f", "a", "b")],
        equations: &[(&["f"], &["f"])],
        proposed: &[(&["f"], &["f"])], // the accepted equation's proposed twin
    });
    let proj = project(&empty_model(s));
    assert_eq!(
        proj.legend.len(),
        1,
        "accepted equations only in the legend"
    );
    let a = rail_of(&proj, "a");
    assert!(a.armed);
}

#[test]
fn projection_is_deterministic_and_serializable() {
    let m = model(
        schema(SchemaInput {
            objects: &["a", "b"],
            arrows: &[("f", "a", "b")],
            equations: &[(&["f"], &["f"])],
            proposed: &[],
        }),
        instance(&[("a", 1)], &[("f", vec![Some(0)])]),
    );
    let one = project(&m);
    let two = project(&m);
    assert_eq!(one, two, "same document, same projection");
    let json = envelope(&one);
    assert!(json.contains("rails") && json.contains("islands"));
}
