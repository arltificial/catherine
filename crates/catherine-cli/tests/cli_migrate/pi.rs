//! Acceptance tests for the Π pushforward (`--direction pi`,
//! add-sigma-pi-migration task 2, beads `catherine-y95`): the product
//! over each target row's fiber, the `invented_default_row` finding for
//! the empty-fiber fixture, the fully-witnessed fixture staying clean,
//! and totality claims NOT borrowed from Π.
//!
//! Purpose: pin the product's failure mode end to end through the real
//! binary — one finding per invented default row, naming the target
//! row; the finding-bearing exit class; the human and JSON spellings.
//!
//! Rationale: Π invents where nothing supplied one — the empty-fiber
//! fixture keeps the invention observable (a `Config#2` row no source
//! row ever produced) and the negative side pins that totality ("every
//! ticket has a test") is keys+dangling's job: Π runs clean over the
//! partial-map fixture that `check` flags dangling.
use crate::common::{code, envelope, lost, run, stderr, stdout, try_run};
use serde_json::json;

/// The empty-fiber fixture (`migrate_pi_empty.ct.json`): Config#2's
/// fiber is empty — no Repo row pins pin1/pin2/pin3 at c2.
const PI_EMPTY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_pi_empty.ct.json"
);

/// The fully-witnessed fixture (`migrate_pi_witnessed.ct.json`): every
/// target row's fiber is non-empty.
const PI_WITNESSED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_pi_witnessed.ct.json"
);

/// The totality fixture (`migrate_pi_totality.ct.json`): `has_test` is
/// a partial map — a totality claim, NOT a product.
const TOTALITY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_pi_totality.ct.json"
);

/// The document without a `schema_map` (the bowling fixture) keeps its
/// labeled error under every direction.
const NO_MAP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/bowling.ct.json"
);

/// The Σ/Π fan-out fixture: `Repo#0` reaches `Config#0/#1/#2` and
/// `Repo#1` only `Config#0`; `Config#3`'s fiber is empty.
const FANOUT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/migrate_sigma_fanout.ct.json"
);

/// The Π payload IS the fiber product (CORR-003): one anchor row per
/// position (the position's first section, or the invented default row
/// where the fiber is empty — `Config#3` invents nothing) plus the
/// second section of `Config#0`'s two-row fiber, and Π's own
/// correspondence — not Δ's four-row payload.
#[test]
fn pi_constructs_the_fiber_product_payload() -> Result<(), Box<dyn std::error::Error>> {
    let out = try_run(&["migrate", FANOUT, "--direction", "pi", "--json"])?;
    assert_eq!(code(&out), 8, "the invented default row is a finding");
    let v = envelope("stdout", &stdout(&out))?;
    assert_eq!(
        v["data"]["rows"],
        serde_json::json!({"Config": 5}),
        "four anchors (one per position, #3 invented) plus Config#0's second section"
    );
    assert_eq!(
        v["data"]["row_map"],
        serde_json::json!({"Config": {"0": 0, "1": 4, "2": 2, "3": 3}}),
        "the base rows anchor their positions; Repo#1's image is its own section"
    );
    Ok(())
}

#[test]
fn pi_reports_one_invented_default_row_for_the_empty_fiber(
) -> Result<(), Box<dyn std::error::Error>> {
    let out = try_run(&["migrate", PI_EMPTY, "--direction", "pi", "--json"])?;
    assert_eq!(code(&out), 8);
    let v = envelope("stdout", &stdout(&out))?;
    let rows = lost(&v);
    assert_eq!(rows.len(), 1, "exactly one invented default row");
    assert_eq!(
        rows[0],
        json!({"label": "executed", "kind": "invented_default_row",
        "witness": {"object": "Config", "row": 2}})
    );
    Ok(())
}

#[test]
fn pi_invention_is_the_human_line() -> Result<(), Box<dyn std::error::Error>> {
    let out = run(&["migrate", PI_EMPTY, "--direction", "pi"]);
    let text = stdout(&out);
    assert!(
        text.contains("invented-default-row: Config#2 (empty fiber)"),
        "{text}"
    );
    assert!(text.contains("1 invented default row"), "{text}");
    Ok(())
}

#[test]
fn fully_witnessed_pi_run_is_clean() -> Result<(), Box<dyn std::error::Error>> {
    let out = try_run(&["migrate", PI_WITNESSED, "--direction", "pi", "--json"])?;
    assert_eq!(code(&out), 0);
    let v = envelope("stdout", &stdout(&out))?;
    assert!(lost(&v).is_empty());
    Ok(())
}

#[test]
fn a_totality_claim_is_not_reported_through_pi() -> Result<(), Box<dyn std::error::Error>> {
    // "every ticket has a test" is a surjectivity condition on
    // `has_test` — `check` reports it dangling (exit 4). Π must NOT
    // borrow it: t1's missing test leaves no Test row's fiber empty
    // (x0 is still reached by t0), so the product invents nothing.
    // The one finding is Δ's shared null-cell loss for t1's cell —
    // every direction carries it; the totality claim itself is not a
    // Π finding.
    let check = run(&["check", TOTALITY, "--json"]);
    assert_eq!(code(&check), 4, "check flags the dangling totality claim");
    let out = try_run(&["migrate", TOTALITY, "--direction", "pi", "--json"])?;
    let v = envelope("stdout", &stdout(&out))?;
    let rows = lost(&v);
    assert_eq!(
        rows,
        lost(&serde_json::json!({"data": {"lost": [
            {"label": "executed", "kind": "lost_row",
             "witness": {"object": "Ticket", "row": 1}}
        ]}})),
        "no invented default row for the totality claim"
    );
    Ok(())
}

#[test]
fn no_schema_map_is_still_the_labeled_error_under_pi() -> Result<(), Box<dyn std::error::Error>> {
    let out = run(&["migrate", NO_MAP, "--direction", "pi"]);
    assert_eq!(code(&out), 1);
    assert!(stderr(&out).contains("no_schema_map"));
    Ok(())
}
