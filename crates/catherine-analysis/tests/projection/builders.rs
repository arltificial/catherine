//! Document + assertion builders for the projection tests (moved from
//! the former single-file `projection.rs`: only that binary uses them).
//! Owned constructors throughout — nothing here takes or holds mutable state.

use catherine_analysis::projection::{Projection, Rail};
use catherine_core::model::{
    Arrow, ConstraintStatus, Equation, Ident, Instance, Model, Path, RowId, Schema, Version,
};
use catherine_core::parse;
use std::path::PathBuf;

// ── document builders (owned, by value) ───────────────────────────────

pub(crate) fn empty_model(schema: Schema) -> Model {
    Model {
        format_version: Version::default(),
        schema,
        instance: Instance::default(),
        schema_map: None,
        rule_presentation: None,
        instance_map: None,
        completeness: None,
        scales: None,
    }
}

/// The parts of one schema fixture, grouped so the builder stays within
/// the two-parameter test limit.
pub(crate) struct SchemaInput<'a> {
    pub(crate) objects: &'a [&'a str],
    pub(crate) arrows: &'a [(&'a str, &'a str, &'a str)],
    /// Equations, accepted (P0: `Accepted` when the document omits a
    /// status); these builders spell the accepted surface directly.
    pub(crate) equations: &'a [(&'a [&'a str], &'a [&'a str])],
    /// Proposed twin equations — rejected from the legend, never arming.
    pub(crate) proposed: &'a [(&'a [&'a str], &'a [&'a str])],
}

pub(crate) fn schema(input: SchemaInput<'_>) -> Schema {
    let proposed_equations: Vec<Equation> = input
        .proposed
        .iter()
        .map(|(l, r)| proposed((l, r)))
        .collect();
    Schema {
        objects: input
            .objects
            .iter()
            .map(|o| (Ident(o.to_string()), ()))
            .collect(),
        arrows: input
            .arrows
            .iter()
            .map(|(name, src, tgt)| (Ident(name.to_string()), arrow(src, tgt)))
            .collect(),
        equations: input
            .equations
            .iter()
            .map(|(l, r)| accepted((l, r)))
            .chain(proposed_equations)
            .collect(),
        ..Schema::default()
    }
}

fn arrow(src: &str, tgt: &str) -> Arrow {
    Arrow {
        src: Ident(src.to_string()),
        tgt: Ident(tgt.to_string()),
    }
}

fn path(names: &[&str]) -> Path {
    Path(names.iter().map(|n| Ident(n.to_string())).collect())
}

/// An accepted equation fixture from its two paths.
fn accepted(paths: (&[&str], &[&str])) -> Equation {
    Equation {
        lhs: path(paths.0),
        rhs: path(paths.1),
        rationale: String::new(),
        status: ConstraintStatus::Accepted,
    }
}

/// A proposed twin of an accepted equation, same paths.
pub(crate) fn proposed(paths: (&[&str], &[&str])) -> Equation {
    Equation {
        status: ConstraintStatus::Proposed,
        ..accepted(paths)
    }
}

pub(crate) fn instance(rows: &[(&str, usize)], tables: &[(&str, Vec<Option<usize>>)]) -> Instance {
    Instance {
        rows: rows
            .iter()
            .map(|(object, n)| (Ident(object.to_string()), (0..*n).map(RowId).collect()))
            .collect(),
        values: tables
            .iter()
            .map(|(arrow, cells)| {
                (
                    Ident(arrow.to_string()),
                    cells.iter().map(|c| c.map(RowId)).collect(),
                )
            })
            .collect(),
    }
}

pub(crate) fn model(schema: Schema, instance: Instance) -> Model {
    Model {
        format_version: Version::default(),
        schema,
        instance,
        schema_map: None,
        rule_presentation: None,
        instance_map: None,
        completeness: None,
        scales: None,
    }
}

// ── fixture + assertion helpers (unwrap/expect budget lives here) ─────

/// The JSON fixture files of a corpus directory.
pub(crate) fn corpus(dir: &str) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .expect("fixture corpus present")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
        .collect()
}

/// A named fixture file's text.
pub(crate) fn fixture(rel: &str) -> String {
    let path = format!(
        "{}/../../fixtures/migration/{}",
        env!("CARGO_MANIFEST_DIR"),
        rel
    );
    std::fs::read_to_string(path).expect("fixture present and readable")
}

/// A fixture corpus file's text.
pub(crate) fn fixture_at(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).expect("fixture readable")
}

/// A named fixture, parsed.
pub(crate) fn parsed_fixture(rel: &str) -> Model {
    parse::parse(&fixture(rel)).expect("fixture parses")
}

/// The rail one declared object renders as.
pub(crate) fn rail_of<'a>(proj: &'a Projection, object: &str) -> &'a Rail {
    proj.rails
        .iter()
        .find(|r| r.object == object)
        .unwrap_or_else(|| panic!("rail {object} present"))
}

/// The serialized JSON envelope of one projection.
pub(crate) fn envelope(proj: &Projection) -> String {
    serde_json::to_string(proj).expect("the projection serializes")
}
