//! Purpose: the SQL check emitter (beads `catherine-g8z`; design note
//! `docs/design/sql-check-emitter-2026-12-29.md`) — compiles one
//! kernel-built model document into a deterministic vanilla-SQLite
//! script (banner-marked `SCHEMA` / `DATA` / `CHECKS`, one query per
//! accepted fact, a per-fact verdict of holds / fails / untested) so
//! bogart serving-side validation and aleandro grounding execute
//! catherine facts without importing the kernel.
//!
//! Responsibilities: [`emit_sql`] — the single public entry point.
//! Contract: byte-identical output for identical input, canonical
//! orders only, identifiers double-quoted verbatim and literals
//! single-quoted with doubling; an object/arrow namespace collision is
//! a labeled refusal, never a rename; the kernel parse/build runs
//! first, so what `catherine check` rejects, the emitter rejects with
//! the same labeled errors. The emitted script has no runtime kernel
//! dependency; this crate gains no runtime SQLite dependency (the
//! embedded engine is a test-only dev-dependency of the parity gate).
//!
//! Rationale: cross-source agreement is a path equation, not a
//! per-record rule — the pilot's citation-format mismatches ("9/2025"
//! vs "09/2025" resolving to different rows) are invisible to
//! per-record checks and flagged by path equations — and the triad's
//! `untested` arm exists so a gap cannot wear a pass: a fact whose
//! domain binds zero rows reports untested, never holds.
//!
//! This is a stub surface: the body is `todo!`, red-gated by
//! `tests/emit_sql_red.rs` until the emitter lands (vgp pattern).
//!
//! todo: implement per docs/design/sql-check-emitter-2026-12-29.md
//! §Emission layout; spec `add-sql-check-emitter`.

use crate::model::Model;

/// Compile a built model document into the SQLite check script (design
/// note §The contract and §Emission layout): `SCHEMA` (object tables,
/// arrow tables with `PRIMARY KEY (src)`, the report table), `DATA`
/// (the declared instance, canonical order), `CHECKS` (one query per
/// accepted fact across equations, keys, coproducts, pullbacks;
/// proposed constraints listed, not evaluated), ending in a
/// deterministic verdict `SELECT`. Refuses with the kernel's labeled
/// errors on documents that do not build, and with a labeled
/// naming-collision error when the object and arrow namespaces
/// collide.
///
/// todo: implement per docs/design/sql-check-emitter-2026-12-29.md
/// §Emission layout; the red tests pin the parity contract on the two
/// pinned aleandro norm-mutation fixtures.
pub fn emit_sql(model: &Model) -> String {
    let _ = model;
    todo!("docs/design/sql-check-emitter-2026-12-29.md §Emission layout")
}
