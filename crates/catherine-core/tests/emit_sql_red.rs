//! Purpose: the RED GATE for beads `catherine-g8z` — the SQL check
//! emitter (design note `docs/design/sql-check-emitter-2026-12-29.md`)
//! pinned before it exists. All tests are `#[ignore]`d at HEAD and
//! compile against the stub signature in `emit_sql`, so the tree
//! stays green while the gate stays red by intent; un-ignoring them
//! runs the stub's `todo!` (vgp pattern).
//!
//! Responsibilities: pin the emitted-text contract — three
//! banner-marked sections, arrow functionality as `PRIMARY KEY (src)`,
//! no foreign keys (an unresolvable endpoint is a finding, not a load
//! error), the report table, byte-identical repeat emission — and the
//! red shape: the seeded citation mismatch on
//! `norm_mutation_schema_red.ct.json` must be flagged exactly where
//! the kernel flags it (`eq-0` at `RecitalClaim#0`, witness values
//! OperationTarget#1 / OperationTarget#0, exit 3 at HEAD 2026-12-29).
//! The full parity gate (embedded SQLite executing the script against
//! the kernel's classification) lands with the implementing change
//! (spec `add-sql-check-emitter`, design Decision 4); these tests pin
//! the emitted-text contract that gate sits on.
//!
//! Rationale: the fixtures are pinned by the implementing wave (spec
//! task 1) under `crates/catherine-cli/tests/fixtures/emit_sql/`; the
//! paths below name the pinned locations, so the gate compiles now
//! and runs the moment the fixtures and the emitter land.

use catherine_core::emit_sql::emit_sql;
use catherine_core::parse::parse;

fn base_fixture() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../catherine-cli/tests/fixtures/emit_sql/norm_mutation_schema.ct.json"
    ))
    .expect("pinned base fixture (spec add-sql-check-emitter task 1)")
}

fn red_fixture() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../catherine-cli/tests/fixtures/emit_sql/norm_mutation_schema_red.ct.json"
    ))
    .expect("pinned red fixture (spec add-sql-check-emitter task 1)")
}

#[test]
#[ignore = "RED GATE catherine-g8z: SQL check emitter unbuilt (docs/design/sql-check-emitter-2026-12-29.md)"]
fn emitted_script_has_three_sections_and_arrow_functionality() {
    let model = parse(&base_fixture()).unwrap();
    let sql = emit_sql(&model);
    for banner in ["-- SCHEMA", "-- DATA", "-- CHECKS"] {
        assert!(sql.contains(banner), "missing banner: {banner}");
    }
    assert!(
        sql.contains("PRIMARY KEY (src)"),
        "arrow functionality must be DDL, not a query"
    );
    assert!(
        !sql.to_ascii_lowercase().contains("foreign key"),
        "no FKs: an unresolvable endpoint stays a finding, not a load error"
    );
    assert!(sql.contains("fact_report"), "the verdict report table");
}

/// The seeded citation mismatch, where the kernel flags it: the red
/// fixture's accepted equation `reportsOperation∘carriesEffect =
/// claimsEffect` fails at `RecitalClaim#0` — lhs
/// `tgt_v_293_2025_repeal_target_bc13a93d` (OperationTarget#1), rhs
/// `tgt_v_293_2025_recital_claim_b9977e8d` (OperationTarget#0).
#[test]
#[ignore = "RED GATE catherine-g8z: SQL check emitter unbuilt (docs/design/sql-check-emitter-2026-12-29.md)"]
fn red_fixture_seed_is_flagged_at_the_kernel_witness() {
    let model = parse(&red_fixture()).unwrap();
    let sql = emit_sql(&model);
    assert!(
        sql.contains("'rc_v_293_2025_recital_moder_2f18d339'"),
        "the seed row must be a flagged subject"
    );
    assert!(
        sql.contains("'tgt_v_293_2025_repeal_target_bc13a93d'"),
        "the lhs witness value (the operation's carried target)"
    );
    assert!(
        sql.contains("'tgt_v_293_2025_recital_claim_b9977e8d'"),
        "the rhs witness value (the recital's claimed target)"
    );
}

#[test]
#[ignore = "RED GATE catherine-g8z: SQL check emitter unbuilt (docs/design/sql-check-emitter-2026-12-29.md)"]
fn emission_is_byte_identical_across_calls() {
    let model = parse(&base_fixture()).unwrap();
    let first = emit_sql(&model);
    let second = emit_sql(&model);
    assert!(!first.is_empty(), "the emitted script has bytes");
    assert_eq!(first, second, "repeated emission must be byte-identical");
}
